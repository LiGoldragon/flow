// OpenCode 2.4.1 server plugin. These are raw harness observations, not
// proof of the interactive seat, its process birth, or native delivery.
import { spawn } from "node:child_process"
import { isAbsolute } from "node:path"

const named = value => typeof value === "string" && value.length !== 0
const hookFailure = () => new Error("flow-report: hook delivery failed")

function runHook(hook, configuration, input, signal) {
  // The hook needs its Flow identity, not the server or provider's credentials.
  const env = Object.fromEntries(["FLOW_ID", "HERDR_PANE_ID", "HERDR_SESSION", "HOME",
    "XDG_RUNTIME_DIR", "XDG_STATE_HOME", "XDG_CONFIG_HOME", "PATH"]
    .filter(key => key in process.env).map(key => [key, process.env[key]]))
  return new Promise((resolve, reject) => {
    const child = spawn(hook, [configuration], { env, signal, killSignal: "SIGKILL", stdio: ["pipe", "ignore", "ignore"] })
    let failed = false
    // EPIPE and spawn errors can precede close. Wait for close before the
    // next report; never log a child's diagnostic or command line.
    child.once("error", () => { failed = true })
    child.stdin.on("error", () => { failed = true })
    child.once("close", code => !failed && code === 0 ? resolve() : reject(hookFailure()))
    child.stdin.end(JSON.stringify(input))
  })
}

export default {
  id: "flow-report",
  async setup(context) {
    const { hook, configuration, session } = context.options ?? {}
    if (!named(hook) || !isAbsolute(hook) || !named(configuration) || !named(session)
        || [hook, configuration, session].some(value => value.includes("\0"))) {
      throw new Error("flow-report: expected an absolute hook path, configuration and native session")
    }
    const controller = new AbortController()
    const { signal } = controller
    const registrations = []
    const jobs = new Map()
    let started = false
    let execution
    let ended = false
    let pending = Promise.resolve()
    function enqueue(action) {
      const delivery = pending.then(() => {
        if (!signal.aborted && !ended) return action()
      })
      // Hook callbacks get the rejection. The event stream has no caller:
      // report the failure there too, without logging hook input or output.
      pending = delivery.catch(() => {
        if (!signal.aborted) console.error("flow-report: hook delivery failed")
      })
      return delivery
    }

    function report(hook_event_name, fields) {
      return runHook(hook, configuration, { hook_event_name, session_id: session, ...fields }, signal)
    }
    async function start() {
      if (!started) {
        await report("SessionStart")
        started = true
      }
    }
    function prompt(input) {
      if (input.sessionID !== session || !named(input.messageID) || typeof input.prompt?.text !== "string") return
      const fields = { prompt_id: input.messageID, prompt: input.prompt.text }
      return enqueue(async () => { await start(); await report("UserPromptSubmit", fields) })
    }
    function tool(input) {
      if (input.sessionID !== session || !named(input.tool)) return
      const tool_name = input.tool
      return enqueue(async () => { await start(); await report("PostToolUse", { tool_name }) })
    }

    async function observe({ type, data, durable }) {
      if (type === "experimental.job.updated") {
        // 2.4.1 puts the owner on data.info, not on the envelope.
        const job = data?.info
        if (job?.sessionID !== session || !named(job.id) || !named(job.kind)) return
        if (job.status === "running") {
          jobs.set(job.id, { id: job.id, type: job.kind, status: job.status, description: job.title ?? job.id })
        } else if (["completed", "cancelled", "error"].includes(job.status)) jobs.delete(job.id)
        return
      }
      if (data?.sessionID !== session || (durable && durable.aggregateID !== session)) return
      switch (type) {
        case "session.created":
          return start()
        case "session.execution.started":
          execution = {}
          return start()
        case "session.step.started":
          if (execution) {
            execution.message = data.assistantMessageID
            delete execution.text
          }
          return
        case "session.text.ended":
          if (execution && named(execution.message) && data.assistantMessageID === execution.message
              && typeof data.text === "string") execution.text = data.text
          return
        case "session.execution.succeeded":
        case "session.execution.failed":
        case "session.execution.interrupted": {
          // Never infer an execution at setup, at a prompt, or when the stream
          // ends. Only a terminal event paired with an observed native start
          // can report Stop. A failed/interrupted execution claims no reply.
          if (!execution) return
          const fields = { background_tasks: [...jobs.values()] }
          if (type === "session.execution.succeeded" && execution.text !== undefined) {
            fields.last_assistant_message = execution.text
          }
          execution = undefined
          return report("Stop", fields)
        }
        case "session.deleted":
          ended = true
          jobs.clear()
          execution = undefined
          return report("SessionEnd")
      }
    }

    let reader
    async function dispose() {
      controller.abort()
      try {
        await Promise.all(registrations.map(registration => registration.dispose()))
      } finally {
        await reader
        await pending
        jobs.clear()
        execution = undefined
      }
    }
    try {
      registrations.push(await context.session.hook("prompt", prompt))
      registrations.push(await context.tool.hook("execute.after", tool))
      const events = context.event.subscribe({ signal, types: [
        "experimental.job.updated", "session.created", "session.execution.started",
        "session.step.started", "session.text.ended", "session.execution.succeeded",
        "session.execution.failed", "session.execution.interrupted", "session.deleted",
      ] })
      reader = (async () => {
        try {
          for await (const event of events) {
            if (signal.aborted) break
            // enqueue has already recorded any hook failure and allows the
            // following observation to proceed.
            enqueue(() => observe(event))
            await pending
          }
        } catch {
          if (!signal.aborted) console.error("flow-report: native event stream failed")
        }
      })()
      return dispose
    } catch (error) {
      await dispose()
      throw error
    }
  },
}
