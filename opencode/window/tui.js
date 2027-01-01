// Flow's part in OpenCode's window. Before that is shown, it opens the session
// of the flow in it. Then it has two keys for Flow: after the first, what is
// pasted and entered goes to the session past the line the living is typing,
// and the second stops a turn. What is given and begins with the naming is the title of
// the session from then on.
import { agent, keys, naming, tell } from "../hooks.js"

const { FLOW_SESSION, FLOW_MODEL, FLOW_EFFORT = "" } = process.env
let title = process.env.FLOW_TITLE

const open = async ({ session }, sessionID) => {
  const isThere = await session.get({ sessionID }).catch(() => undefined)
  if (isThere) {
    // What had waited there as it ended is given by Flow once more, his own lines
    // too: it would be begun on with the next that comes.
    for (const { type, id: inboxID, payload } of await session.inbox.list({ sessionID })) {
      if (type !== "user") continue
      const told = { session_id: sessionID, inbox_id: inboxID, is_taken_out: true }
      await tell("prompted", { ...told, prompt: payload.text })
      await session.inbox.cancel({ sessionID, inboxID })
    }
    const text = await tell("reopened", { session_id: sessionID })
    return session.synthetic({ sessionID, text, resume: false })
  }
  const [, providerID, id, variant] = /^([^/]+)\/([^#]+)#?(.*)$/.exec(FLOW_MODEL + FLOW_EFFORT)
  const model = { providerID, id, ...(variant && { variant }) }
  return session.create({ id: sessionID, title, agent, model, location: { directory: process.cwd() } })
}

export default {
  id: "flow.window",
  async setup({ client, data, keymap, renderer, ui }) {
    await open(client, FLOW_SESSION)
    ui.router.navigate({ type: "session", sessionID: FLOW_SESSION })
    // Herdr reads in the title of the pane how the flow's session is, whatever
    // the window shows.
    const isOpen = () => !["base", "autocomplete"].includes(keymap.mode.current())
    const isAtWork = () => data.session.status(FLOW_SESSION) === "running"
    const how = () => (isOpen() ? "open" : isAtWork() ? "at work" : "at rest")
    setInterval(() => renderer.setTerminalTitle(`${title} ${how()}`), 100)

    let given
    renderer.keyInput.on("paste", (pasted) => {
      if (given === undefined) return
      pasted.preventDefault()
      given += new TextDecoder().decode(pasted.bytes).replace(/\r\n?/g, "\n")
    })
    const enter = () => {
      const text = given
      given = undefined
      if (!text) return false
      if (text.startsWith(naming)) {
        title = text.slice(naming.length)
        return void client.session.update({ sessionID: FLOW_SESSION, title })
      }
      void client.session.prompt({ sessionID: FLOW_SESSION, text })
    }
    const commands = [
      { id: "flow.give", title: "What Flow gives follows", bind: keys.give, run: () => void (given = isOpen() ? undefined : "") },
      { id: "flow.enter", title: "Give it", bind: keys.enter, run: enter },
      { id: "flow.stop", title: "Stop the turn", bind: keys.stop, run: () => void client.session.interrupt({ sessionID: FLOW_SESSION, resume: true }) },
    ]
    keymap.layer(() => ({ mode: "global", priority: 1000, commands }))
  },
}
