// Flow's part in OpenCode's server: it tells what a session was given, that a
// turn of it begins, also where nobody gave it anything, and when that is over,
// with the size it has then.
import { tell } from "../hooks.js"

export default {
  id: "flow.server",
  setup(ctx) {
    const sizes = new Map()
    // Only a session that is there, and is not a subagent's, is a flow's.
    const isOwn = async (sessionID) => {
      const session = await ctx.session.get({ sessionID }).catch(() => undefined)
      return session && !session.parentID
    }
    const listen = async () => {
      for await (const { type, data } of ctx.event.subscribe()) {
        const isGiven = type === "session.inbox.enqueued" && data.item.type === "user"
        const isBegun = type === "session.execution.started"
        const isOver = /^session\.execution\.(succeeded|failed|interrupted)$/.test(type) && data.reason !== "shutdown"
        if (type === "session.step.ended") {
          const { input, output, reasoning, cache } = data.tokens
          sizes.set(data.sessionID, input + output + reasoning + cache.read + cache.write)
        }
        if (!(isGiven || isBegun || isOver) || !(await isOwn(data.sessionID))) continue
        const told = { session_id: data.sessionID }
        if (isOver) await tell("stopped", { ...told, tokens: sizes.get(data.sessionID) })
        else await tell("prompted", { ...told, prompt: isGiven ? data.item.payload.text : "" })
      }
    }
    void listen()
  },
}
