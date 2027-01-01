// What Flow has a harness tell it, told by its hooks as Claude and Codex do.
// All that is Flow's stands in the variables of the pane, as it is declared.
import { spawn } from "node:child_process"

export const { agent, keys, naming, hooks } = JSON.parse(process.env.FLOW_PLUGIN)

const run = (command, told) =>
  new Promise((said) => {
    const hook = spawn("sh", ["-c", command], { stdio: ["pipe", "pipe", "ignore"] })
    let words = ""
    hook.stdout.on("data", (some) => (words += some))
    hook.stdout.on("end", () => said(words))
    hook.stdin.end(JSON.stringify(told))
  })

/** Runs the hooks of this, and gives what they have to say to the model: one that finds
 * nobody to tell has said all, and waits on by itself. */
export const tell = async (name, told) => {
  const commands = hooks[name].flatMap((of) => of.hooks).map((hook) => hook.command)
  const said = await Promise.all(commands.map((command) => run(command, told)))
  return said.join("").trim()
}
