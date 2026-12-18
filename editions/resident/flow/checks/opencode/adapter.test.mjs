import assert from 'node:assert/strict'
import { execFile } from 'node:child_process'
import { access, mkdir, mkdtemp, readFile, rm, stat, writeFile } from 'node:fs/promises'
import { tmpdir } from 'node:os'
import { join } from 'node:path'
import { fileURLToPath } from 'node:url'
import { test } from 'node:test'
import { promisify } from 'node:util'

const execute = promisify(execFile)
const packageBin = process.env.FLOW_OPENCODE_ADAPTER
const adapter = fileURLToPath(new URL('../../launcher/opencode/adapter.mjs', import.meta.url))
const source = await readFile(new URL('./fake-opencode.mjs', import.meta.url), 'utf8')

async function fixture(t, mode = 'happy') {
  const root = await mkdtemp(join(tmpdir(), 'flow-opencode-adapter-'))
  t.after(() => rm(root, { recursive: true, force: true }))
  const directory = join(root, 'work'), configurationRoot = join(root, 'config')
  await Promise.all([mkdir(directory), mkdir(configurationRoot)])
  const executable = join(root, 'fake-opencode.mjs')
  await writeFile(executable, '#!' + process.execPath + '\n' + source.slice(source.indexOf('\n')+1), { mode: 0o700 })
  const plan = {
    executable, directory, configurationRoot, hook: join(root, 'hook'), session: 'ses_0123456789abCdefghijklmnop', agent: 'seat',
    model: 'openai/gpt-test', effort: 'medium', systemPrompt: 'system markers with spaces', hookConfiguration: 'configuration',
    autoApprove: false, startupTimeoutMs: mode === 'startup-timeout' ? 500 : 8000, shutdownTimeoutMs: 500, retryIntervalMs: 10,
  }
  const planFile = join(root, 'plan.json')
  await writeFile(planFile, JSON.stringify(plan))
  const marker = join(root, 'tui.json')
  const env = { PATH: process.env.PATH, HOME: root, FAKE_MODE: mode, FAKE_TUI_MARKER: marker }
  const run = () => execute(packageBin || process.execPath, packageBin ? [planFile] : [adapter, planFile], { env, timeout: 20000 })
  return { root, marker, plan, run, owned: join(configurationRoot, plan.session) }
}

test('native order: read agent after delayed discovery, open chosen session, attach empty TUI, reap and reopen', async t => {
  const f = await fixture(t, 'lookup-404-once')
  for (let i = 0; i < 2; ++i) {
    const { stdout, stderr } = await f.run()
    assert.equal(stdout + stderr, '')
    const tui = JSON.parse(await readFile(f.marker))
    assert.deepEqual(tui.args, ['--server', tui.args[1], '--session', f.plan.session, f.plan.directory])
    assert.equal(tui.authenticated, true)
    assert.equal(await access(f.owned).then(() => true, () => false), false)
  }
})

for (const mode of ['lookup-500', 'wrong-agent', 'wrong-model', 'wrong-system', 'wrong-location', 'session-500', 'session-mismatch', 'resumed-model-mismatch', 'subagent', 'startup-timeout']) {
  test(mode + ': no TUI, no server password in diagnostics, only owned directory removed', async t => {
    const f = await fixture(t, mode)
    await writeFile(join(f.plan.configurationRoot, 'other-launch'), 'untouched')
    await assert.rejects(f.run(), e => e.code === 1 && !e.killed && !(e.stdout + e.stderr).includes('synthetic-listener-password'))
    await assert.rejects(access(f.marker))
    await assert.rejects(access(f.owned))
    assert.equal(await readFile(join(f.plan.configurationRoot, 'other-launch'), 'utf8'), 'untouched')
  })
}

test('cannot replace or clean another open configuration for the chosen session', async t => {
  const f = await fixture(t)
  await mkdir(f.owned)
  await writeFile(join(f.owned, 'held'), 'keep')
  await assert.rejects(f.run())
  assert.equal((await stat(join(f.owned, 'held'))).isFile(), true)
})
