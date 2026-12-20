# Flow Nexus

Flow Nexus starts, restarts, delivers to, stops, lists, and resolves flows,
and is the only writer into their panes. `flow-nexus-daemon` is the
long-running process, started with its place; `flow` is its ordinary
client, `flow-meta` its privileged client, and `flow-hook` the
hook Claude Code runs in every Claude flow. The Nexus persists Flow identity
and policy in one Sema store, and its sockets carry only length-prefixed rkyv
Signal archives.

The wire contracts are independent repositories:

- `signal-flow` defines `Start`, `Refresh`, `Stop`,
  `List`, `ResolveRecipient` for Message Nexus routing, `ResolveCaller`,
  which names the flow, aspect and model of the process that calls,
  and `Observe.Agent`, a flow's authoritative seat state on open and on each
  change. For Codex, the whole loaded parent/child family is read: an active
  descendant keeps an otherwise idle parent `Working` until the last active
  descendant rests.
  A frame that decodes as no Input, an earlier hook's Report among them, is
  answered `FrameRefused` with its caller's process and seat and recorded;
  `Observe.Undecodable` shows every record and each new one.
  `Observe.TurnEnds` sends the last turn end of each harness, then each
  turn end (a Claude Stop in its own session, a Codex turn completed) with
  the metaflow's Address, the harness and the flow.
  `Observe.Metaflows` sends the metaflows as `Metaflows` lists them, then,
  at each commit that changes them, each metaflow that changed as it now
  stands (`MetaflowChanged`) and the Address of each no longer listed
  (`MetaflowGone`); `Metaflows` stays the one-shot read.
  Nothing on the ordinary socket writes into a pane.
  Ordinary `Send` returns `SendAccepted` when the request is durably
  admitted. Keep its request ID and cursor. `ObserveSends.None` opens a
  stream with the current durable snapshot; `ObserveSends.Some.<cursor>`
  opens it with changes after that cursor, and later changes keep arriving.
  For one bounded read use `SnapshotSends.None` or
  `SnapshotSends.Some.<cursor>` instead. It returns exactly one
  `SendsSnapshotted.VisibleSendObservation` frame and the connection closes.
  Both forms expose the same public Address projection and durable cursor;
  match the original request ID rather than sending the request again.
- `meta-signal-flow` defines `Configure`, reset-credit consumption, the
  override panel at its root (`SetState`, `CrystallizeNow`, `Renew`,
  `Close`, `Deliver`, `Unlock`, `Forget`, `Hold`, `Resume`), and the pane
  writes: `TypeMessage`, `Vet`, `Command`, plus `ResolvePeer`.

The ordinary client accepts exactly one inline `Input` Datom from the
`signal-flow` contract. `Start` and `Replace` also require the caller to name
the selected SYSTEM modules explicitly; use an empty vector when none are
selected. This CLI-only list filters those exact names from the resolver's
expanded USER skill vector. It does not change the typed profile or inspect
the supplied precomposed SYSTEM file.

```sh
flow '<one inline Input datom>'
flow --system-modules '[ spirit-core vision-design ]' '<one inline Start or Replace Input datom>'
flow --system-modules '[]' '<one inline Start or Replace Input datom>'
```

`Rehearse` carries the same declared `LaunchRequest` as `Launch`. It reads the
metaflow's configuration and composed context, then returns the one final
native invocation without creating a pane, thread, identity, prompt fd, file,
registration, queue entry, or lifecycle record. Every argv word is
single-quoted, including semantic placeholders such as `'<flow-id>'`,
`'<pane>'`, `'<prompt-fd>'`, and `'<thread>'`; a manual runner supplies those
resources before invoking the result.

Each metaflow may configure a `HarnessFlags.String`. Its words form the final
harness-option tail after effort. Unquoted whitespace separates words; single
quotes preserve their entire interior; double quotes preserve whitespace and
only interpret backslash before dollar, backtick, double quote, backslash, or
newline; outside quotes backslash protects the next character and continues a
line before newline. Quoted empty words are kept. The syntax performs no
expansion, substitution, evaluation, assignment, comment, or operator
interpretation, so `Artifact*`, `#`, `;`, `|`, and `>` are literal words.
Unclosed quotes and incomplete trailing escapes are typed refusals before any
launch effect.

The ordinary pane operations use the same typed edge:

```sh
flow 'Stop.00f95a'
flow 'Metaflows'
flow 'Observe.Agent.00f95a'
flow 'Observe.Undecodable'
flow 'Observe.TurnEnds'
flow 'Observe.Metaflows'
flow-meta 'ObserveConfiguration'
```

A Nexus is started with one datom, its place's name: `flow-nexus-daemon
main`. Before any socket opens it reads its place from its place file,
`$XDG_CONFIG_HOME/nexus/main/flow-nexus.signal` (`~/.config` when the
variable is unset): one framed signal holding the Place every Nexus shares
(translator's placement), the place name, Runtime (its sockets `flow.sock`
and `flow-meta.sock`) and State (its memory `flow.sema`). The place file is
the Place alone, found by the place name and the standard configuration home,
and nothing else is read to find it: with no file, or one that is not one
framed Place of this place's or holds a relative directory, the Nexus is
refused naming the file, and does not start. No default place is resolved
from `XDG_RUNTIME_DIR` or `XDG_STATE_HOME`. One tool compiles the place file from datom for every Nexus,
translator's `nexus-configure`:

```sh
echo '{ main /run/user/1001/nexus/main /home/li/.local/state/nexus/main }' > place.datom
nexus-configure "{ place.datom «$HOME/.config/nexus/main/flow-nexus.signal» }"
```

Beside `flow-nexus.signal`, the daemon requires
`flow-nexus-native-prompt-receipt-wait-ms.datom`: one positive integer Datom,
in milliseconds. For example `60000` declares a 60-second observation wait
for either harness. The shared Place and CLI selectors are unchanged.
The daemon also reads `flow-nexus-store-backup-directory.datom` beside it, one
datom holding an absolute directory path (`/var/backups/flow`), absent when
none is declared. Before it opens a store an older Matrix format wrote, it
copies the store there, as `flow-<major>.<subversion>.<revision>.sema`,
verifies the copy and logs one line; with no directory declared it refuses to
start. See UPGRADES.md, Flow 0.95.1.

An accepted prompt transport can precede native input; this wait expires
as `LaunchPending` for the same launch, not as permission to resend or close
its pane.


The executable holds no configuration. A new memory is made empty and the
Nexus starts unconfigured: it binds, announces readiness and answers
`Unconfigured`, and a release replays the configuration through
`flow-meta`, `Configure.Nexus` first, each family taking effect as it
commits. A memory that exists keeps its configuration. A
client takes the datom and nothing else: `flow '<Query>'` or
`flow-meta '<Query>'`, the component's name and the same with `-meta`. The place is their
configuration's, one datom at `$XDG_CONFIG_HOME/nexus/flow-nexus.datom`
(`~/.config/nexus/flow-nexus.datom` when the variable is unset),
`CliConfiguration.{ PlaceName }`, `{ main }`; the place name locates the
place file the Nexus reads, `$XDG_CONFIG_HOME/nexus/main/flow-nexus.signal`,
and the sockets are in the Runtime that file holds (the CLI reads no
`XDG_RUNTIME_DIR`), so a place whose Runtime is not the default is reached as
well. A configuration or a place file that is missing, cannot be read or is
no place is a typed refusal naming the file (`Missing.<path>`,
`Unreadable.{ <path> <reason> }`, `Invalid.{ <path> <reason> }`, exit 2), and
nothing is sent. No place is
ever typed: a second argument is refused. Two places are two names: the
stable version runs at `main`, a candidate at `next` with its own memory,
and a version becomes main by being started at `main` once the version
there has stopped; a client reaches `next` by a configuration naming it.
The
socket every flow's hook reports to is its launching place's, so a flow
launched at main keeps reporting to whichever version is main.

Every connection greets first, on both sockets. The client writes its
contract's Signal greeting (`signal_flow::Input::greeting()` on `flow.sock`,
`meta_signal_flow::Input::greeting()` on `flow-meta.sock`) and reads the
receipt; it writes its Input only after `Greeted` names its own digest. A
first frame that is not this contract's greeting, an older peer's greeting
or its raw Input among them, is answered `GreetingRefused.ContractMismatch`
with this contract's digest before anything is decoded, the connection
ends, and the refusal is recorded, metadata alone, in `Observe.Undecodable`.
The `flow` CLI, `flow-hook` and `flow-meta` greet; a
refused greeting is the CLI's error (exit 2) and the hook's `2` line.

A place's two directories are shared with every other Nexus at it and are
declared by the environment (CriomOS-home declares them as user tmpfiles
rules): the Nexus finds them, does not start when either is absent, and
makes and removes only its own two sockets there. A socket appears at its
name only once it listens: each is bound under a temporary name beside it,
`.flow.sock.<pid>`, its mode set to `0600`, made to listen, then renamed to
its name, replacing a stale socket a crashed Nexus left there; a peer
waiting for Flow waits on its name moved in (inotify `IN_MOVED_TO`) and
connects at once. Both are placed before the Nexus serves, then it sends
`READY=1` to `$NOTIFY_SOCKET` when it is set, so a systemd unit of
`Type=notify` is started only once both listen. A
fresh memory starts with the configuration built into the executable, so
the Nexus binds and announces readiness before it is configured. Every
meta `Configure` is applied to the running Nexus at once, without a
restart, and `ObserveConfiguration` streams the configuration, then each
change. `Configure.HarnessHook.<path>` names the hook command written into
every Claude flow; unconfigured, it is the `flow-hook` beside the
Nexus.

Every write into a pane goes through the privileged socket, and Flow is the
only writer. `TypeMessage` carries a typed `Message` whose head is its
Priority, answered `MessageTyped`:

```sh
flow-meta 'TypeMessage.{ m-7f3a2c:00f95a:0 00f95a Soft.{ m-7f3a2c Owner Text.«continue with the implementation» } }'
flow-meta 'TypeMessage.{ m-81b0e4:00f95a:0 00f95a HardAbrupt.{ m-81b0e4 Flow.e167d8 Text.«stop the build» } }'
flow-meta 'Command.{ 00f95a Compact }'
```

Compaction is an emergency measure: `Command.{ 00f95a Compact }` is refused,
before anything reaches the pane, unless the flow's context at its last Stop
reached the Refresh threshold configured for its model
(`CommandRejected.CompactionRefused.BelowThreshold.{ 120000 200000 }`,
`.Unmeasured` with no context recorded, `.NoThreshold` with no threshold for
its model).

Flow renders the Message itself, so the pane text always begins
`HardAbrupt.`, `MiddleAbrupt.` or `Soft.`, then the letter's MessageId:

```
Soft.{ m-7f3a2c Owner Text.«continue with the implementation» }
```

That id is the whole of what a recipient needs to answer
`message 'Acknowledge.m-7f3a2c'`, which is the only source of Read. Flow
never interprets it; the DeliveryId beside it is Message's own per-attempt
key.

The body may hold no control character but LF and TAB (`ControlCharacter`
carries the byte offset in the pane text), and a first line that is a harness
command is refused as `HarnessCommand`: use `Command`. Every tier needs the
recipient bound, not Blocked, and its composer blank. A `Soft` Send to a
recipient in its turn waits in its metaflow's queue for the recipient's idle
event, its Stop or its Codex thread's turn completed, and is delivered then
with everything queued for it, oldest first; `HardAbrupt` and `MiddleAbrupt`
are delivered when they arrive. `HardAbrupt` presses the harness profile's interrupt keys when the
recipient is Working and reports whether it was seen leaving Working; it reads
the composer first, and a draft there refuses it before any key. A prompt the
interrupt puts back into the blank composer is the cancelled turn's, and it is
submitted again before the letter. A write
holds the pane's lease from its first key to its last, so two writes never
interleave. `Presented` means the recipient was seen reacting on the exact pane
— Herdr's own `agent_prompted` reply after it waited, naming the pane and
terminal the route names, never the agent's label, which Herdr omits for panes
it was never given a name for. `Transported` means Herdr accepted the text,
`Uncertain` that it may have been typed and was not observed; Uncertain is
never retried, and a delivery a crash left under its lease settles Uncertain
when the Nexus opens. For a soft letter steered into a Working Codex thread, Flow
subscribes the exact bound thread and waits for its app-server `thread/resume`
reply before the single pane placement. It reports `Presented` only for a
subsequent `item/started` user message on that thread whose sole text part
exactly matches the letter. A prior item, its later `item/completed`, another
thread, malformed or multipart input, or a missed notification does not prove
presentation: the delivery is `Uncertain` and is never placed again. If the
subscription cannot be established before placement, conservative transport
observation remains available: Herdr acceptance may be `Transported` without a
native receipt. The pane lease serializes Flow placements, but Codex exposes no
TUI client-message ID before placement: byte-identical input an external actor
enters on the same thread after the cut cannot be distinguished. `Read` is a
separate later acknowledgement. `Deliver` is idempotent on its DeliveryId. A Pending row
becomes Active when the flow is witnessed live: on a `Presented` Deliver, or
when `List` finds its bound pane present in Herdr. Presented is not Read.
`Stop` closes the flow's recorded Herdr pane when a fresh snapshot still
shows its binding there, whatever the seat's readiness and whether its FlowId
claim was given back, so a Pending flow whose launch was refused is stopped
too; it persists the Stopped lifecycle only after `herdr pane close`
succeeds, and answers `RouteUnavailable` when Herdr does not show the pane. `List` returns all durable rows, sorted by Flow ID, and reports each one's
true lifecycle. A row that is still live is reconciled against Herdr before it
is answered: its bound pane present, the route is refreshed and the flow is
reported Active; its bound pane gone, the flow is reported `Exited`, with no
route and no endpoint. A Herdr that cannot be read changes nothing. `List`
writes nothing — it is a query, and a query does not change what it is asked
about; only a command that witnesses a pane's fate persists an ended
lifecycle. The three ended states each name who ended the flow: `Stopped` is
Flow's own act, `Exited` is the seat's, `Retired` is an owner's, through the
override panel's `Close`. A pane going away never retires a flow: an exit retains
the record, and retirement comes from authority, never from an observation.
None of the three is a deletion — each keeps the row, its origin and its
history — and `TypeMessage`, `ResolveRecipient`, `Stop` and `Replace` treat all three
as gone. `Close` of a flow that has already ended closes nothing
more and answers `Closed`; it closes the flow a Maintained metaflow is
Awake as on the owner's word.

The override panel stands at the root of the meta Signal: the owner's hand
on what the Nexus holds and does, `SetState`, `CrystallizeNow`, `Renew`,
`Close`, `Deliver`, `Unlock`, `Forget`, `Hold` and `Resume`, each recorded
as a transition of the flow it acts on with the cause `Overridden`, and
refused with the one meta `Refused` (`UnknownFlow`, `UnknownAddress`,
`Harnessed`, `Unharnessed`, `Restarting`, `CapsuleRefused`, `Unrenewed`,
`StoreRefused`). `Hold` is the shutdown switch, kept in Memory: the Nexus
takes no act of its own, its clocks, deliveries and launches, and still
answers; `Resume` takes up what is owed. `Renew` answers its fresh flow's
`Started`: the old flow's running turn is interrupted, a Claude flow seen
working by its interrupt keys and a Codex flow's turn by `turn/interrupt`
in its app-server, and then its pane is closed.

```sh
flow-meta 'Hold'                  # Held
flow-meta 'Renew.{ Mind core Sol }'   # Renewed.<fresh flow>
flow-meta 'Resume'                # Resumed
```

Releasing a hold is deliberately separate from deciding the fate of launches
parked behind it. First try the ordinary release:

```sh
flow-meta 'ReleasePermaflow.{ Mind flow Sol }'
```

If it answers
`ParkedLaunchReleaseRejected.{ { Mind flow Sol } [ first second ] }`, copy the
complete returned launch-request-ID cohort and choose explicitly:

```sh
flow-meta 'ReleaseParkedLaunches.{ { Mind flow Sol } Start [ first second ] }'
flow-meta 'ReleaseParkedLaunches.{ { Mind flow Sol } Drop [ first second ] }'
```

The complete set is compared while the hold is locked; duplicate, missing or
unexpected IDs change nothing. `Start` records permission before draining and
means neither that a process started nor that launch succeeded, so follow
`LaunchStatus` for every original ID. `Drop` records each terminal
`StartRejected.ParkedLaunchDropped` before clearing the hold. Repeating either
release, disconnecting, or restarting cannot mint a second launch or revive a
dropped one.

`Start` carries a typed `LaunchProfile` alone. A profile names the module
identities of its system prompt and of its first USER message, the launched
flow's Address (aspect, topic, Model), model, effort, predecessor, remembered
flows, Herdr target session, leave-outs, flow kind, tool set, and first
instruction. The Nexus
derives the rest: the origin from the calling process, as Identify reads a
caller (the one flow bound in its Herdr pane, with that flow's native
session, or `Unbound` for any other caller, which is recorded and not
refused); and the harness from the model, Codex when a configured Codex endpoint serves it and Claude otherwise. Once the seat's native binding is witnessed and its flow
registered, before its first prompt, the launch records that Address's
metaflow Awake as the launched flow, so the seat's first tool call is
identified and sends through Message. Until the Nexus confirms the native
seat, new sends to that down address are refused as `Down.<Address>`.
Once confirmed, a Maintained flow stays Awake at rest and receives queued
work in its own pane; a OneShot flow closes after its work ends with none
queued. Stop or a positively observed native exit leaves either kind down.
Only `Start` starts from down: a new Send to a down address is not given an
id or kept, and the declared `Launch` shorthand answers
`StartRejected.StartRequired` when no live predecessor is running.
`HarnessReset.{ Design FlowZero }` closes the faculty's harness and reopens
the same native session, keeping the conversation. It is not a Refresh.
An ended seat with no harness to reopen answers `HarnessResetRefused.Asleep`.
A Start
whose Address a live seat or another unsettled launch holds answers
`StartRejected.AddressAwake`. No model ranks above another: a Start is admitted by
its own Address alone, waits for no other model's seat, and starts nothing
before itself. Profile producers should use the
generated `signal-flow` Datom types rather than assembling positional text.
The old `flow start ...`, `flow restart ...`, and `flow resolve ...` argument
forms are rejected.

A metaflow declaration sets `FlowKind` (`Regular` or `Simplified`) and
`ToolSet` (`Default` or `Explicit.[ ... ]`). A simplified flow carries its
own system modules. `Default` keeps the harness's ordinary catalog. An
explicit Claude catalog is admitted only when a local harness authority can
enforce and read back the exact model-visible catalog before any provider or
pane is opened. Stock Claude supplies no such authority, so it fails closed,
for example
`StartRejected.ToolCatalogRefused.Unenforceable.{ Claude { [ Bash Read ] [] None } }`:
the fields are declared tools, configured unavoidable fixed tools, and the
observed catalog (`None` means it could not be read). Provider, plugin and MCP
tools are never silently treated as fixed. Codex and Default launches retain
their existing catalog behavior. A Simplified Default launch or refresh with
no instruction and no queued request starts a **Dry** native session without
submitting a turn. Dry is available but is neither Working nor Resting: Start
answers `Started`, its persisted launch intent records zero submitted parts,
and `Observe.Agent` remains `Unknown` until authenticated native activity.
A Soft Notice alone queues without starting a turn. The first request that
asks, at any priority, becomes the first input and carries older Notices in
one oldest-first native prompt, even after a Nexus restart. Flow durably names
that exact batch before pane delivery: a crash before any pane lease restores
it, while a crash after a pane lease is conservatively `Uncertain` and never
retypes it. Positive native activity irrevocably ends Dry authority; a later
unavailable snapshot cannot revive it. A request already queued is submitted
after the Dry native seat is bound, also without a synthetic startup turn.
The Stop hook's `last_assistant_message` becomes a `Result` to the sender of the
consumed request. The response binding follows that request's native
receipt, rather than whichever sender wrote most recently.

Flow passes no tool restriction of its own: every tool list is
configuration, and a seat declared `Regular Default` launches with every
tool and subagent.

For the `Psyche core Fable` simplified presentation, the witnessed final source is queued
unchanged as one Order to `Psyche book Sonnet`; Psyche core Opus receives only a
notification. Completion and both queues commit atomically, so replayed
Stop hooks create no second publication path.

The core presentation launch reads its final literal authored role from
`FLOW_CORE_PRESENTATION_PROMPT`. The declared service supplies that file;
missing, unreadable or empty content refuses the launch. Its bytes follow
the composed modules and identity metadata, and the final text is hashed.
Claude Code receives the whole authored text through
`--system-prompt-file`; this makes no claim about hidden vendor context.

`flow-meta reset <idempotency-key>` asks the Codex app-server to consume the
next eligible reset credit. `flow-meta reset <idempotency-key> <credit-id>`
selects a specific credit. Reusing the key makes a retry stable. It sends the
privileged request through the meta socket; the command never talks to Codex
directly.

Existing daemon sessions enter the authoritative registry through typed meta
operations:

```sh
flow-meta register-codex <flow-id> <session-id> <herdr-session> <herdr-agent> <herdr-pane> <herdr-terminal> [control-socket]
flow-meta register-claude <flow-id> <session-id> <herdr-session> <herdr-agent> <herdr-pane> <herdr-terminal> [daemon-control-socket]
```

The two sockets are mode `0600`. The meta edge separates ordinary Flow
operations from administrative operations within the owning Unix user's
processes; it is not a security boundary between processes running as that
same user.

Claude resolution rechecks the job state, daemon roster, rendezvous socket,
control socket, and worker process on every request. It reports `Parked` when
that evidence no longer matches, when a permission wait is recorded, or when
the lifecycle is terminal. An ordinary `blocked` lifecycle remains routable.

Herdr routes live in a separate table in the same Flow Sema store, keyed by
Flow ID, so the existing v5 Flow rows retain their exact layout. Registration
requires a valid `flow-id` claim marker for the Flow ID and harness, then binds
the current native session to the exact Herdr agent, pane, terminal, and
harness. This keeps imported native sessions valid without inferring identity
from a UUID substring. A repeated registration cannot replace either the
native harness session or the Herdr binding.
Resolution rechecks that binding against `herdr api snapshot`; it returns the
route as available while the exact agent is idle or working and
`interactive_ready`, and otherwise returns `HerdrRouteSelection::Unavailable`.
The Message consumer owns its harness-specific blank-composer guard before it
submits input. Rows written before the route table was added also resolve with
an unavailable Herdr route.

The sockets and the store are the place's. The remaining defaults are
derived from two anchors, `HOME` and `XDG_RUNTIME_DIR` (`flow-defaults` is
their one home):

- source root: `$HOME/primary`
- Codex control socket:
  `$HOME/.codex/app-server-control/app-server-control.sock`

A new store persists these; a populated store resumes what it holds; meta
`Configure` is the only way to change them. Each `Configure` declares one
family whole, `Nexus`, `Models`, `Thresholds` or `Metaflows`, and replaces
the committed family in one commit, so the effective configuration is always
the last declaration of each family: an entry the declaration leaves out is
removed. It answers `Configured` with the change it was given, echoed
whole, also when nothing differs and nothing is written:
`Configured.Models.[ { Sol gpt-6-sol } ]`. `ConfigureRefused.DuplicateEntry`
(one Model, or one Address, named twice),
`ConfigureRefused.CodexModelsOverlap` and
`ConfigureRefused.UnknownFeature` change nothing. `Models` holds one
native model per Model, `{ Sol gpt-6-sol }`. To set one model and its declared
choices together, use `Configure.ModelWithEfforts.{ Sol gpt-6-sol [ Sol.Low Sol.High ] }`.
`InspectModelEffort.Sol` reads the current name and ordered choices; the
model's selected default is configured separately by `Configure.ModelEffort`.
A Start or Replace naming any other model than the one configured for its Address's
Model, compared name for name, is
`StartRejected.ModelRefused.Differs.<configured>`, or
`ModelRefused.Unconfigured` when none is, before anything is written,
composed or opened. A model,
declared or named by a launch, is the exact native model: a Codex model a
configured endpoint lists, or a Claude model's full name as its transcript
records it (`claude-haiku-5-5`); a launch naming an alias (`haiku`) or a
suffixed name (`claude-opus-5-5[1m]`) is `StartRejected.CompositionRefused`.
A permaflow is one definition: its declaration (`Configure.Permaflow`, or
an entry of `Metaflows`) carries, after its Address, its name, then its
workspace, then the leave-outs its flows start without, each the name of a
feature the harness its Model runs on declares, then its
`SystemModules`, composed into the system prompt, and its `PromptModules`,
composed into the first prompt,
`{ { Psyche flow Opus } Design.FlowOpus None [ SkillTool WorkflowTool ] [ spirit:core:0 ] [] Regular Default OneShot Automatic «» [] Default }`;
the row's second field, `Design.FlowOpus`, is the faculty's name, a Role
carrying a Domain, and its domain word is registered with
`Configure.Domains.[ FlowOpus ]` before the Configure that declares it;
one naming a feature its harness does not declare is refused
`UnknownFeature.<name>` while that harness is known (the Model's native
model configured, a Nexus declared). A harness declares its features with
`Configure.Harness.{ <Harness> [ { <FeatureName> [ <Effect> ... ] } ... ] }`,
the declaration replaced whole; an Effect is `Flag.«--flag value»`,
`Environment.{ NAME value }` or `Setting.{ name value }`, the setting's
value written as the harness spells it. `Harnesses` reads the declarations
and `Remove.Harness.<Harness>` takes one away. A launch composes the
effects of the features its leave-outs name, flags of one word merged with
their values comma-joined once each, and pins them with the launch, so a
changed declaration reaches the next fresh launch alone. A Start takes its
own leave-outs, otherwise its permaflow's; a Start naming a feature its
harness does not declare is refused `LeaveOutRefused.UnknownFeature.<name>`.
`Configure.Amend.{ <Address> <Change> }` changes one value of one
permaflow alone: `Workspace`, `Purpose`, `Kind` or `Continuity` replaced, or
one `SystemModule`, `PromptModule` or `LeaveOut` added with `Add` or taken
out with `Remove`, `Configure.Amend.{ { Psyche core Fable } Add.PromptModule.vision:energy-nexus:1 }`.
It is read and written back in one single-entry commit, the rest of the
store kept, and answers `Configured` with the Amend echoed,
`Configured.Amend.{ { Psyche core Fable } Add.PromptModule.vision:energy-nexus:1 }`;
a change that changes nothing writes nothing and answers the same echo.
An Address with no permaflow is refused `UnknownPermaflow`; a module added
is resolved by Curriculum first (`UnknownModule`, `CurriculumUnavailable`).
Every declaration takes effect at the permaflow's next flow. A
running Nexus serves replaced Codex endpoints from its next start. No `FLOW_` variable reaches the
Nexus's configuration. The source root selects the bounded root used for
exact-byte composition, the Codex native skill catalog working directory, the
Flow workspace root, and the project Claude skill catalog. `CODEX_HOME` and
`CLAUDE_CONFIG_DIR` select native transcript and personal-skill roots, and
`CLAUDE_ENTERPRISE_SKILLS_DIR` optionally adds the highest-precedence Claude
skill catalog (see `NON_IDEAL_AGENTS.md`). Each client invocation is one
typed struct: the target socket followed by its existing Input. The client
sends the Input alone over that socket. Every Claude hook command carries
the launching Nexus's ordinary socket in typed hook configuration.

A fresh Flow receives exactly one prompt. The harness starts with no
positional prompt, and the composed first prompt opens with the native skill
invocation. For Codex, the Nexus resolves every ordered skill name through the
bound app-server's `skills/list`, journals the selected absolute path and
exact source hash, then sends the typed skill inputs and one text, headed by
`$name` lines, in one `turn/start` on the empty Herdr-bound thread. Codex
keeps its stock base instructions; the main Flow's system-prompt bundle text
opens that one text, above the `$name` lines, and native Codex descendants
never receive it. The bundle text ends with the launch section: a
`Predecessor: <flow-id>` line when the profile names a predecessor and a
`Remembered: <ids>` line when it remembers flows, and no line otherwise.
That section is the only place the prompt names them; the `# Flow launch`
record below it carries role, harness, model, effort, Herdr session and
remote control. For Claude, it resolves the ordered enterprise, personal, and project catalogs and
journals the same typed selection. The Claude prompt is one line of at most
800 characters with no line break, because Claude Code wraps a longer line, or
any submission of four or more lines, as pasted content, and a wrapped block
expands no command. The line opens with up to five space-separated
`/<skill>` commands in the profile's order, because Claude reads commands only
at the head of a block and loads at most five stacked ones. One instruction
sentence follows: read the launch's system-prompt bundle at its path, load any
further skills through the Skill tool in order, then the goal and any source
paths. The first prompt is the brief, and the seat's first answer performs
it. At Start the Nexus writes each Claude launch
its own copy of the caller's bundle, under `~/.local/state/flow/launch-bundles/`,
named by the launch request's short form: the caller's bytes unchanged, then,
after a blank line, the same launch section Codex receives. That copy is the
`--system-prompt-file` and the path the line names; the caller's file is never
edited. Predecessor and remembered flows reach Claude through that copy;
role, model, effort and remote control through its argv, not the line. A copy
is kept while its launch can need it: it is removed once the launch is refused
and that outcome is stored, or when the Flow the launch bound is stopped (by
`Stop` or by a `Replace` reap). A Started Flow keeps its copy. A profile whose line would
break or pass 800 characters is refused (`CompositionRefused`), never
truncated. The observer requires one command record and one harness expansion
per stacked command, each carrying the same argument, then native Skill tool
calls, successful results, and expansion evidence for the rest, before
accepting the launch; a first turn wrapped as pasted content, or
recorded as plain text with no command loaded, is refused. Skill bodies are
not pasted into the composed first prompt.

After the Flow ID is claimed and registered, and before any prompt, Start
sets the canonical native title. A flow at a faculty's Address is titled by
the faculty's name as the directory holds it when the launch is titled, its
Role and its Domain as two fields in braces: `{ Design NexusOne }`,
`{ Direction System }`, `{ Operation Gathering }`. A Rename shows at the
faculty's next start. A flow at an Address no faculty holds is titled by its
Datom `{ <Aspect> <Topic> <Model> <FlowId> }` (for example
`{ Field flow Terra 2712d3 }`), built from the profile's Address and the
claimed Flow ID. The native model never enters either. Claude is named at launch: it
starts with `--name <title>`, which Claude records in its transcript and shows
in the prompt box, the resume picker and the terminal title. `/rename` is a
slash command, and a launch leaving out the Skill tool starts with
`--disable-slash-commands`, so nothing is typed to title it. After it binds,
Claude is waited for with Herdr's `agent wait --until idle --until done`, then
until Herdr reports its official native session and interactive readiness;
the title is read back from the terminal title Herdr reports, and the
session's latest transcript title record, once one is written, must be the
title. A Claude start without a reserved FlowId carries no name and its title
is refused. Codex is named with `thread/name/set` and
read back with `thread/read`. The Herdr pane label is set to the same title
and read back. A refused title refuses the Start with
`NativeLaunchRefused.{ Naming <category> }`, and the Nexus log names the same
reason (`flow-nexus: herdr stage=title category=<category>`). Every native
step that refuses a Start carries its stage and fixed category the same way
(`Open`, `CodexThread`, `Spawn`, `Bind`, `Naming`, `Receipt`, `Confirm`), and
a refused registration carries its stage
(`RegistrationRefused.NativeTarget.IdentityInexact`); LaunchStatus reports
the same answer. A Codex TUI is started
as `resume <thread>` on the thread Flow opened through the app-server and gave
its first turn. That thread declares Flow's `send` tool, and the Nexus answers
its calls by queueing a request for the named Address from the thread's own
metaflow (see `DESIGN.md`). Herdr reports no agent session for such a TUI, and the
app-server names no client attached to a thread, so the pane binds to that
thread once Herdr recognizes the pane's Codex agent, exact and interactively
ready; a session Herdr does report must be the thread. Spawn records that
thread for the launch request before the TUI attaches, so a launch recovered
after its start binds to it the same way. An explicit Start must not duplicate
a pane still running the ended flow's session: a pane whose agent reports it, or, for Codex,
the pane Flow recorded for the flow with Herdr recognizing a Codex agent in
it and no other session reported. The launch receipt
then reads that thread's first turn and answer. A launch refused once its
pane exists closes that pane and records the flow it registered Stopped
before it gives back its claim. Before Claude starts, the pane's shell drops inherited
`CLAUDE_CODE_CHILD_SESSION`, `CLAUDE_JOB_DIR`, `CLAUDE_CODE_SESSION_ID` and
`CLAUDE_CODE_SESSION_KIND`, so a new Flow shares no job state, and so no title,
with the process that opened its pane. Claude also starts with
`--settings '{"permissions":{"defaultMode":"bypassPermissions"}}'`: a
flag-settings default mode suppresses Claude's "make auto mode your default"
offer without writing any settings file.

The prompt is lean: no launch request ID, no hash, and no inlined source text.
Sources are named by absolute path after their bytes are checked against the
profile hash. A profile may write a source path absolute or relative: an
absolute path is taken as written, a relative one under the configured source root,
and either is read exactly when what it resolves to lies inside that root. The launch is witnessed in the native transcript of the bound session,
watched for file changes: the first turn authenticated by its body digest,
which stays in the store, every selected skill loaded in order, and, for
Claude, the seat's first answer after them at the intended model and effort
(Codex records its turn's model and effort before the input). That is the
receipt, and no caller and no human has to follow a launch. A Claude launch is remotely controllable under a
name unique to the Flow, `flow-` and the launch request ID's short form (the
first sixteen hex digits of its SHA-256; the bundle copy is named by the same
short form, so two launch requests never share either). The Flow ID is claimed from the native
session only after the harness has started, too late for the start flag.

The Codex adapter opens `codex app-server proxy`, then sends `initialize`,
`thread/start`, and `turn/start`. The returned thread is owned by the running
app-server and remains visible to remote-control clients. The legacy direct Codex starter
injects `FLOW_ID` and `FLOW_DIRECTORY`; typed launches derive their workspace
from the configured source root.

The Flow commands and the `flow-nexus.service` user unit are declared by the
operating system's Home configuration, which pins this repository's package
and writes the unit; this repository carries no installable unit.

`launcher/flow-start.mjs` reports that this package has no launcher until its
external workspace adapter has a packaged typed socket invocation contract.
Launching remains available through an explicit typed Flow client invocation.

This branch is source-published and is not an installed or live-accepted
deployment. Its final compilation and test gate must run on the configured
remote Nix builder; local fallback is not an acceptance path. Nix builds
every crate as its own derivation on the build base
(github:LiGoldragon/build-base) from the committed `Cargo.nix`. Each member
with tests has one check, `checks.<system>.<member>`, which runs the test
binaries its test build compiled and compiles nothing, and fails when no test
ran; `checks.<system>.default` is every member's check, beside `cargo-nix`,
`clippy`, `fmt`, `capsule-witnesses`, the trait-law checks, the
`predecessor-writer-refused` process check with its `predecessor-writer-selector`
and `predecessor-writer-controls`, and the immutable contract pins. The
predecessor-writer check opens a store the real accepted 0.53.2 Flow wrote
and must see each open refuse it as another Matrix format before any write;
this Flow converts no earlier store. The six stores the historical
archive-producer helpers wrote are a separate grade, an ordinary test of
their own. The repository root holds the one Cargo workspace, `Cargo.lock`,
`Cargo.nix` and `flake.nix`: `flow/crates/*`, `signal-flow` and
`meta-signal-flow` are its members. After editing a `Cargo.toml` or `Cargo.lock`,
regenerate the root `Cargo.nix` with
`nix run github:LiGoldragon/build-base#crate2nix -- generate`.

## Taking an address down and starting it again

`flow 'TakeDown.{ Mind topic Sol }'` ends the current flow without asking it
to crystallize. The address remains Down across Nexus restarts and Release;
`Current` distinguishes it from Asleep. A Send to a Down address answers
`Down` and retains nothing.

`flow 'Start.{ Mind topic Sol }'` starts a fresh native flow. Its first user
prompt contains only the complete frozen Keep sections. It does not carry old
requests or launch instructions. With no saved Keep sections it starts dry
and answers `StartedDry`, without submitting a prompt. The archived
`StartProfile` request remains readable for exact recorded launch
reconciliation; it does not authorize a new start at an absent, Asleep, or
explicitly Down address. Capsule admits its brief separately, only after it
has confirmed the exact seat that Start names.

### Switch two Seal-capable places

The successor needs a separate Runtime and a place declaration. Give its
daemon `FLOW_SWITCH_SUCCESSOR_FILE`, an absolute path to a file containing
`{ /path/to/incumbent-state/flow.sema /path/to/new-curriculum/curriculum.sock }`.
Supply positive Datom limits in `FLOW_SWITCH_SUCCESSOR_NODES` and
`FLOW_SWITCH_SUCCESSOR_DEPTH` (for example, 64 and 8). These are needed
only for the declaration. Start B at its own place. It binds both sockets
without serving normal calls until its own Take is recorded.

1. On A's current meta socket, send `Seal./path/to/B/flow.sock`. Flow
   closes admission, joins admitted operations and native producers, and
   records Seal as its last Matrix write. The marker names the exact
   SocketLinks to move. A retargets them while still holding its writer.
   Require `Sealed.MatrixPath`; stragglers on A's current signals get
   `Moved.SocketPath` without dispatch.
2. On B's current meta socket, send `Take.MatrixPath`. B checks the
   declared path and links. Its first commit on the held, finalized image
   records Take and replaces the Curriculum route together. Then it
   durably records the exact Matrix path as B's ordinary placement (the
   `.matrix` companion to `flow-nexus.signal`) and removes the operator's
   declaration. It keeps the writer, establishes its own observations and
   releases waiting calls. A restart after a durable Take finishes any
   interrupted promotion and runs normal startup recovery. It does not
   replay a submission for which no native receipt was observed.
3. If link movement was interrupted, repeat `Seal` for the same route
   on A to finish it. Before sending Take, `Unseal` on A instead restores
   the recorded links under the exclusive writer before committing Unseal
   and resuming A. Once **any** Take has been sent,
   never send Unseal; a lost reply does not prove a failed take. Settle
   custody before retiring either place.

After an unclean exit, either declared place can repair only the allocator
of the exact marked Matrix, with nobody else holding it. The last audited
commit must be the same before and after; an unprovable checkpoint does
not announce readiness. Repair is not authority: the custody rows decide
whether the place boots as owner, stays sealed, or waits passively. A
place never Takes by opening a different Matrix. This switch does not
cover a stock incumbent or clients speaking an unqualified earlier greeting.

### Offline cut preflight

Do not boot the serving daemon on populated incumbent Memory merely to check
compatibility. A normal boot can recover queued deliveries or successors; a
stock Hold is not an admission fence. With both service sockets and existing
connections fenced, and producers quiescent with reports acknowledged (or
covered by an independently proven durable buffer), stop the stock writer
and preserve a pristine checkpoint of its state, configuration, and package
pins. The stock Claude hook has no durable retry for a failed Report, so
closing sockets without fencing producers is not a lossless cut.

Use the candidate package's `flow-store-check '{ «/path/to/checkpoint/flow.sema» }'`
on an isolated checkpoint. Require `Opens`, not merely exit zero: `Absent`
also exits zero. It runs the configured opener on a private copy without
binding sockets or running the daemon's native workers. This proves opening
the checkpoint, not safety of an unheld serving takeover. A populated
incumbent rehearsal and classification of restart, replacement, ambiguous
native work and queued deliveries remain cut prerequisites, as does a
matched greeting for both clients and the server. Do not use the old
clients with the candidate. If separately authorized to activate, keep the
admission/producer fence up until recovery effects are approved and accounted
for. Roll back from the untouched stock checkpoint, never by opening
candidate-written state with stock.

## Harness-event metadata in 0.54.6

Ordinary signal-flow60 Report remains transient transport, including its optional
assistant message. The shared recording boundary projects every Report into
Memory6 RecordedHarnessEvent before append. ReadEvents uses meta-signal-flow76
HarnessEventMetadata: Stop has three positions, session option, transcript-path
option and BackgroundWork. Hook stderr likewise describes metadata and outcome.

Simplified answers still come from the exact bound native transcript and input
receipt; the hook message is never their source. Existing v5 event rows and
supported v4-era Memory upgrade before serving, preserving original row keys,
metadata and order. This is logical removal from current rows, not physical
erasure of historical database pages or external transcripts.

## Tagged calls from harness MCPs

The ordinary and meta sockets each support two exact greetings. The
existing clients still greet and exchange their original Signal. The
paired `flow-mcp-signal` contracts greet separately and carry
`FromFlowId.{ FlowId Input }`; they answer `Answered.Output` or
`UnknownFlow.FlowId`. A tagged call reads its caller from the one exact,
uniquely addressed live Flow binding, never from the socket process or an ID
prefix. Kernel process evidence, where the underlying operation records
it separately, remains kernel evidence.

The Codex MCP uses the place's private runtime file
`flow-mcp-codex-bindings.json` as `FLOW_MCP_CODEX_BINDINGS`. It reads the
file afresh and needs one exact match for the harness-stamped thread ID.
The file is withdrawn before a binding write and republished from the
committed Flow rows; an absent or unreadable file supplies no identity.
Only the resulting FlowId is sent as the caller. A dedicated Claude MCP
takes the exact `FLOW_ID` it inherits.
