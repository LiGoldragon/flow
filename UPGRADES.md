# Flow 1.14.0 — made again

The store of 1.10.4, and of each release since, is kept: see below what is
otherwise since each. After any Flow before that, the store starts empty, with
no `flow.memory` there. The permaflows are minted and edited again by the
signals that made them, and each thread is given its handover once, by
StartWith.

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

From 1.10.4 only the tuning is another. A word, and a Json
property, says by what the harness is told it, a flag or a variable of its
pane: what was `{ --model «» ModelName }` is `{ Flag.--model «» ModelName }`,
and `Json.{ --settings …` is `Json.{ Flag.--settings …`. And there is a third
harness, OpenCode, which is told by variables. It has no shell hooks: the two
plugins in `opencode/` stand in for them, and their folders are named in its
declaration. Its models are named with their provider in the settings, as
`openai/gpt-6-luna`.

From 1.10.6 the declarations are in Logos, generated with Logos Zero 55.0.0.
The generated Rust, the digests of the signals, the addresses and the Matrix
are the same.

From 1.10.7, and from 1.12.0 here, Nexus is 0.21.1 (`268ca5f`),
signal-curriculum-nexus 0.23.2 (`032a06e`) and the Translator 0.1.2
(`9c95fb4`), all generated with Logos Zero: no build fetches, compiles or runs
Ethos Zero any more. The generated Rust, the digests, the Matrix and the tuning
are the same. What shares a Nexus with this is pinned to the same one.

From 1.11.5 the domains have 28 names more, those of the threads of 29
December. The store, `settings.signal` and `programs.signal` are kept, and what
is there under Ethos or any other former name is read as before. The digests of
the ordinary signal and of the meta signal are others: what calls the Nexus on
either is of this release too.

A thread that runs on over the switch keeps the hook its harness was started
with, and a former hook cannot read an address with one of the new names: it
takes the prompt for something he typed. The Nexus never hears that the message
is there, and gives it again and again, each time a turn of the model. So the
tuning names `flow-hook` and `flow-mcp` by a link to the release, which goes
over with the switch, and not by the path of one release, nor by PATH. A
thread that was started without that link is given a HarnessReset after the
switch, before anyone with a new name writes to it. This holds for each later
release with new names.

The store knows an added word by its place too, which is another now:
`{ Assistance openCode }` would come up as `{ Assistance Avatar }`, and so
would `{ Assistance haiku }`: the two would be one, also in what they asked. So
before the switch each address with an added word is given, by EditPermaflow, a
former name that nothing has; after it, its own again. An added word in the
settings, of the Outsider or the Investigator, is another in the same way:
ReadSettings shows it, and Configure sets it again.

From 1.14.0 each harness in the tuning says the way it is reached, after all
else: what was `[ esc ] [ ctrl+s ] []` is `Pane.{ [ esc ] [ ctrl+s ] [] }`. And
there is a fourth harness, Hermes, by `Gateway`: see below. An answer may be
Refused.Gateway or Refused.Untaken, so the digests of the two signals are
others. The store and `settings.signal` are kept.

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

Herdr needs the rules of `runs/claude.toml`, `runs/codex.toml` and
`runs/opencode.toml` after its own, in `agent-detection/`: without them it calls most open menus idle. A
message sent into such a menu is not lost, but waits until something else
happens there. Of OpenCode it would see only what the window shows, which may
be another session: those rules read in the title of its pane how the thread's
own is, as `opencode/window` writes it.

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

In OpenCode a thread has its own session alone, whatever its window shows. One
he begins there with `/new`, or opens from the list, is his: Flow puts nothing
into it, and is not told what he types there.

What he has half typed in a pane is lost where that pane is closed.

A harness that is stopped before its model has said a word puts what it was
given back before whoever stopped it, to be edited. An Interrupt puts that in
again with its own message. Where he pressed Escape himself it is his, to send
again or to clear; the next flow is told of it all the same.

# Hermes

Its threads are in one gateway of Hermes 1.0.6, which has a home of its own and
runs by itself, as Herdr does; Flow attaches to it. `runs/hermes.yaml` is that
home's `config.yaml`, whole, but for the model, the place, and the words of the
tool, which are those of the tuning. The folder `hermes/` is linked there as
`plugins/flow`: it puts the flow's prompt into each request, and gives the tool.
No `FLOW_` variable is in the gateway's environment: it is that of all its
threads.

- There is no pane. He opens a window on a thread wherever he likes, with the
  session that Read shows: `hermes --tui --resume <session>`. What he has open
  there, or has half typed, holds no message back.
- Before each prompt the plugin is asked whether the flow's prompt takes. Where
  it does not, a start is Refused.Untaken; for a flow that runs, the message
  waits for the next one, and the journal says why.
- A thread there calls Flow by its tool alone: in a shell of Hermes the `flow`
  command is refused.
- The one provider of its home is that of all its threads.
- Hermes goes by the word `Pi` in both datoms, until the Target of
  signal-curriculum-nexus has its own.

# The runs

`runs/run.sh`, on a machine with Claude, Codex, OpenCode, Hermes and Herdr, builds the pair and
runs it with them, the model alone being played: a day of messages up to the
next flow; turns that end by Escape, a fault of the model, a kill and a boot;
an open menu and his own editor; what he types at a refresh; and a storm of
messages with refreshes in it. All twenty, five for each harness, take under
five minutes.
