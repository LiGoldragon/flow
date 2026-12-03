import assert from "node:assert/strict"
import { test } from "node:test"
import { mkdtemp, rm, readFile, writeFile } from "node:fs/promises"
import { join } from "node:path"
import { tmpdir } from "node:os"
import plugin from "../../launcher/opencode/report/index.js"

const chosen = "ses_chosen"
function deferred() {
  let resolve
  const promise = new Promise(r => { resolve = r })
  return { promise, resolve }
}

async function server(t, { fail, missingHook = false, closeAfterStart = false } = {}) {
  const root = await mkdtemp(join(tmpdir(), "flow-report-test-"))
  t.after(() => rm(root, { recursive: true, force: true }))
  const path = join(root, "hook"), log = join(root, "calls")
  const configuration = JSON.stringify({ sample: "an argument with spaces and '$quotes'", log, fail, closeAfterStart })
  await writeFile(log, "")
  if (!missingHook) await writeFile(path, `#!${process.execPath}
const { appendFileSync, statSync } = require("node:fs");
(async () => {
  const options = JSON.parse(process.argv[2]);
  if (options.closeAfterStart && statSync(options.log).size) process.exit(0);
  const chunks = [];
  for await (const chunk of process.stdin) chunks.push(chunk);
  const input = JSON.parse(Buffer.concat(chunks));
  appendFileSync(options.log, JSON.stringify({argv: process.argv.slice(2), input}) + "\\n");
  if (input.hook_event_name === options.fail) {
    process.stderr.write("sensitive diagnostic");
    process.exitCode = 17;
  }
})()
`, { mode: 0o700 })
  const hooks = {}
  const register = async (name, callback) => {
    hooks[name] = callback
    return { dispose: () => { delete hooks[name] } }
  }
  let next = deferred()
  let signal
  const event = {
    async *subscribe(options) {
      signal = options.signal
      const done = () => next.resolve()
      signal.addEventListener("abort", done, { once: true })
      try {
        while (!signal.aborted) {
          const item = await next.promise
          next = deferred()
          if (!item) return
          assert.ok(options.types.includes(item.event.type))
          yield item.event
          item.handled.resolve()
        }
      } finally { signal.removeEventListener("abort", done) }
    },
  }
  const cleanup = await plugin.setup({
    options: { hook: path, configuration, session: chosen },
    session: { hook: register }, tool: { hook: register }, event,
  })
  let closed = false
  async function dispose() {
    if (closed) return
    closed = true
    await cleanup()
    assert.ok(signal.aborted)
    assert.deepEqual(hooks, {})
  }
  t.after(dispose)
  return {
    hooks, dispose,
    async emit(type, data, durable) {
      const handled = deferred()
      next.resolve({ event: { type, data, durable }, handled })
      await handled.promise
    },
    async input() {
      const text = (await readFile(log, "utf8")).trimEnd()
      return text ? text.split("\n").map(line => {
        const record = JSON.parse(line)
        assert.deepEqual(record.argv, [configuration])
        return record.input
      }) : []
    },
  }
}

const event = (hook_event_name, fields = {}) => ({ hook_event_name, session_id: chosen, ...fields })
const sessionID = chosen
const terminal = "session.execution.succeeded"
const prompt = (who, messageID, text) => ({ sessionID: who, messageID, prompt: { text } })

test("setup and disposal do not report a dry binding, execution or deletion", async t => {
  const s = await server(t)
  await s.dispose()
  assert.deepEqual(await s.input(), [])
})

test("prompt and tool hooks serialize exact-session reports without reporting tool contents", async t => {
  const s = await server(t)
  await Promise.all([
    s.hooks.prompt(prompt(chosen, "msg_1", "user text")),
    s.hooks["execute.after"]({ sessionID: chosen, tool: "read", input: "unreported", result: "unreported" }),
    s.hooks.prompt(prompt("nested", "msg_2", "foreign")),
    s.hooks["execute.after"]({ sessionID: "nested", tool: "bash" }),
    s.hooks.prompt({ sessionID, prompt: { text: "has no identity" } }),
  ])
  assert.deepEqual(await s.input(), [
    event("SessionStart"), event("UserPromptSubmit", { prompt_id: "msg_1", prompt: "user text" }),
    event("PostToolUse", { tool_name: "read" }),
  ])
})

test("two executions cannot borrow previous-turn text or another session's jobs", async t => {
  const s = await server(t)
  const scope = { sessionID }
  const job = (owner, status) => ({ info: { id: "job_1", sessionID: owner, status, kind: "subagent", title: "research" } })
  await s.emit("session.execution.started", scope)
  await s.emit("session.step.started", { ...scope, assistantMessageID: "asst_1" })
  await s.emit("session.text.ended", { ...scope, assistantMessageID: "asst_1", ordinal: 0, text: "turn one" })
  await s.emit("experimental.job.updated", job(chosen, "running"))
  await s.emit("experimental.job.updated", job("nested", "completed"))
  await s.emit(terminal, scope)
  await s.emit("session.execution.started", scope)
  await s.emit("session.step.started", { ...scope, assistantMessageID: "asst_2" })
  await s.emit("session.text.ended", { ...scope, assistantMessageID: "asst_1", text: "late previous text" })
  await s.emit("experimental.job.updated", job(chosen, "completed"))
  await s.emit(terminal, { sessionID: "nested" })
  await s.emit(terminal, {}, { aggregateID: chosen })
  await s.emit(terminal, scope, { aggregateID: "nested" })
  await s.emit(terminal, scope)
  await s.emit(terminal, scope)
  await s.emit("session.deleted", scope)
  assert.deepEqual(await s.input(), [
    event("SessionStart"),
    event("Stop", { last_assistant_message: "turn one", background_tasks: [
      { id: "job_1", type: "subagent", status: "running", description: "research" },
    ] }),
    event("Stop", { background_tasks: [] }), event("SessionEnd"),
  ])
})

test("failed and interrupted executions require a native start and claim no successful answer", async t => {
  const s = await server(t)
  await s.emit(terminal, { sessionID })
  for (const ending of ["session.execution.failed", "session.execution.interrupted"]) {
    await s.emit("session.execution.started", { sessionID })
    await s.emit("session.step.started", { sessionID, assistantMessageID: "asst" })
    await s.emit("session.text.ended", { sessionID, assistantMessageID: "asst", text: "unfinished" })
    await s.emit(ending, { sessionID })
  }
  assert.deepEqual(await s.input(), [event("SessionStart"), ...Array(2).fill(event("Stop", { background_tasks: [] }))])
})

test("a failed hook is reported without printing child output, prompt text or options", async t => {
  const s = await server(t, { fail: "UserPromptSubmit" })
  const errors = []
  t.mock.method(console, "error", (...fields) => errors.push(fields))
  await assert.rejects(s.hooks.prompt(prompt(chosen, "msg", "private text")), /^Error: flow-report: hook delivery failed$/)
  assert.deepEqual(errors, [["flow-report: hook delivery failed"]])
  await s.hooks["execute.after"]({ sessionID, tool: "read" })
  assert.equal((await s.input()).at(-1).hook_event_name, "PostToolUse")
})

test("an unspawnable absolute hook is reported without crashing the server", async t => {
  const s = await server(t, { missingHook: true })
  t.mock.method(console, "error", () => {})
  await assert.rejects(s.hooks.prompt(prompt(chosen, "msg", "x")), /hook delivery failed/)
})

test("an executable that closes stdin before consuming the report does not acknowledge the write", async t => {
  const s = await server(t, { closeAfterStart: true })
  t.mock.method(console, "error", () => {})
  await assert.rejects(s.hooks.prompt(prompt(chosen, "large", "x".repeat(2 ** 21))), /hook delivery failed/)
  assert.deepEqual(await s.input(), [event("SessionStart")])
})

test("configuration cannot substitute a relative executable or omit a session", async () => {
  for (const options of [{ hook: "flow-hook", session: chosen }, { hook: "/hook" }]) {
    await assert.rejects(plugin.setup({ options: { configuration: "one", ...options } }), /expected an absolute hook path/)
  }
})
