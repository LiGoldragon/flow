#!/usr/bin/env node
import { createServer } from 'node:http'
import { readFileSync, writeFileSync } from 'node:fs'
import { join } from 'node:path'
const args = process.argv.slice(2), mode = process.env.FAKE_MODE
const password = 'synthetic-listener-password'
const config = JSON.parse(readFileSync(join(process.env.OPENCODE_CONFIG_DIR, 'opencode.json')))
const agent = config.default_agent, session = config.plugins[0].options.session
const directory = process.cwd(), declaration = config.agents[agent]
const [selected, variant] = declaration.model.split('#')
const [providerID, id] = selected.split('/')
if (args[0] !== 'serve') {
  writeFileSync(process.env.FAKE_TUI_MARKER, JSON.stringify({ args, authenticated: process.env.OPENCODE_PASSWORD === password }))
} else if (mode === 'startup-timeout') {
  setInterval(() => {}, 1000)
} else {
  let seen = false, resolved = false
  const server = createServer(async (request, response) => {
    const answer = (status, data) => response.writeHead(status, { 'content-type': 'application/json' }).end(JSON.stringify(data))
    if (request.headers.authorization !== 'Basic ' + Buffer.from('opencode:' + password).toString('base64')) return answer(401)
    if (request.method === 'GET' && request.url === '/api/agent/' + encodeURIComponent(agent)) {
      if (mode === 'lookup-500') return answer(500)
      if (mode === 'lookup-404-once' && !seen) { seen = true; return answer(404) }
      resolved = true
      return answer(200, { location: { directory: mode === 'wrong-location' ? '/' : directory },
        data: { id: mode === 'wrong-agent' ? 'other' : agent, mode: mode === 'subagent' ? 'subagent' : 'primary',
          model: { providerID, id: mode === 'wrong-model' ? 'else' : id, variant },
          system: mode === 'wrong-system' ? 'else' : declaration.system } })
    }
    if (request.method === 'POST' && request.url === '/api/session') {
      const chunks = []
      for await (const chunk of request) chunks.push(chunk)
      const body = JSON.parse(Buffer.concat(chunks))
      if (!resolved || body.id !== session || body.agent !== agent || body.model?.providerID !== providerID || body.model.id !== id || body.model.variant !== variant || mode === 'session-500') return answer(500)
      return answer(200, { data: { id: mode === 'session-mismatch' ? 'wrong' : session, agent, model: mode === 'resumed-model-mismatch' ? { providerID, id: 'other' } : body.model, location: { directory } } })
    }
    return answer(400)
  })
  server.listen(0, '127.0.0.1', () => {
    const port = server.address().port
    process.stdout.write('server listening on http://127.0.0.1:' + port + '\nserver pass')
    setImmediate(() => process.stdout.write('word ' + password + '\n'))
  })
}
