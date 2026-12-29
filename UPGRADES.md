# Flow 1.10.7 — Nexus of the Logos release

Nexus is 0.21.1 (`268ca5f`), signal-curriculum-nexus 0.23.2 (`032a06e`) and the
Translator 0.1.2 (`9c95fb4`), all generated with Logos Zero: no build fetches,
compiles or runs Ethos Zero any more. The generated Rust, the digests, the
Matrix and the tuning are the same. What shares a Nexus with this is pinned to
the same one.

# Flow 1.10.6 — Logos declarations

The declarations and their generation check now use Logos Zero 55.0.0.
Generated Rust, Signal digests, faculty addresses and the Matrix format are unchanged.

# Flow 1.10.5 — made again

The store starts empty, with no `flow.memory` there: this opens none of a Flow
before it. The permaflows are minted and edited again by the signals that made
them, and each thread is given its handover once, by StartWith.

Both programs run in one directory, their place, and take no argument:

| in the place | whose | what it is |
|---|---|---|
| `flow.memory` | the Nexus | the Matrix |
| `settings.signal` | the Nexus | what it decides by, read as it starts |
| `programs.signal` | the translator | what it does things with, read at each call |
| `nexus`, `nexus-meta` | the Nexus | sockets, in signal |
| `translator`, `translator-meta`, `tuning` | the translator | sockets, in datoms |

`flow-compile`, run in the place before the first start, makes the two
`.signal` files from `settings.datom` and `programs.datom`. A unit takes away
its own sockets before each start. The two may start in any order, after
Herdr: the Nexus waits for its translator. The two, and every Nexus that calls
this one, are of one release.

What the tuning says otherwise than for 1.7.1; `runs/programs.datom` is one,
whole, and its text of the tool is to be taken over:

| where | was | is |
|---|---|---|
| Herdr | a socket and two times | and a third: 1500, the milliseconds it has to stay at rest |
| a hook | `Rested` | `Stopped` |
| Claude's hooks | `PreToolUse` | none |
| Codex's arguments | `-c tui.animations=false` | none: with it Herdr never sees Codex at work |
| the end of a harness | an AgentStatus | none |

The settings have one number more, after the models: how many tokens before its
refresh size a flow is asked for its handover, 20000. Their last number is no
longer the time until a reminder is tried again: it is how long a harness may
take to say it has what it was given, 5000.

Herdr needs the rules of `runs/claude.toml` and `runs/codex.toml` after its
own, in `agent-detection/`: without them it calls most open menus idle. A
message sent into such a menu is not lost, but waits until something else
happens there.

What is otherwise than before, to who uses it:

- A Send is put in at once, also in a turn. It waits only where a menu is
  open, he writes his line in his own editor, a handover is being written, or
  a refresh is due.
- Read shows what waits, and what was given and is not covered by a handover
  yet, each under its id.
- What the harness was given in a turn that was cut, by a kill, a boot, a
  HarnessReset or a Renew, is given again under the same id. A Refresh cuts no
  turn, and gives nothing again: it tells the next flow what the one before
  was given since its handover.
- HandoverRequest, RefreshFailed and Typed have an id, as all that is
  delivered.
- What was asked, and what is due, is the asker's still where its address has
  passed to another. A Result or a Done sent to anyone else is
  Refused.AskedBy, with the asker's address. A Result closes a Question, and a
  Done a Task.
- What SendFlow sends reaches that flow alone, also where a refresh is due.
  Once the next flow is being started it is Refused.Replaced; what was taken
  before that, and the flow ended without, comes back to its sender as
  Refused, under its id.
- What one SendSeveral sends to one address is in one prompt.
- A translator with no tuning answers Untuned.
- What the tool cannot read is a fault of the call, to the harness too: before,
  a model took it for done.
- What the turn began with in which a flow kept its handover is covered by it:
  the next flow is not told it. A smaller model did such an order again.
- A flow whose modules give no system prompt has the harness's own. Codex did
  not start with an empty one.

What he has half typed in a pane is lost where that pane is closed.

A harness that is stopped before its model has said a word puts what it was
given back before whoever stopped it, to be edited. An Interrupt puts that in
again with its own message. Where he pressed Escape himself it is his, to send
again or to clear; the next flow is told of it all the same.

# The runs

`runs/run.sh`, on a machine with Claude, Codex and Herdr, builds the pair and
runs it with them, the model alone being played: a day of messages up to the
next flow; turns that end by Escape, a fault of the model, a kill and a boot;
an open menu and his own editor; what he types at a refresh; and a storm of messages with
refreshes in it. All ten, five for each harness, take under four minutes.
