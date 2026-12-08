// One foreground OpenCode seat. Creating a session and starting a TUI are
// not a registration, a prompt submission, or a receipt from the model.
import { spawn } from 'node:child_process'
import { lstat, mkdir, readFile, realpath, rm, writeFile } from 'node:fs/promises'
import { isAbsolute, join } from 'node:path'
import { fileURLToPath, pathToFileURL } from 'node:url'
import { createInterface } from 'node:readline'
import { setTimeout as delay } from 'node:timers/promises'

const plugin = fileURLToPath(new URL('./report/', import.meta.url))

function requireThat(condition, message) {
  if (!condition) throw new Error(message)
}

function checkPlan(plan) {
  for (const field of ['executable', 'directory', 'configurationRoot', 'hook']) {
    requireThat(typeof plan[field] === 'string' && isAbsolute(plan[field]), field + ' must be an absolute path')
  }
  for (const field of ['startupTimeoutMs', 'shutdownTimeoutMs', 'retryIntervalMs']) {
    requireThat(Number.isSafeInteger(plan[field]) && plan[field] > 0 && plan[field] <= 0x7fffffff, field + ' must be a positive timer duration')
  }
  requireThat(/^ses_[0-9a-f]{12}[a-zA-Z0-9]{14}$/.test(plan.session), 'invalid native session')
  requireThat(typeof plan.agent === 'string' && /^[a-zA-Z0-9_-]+$/.test(plan.agent), 'invalid agent name')
  requireThat(typeof plan.model === 'string' && /^[^\s/#]+\/[^\s#]+$/u.test(plan.model), 'expected a provider/model')
  requireThat(typeof plan.effort === 'string' && !/[#\s]/u.test(plan.effort), 'invalid model variant')
  requireThat(typeof plan.systemPrompt === 'string' && typeof plan.hookConfiguration === 'string' && plan.hookConfiguration.length > 0, 'missing system prompt or hook configuration')
  requireThat(typeof plan.autoApprove === 'boolean', 'autoApprove must be specified')
}

class NativeChild {
  constructor(executable, args, options) {
    this.process = spawn(executable, args, options)
    this.closed = new Promise(resolve => {
      this.process.once('error', () => resolve({ code: null, error: 'native executable failed' }))
      this.process.once('close', (code, signal) => resolve({ code, signal }))
    })
  }

  async stop(grace) {
    if (this.process.pid === undefined || this.process.exitCode !== null || this.process.signalCode !== null) return this.closed
    this.process.kill('SIGTERM')
    const timer = setTimeout(() => this.process.kill('SIGKILL'), grace)
    try { await this.closed } finally { clearTimeout(timer) }
  }
}

class NativeServer {
  constructor(child) {
    this.child = child
  }

  // OpenCode prints its generated *local server* password on stdout. Neither
  // that stream nor a request with authorization may go to the pane or logs.
  async listen(signal) {
    const lines = createInterface({ input: this.child.process.stdout, crlfDelay: Infinity })
    const cancel = () => lines.close()
    signal.addEventListener('abort', cancel, { once: true })
    try {
      signal.throwIfAborted()
      for await (const line of lines) {
        const listening = /^server listening on (http:\/\/127\.0\.0\.1:[0-9]+)\/?$/.exec(line)
        if (listening) this.url = new URL(listening[1])
        const credential = /^server password (\S+)$/.exec(line)
        if (credential) this.password = credential[1]
        if (this.url && this.password) return
      }
      signal.throwIfAborted()
      throw new Error('OpenCode closed its startup stream before announcing a private listener')
    } finally {
      signal.removeEventListener('abort', cancel)
      lines.close()
      this.child.process.stdout.resume()
    }
  }

  async request(path, signal, body) {
    const authorization = Buffer.from('opencode:' + this.password).toString('base64')
    const response = await fetch(new URL(path, this.url), {
      method: body === undefined ? 'GET' : 'POST', signal, redirect: 'error',
      headers: { Authorization: 'Basic ' + authorization, 'Content-Type': 'application/json' },
      body: body === undefined ? undefined : JSON.stringify(body),
    })
    if (!response.ok) {
      await response.body?.cancel()
      return { status: response.status }
    }
    // SyntaxError from JSON.parse may quote the response. Do not pass it
    // through: the document may contain a private prompt or native secret.
    let value
    try { value = await response.json() } catch { throw new Error('invalid OpenCode API response') }
    return { status: response.status, value }
  }

  async open(plan, signal) {
    // Agent discovery is asynchronous. Do not let OpenCode silently choose
    // its build agent because the requested agent has not been registered.
    let answer
    do {
      answer = await this.request('/api/agent/' + encodeURIComponent(plan.agent), signal)
      if (answer.status === 404) await delay(plan.retryIntervalMs, undefined, { signal })
    } while (answer.status === 404)
    requireThat(answer.status === 200, 'agent lookup refused (HTTP ' + answer.status + ')')
    const agent = answer.value?.data
    const matchesModel = model => model && model.providerID + '/' + model.id === plan.model && (model.variant ?? '') === plan.effort
    requireThat(agent?.id === plan.agent && ['primary', 'all'].includes(agent.mode) && matchesModel(agent.model) && agent.system === plan.systemPrompt, 'effective agent, model, variant or system prompt differs from launch')
    requireThat(answer.value.location?.directory === plan.directory, 'agent resolved at a different directory')

    const session = await this.request('/api/session', signal, { id: plan.session, agent: plan.agent, model: agent.model })
    requireThat(session.status === 200, 'session open refused (HTTP ' + session.status + ')')
    const opened = session.value?.data
    requireThat(opened?.id === plan.session && opened.agent === plan.agent && opened.location?.directory === plan.directory && !opened.parentID && matchesModel(opened.model), 'created or resumed session differs from launch')
  }
}

export async function runSeat(plan) {
  checkPlan(plan)
  const directory = await realpath(plan.directory)
  plan = { ...plan, directory }
  // Atomic acquisition. A second opener cannot overwrite or clean a running
  // seat's config. An unclean death leaves evidence rather than taking over.
  const parent = await realpath(plan.configurationRoot)
  const custody = await lstat(parent)
  requireThat(custody.isDirectory() && custody.uid === process.getuid() && !(custody.mode & 0o022), 'configuration root must be owned and not writable by others')
  const config = join(parent, plan.session)
  await mkdir(config, { mode: 0o700 })
  const acquired = await lstat(config, { bigint: true })
  const stop = new AbortController()
  const abort = () => stop.abort(new Error('seat interrupted'))
  const signals = ['SIGHUP', 'SIGTERM', 'SIGINT']
  for (const name of signals) process.on(name, abort)
  let serverChild, tui
  try {
    const env = { ...process.env, OPENCODE_CONFIG_DIR: config }
    // Never propagate a parent's local-server password into a new server.
    delete env.OPENCODE_PASSWORD
    delete env.OPENCODE_SERVER_PASSWORD
    const model = plan.model + (plan.effort ? '#' + plan.effort : '')
    const document = {
      model, default_agent: plan.agent,
      agents: { [plan.agent]: { model, system: plan.systemPrompt } },
      plugins: [{ package: plugin, options: { session: plan.session, hook: plan.hook, configuration: plan.hookConfiguration } }],
    }
    await writeFile(join(config, 'opencode.json'), JSON.stringify(document), { flag: 'wx', mode: 0o600 })
    stop.signal.throwIfAborted()
    serverChild = new NativeChild(plan.executable, ['serve', '--hostname', '127.0.0.1', '--port', '0'], {
      cwd: directory, env, stdio: ['ignore', 'pipe', 'ignore'],
    })
    const startup = AbortSignal.any([stop.signal, AbortSignal.timeout(plan.startupTimeoutMs)])
    const server = new NativeServer(serverChild)
    await server.listen(startup)
    await server.open(plan, startup)
    startup.throwIfAborted()
    const args = ['--server', server.url.origin, '--session', plan.session]
    if (plan.autoApprove) args.push('--auto')
    args.push(directory)
    tui = new NativeChild(plan.executable, args, { cwd: directory, env: { ...env, OPENCODE_PASSWORD: server.password }, stdio: 'inherit' })
    let onAbort
    try {
      const end = await Promise.race([
        tui.closed.then(result => ({ tui: result })),
        serverChild.closed.then(() => ({ error: 'OpenCode server ended with its seat open' })),
        new Promise(resolve => {
          onAbort = () => resolve({ error: 'seat interrupted' })
          stop.signal.addEventListener('abort', onAbort, { once: true })
          if (stop.signal.aborted) onAbort()
        }),
      ])
      if (end.error) throw new Error(end.error)
      requireThat(end.tui.code === 0, end.tui.error ?? 'OpenCode TUI exited unsuccessfully')
    } finally {
      stop.signal.removeEventListener('abort', onAbort)
    }
  } finally {
    try {
      await Promise.all([tui?.stop(plan.shutdownTimeoutMs), serverChild?.stop(plan.shutdownTimeoutMs)])
      const current = await lstat(config, { bigint: true })
      requireThat(current.dev === acquired.dev && current.ino === acquired.ino, 'configuration claim changed; refusing to remove replacement')
      await rm(config, { recursive: true })
    } finally {
      for (const name of signals) process.off(name, abort)
    }
  }
}

if (process.argv[1] && pathToFileURL(process.argv[1]).href === import.meta.url) {
  try {
    requireThat(process.argv.length === 3, 'usage: flow-opencode-adapter LAUNCH-PLAN')
    let plan
    try { plan = JSON.parse(await readFile(process.argv[2], 'utf8')) }
    catch { throw new Error('could not read launch plan') }
    await runSeat(plan)
  } catch (error) {
    // Never print the server announcement, native HTTP body, plan or argv.
    console.error('flow-opencode-adapter: ' + error.message)
    process.exitCode = 1
  }
}
