# Flow 0.98.7: exact removal of a failed pre-prompt launch owner

The meta socket adds:

```datom
RemoveFailedLaunchOwner.{
  { Code Example }
  launch-example
  <reserved-flow-id>
  <full-native-session-id> }
```

This names one already-refused Claude Start. It requires the exact Down.Starting
custody, a terminal Spawn refusal before registration or prompt, matching
reservation identity, and absence from the recorded Herdr pane and Claude's
process registry. Unsupported, competing, or unproved custody refuses without
closing or starting a native process. On success the exact stale launch
reservation is returned and that faculty is Down, with its declaration,
crystals and terminal launch history retained. It does not reopen the launch,
wake the faculty or run a deferred drain. It is not a generic removal of a
registered or active flow.

Use Flow 0.98.7 and its matched meta client (meta Signal 0.148.0). The ordinary
Signal and Matrix shapes are unchanged from 0.98.6. Read
`flow/docs/operations-inventory.md` for the versioned dispatch inventory.
No deployment action is implied by this release note.

# Flow 0.98.6: permission defaults from the harnesses

Deploy this package with the matching Claude launcher. Neither the daemon
nor the installed Claude launcher should force a bypass flag. Codex reads
`approval_policy` and `sandbox_mode` from the selected app-server's runtime
configuration; the managed defaults are `never` and `danger-full-access`.
A seat's existing Codex `Setting` effects can override these values in
`thread/start.config`. A deliberately restricted endpoint keeps its own
policy and tool settings.

Claude normally loads `permissions.defaultMode` from its settings sources.
The managed user default is `bypassPermissions`. A Flow seat that disables all
ordinary settings sources still gets just that default, by merging the value
from the Claude user settings file into its inline launch settings. Explicit
Claude mode flags and inline permission modes take precedence; existing hooks,
tool flags and permission lists are kept. The wrapper does not load the other
user settings on such a seat.

Before switching, read back the selected Codex app-server configuration
(including any restricted endpoints) and the Claude settings file as seen
from the target Herdr panes. Rehearse representative ordinary and restricted
declarations; qualify the matched package on new, isolated launch fixtures.
Do not restart existing native sessions for this change. The Flow Matrix and
Signal contracts are unchanged from 0.98.5.

# Flow 0.98.5: configurable Codex app-server endpoints

The Nexus routes Codex through records keyed by endpoint. Each record gives the
client executable, Codex home, control socket and exact model names. The home
still determines where that endpoint's Codex transcripts are read. An empty
endpoint-edit table inherits the two endpoints in the existing
`Configure.Nexus` declaration as `Legacy.First` and `Legacy.Second`; no existing
endpoint, selector, launch pin or native session is rewritten on upgrade.

Declare or replace one record with `Configure.CodexEndpoint`, remove it with
`Remove.CodexEndpoint`, and read the effective list and selections at the end
of `Configuration`. These are examples, not installed paths or values:

```datom
Configure.CodexEndpoint.{
  Named.preview
  { /example/bin/codex
    /example/codex-home
    /example/run/codex.sock
    [ gpt-example ] } }
Configure.NextCodexEndpoint.{ { Code System } Some.Named.preview }
```

`Configure.NextCodexEndpoint` names the faculty's next fresh launch;
`Configure.DefaultCodexEndpoint` sets the choice for faculties that name none.
`None` clears the choice at that level. The old First/Second selector commands
continue to write the same levels; a later edit of a level replaces its
previous choice. The legacy positional endpoints remain compatibility input.
A per-record edit to a legacy key takes precedence over that positional input;
a removed key stays absent until redeclared. To update a per-record override,
use the per-record command rather than editing the older positional field.

The launch still takes a faculty choice, then the configured default, then a
unique exact model match. An explicit endpoint must list the model. More than
one match without a choice still refuses; endpoint order gives no preference.
A running pinned thread remains on its exact endpoint key, home, and socket.
Changed client executables or model lists do not move it. A removed endpoint or
changed home/socket refuses a pinned thread instead of sending to another
endpoint. The legacy no-pin case still resolves by unique model. The existing
subagent lookup searches the configured transcript roots and still requires a
unique rollout. Send-tool gates, native session and exact process checks,
reconnect behavior and Codex restrictions are unchanged. Reset credits and
heartbeat keep their existing scope on the legacy Second endpoint; including
additional endpoints in either is a separate routing decision.

## Later switch and rollback

This is a follow-on, not part of the 0.98.4 side-by-side rollout. Before the
later authorized switch, stop the relevant writer and preserve the exact
pre-open Matrix and package/configuration. Rehearse the new opener against an
isolated checkpoint. No manual conversion of First/Second or their pins is
needed: two optional Matrix families are added, and prior 0.98 archives are
left intact. An older 0.98 binary does not recognize a catalog after the new
families have been registered, so roll back with the untouched pre-open
checkpoint, not the expanded Matrix. Keep the matched workspace package
together. Meta-signal-flow is 0.147.0; the meta greeting and the tagged meta
entrance's fingerprint change. The ordinary contract is unchanged.

After an authorized switch, read back the inherited endpoints and selections
before changing them. An endpoint with already-bound threads is not a
substitute for another: keep its home and socket until those threads no
longer need it. Add a new endpoint with its own configured paths and models,
read it back, then select it only for the intended fresh launches. Do not
repurpose a stored endpoint key for an unrelated app-server.

# Flow 0.98.4: a slow first answer confirms its Codex launch at a turn end; the Curriculum answer limit and the name of Flow's own MCP server are configuration

A Codex launch waits for its first prompt's receipt only as long as its place
gives it. A first answer slower than that left the launch pending, its flow
unconfirmed and its faculty unreachable, until the same Start was sent again.
Now the end of a turn of the pending flow's thread reads the receipt again,
once: a receipt that is there is recorded, and the launch is confirmed and
settled as its own wait would have settled it. A fresh Start is Started; a
refresh's successor is ReapPending, its predecessor's reap owed; and the
faculty's queue is drained. There is no clock and no longer wait: a turn end
with no receipt changes nothing, and nothing is typed or launched again.

The turn end is noted as it arrives, whatever the launch's phase, and taken up
at once under the faculty's admission, as a Start takes it. When the launch's
own call holds the launch, that call reads the receipt again as soon as its
exact lease drops, by the note or by the thread's turn ledger, and answers its
caller with the confirmation; this does not depend on its reply being
written. A note that another effect on the faculty kept is taken up by the
sweep after the next reply, and the sweep settles each flow's Stop alone. A
thread that closed confirms nothing, whether its turn end was seen before or
after the close. A close, a hold or a stop of the Nexus while the receipt is
read admits no write: the launch, its thread and the Nexus are read again
under the dispatch gate before anything is recorded.

Two values join the Configure vocabulary (meta-signal-flow 0.145.0), each set
alone and read back at the end of the Configuration snapshot.
`CurriculumAnswerLimit` is the length, in bytes, past which one Curriculum
answer frame is refused unread (before, a fixed 64 MiB). `FlowMcpServerName`
is the name Flow's own MCP server stands under in a thread's MCP
configuration, Claude's `--mcp-config` key and Codex's `mcp_servers.<name>`,
unless a fixed pair names its two (before, a fixed `flow`). A new Memory, and
an older one on its first open, is seeded with those values: 67108864 bytes
and `flow`. Each is read while the Nexus runs, with no restart: every
Curriculum composer shares the Nexus's limit, so an exchange begun after the
Configure reads the new one; every launch and every restart composes the
name configured as it begins. A running thread keeps the name it was given
until it is restarted; a Codex restart composes the thread's configuration
anew under the configured name and finds the new flow-mcp by the name its
binding gives it, so a thread launched under the old name restarts under the
new one. A limit below 1 is refused (`CurriculumAnswerLimitRefused`), and a
name that is empty or that a configured further MCP server holds is refused
(`FlowMcpServerNameRefused.Empty`, `FlowMcpServerNameRefused.HeldByFurtherServer`);
a refusal changes nothing. A further MCP server is refused `NameIsFlows` for
the name configured when it is declared, so after a rename `flow` is a
further server's to take.

Each value is a family of its own, one row, optional in the store catalog. The
Matrix format does not change and no upgrade is written: a Matrix Flow 0.98.0
to 0.98.2 wrote opens as it stands, running or for configuration only, and the
open registers the two families and writes each one's seed. A family that
holds no row reads as its seed. A binary of an earlier 0.98 revision refuses
a Matrix this one has opened, since it holds two families that binary does
not author: return to it only with the Matrix as it was before.

The meta contract's text changes, so its greeting does, and with it the tagged
meta entrance's, which fingerprints the meta text: use a `flow-meta` and a
`flow-mcp` of this Flow. The ordinary contract is unchanged.

# Flow 0.98.2: a Codex restart's resumes and poll and the app-server timeout are configuration

Three values join the Configure vocabulary (meta-signal-flow 0.144.0), each set
alone and read back at the end of the Configuration snapshot.
`CodexAppServerTimeout` is how long one exchange with a Codex app-server is
waited on (before, a fixed 10 seconds). `CodexColdResumes` is how many times a
restart resumes a Codex thread cold before it calls the thread's configuration
unapplied (before, a fixed 3); each resume waits the timeout divided by the
resumes for the new flow-mcp to run. `CodexChildPoll` is how often a restart
reads the app-server's children while the resumed thread's servers start
(before, a fixed 100 milliseconds). A new Memory, and an older one on its first
open, is seeded with those values: 10000 milliseconds, 3 resumes and 100
milliseconds. Each is read while the Nexus runs, with no restart: the timeout
rides on the Codex endpoints, in the Nexus's copy and in Herdr's, so every
adapter built after the Configure waits the new timeout; a restart reads the
resumes and the poll as it begins, and one already under way keeps the values
it began with. A value below 1 is refused (`CodexColdResumesRefused`,
`CodexChildPollRefused`, `CodexAppServerTimeoutRefused`) and changes nothing:
0 resumes would divide the timeout by nothing, and a poll or a timeout of
nothing would spin.

Each value is a family of its own, one row, optional in the store catalog. The
Matrix format does not change and no upgrade is written: a Matrix Flow 0.98.0
or 0.98.1 wrote opens as it stands, running or for configuration only, and the open
registers the three families and writes each one's seed. A family that holds
no row reads as its seed. A binary of an earlier 0.98 revision refuses a Matrix
this one has opened, since it holds three families that binary does not
author: return to it only with the Matrix as it was before.

The meta contract's text changes, so its greeting does, and with it the tagged
meta entrance's, which fingerprints the meta text: use a `flow-meta` and a
`flow-mcp` of this Flow. The ordinary contract is unchanged.

# Flow 0.98.1: further MCP servers beside Flow's own

Flow hands every thread the further MCP servers its configuration names,
beside its own flow-mcp, so a server such as the Communication MCP reaches a
thread with no shell. A new meta setting, `McpServer` (meta-signal-flow
0.143.0), declares one server whole: its name, its command (an absolute
path), its arguments, and the names of the environment variables it is given
from the thread's environment. The servers are a family of their own, keyed
by name and empty by default: a Configure of a name held replaces that
server, `Remove.McpServer.<name>` takes it away, and the snapshot shows them
last, as `ConfiguredMcpServers`. A command that is not absolute is refused
`McpServerRefused.CommandNotAbsolute`, and the name Flow's own server has,
`flow`, `McpServerRefused.NameIsFlows`.

Every launch composes the servers as they are configured then: a start, a
wake, a refresh, a replacement and a Restart, a Claude spawn and a Claude
resume. Claude is given them in the same `--mcp-config` object as `flow`,
under `--strict-mcp-config` still, as `{ "type": "stdio", "command",
"args" }`. Codex is given them in the thread's app-server configuration, as
`mcp_servers.<name>` with `command`, `args` and `env_vars`, the variables
named. Codex starts an MCP server with a cleared environment: only HOME,
LOGNAME, PATH, SHELL, USER, LANG, LC_ALL, TERM, TMPDIR and TZ from the
app-server's own environment, and the names `env_vars` lists (codex-rs
`rmcp-client/src/utils.rs`, 0.171.0 and 0.174.0). Claude gives a server its
whole environment and reads no names. A thread given no flow tool
(OrdinaryMcp unset) is given the further servers alone. Flow's own servers
stand over a further one of the same name, as a fixed pair's place-given
names can be. A running thread gets the servers at its next launch or
Restart; a Codex thread attached on resume keeps the configuration it
started, or was last restarted, with.

A Codex Restart finds its flow-mcp by the name Flow gave it, where it took
the first `mcp_servers` entry: a further server whose name sorts before
`flow` is never taken for it.

No Matrix format change: a 0.98.0 Matrix opens with the family empty, and
nothing is upgraded. The ordinary contracts are unchanged, so every running
thread's hook, CLI and flow-mcp keeps greeting; the meta greeting changes,
so flow-meta and flow-meta-mcp must be this build's.

For the Communication MCP (Communication Nexus 0.2.1), which finds its Nexus
from `XDG_CONFIG_HOME` and `XDG_RUNTIME_DIR`:
`Configure.McpServer.{ communication /home/li/.nix-profile/bin/communication-mcp [ «{ communication «Hand the living something through the Communication Nexus: it is posted to him on Matrix as a thread of its own, and his reply comes back to the named faculty as a Living.» «One Communication Nexus Input datom, e.g. Communicate.{ { Code Communication } «The reset rule» «Is it ready to ship?» }» }» ] [ XDG_CONFIG_HOME XDG_RUNTIME_DIR ] }`.

# Flow 0.98.0: a flow is named by its faculty; request tracking is gone

A flow is reached by its faculty name, `{ Role Domain }`, alone. The
three-field address `{ Aspect Topic Model }` and `Target` leave the contracts
(signal-flow 0.92.0, meta-signal-flow 0.142.0, flow-ethos 0.61.0,
flow-mcp-signal 0.8.0), the daemon, its Matrix and the clients: `flow`,
`flow-meta`, `flow-hook` and `flow-mcp` read and write the faculty alone, and
the three-field form is refused. A faculty's model is its directory entry's,
set by its declaration or by `NextModel`. Send, Interrupt, SendSeveral,
Current, Rename, NextModel and NextCodexServer resolve a name the faculty has
had; every other input takes the faculty as written, and a faculty with no
declaration is answered as each input's unknown, so it is no longer started,
bound or adopted. The startup header writes `Metaflow: { Role Domain }`, a
pane's title is the bare faculty, a handover archive is kept at
`Role/Domain/<flow>.md`, and Curriculum is sent `CallerFaculty`
(signal-curriculum-nexus 0.3.4). The Nexus configuration's `MetaAspects` is
`MetaFaculties`.

Readdress is gone. Rename, or an Amend of a permaflow's name, rekeys every row
under the new name in one commit, `MetaFaculties` and the delivery
configuration among them, keeps the old name in the directory's Former, and
moves the Nexus's pending rests and recipient retries. It is refused
`FacultyActing` while an effect (a launch, restart, refresh or deferred wake)
is under way at either name. The presentation prompt goes to the faculties a
new meta setting, `PresentationFaculties`, names, empty by default; it went
only to `{ Psyche core Fable }`, which no permaflow held. The reply redirect
from that address to the book is removed with it.

No earlier contract is retained: the Nexus greets signal-flow 0.92.0 and
meta-signal-flow 0.142.0 alone, direct or tagged, and every frozen contract
crate, entrance and client reader of 0.79 to 0.97 is removed. A thread whose
hook, CLI or flow-mcp is older is refused at its greeting until it is
Restarted onto the new clients.

Request tracking leaves the Nexus. A request is a message, and its kind is a
label: a Task is `Task.String`, with no minutes; there is no open set, no
closed record, no wrong-kind refusal, no task reminder, no carry of open
requests into a successor's first prompt, and no `Cancel`, `CloseRequest`,
`Answer` or `Silence`. A Result or Done reaches its asker through the
request id's binding alone, and one whose asker is no faculty is refused
`Unresolved`. `Remind` stays, a flow's own timer. A Task's prompt reads
`Task:` and its words.

The Matrix format changes. A Matrix a 0.97 Nexus last wrote is upgraded on
open, in one atomic commit with the new stamp: the families keyed or holding
an address are rewritten under the faculty the directory names for it (rows
naming an address no faculty holds are dropped and logged), the request ids
lose their state, a stored Task loses its minutes, and the families of
request tracking (reminders, kept answers, closed requests, the default
minutes and the task reminder text) are emptied. Any other format is refused
`OtherMatrixFormat`; the upgrades from formats before 0.97 are removed. On a
copy of the live 0.97.1 Matrix it carried 22462 rows, dropped 41 and emptied
178.

A Claude start that Herdr refuses after its pane exists no longer leaves a
successor that can never be retired: once Herdr's snapshot shows its pane
gone and no process holds the session reserved for it, its custody is proven
clear, the successor's retirement accepts that proof, and the next Refresh
or Renew launches under a new request id. Until then a Refresh is answered
`SuccessorUnconfirmed` and runs no new start; a refusal stored for an earlier
request is never the answer to a new Refresh.

Before every start of a harness whose workspace trust is declared (a new meta
setting, `WorkspaceTrust`, in a family of its own, empty by default), the
Nexus writes the declared value at the declared key of the declared file for
the launch's trust root, by read, merge and atomic rename, keeping every other
key, and reads it back; a start whose key does not read back is refused
`WorkspaceUntrusted` and never meets the harness's trust question. A Restart
checks it before it closes anything. For Claude:
`Configure.WorkspaceTrust.{ Claude UnderHome.«.claude.json» [ Key.«projects» TrustRoot Key.«hasTrustDialogAccepted» ] «true» RepositoryMainCheckout }`.

# Flow 0.97.4: Current takes a faculty's name

`Current` names its flow as `Send` does, by a faculty's name or by an Address
(signal-flow 0.91.0, `Current.Target`): `Current.{ Direction System }` answers
as `Current.{ Mind flowNexusNext Opus }` does for the Address that faculty is
at. Before, a name was refused `Arity { expected: 3, found: 2 }`. The name is
resolved through the faculty directory on each call, as a Send's is, so after
a Readdress it answers for the Address the faculty moved to. A name no faculty
answers to is answered `UnknownFaculty.Target`, as a Send to it is; an Address
no faculty holds is read as itself, as before. The output is unchanged, and
every Current text written before still reads, now as `Target::Addressed`.

The ordinary contract's text changes, and the meta greeting fingerprints it, so
both greetings change (signal-flow 0.91.0, meta-signal-flow 0.141.0, whose own
text is unchanged; flow-mcp-signal 0.7.0). The contracts of 0.97.0 to 0.97.3
stay as retained entrances, so the clients still running are answered after the
deploy: ordinary 0.90 (`Ordinary090`), which the flow CLI and hooks of 0.97.3
greet with, and meta 0.140 (`Meta140`), which flow-meta greets with, frozen as
signal-flow-090 and meta-signal-flow-140 (on the current flow-ethos, which did
not change); and the two tagged entrances flow-mcp 0.97.3 writes
(`TaggedOrdinary090`, `TaggedMeta140`; flow-mcp-signal 0.6.0's, now
`retained_0_97`, their digests pinned). A 0.90 Current crosses into the current
one as `Target::Addressed`, by projection; every other request and every reply
crosses by the archive of its payload, each type declared the same on both
sides. The retained readers of ordinary 0.79, 0.87, 0.88 and 0.89 project their
Current the same way, where they crossed it by its archive, which would now read
an Address's bytes as a Target. No entrance is retired. No stored format change.

# Flow 0.97.3: plain Herdr, the move into it, and a Restart's title

Flow runs plain `herdr`, as its user does. Its one Herdr setting is the session
it launches into, the Nexus's `herdr_session_name`, which may now be `default`,
the session `herdr` opens by itself. Every Herdr call is
`herdr --session <that session> …` in the Nexus's own environment: Flow sets no
Herdr variable, writes no socket path, and reads no config root. The session's
socket is the one `herdr session list --json` reports, held, and asked for again
after a failed connection. A command naming another session is not run.

Herdr 0.9.5 is required: its snapshot protocol 22 is read (20 and 21 are
refused), and `agent_prompt_failed` or a stalled prompt is Uncertain, not a
refusal before input.

A Codex thread's endpoint pin is compared by its app-server's home and socket
alone: a new client wrapper path moves no thread.

A Restart moves a thread whose seat is in a session other than the configured
one into the configured session, with the same native session and FlowId.
Nothing of its old pane is read, since Herdr is not run on that session, so its
old harness must be proven exited instead: for Claude, no live Claude process
holding the session (Claude's own session records, each checked against the
kernel) and any birth a restart recorded exited; for Codex, no live process
whose arguments resume the thread. Not proven, the Restart is refused
`ResumeRefused.ExitUnproven` and writes nothing. The old pane is not closed:
the close owed to that session, no longer served, is settled, and its journal
line is its record. A Claude thread whose exit was recorded while its session
was out of reach (Exited, its Address Asleep with it as the last flow) is moved
the same way; the one write that binds the resumed seat makes it Active and its
Address Awake as it again, and its queue is then delivered. The move is meant
to run after the old session's server has stopped.

A Codex Restart names the resumed thread with the title a launch composes
(`thread/name/set`), which its TUI shows as the tab's title, and labels the new
workspace with it, before the TUI attaches. Refused, the new pane is abandoned
as a resume that did not bind.

A Claude Start that Herdr refused after its pane was made (its agent not ready)
no longer fences its Address for good. ReleasePermaflow settles it once Herdr's
own snapshot shows the recorded pane gone, a bare pane being closed first: the
pane custody is orphaned, the launch reservation released, and the Address goes
from Down.Starting to Down, so a new Start launches fresh. A pane that still
shows its agent, or a snapshot that cannot be read, keeps the fence.

No contract or stored format changes.

# Flow 0.97.2: a Restart reloads a thread with its whole configured launch

A Restart closes a thread's harness and reopens it in the same native session,
with the same FlowId and conversation, sends it nothing, and now gives it the
launch a start gives it.

A Claude thread is resumed through the command a start composes, `--resume`
for `--session-id`: its per-flow socket link (the link it already holds is kept
when publishing finds it), its Flow MCP registration (`--mcp-config`, the flow
tool given that link), the link as its hook socket, and the pane's PATH and
`FLOW_SOCKET`. Its declared model, effort, tool flags and leave-out effects
(Book's executable profile among them) are composed from the declaration as it
stands, as before. Before, a Restart passed no MCP config and no link.

A Codex thread is given its configuration anew: the Restart composes it as a
launch does (flow-mcp, binding file, tool-shell PATH, FLOW_ID, FLOW_DIRECTORY,
FLOW_SOCKET) before anything is closed, so a refusal closes nothing; it
replaces the thread's stored configuration; the send-tool responder leaves the
thread while the restart record stands; once the old TUI is closed the Idle
thread is resumed with the new configuration, so the app-server loads it cold
and applies it; and a child of the app-server must be seen running the new
flow-mcp with the new binding, else the Restart fails
`ResumeRefused.«ConfigNotApplied: …»`. The new TUI then attaches to the
thread. Before, a Restart only attached a TUI to the thread as it ran.

The Flow clients a thread is given, `flow-mcp` and the `flow` CLI on its PATH,
are found in the directory of the configured HarnessHook. A deployment that
configures the hook at `<state>/current/bin/flow-hook` gives every launch and
Restart the clients of the Flow `current` names. Unconfigured, the directory is
the Nexus's own executable's, as before.

No contract or stored format changes.

# Flow 0.97.1: the refusal of an invalid Flow Input names the form expected

0oxe item 6. When a flow CLI request reads in no form (the current one, the
0.95 form or the form before a message named no priority), the refusal keeps
the codec's error and adds, on the next line, the Ethos form expected at the
place the codec refused it: `Send.{ { Code FlowNexus wcvq } }` adds `expected
TargetedRequest.{ Target SendableRequest }`, and a head that is no Input lists
the Input variants. The form is found by walking the error's path along the
input text and the declarations of `signal_flow::ETHOS` and
`flow_ethos::ETHOS`, read only when a refusal is made. A text that is not
Protos at all is refused with the codec's error alone. No contract, stored
format or Nexus behaviour changes.

# Flow 0.97.0: a faculty moves to another Address, an answer to the wrong kind of request is named, and a Task's reminder text is configuration

A Result or Done naming a request of a kind it does not answer is refused
`WrongAnswer.{ RequestId RequestKind }` (signal-flow 0.90.0, appended to
`Refusal` and `VisibleRefusal`, with `RequestKind.[ Order Question Living Result
Notice Task Done Reminder ]`): a Result to an Order, a Task or another Result, a
Done to a Question, each named with the request's id and kind, queued or
delivered. Before, it was refused `Unresolved`. `Unresolved` stays for an answer
naming no request, a closed one, or one of the right kind not yet delivered. The
Codex `send` tool's `SendRefusal` appends the same `WrongAnswer.{ RequestId
RequestKind }`, and a refused call keeps it as its durable outcome.

A Task's reminder is written from configuration, and names its recipient by
its faculty. The text a Task's sender is reminded with when the Task's minutes
lapse with no Done is a value Configure sets and the Configuration snapshot
reads (meta-signal-flow 0.140.0, `TaskReminderText`): `{faculty}` stands for
the recipient's faculty name and `{minutes}` for the minutes since the Task was
sent. The seed is the text the code held, `The task to {faculty} has no Done
after {minutes} minutes.`; a text with neither placeholder is accepted and
written as it stands. It is read at each reminder, so the next reminder uses
the new text, with no restart. The recipient is named by its faculty's name as
the one generated codec writes it, `{ Operation Commit }`, found through the
faculty directory; an Address no faculty holds is written by the codec as the
Address, `{ Psyche committer Luna }`. Before, the reminder printed the
recipient's Address words, `Psyche committer Luna`.

`Readdress.{ Target Address }` moves a faculty to another Address in one commit
(meta-signal-flow 0.140.0) and answers `Readdressed.{ Faculty Address Address }`,
the faculty, the Address it left and the Address it is at. The permaflow must be
held and at rest: the flow is not working, and no wake, restart, refresh, launch
or deferred wake is under way at either Address. The faculty keeps its identity,
its flow and native session, its live bindings and link, its queue, its open
requests in both directions, its reminders and its handovers: every record keyed
by the Address or holding it is re-keyed or rewritten, among them the metaflow
with its queue and Past, the declaration, the directory entry, the hold, the
handover and its reminders, locks, the process alias, heartbeat standing, the
last turn end of the Address, harness flags, protection, the queue entries and
delivery attempts, requests, purposes and reminders that name it, the reply
bindings and deliver calls it made, pending reaps, the Codex responder
authority, the flow's transitions and launch attempts, and the heartbeat and
investigation configuration; the queues of other Addresses lose nothing and
carry the new Address as sender. Each delivery snapshot that changes is
appended as an event, so an observer of sends is told; refusal payloads, kept
answers, launch outcomes, send outcomes and send calls are history and stay as
they were. An Address of another Aspect also changes the flow's role and flow
type. It is refused, and nothing is written, as `Unknown` (no such faculty),
`NotHeld`, `NotAtRest`, `Down`, `Parked`, `Taken.Address` (the new Address holds
any record: there is no merge), `Pending` (a pending handover, successor intent,
ordered replacement, fresh launch, unbegun launch, restart or address hold) or
`StoreRefused`. The thread's own context still says its old Address, and the
authored configuration still declares it; the caller weaves both. Readdress
adds no family and changes no format.

The Matrix gains a family, `flow_nexus_meta_task_reminder_configuration` (one
row), registered and seeded on open: a Matrix Flow 0.96 wrote opens, running or
for configuration only, holds the seed after it, and is stamped with this
Flow's version. The pin-move corpus gains its entry, `meta_task_reminder_configuration/value`,
in the goldens of 0.96 and in the record of 0.93.

The contracts change again, so the contracts of 0.96 stay as retained
entrances: ordinary 0.89 and meta 0.139, frozen as signal-flow-089 and
meta-signal-flow-139 (both on the current flow-ethos, which did not change),
and the two tagged entrances Flow 0.96's flow-mcp wrote (flow-mcp-signal 0.5.0,
now `retained_0_96`, its digests pinned). A request crosses from the old
contract to the current one, and a reply from the current one to the old, by
typed projection. Every 0.96 type exists unchanged in the current contract. In
the other direction a `WrongAnswer` refusal is answered `Unresolved`, as a Flow
0.96 Nexus answered it, wherever a refusal stands; the Configuration snapshot
drops `TaskReminderText`; and a reply that has no 0.96 form (`Readdressed`,
`ReaddressRefused`, or a `Configured` that echoes `TaskReminderText`) is not
written, and the projection failure is worded as the other retained entrances'
are. flow-mcp-signal is 0.6.0.

Seven retained entrances are retired, because the 0.96.1 journal, which names
each (entrance, client executable) pair once, showed none of them greeted since
its deploy: the incumbent meta 0.109 (`IncumbentMeta`), meta 0.118 (`Meta118`),
ordinary 0.76 and its tagged form (`Ordinary076`, `TaggedOrdinary076`), ordinary
0.81 and its tagged form (`Ordinary081`, `TaggedOrdinary081`), and the tagged
meta 0.138 of Flow 0.95's flow-mcp (`TaggedMeta138`). A peer that greets through
one is refused at the greeting, as any contract this Nexus does not offer. Their
modules, tests and the frozen crates only they used (`signal-flow-076`,
`incumbent-meta`, and the flake's digest check of the former) are gone;
`signal-flow-081` and `retained-meta-118` stay as the types the 0.79 store's
frozen records name, with no entrance. The entrances kept are the current
direct and tagged ones, untagged meta 0.138, ordinary 0.79 and its tagged form,
ordinary 0.87, ordinary 0.88 and its tagged form, and the 0.96 entrances: meta
0.139, ordinary 0.89 and the two tagged forms of Flow 0.96's flow-mcp.
flow-mcp's meta tool no longer reads the 0.95 form, while flow-meta still does
through Meta138.

# Flow 0.96.1: a cancel tells only its caller, and the journal names each retained entrance in use

Cancel answered its caller `Cancelled`, and then queued a Soft Notice from Flow,
«Request … was cancelled.», for the recipient that the request had reached.
vision:flow-nexus:0 says the Flow Nexus sends no notification unasked, and that
the answer to a call is all its caller is told. Cancel now answers the caller
alone and queues nothing for any other flow, as CloseRequest already did.

A Result or Done already goes to the request's sender Address, whatever flow
now runs there, so a refreshed sender's successor receives it. A test now pins
this.

The journal now names each retained entrance that a client greets through,
once for each client executable, with the flow it first came from:
`flow-nexus: the retained entrance Ordinary088 was greeted by
/nix/store/…/bin/flow-hook, first from flow 8b2ff0`. A retained entrance the
journal does not name since a deploy is spoken by no running thread, and the
next contract change retires it (15ni).

No format change (0.96), no request or configuration change.

# Flow 0.96.0: the Matrix holds a faculty's name as a Faculty of two fields

A faculty's name was a Role, an open enum whose variants carry a Domain,
`Design.System`. It is now a `Faculty` of two fields, `{ Design System }`,
with Role and Domain payloadless (flow-ethos 0.60.0, meta-signal-flow 0.139.0,
signal-flow 0.89.0). The Matrix format changes: two stored families hold the
name, so they change layout, and nothing else does.

- The faculty directory, `flow_nexus_meta_faculties` (`-v1` to `-v2`): each row's
  name and every former name it has had.
- The permaflow declarations, `flow_nexus_meta_metaflow_configuration` (`-v11`
  to `-v12`): each declaration's name.

On open each is read as 0.95 wrote it and upgraded, every row and every field
kept, each name crossed word by word through the current Role and Domain, never
by its text. A name with a word the current enums refuse refuses the upgrade
and names its family, and the store is left as it was. The faculty settings, the
one row of added roles and domains, archive the same bytes in both forms and
stay at `-v1`. No other stored family holds a name: a Target is an Address
there.

The writers 0.78, 0.79, 0.80, 0.81, 0.86, 0.92, 0.93, 0.94 and 0.95 are opened.
A store of 0.78 or 0.79 holds its declarations as `-v10`, takes its own step
first, straight to `-v12`; this step then takes the faculty directory, where
the store holds it as `-v1`. The declarations name two predecessors, `-v10` and `-v11`, and each
upgrade names the one it takes. A store stamped 0.96 that holds either family
under its 0.95 identity is refused before any write, as every family under an
earlier identity is. The store is backed up before this upgrade, as before any
upgrade of an older format (0.95.1): a 0.95 stamp is an older format than 0.96.

The pin-move corpus gains its 0.96 goldens beside the records of 0.92 and 0.93:
of every recorded entry, two archived rows (a fixed role with an added domain)
and six Datom texts change.

Everything that reads or prints a faculty's name goes through the Faculty's own
generated codec: the Target and MessageSender of a message, a delivered
message's sender, Listed and ListedWithIds, the Faculties reply, Rename,
ConfigureMetaflow and its refusals, Deliver, and a flow's title and Herdr pane,
which are the encoded Faculty itself. Target and MessageSender stay one hand
dispatcher (flow-ethos naming.rs) that tells a name, a struct of two fields,
from an Address, a struct of three, and hands each to its generated codec.

The contracts change their greetings. signal-flow's Ethos text is unchanged, so
its greeting, meta-signal-flow's and flow-mcp-signal's (0.5.0) now also
fingerprint flow-ethos's: a 0.95 peer greets with its old digest and is served
at its own retained entrance. Ordinary 0.88 and meta 0.138, the contracts of
0.95, are frozen as signal-flow-088 and meta-signal-flow-138 on the frozen
flow-ethos-before-faculty-struct, and kept as entrances, with the 0.95
flow-mcp's two tagged entrances. Ordinary 0.87 moves onto that frozen flow-ethos
and keeps its form. At each retained entrance, ordinary 0.87 and 0.88, meta
0.118 and 0.138, every value that holds a name crosses by type, never by
archive; a name read in the old form is journaled
`flow-nexus: amiss: a retained entrance read the faculty name Design.System in
its form before 0.96; read as { Design System }`, and the request goes on.

The clients `flow`, `flow-meta` and `flow-mcp` read the current form first. Text
that is not the current form is read as 0.88 or 0.138 by that frozen contract's
own codec and sent to its retained entrance; `flow` then tries 0.79, as before.
The reply is crossed to the current Output and printed in the current form; a
reply that holds a name and does not cross is printed in its old codec. This
reading is retired once the modules and records that teach the old form change.

# Flow 0.95.3: a superseded visitor's pane is reaped when its old Nexus is an alias of this one

A visitor, a session carried from an older Nexus, keeps the link it came with,
to that Nexus's socket path, for example `/run/user/1001/nexus/v0670/flow.sock`.
When such a visitor was refreshed or replaced, its reap found the link naming
another socket path and lapsed (`ForeignRegistration`) before closing its pane,
at every start and rest, so the reap stood Owed and the old session ran on.

The reap now asks where the link reaches, through every alias. A link whose
target resolves to this Nexus's own ordinary socket names no other Nexus, so
the reap closes the predecessor's pane and settles as any other does. A link
that reaches another live socket still lapses, as before. Once the reap
settles, a visitor's link is removed when it is still the link its
registration stamped (its target, device and inode).

Reaps that stood Owed on such a link are taken up at the next start, when the
reap workers are armed again.

No format change (0.95), no request or configuration change.

# Flow 0.95.2: a faculty's flow is titled by its faculty name

The title a started flow's chat and its Herdr pane show, set at start, is now
its faculty's name when a faculty holds its Address: the Role and the Domain,
two fields in braces, read from the faculty directory as the launch is
titled. `{ Design NexusOne }`, `{ Direction System }`,
`{ Operation Gathering }`. Claude gets it as `--name`, Codex through
`thread/name/set`, and the pane, its workspace and its displayed agent are
labelled with it. A restart of a Claude flow names it the same way. A flow at
an Address no faculty holds keeps the Datom of its Address and Flow ID,
`{ Field flow Terra 2712d3 }`.

The title is data: a Rename of a faculty shows at its next start, and nothing
in Flow holds a title of its own. A running chat keeps the title it was started
with until it is started again, by a refresh for example. Several flows of
one faculty share its title. Nothing identifies a flow by its title: the
readback compares the title only with the pane and the session the start
bound.

The store's format is unchanged (0.95), so no backup is made and no client
changes.

# Flow 0.95.1: the store is backed up before its format is upgraded, and a superseded flow is closed

A store an older Matrix format wrote is upgraded in place on open, and no
earlier Flow opens it afterwards. So the daemon now copies it first. The
directory the copy goes to is declared in a new place option, the file
`flow-nexus-store-backup-directory.datom`, beside `flow-nexus.signal` (for
place `v0810`, `~/.config/nexus-v0810/nexus/v0810/`). It holds one datom: an
absolute directory path, for example `/home/li/.local/state/nexus/v0810/backups`
(`«/path»` is read the same). The directory must exist; the Nexus never makes
it. An absent file declares no directory. A file that is no path, or whose
path is relative, refuses the start.

The copy is made at start, before the store is opened, when its stamp names an
older format (major and subversion) than this Flow's. A store of this format
or a newer one is not copied. The copy is named for the stamp:
`<directory>/flow-<major>.<subversion>.<revision>.sema`, for example
`flow-0.94.10.sema`. It never overwrites: it is written to a new file, and
synced. A file of that name that already exists is compared with the store; if
they are equal byte for byte it is an earlier attempt's verified backup and the
start goes on, and if they differ the start is refused naming both, and
neither is touched.

The copy is verified by reading both files back and comparing their bytes. If
they differ, the partial copy is removed, the start is refused and the store
is untouched. Once verified, one line goes to stderr, which the journal keeps:

    flow-nexus: the store <store> stamped <a.b.c> is backed up to <backup> and verified; this Flow <x.y.z> upgrades it

A store that needs an upgrade, with no directory declared, is refused at start:
the refusal names the file to declare, and nothing is written.

A superseded flow is now closed (vision:flow-nexus:0). Before, a refresh's reap
closed the old flow's pane and recorded its row Stopped, but its seat kept
reading alive, so `Observe.Agent` answered Idle for good. No path archived a
superseded Codex thread either. Now the commit that settles a reap, once the
old pane is seen gone, also ends the old flow's seat. While the reap is still
owed the seat is left as it is, since a pending reap alone is no proof that
the flow ended. With the gate free, the reap worker then archives the old
flow's Codex thread through the app-server that holds it, unless a live flow
still runs that thread. A Claude flow has no thread to archive. At start, a
flow is closed the same way when its row has ended, no seat is Awake as it, it
owes no reap and its seat still reads alive. That covers the flows earlier
Flows left so. Each closing is a journal line: `the seat of ended <id> read
alive; it is ended`, then `the thread <thread> of superseded <id> is archived`,
or `is not archived: <reason>`.

No contract and no Matrix format changes.

# Flow 0.95.0: six more waits, the readiness line window and the hook's ancestry are configuration

Seven values join the Configure vocabulary (meta-signal-flow 0.138.0), set one
at a time and read back in the Configuration snapshot. Six join the `Wait`
family, which 0.94.0 began: `HerdrReply`, Herdr answering one socket request
(before, a fixed 30 seconds); `CurriculumExchange`, one exchange on the
Curriculum socket (before, a fixed 30 seconds); `PaneTitle`, a launch's title
showing (before, a fixed 10 seconds); `AgentRest`, Herdr's agent wait for a
harness to rest (before, a fixed 30 seconds); `PromptSubmission`, a seat's own
word of a submission once Flow typed into its pane (before, a fixed 5
seconds); and `PaneRender`, a composer showing keys whose effect no event marks
(before, a fixed 1 second). `ReadinessLines` is the recent lines of a launch
pane read for its readiness marker (before, a fixed 50). A new Memory, and an
older one on its first open, is seeded with those values: HerdrReply 30000,
CurriculumExchange 30000, PaneTitle 10000, AgentRest 30000, PromptSubmission
5000, PaneRender 1000 and 50 lines. Each is read while the Nexus runs, so a
step or a launch after the Configure uses the new value, with no restart; a
step already under way keeps the wait it began with. A negative value is
refused (`WaitRefused`, naming the step; `ReadinessLinesRefused`) and changes
nothing.

The `flow-hook` client has no ancestry limit of its own any more; before, it
read a fixed 64 ancestors to find the harness that runs its session. Its
configuration, which Next writes into a Claude thread's settings at launch,
now carries the AncestryLimit Next holds then:
`HookConfiguration.{ OrdinarySocketPath AncestorBound }`. So a Configure of
AncestryLimit reaches a thread's hook at its next flow. A hook started with no
configuration reads no ancestor. A thread launched before runs the hook its
settings name. Where HarnessHook is unconfigured, as on Next, that is the hook
beside the Nexus that launched it, which reads the one-field form. A hook at a
configured HarnessHook path is the new one, and it refuses the one-field form
as an invalid hook configuration until the thread's next flow.

The Matrix format changes: the wait family holds six more rows, and a new
family, `flow_nexus_meta_readiness_configuration` (one row), is registered and
seeded on open. A Matrix Flow 0.94 wrote opens, running or for configuration
only, holds the seeds after it, and is stamped 0.95. A 0.94 binary does not
open a 0.95 Matrix: it is of another Matrix format to it, refused before any
write, so a Matrix stays with the Flow that opened it last.

# Flow 0.94.10: an ended Codex flow leaves no link

The start sweep of 0.94.8 removed nothing on Next. It held the flow claimed
for each Codex thread a launch opened, unless that launch's refusal was
cleaned up. A launch that started has no cleanup, and its claim file stays
for good, so every Codex flow Next ever launched stayed held, and so did its
link and its binding file.

An opened thread now holds its claimed flow only while its launch has
neither started nor completed its cleanup. Once a launch has started, its
flow is held by its row or its seat alone, as a Claude flow is. So at start
the sweep removes the link and the binding file of a Codex flow that ended,
whether its row reads Stopped or was forgotten. A launch under way, and a
refusal whose cleanup is not done, keep theirs. No contract and no Matrix
format changes.

# Flow 0.94.9: each thread's flow tool is built from Next's own source

The flow tool, the MCP server a thread calls Flow through, is now the crate
flow/crates/flow-mcp in this workspace, at Flow's own version. The package
flow-workspace ships its flow-mcp and flow-meta-mcp beside
flow-nexus-daemon. The tool came from flow-mcp 0.2.6 in its own repository,
which spoke ordinary 0.79 through a retained tagged entrance. The port
changes no behaviour, argument, environment variable or tool name. Its
example request now uses the current Send form, which has no priority.

Next gives every thread it starts, Claude or Codex, the flow-mcp beside its
own executable. So a thread's flow tool speaks the contract of the Nexus it
reaches, on the current tagged entrance, and reads `Metaflows`, which ordinary
0.79 has no reply for (vision:versioning:0, One source). The meta setting
OrdinaryMcp now says only whether threads get a flow tool. A path stored
there is not read: Next says so on stderr at start and when the path is
configured, and goes on. The next meta version removes the field.

A thread keeps the flow tool it was started with, and a Codex thread keeps
it across resumes (0.94.7), so a thread gets the new tool at its next fresh
launch or refresh. No contract and no Matrix format changes.

# Flow 0.94.8: an ended flow leaves no link

At its start, the Nexus sweeps its link directory. It removes each link to
its own ordinary socket that belongs to no flow it holds, together with
that flow's binding file. Before 0.94.8, it held every flow it had a row
for, and every flow named in a seat's Past, so the link and binding file of
a flow that had ended stayed for good: 5f1e47.sock and .tmphKFGb2 on Next,
among others. It now holds only a flow whose row is live (Pending or
Active), a seat's Awake flow, a launch under way, and an opened thread whose
launch is not cleaned up. The sweep therefore removes the link and the
binding file of every flow that has ended. A link to another Nexus's socket
still stays. No contract and no Matrix format changes.

# Flow 0.94.7: a cold resume comes back whole

A Codex thread's launch configuration is now one record, kept by the Nexus
and keyed by the thread. It holds the leave-outs and effort, the Flow MCP
servers that are its flow tool, its binding and link directory, and its shell
PATH with this Nexus's directory first. The launch composes it once and
`thread/start` sends it. Once the launch names the thread, the record adds
the thread's FlowId, flow directory and FLOW_SOCKET and is stored in the
new Matrix family flow_nexus_codex_thread_configuration, which starts empty.

Every `thread/resume` the Nexus sends now gives that record as its
`config`: the resume at Submit, the send tool's subscription, which also
runs when the app-server's socket comes back, and the delivery receipt's
subscription. The app-server (codex 0.171.0) applies a resume's
configuration only when it loads the thread, after a restart or once an idle
thread with no subscriber was unloaded, and its rollout keeps none of the MCP
servers or the shell environment. Before 0.94.7, the thread such a resume
loaded came back with no flow tool and no way to this Nexus.

The resume at Submit no longer sends its own shell_environment_policy
table. It sends the record's keys, one each, so the app-server's own `set`
entries stay. A thread opened before 0.94.7 has no record, and its resumes
send no configuration, as before. No contract changes. The Matrix gains one
family.

# Flow 0.94.6: a visitor stays verified when its Nexus's socket path is a link

A visitor's link names the socket path of the Nexus that started it, such as
A's /run/user/1001/nexus/v0670/flow.sock. When A stops and that path is made
a link to Next's socket, the stamp read the target without following it,
found a link and not a socket, and the visitor read Unverified: its flow tool
was answered UnknownFlow and nothing was delivered to it. The stamp now
follows the target to the socket it names, so the visitor stays a visitor
and reaches Next unchanged. A target path that names nothing still stamps
nothing. No contract and no Matrix format changes.

# Flow 0.94.5: peers on ordinary 0.87 are still answered

0.94.3 moved the ordinary contract to signal-flow 0.88.0, whose greeting is
not 0.87's. A thread keeps the hook and the shell `flow` it was started
with, and every thread Flow 0.93.2 to 0.94.2 started has them at ordinary
0.87, so after a restart onto 0.94.3 each of its hook reports would have been
refused at the greeting. The Nexus now offers ordinary 0.87 beside the
current contract, as it offers 0.76, 0.79 and 0.81: the new crate
signal-flow-087 0.87.1 holds that contract whole, and `ordinary_087` crosses
each input and reply by its archive, since 0.87 differs from 0.88 only by the
appended `HeldElsewhere`. A reply that holds HeldElsewhere has no 0.87 form,
and the peer reads `Refused.Direct` naming why. That is also what a peer on
0.76, 0.79 or 0.81 reads for it, and not no reply, as 0.94.3's note said. The
0.87 entrance is direct only: no flow tool speaks the tagged form of 0.87.
No contract and no Matrix format changes.

# Flow 0.94.4: the clippy gate reaches every crate

`cargo clippy --workspace --all-targets -- -D warnings` passes. It stopped at
line 5 of the build scripts of meta-signal-flow, incumbent-meta and
retained-meta-118 (`single_element_loop`), so it never reached flow-nexus.
Each build script now names its one source directly. Beyond them the gate
showed two findings in tests, a unit let-binding in flow-nexus's configuring
tests and an unnamed tuple type in flow's hook tests, and both are mended.
meta-signal-flow 0.137.1, incumbent-meta 0.109.2 and retained-meta-118 0.118.3
change in their build scripts alone; no contract and no Matrix format changes.

# Flow 0.94.3: a refusal names its own cause

A Start, StartWithHandover, TakeDown, Stop or restart at an address another
Flow Nexus holds, or whose registration here is not verified, answered
`Refused.NotConfigured`, as if the address had no definition. It now answers
`Refused.HeldElsewhere.<address>`, from signal-flow 0.88.0. The meta socket's
`UnknownAddress` is unchanged. An older ordinary contract has no
HeldElsewhere, so a peer on one is written no reply for that refusal, as for
any other reply its contract lacks. meta-signal-flow 0.137.0 nests the new
ordinary source, so the meta greeting changes too. The Matrix format is
unchanged.

# Flow 0.94.2: a configuration read is never refused for a write elsewhere

The configuration is read table by table, and a commit anywhere in the store
between those reads made the read answer that its view changed. Every reader
then failed: a queued delivery among them, refused PersistenceRefused and left
queued with nothing to retry it while its seat rested (the committer 4312cd's
task 55z3, at 07:18:35). The read is now made again until one view holds every
table, so the delivery goes once the write that crossed it has landed. Each
store failure a delivery answers PersistenceRefused is now written to the
journal with its cause and the step it stopped, since the refusal carries
neither. The Matrix format is unchanged.

# Flow 0.94.1: a visitor ended here is withdrawn when its address is next read

A visitor's end can be recorded by this Nexus before it reads the visitor gone:
its harness's exit, seen in the shared Claude session registry, or its address
put to sleep as an ended seat. The visitor's registration and its own link then
outlived its process, and its address, Asleep with the visitor last among its
past flows, read as another Nexus's at every read: a Start or StartWithHandover
by hand was refused NotConfigured, and the link stayed in the link directory.
Now the next read of such an address withdraws what is left of the visitor, its
rows and its own link, as an Awake visitor's are withdrawn, and reads the
address again; a Start by hand is then admitted. A link replaced since the
visitor registered is still left as it is. The Matrix format is unchanged.

# Flow 0.94.0: the start-path waits and the ancestry limit are configuration

Two families join the Configure vocabulary (meta-signal-flow 0.136.0), set one
value at a time and read back in the Configuration snapshot. `Wait` replaces
the wait of one step of a launch: `AgentStart`, Herdr starting the harness in
its pane (before, the fixed `agent start --timeout 30000`), and `PaneReady`,
the launch pane's shell printing its readiness marker (before, a fixed 5000
milliseconds, shared by the Codex and Claude starts). `AncestryLimit` replaces
the ancestors of a calling process that are read to find its pane, its Codex
thread or the visitor it runs for (before, 64 in three places). A new Memory,
and an older one on its first open, is seeded with those values: AgentStart
30000, PaneReady 5000, 64 ancestors. Each is read while the Nexus runs, so a
launch or a call after the Configure uses the new value, with no restart; a
launch already under way keeps the wait it began with. A negative value is
refused (`WaitRefused`, naming the step; `AncestryLimitRefused`) and changes
nothing. The `flow-hook` client's own 64-ancestor walk is not configuration.

The Matrix format changes: two new families, `flow_nexus_meta_wait_configuration`
(one row per step) and `flow_nexus_meta_ancestry_configuration` (one row), are
registered and seeded on open. A Matrix Flow 0.93 wrote opens, running or for
configuration only, holds the seeds after it, and is stamped 0.94. A 0.93 binary
does not open a 0.94 Matrix: it is of another Matrix format to it, refused before
any write, so a Matrix stays with the Flow that opened it last.

# Flow 0.93.15: a crash in the middle of a refusal leaves no link behind

At start, after the interrupted launches are reconciled and before anything is
served, the Nexus sweeps its link directory: each link that is a symlink to its own
ordinary socket and whose FlowId it no longer holds is removed, after the binding
file naming that FlowId. A FlowId is held while the Memory names it: a flow's row in
any lifecycle, a seat's Awake or Past, a Claude launch's reservation owner or held
claim, or the claim of a Codex launch's opened thread whose cleanup is not complete.
A Hold, or a held set that cannot be read whole, sweeps nothing. Another Nexus's
link, and a binding file with no link of this Nexus's, stay. A refused launch now
removes its binding file before its link, so a crash between them leaves the link,
which the sweep finds. Before, a crash between a launch's link and its refusal left
both for good. The Matrix format is unchanged.

# Flow 0.93.14: a Codex thread's shell reaches the Nexus that started it

A Codex thread's start configuration names how its shell reaches this Nexus, one
key each under shell_environment_policy.set, so the shared configuration's own set
entries stay: PATH, this Nexus's own directory before the app-server's PATH, and
FLOW_CODEX_BINDING and FLOW_SOCKET_LINKS, the launch's binding file and the link
directory. The flow CLI, given no FLOW_SOCKET, reaches the link of the one FlowId that
binding names. Before, these reached the thread only on the resume at Submit, which
leaves a loaded thread's environment as it is, so the thread's shell flow was the
app-server's and reached the other Nexus. The Matrix format is unchanged.

# Flow 0.93.13: a Codex start waits for its pane; a refused start leaves nothing

A Codex start proves its fresh pane is at its shell, as a Claude start does: a line
that prints a marker is run in the pane and the marker is awaited, with the same wait
Claude's uses, before the binding file, the thread or the link is made. A pane that
does not answer refuses the start before anything was opened. A refused start
removes its socket link and its binding file, and a Codex thread it opened and never
ran is deleted from the app-server after it is archived. Before, the first start into
a fresh pane could be refused agent_pane_busy, and each refused start left an
archived thread, a link and a binding file behind. The Matrix format is unchanged.

# Flow 0.93.12: a visitor's process sends as the visitor

A request that reaches Next's ordinary socket from a process descended from a
visitor's proven process, the harness process RegisterVisitor recorded, is sent as
that visitor's address, while the visitor reads as present. The nearest ancestor
whose process id and start token match one visitor's proof names it. So a thread
another Nexus runs reaches a moved thread with Next's `flow` from its shell, and the
answer is delivered back to it. A visitor gains only the sender of what it sends:
Launch, Refresh and the meta socket do not read it. The Matrix format is unchanged.

# Flow 0.93.11: a thread's shell `flow` reaches the Nexus that launched it

The `flow` CLI takes its ordinary socket from FLOW_SOCKET when that variable is set
and not empty, and reads no place configuration then. Next gives every thread it
launches FLOW_SOCKET, the flow's own socket link, and puts the directory of its own
executable, where its `flow` lies, first on the thread's PATH: a Claude thread
through the line typed into its pane before the harness, a Codex thread through the
shell environment of its thread on the app-server, whose PATH is the app-server's own
after that directory. A `flow` command in a thread's shell so reaches Next whatever
else is on PATH. The Matrix format is unchanged.

# Flow 0.93.10: a withdrawn visitor's link goes with it

When Next withdraws a visitor whose process is gone, it removes the visitor's own
socket link, `<link directory>/<flowid>.sock`, if that path is still the symlink the
visitor was registered with: the same target, device and inode. A link replaced
since, or a flow that was never a visitor, keeps its link. Before, the stale link made
the address read as the other Nexus's and refused its start until it was removed by
hand. The Matrix format is unchanged.

# Flow 0.93.9: registration finds the pane by its session

Register and RegisterVisitor find the thread's Herdr pane by its session: the pane whose
agent reports it, or, for a Codex agent that reports none, whose foreground process
resumes it. They no longer read the pane label, so a pane with no label or a label unlike
the flow title registers. The Matrix format is unchanged: no stored type changes, so the
Matrix is the 0.93 Matrix and a store written by 0.93.8 opens as it did.

# Flow 0.93.8: Rehearse names the configured Herdr session

A rehearsal now composes its command in the configured Herdr session, where it used
the placeholder session and every Rehearse was refused.
No stored type changes, so the Matrix is the 0.93 Matrix and a store written
by 0.93.7 opens as it did.

# Flow 0.93.7: a registered Codex thread drains its queue at rest

A Soft Send to a registered Codex thread is handed over when the thread rests, and
the native receipt is taken only where the Nexus may resume the thread. Every passive
Codex observation commits as any observation does.
No stored type changes, so the Matrix is the 0.93 Matrix and a store written
by 0.93.6 opens as it did.

# Flow 0.93.6: a zombie is dead

Process liveness is now read through ExitProof, which maps a zombie or exited
process to Exited, where a start token alone read it Live.
No stored type changes, so the Matrix is the 0.93 Matrix and a store written
by 0.93.5 opens as it did.

# Flow 0.93.5: Current names a registered visitor

Current now answers Awake with the flow id for a live registered visitor, where it
answered Unknown. Unverified still answers Unknown, and Foreign Down.
No stored type changes, so the Matrix is the 0.93 Matrix and a store written
by 0.93.4 opens as it did.

# Flow 0.93.4: a write in flight reads Attempting

A logical delivery's record now reads Attempting from the start of its write, so a
placed Send never reads Queued; the outcome settles it, and a refused write
reads Queued again.
No stored type changes, so the Matrix is the 0.93 Matrix and a store written
by 0.93.3 opens as it did.

# Flow 0.93.3: a visitor's rest hands over what was queued before it

A Send queued for a visitor whose first (or Working) Codex observation came
after admission stayed queued: the Nexus read the visitor only through its
passive observer, and a passive observation scheduled no retry. A visitor's
observation is now its seat change and retries its recipient once, as any
seat change does; a registered thread's observation still schedules nothing.
No stored type changes, so the Matrix is the 0.93 Matrix and a store written
by 0.93.2 opens as it did.

# Flow 0.93.2: Start with a handover file

The ordinary Signal 0.87.0 appends the input
`StartWithHandover.{ Address HandoverPath }` and the output
`HandoverFileRefused.{ HandoverPath HandoverFileRefusal }`. The Nexus reads
the named file once, when it handles the Start; it refuses a path that is not
absolute, unreadable, not UTF-8 or empty, and otherwise freezes the text as
the start crystals for that one start. Start, refresh and visitor
registration are unchanged. No stored type changes, so the Matrix is the
0.93 Matrix and a store written by 0.93.1 opens as it did.

# Flow 0.93.1: one workspace for the repository

The repository builds as one Cargo workspace with one `Cargo.lock`, one
`Cargo.nix` and one `flake.nix` at its root, holding every crate of
`flow/crates`, `signal-flow` and `meta-signal-flow`, each built from one
source at one version. Signal, Datom Codec, Protos, Sema and Sema Engine are
each declared once, by git revision, in `[workspace.dependencies]`. Nothing
on the wire or in the Memory changes: the ordinary Signal is 0.86.1 and the
meta Signal 0.135.1, with the contracts of 0.86.0 and 0.135.0, and a store
written by 0.93.0 opens as it did.

# Flow 0.93.0: the Matrix moves to Ethos Zero 32.4.0

Ethos Zero 32.4.0 declares the leave-out refusal and the tool-catalog
refusal as structs, where 0.92 declared each as an enum of one variant
(`UnknownFeature`, `Unenforceable`). A start rejection that holds either, at
any depth, archives one byte narrower, so nine stored families change
layout. On open, each is read as 0.92 wrote it and upgraded, every row and
every field kept: the launch outcomes (`flow-nexus-launch-outcome-v13`), the
launch claim attempts (`-v3`), the launches without panes (`-v3`), the native
absences (`-v3`), the deliver calls (`-v3`), the ordinary Send outcomes
(`-v11`), the send tool's calls (`-v11`), and the logical deliveries' current
rows (`-v9`) and events (`-v8`). A row that holds neither refusal archives
to the bytes it had; only the identity moves.

The writers 0.78, 0.79, 0.80, 0.81, 0.86 and 0.92 are opened: a store of 0.78
or 0.79 takes its own steps first, each family straight to its current
identity, and this one after them, for the families it holds at their 0.92
identities. A store stamped 0.93 that holds a family under its 0.92 identity
is refused before any write, as every family under an earlier identity is.
0.82 to 0.85 and 0.87 to 0.91 stay refused. The stored Datom texts, the Deliver call
key and the request digests are as they were.

# Flow 0.92.0: visitor registration and online export

An owner may register a corroborated running seat as a visitor on the
receiving Nexus. Its exact foreign link is left in place and it has no
native ownership or refresh/idle-close authority there. Its normal tagged
Send uses its registered FlowId. A successor is never added automatically.

The role family now also holds the visitor evidence when present. On
open, .86 role records retain their identities with no visitor evidence.
The new direct Meta contract is .134; ordinary Signal remains .85.
This source also carries the unchanged accepted online Database Export
from .86.7.

# Flow 0.86.0: Forget without touching the harness

On the owner socket, `Forget.FlowId` removes the exact current binding and
parks its address, retaining queued and open requests and their IDs. The
native pane, process, session and socket link are untouched. Forget does
not wait for a native-write receipt: a write already issued may still
land. The original sender may cancel or close parked work. Explicit
registration can receive what remains; new sends to the parked address
answer Down. Forget of an already detached historical record still deletes
that record.

The Matrix adds one initially empty parking family. Opening a .81 store
preserves its existing records. Direct Meta .123 and ordinary .85, including
their compatibility entrances, are unchanged.

# Flow 0.80.11: kept handover left by a forgotten writer

The current flow of an Address can replace or drop the live sections when
their previous writer's record is gone. Its successor reads those sections
before any new Keep or Drop, without changing a closed snapshot, archive
identity, Matrix format or caller and launch policy.

# Flow 0.80.10: native faculty test fixtures

The harness feature test addresses its amendment by Faculty. The
Hold/Resume test reads the held order as a named queue over the native
ordinary connection. No runtime or Matrix change.

# Flow 0.80.9: native faculty wire and typed titles

This private integration keeps 0.80.8's faculty wire and retained
projections. A native title carries Aspect, Topic, Model and the claimed
FlowId; the translator renders it at the Claude, Codex and Herdr boundaries.
The native spelling, original Address key, Matrix and launch ordering are
unchanged. No caller binding or start/refresh policy is added.

# Flow 0.80.8: vzip Part 2, private wire proof

Existing faculties are reached by name for definition replacement,
amendment, removal, and explicit delivery to an already-running seat.
Queue and delivery observations present names from the configured
directory. The old Address remains the store and runtime key; no Matrix
record or version changes. The next model lives in the directory as
before; a whole named definition commits its declaration and model
together. Binding, Start, TakeDown, Renew and refresh are unchanged.
The independent 0.80.7 title port is not part of this revision.

This private candidate uses adjacent ordinary and meta contract checkouts.
Retained direct meta 0.118, direct/tagged ordinary 0.81, ordinary 0.76/0.79
and incumbent meta keep their existing greetings and projections. Tagged
meta 0.118 is not admitted.

# Flow 0.80.2: leave-outs as declared harness features

Leave-outs are names of features a harness declares (`Configure.Harness`),
no longer a closed list the Nexus holds. The Matrix format of eight
families changes, since `LeaveOut` and the leave-out refusal are stored in
them, and their labels move: the permaflow declarations (v10 to v11), launch
attempts (v5 to v6), launch outcomes (v11 to v12), ordered replacements (v2
to v3), unbegun launches (v1 to v2), launch claim attempts, launches
without panes and native absences (each v1 to v2). One additive family holds
the harness declarations and one the effects pinned for each launch; the
three Codex tool-group families are retired and admitted as retired. The
seed declares Claude's 20 features and Codex's 6, which drop the prefix
`Codex`.

A store 0.79 wrote is upgraded on open, a real 0.78 store through 0.79's
delivery step first, and stamped 0.80.0 once, after both. The two harness
declarations are written from a table of what 0.79 hardwired, which is
migration data and no fallback; each Codex tool group becomes a Codex
feature, the groups a permaflow left out join its leave-outs, and each
launch in flight with leave-outs is pinned to the effects they composed,
with its pinned Codex settings after them.

A store holding a record with no faithful mapping is refused before anything
is written, the refusal naming each family and record key: a launch refused
with `Indispensable` or `NeedsWorkflowLeftOut` (in a launch outcome, a claim
attempt, a launch without a pane or a native absence), a Codex tool group
named as a feature the Codex declaration holds, with other settings, and a
group a permaflow left out that no configuration held, which 0.79 passed over.
Its records, catalog and stamp are left as they were.

# Flow 0.72.0 private joined cohort

The configured daemon, ordinary and meta clients, hook, and Flow MCP 0.2.6
are one cohort. Signal Flow 0.79.0 includes SendSeveral; the exact meta
contract is 0.112.0. The receiving ordinary socket recognizes the exact
retained 0.76.0 direct and tagged ordinary contracts, with their own typed
frames and replies. Selection is by greeting, never by caller or target
place. There is no new legacy meta entrance and no cross-place fallback.

Open a stopped 0.71.0 copy for verification before using the candidate.
No authority, flow, or queue rows are imported from a different place.
Keep a separate untouched 0.71.0 copy. Register still needs an existing
per-flow link and its exact native identity and route. No-link handoff and
changes to either running place are outside this cohort.

The private Cargo source set is a sibling closure: this repository, ordinary
Signal 0.79.0 in `signal-flow`, exact old ordinary Signal 0.76.0 in
`ordinary-076`, meta 0.112.0 in `register-meta`, and matched `flow-mcp`.
The checked-in Nix realization is not a verified build of this private set.

# Flow 0.71.0 private Register candidate: Codex responder authority

Open a copy of the exact 0.69.1 running Memory. The staged open adds an
empty Codex responder authority family (v1); it does not infer grants for
existing seats. Restore the original copy to roll back to 0.69.1. The
configuration-only Memory, ordinary and meta contracts are unchanged.

Register leaves a moved Codex thread observation-only. The receiving
daemon reconciles working and resting with read-only app-server calls.
An exact fresh explicit adoption may grant a responder for that binding;
a same-binding adoption does not. Local launches retain their own exact
native launch authority. Withdrawing a foreign binding retracts its grant.

# Flow 0.68.0 candidate: launch SocketLinks and one configured endpoint

Configure an absolute shared directory using
`ConfigureSocketLink.Directory.Some.<path>`, and then the executable using
`ConfigureSocketLink.OrdinaryMcp.Some.<path>`. Read the two back with
`SocketLinkConfiguration`. The configuration occupies one additive Memory
family; an earlier store leaves both unset. Existing seats' paths are not
rewritten. Keep the shared directory and the per-seat binding files while
their harnesses are running.

A newly launched Claude hook and ordinary MCP take the stable link path.
Codex selects it on each ordinary MCP call using the exact native thread's
FlowId, supplied by the private binding view declared at launch.
The ordinary wire is unchanged. The paired meta wire is 0.111.0.

The CLI connects once to its configured endpoint. The prior temporary
incumbent Send/identity bridge and automatic peer fallback are absent.
This candidate does not provide Register, SendSeveral, or live migration.
Use a disposable place while evaluating it.

# Flow 0.60.6: permaflow refresh mode

Take a store copy before activation. Permaflow declaration Memory v9 adds
RefreshMode and opens existing declarations as Automatic without changing
their other values. The previous daemon requires the pre-upgrade store.

Meta Signal 0.92.0 carries Automatic or Manual immediately after
Continuity in every full permaflow declaration, including readback. Update
bootstrap declarations and use a paired meta client. For example:
`Configure.Amend.{ { Mind core Sol } RefreshMode.Manual }`; read back
with `Configuration`. Ordinary Signal is unchanged.

Manual keeps a live seat open at rest and delivers later work to that same
native session. It suppresses automatic refresh and default threshold
warning admissions, including stale automatic intents and due timers.
Explicit Refresh and CrystallizeNow remain available; an explicitly
stopped seat starts fresh on waking work. Maintained recovery after an
involuntary exit is unchanged.

# Flow 0.60.5: delivery attempts end with their seats

Take a store copy before activation. QueueDeliveryAttempt Memory v11 adds
the finished Abandoned phase. The open upgrades v10 and preserves every
previous phase and its data. Rolling back requires restoring the store copy.

At open and when a seat is retired, unfinished attempts for that seat get
a last receipt check. A receipt settles the delivery; an attempt for which
no receipt is observed is Abandoned and will not be retried. Its request stays
open, and a Task or Question can be carried as open on the next legitimate
wake. Archiving an open request through Cancel or CloseRequest ends its
unfinished attempts in the same commit. NotYet now names its archive hold.
The meta AbandonQueueDelivery operation records who gave up the attempt and
why; routine reads omit flow IDs from the abandonment record.

The ordinary and meta wire contracts are signal-flow 0.69.0 and
meta-signal-flow 0.91.0. Upgrade both clients with the daemon.

A Task reminder queues Soft and waits for its sender's next wake. A Remind
set by a flow still wakes its destination as MiddleAbrupt.

Cancel replies to its caller and sends a Soft Notice only to a distinct
receiver of reached open work, including Uncertain. Withdrawing queued work
or cancelling an unfired Remind sends no prompt. A refused successor is
reported to the address configured by Configure.Investigation, not to the
kept seat. Queue recovery, Claude compaction, and heartbeat are unchanged.

# Flow 0.60.4: the noise release, Nexus messages removed and shortened

No contract, generated type or stored schema changes. A cancelling flow
receives no cancellation notice; its answer `Cancelled.<id>` is the whole
report, and the other party is still told. A Notice that reached its
recipient, delivered or uncertain, is finished, as is every request but a
Question or a Task (an Order, Living, Result, Done or Reminder): Cancel and
CloseRequest naming it are refused `Closed` and queue nothing. As 0.60.1
reads Orders, the retained kind and delivery evidence decide; such requests
already in Memory keep their historical `Open` binding untouched, need no rewrite,
and are treated as finished on upgrade. A Task's sender is reminded once,
not four times, and no failure notice follows; a Task reminder held from
an older release that has already sent one is spent and sends nothing. A
core presentation's answer still goes to Psyche book Sonnet as an Order,
but its asker is sent no publication notice and is not woken for one.

A typed batch is parked whole in one store commit: its head's Uncertain
attempt is parked, and every further request it carried is given its own
Uncertain attempt at the head's native anchor and parked, its attempt
number reserved in the same commit. Before, each further request was
prepared alone after the head was parked; one refused preparation left the
rest queued though typed, and the next drain typed them again (journal:
`a typed request was not given its attempt`). Preparing a delivery no
longer runs the legacy queue archive, whose read of every metaflow was
refused whenever another write landed during it; the archive runs once,
when the store opens, as it already did.

The handover warning carries every value Flow knows: the configured words,
then `flows/<FlowId>/handover.md`, then the flow's own
`Refresh.{ Aspect topic Model }`, filled in. The configured words are to
carry no placeholder: a live `HandoverPolicies` whose `ReminderText` still
writes `<your flow id>` or `Refresh.{ <your Aspect> <your topic> <your
Model> }` is reconfigured with words that name neither, before or at
activation, or the warning carries both.

A Task's reminder is a Soft `Reminder.{ RequestId String }` from Flow, the
RequestId the task was answered with and one short line, `The task to
Field core Sol has no Done after 10 minutes.`; it no longer repeats the
task's text or counts "Reminder 1 of 1". It is queued marked Queue, as the
Notice it replaces was: a Task's sender that sleeps reads it at its next
waking and is not woken for it. A Reminder wakes by the mark it is queued
with, so a reminder a flow asked for with Remind, marked Wake, still wakes
a sleeping Address.

# Flow 0.60.3: attempts read by membership

Every read of queue delivery attempts visits a bounded key range instead of
the whole attempt table. A new family, `flow_nexus_queue_attempt_memberships`,
holds one row per membership: by logical delivery, by Address, and unsettled
by Address (every phase but Settled and Read). Every attempt write passes
through one helper that writes the attempt and its changed memberships in
one atomic commit. Results, their order and recovery are unchanged.

A store written before holds attempts and no memberships. At its first open
the memberships of every attempt are built in one finite pass, reading the
attempts in pages through the bounded visitor, before anything is served;
`flow_nexus_queue_attempt_membership_built` records the pass and the number of
attempts it indexed, in the same commit, so every later open skips it. There
is no resumable progress: a pass cut short is taken again whole. A store copy
is required before activation, and the pass's peak is measured on it.

Sema 0.1.2 (712a4a9) and sema-engine 0.19.1 (3120626, memory-engine) carry the
ordered visit; no contract changes.

# Flow 0.60.2: configurable launch effort

The meta contract adds `Effort.[ Default High Medium Low ]`,
`Configure.ModelEffort.{ Model Effort }`, and the permaflow `Effort` change.
Every Configure.Metaflows row now requires a trailing Effort field; append
Default to existing textual configurations and configuration producers.
Configuration reads both model values and each permaflow's value.
Permaflow Default inherits its model; model Default leaves effort to the harness.

The permaflow family advances from v7 to v8, preserving every old field and
adding Default. The v6 leave-out fold remains supported. The new model-effort
family initially preserves Medium for seven models and Low for Terra; later
configuration survives reopening. A store copy is required before activation.
Launch, wake, successor and restart all read the stored values. The ordinary
launch wire is unchanged: empty native effort text denotes harness Default.

# Flow 0.60.1: Orders take no answer

Proposal 2 of Overrides.2 changes reply obligations without changing any
request type, contract, generated type, or stored schema. A delivered Order
is finished as an instruction; a Question awaits its Result and a Task its
Done. Only Questions and Tasks enter a successor's open-request block.

The retained request's kind and delivery evidence determine the obligation.
The request-id binding preserves identity and answer history; its historical
`Open` value alone does not mean that an answer is owed. Delivered Orders
already in Memory therefore need no rewrite, synthetic answer, archive, or
new closure variant. Their delivery history and IDs remain inspectable.
An uncertain Order retains its delivery uncertainty, is never treated as an
answer obligation, and a Result cannot turn that uncertainty into a read.
Queued Orders retain their normal delivery path.

The ordinary resolver admits a Result only for a delivered or uncertain
Question. The native Codex send tool now submits public Results to that same
resolver before routing or keeping an answer; it no longer constructs a
private answer with an empty logical-delivery ID. The tool's declared kinds
are unchanged. Task, Done and Living remain available through the ordinary
client. Task deadlines, accepted-answer routing, cancellation, CloseRequest,
archival and historical migration records keep their existing representations.

This source candidate is not a gate or native capsule proof. Release metadata
and immutable whole-gate evidence accompany the final release candidate.

# Flow 0.60.0: CloseRequest closes a request with no answer and tells no one

Contracts: signal-flow 0.68.0 (319e3c3) and meta-signal-flow 89.0.1
(313bc05), on build-base `close-request-7b5174` (7fca4d5), which registers
both. Built on 0.59.5 (3c54a9d2). **The ordinary wire and the stored format
change; the meta wire does not.** Psyche task vaol.

- **CloseRequest.** `flow 'CloseRequest.<id>'` answers `RequestClosed.<id>`:
  the open request is closed with no answer, as Cancel ends it, and no one
  is told. One still queued that never reached its seat leaves its queue;
  it is archived with its id and a Task's reminder, so no successor of its
  recipient is given it among the open requests; a reminder not yet sent
  is retired where it waits; and no Notice is queued for its sender or its
  recipient. A Result or a Done naming it afterwards is refused
  `Unresolved`. It is refused as Cancel is, `CloseRequestRejected.
  [ UnknownRequest NotYet Closed StoreRefused ]`. Any caller closes any
  request; the Nexus records the process the caller's connection showed,
  None for a dispatch no connection stands behind. Cancel, Result and Done
  keep their meaning: Cancel and CloseRequest share one ending
  (`queue_operations::EndsRequests`), and only a Cancel notifies.
- **Memory: one new family, registered empty when absent**, the way
  0.57.0's were: `flow_nexus_closed_requests`
  (`flow-nexus-closed-request-v1`), one `ClosedRequest.{ LogicalDeliveryId
  RequestId Closer.Option<Process> }` per closed request, keyed by its
  logical delivery, asserted in the commit that archives it. No existing
  family changes and no row is rewritten; a 0.59.x store opens as it
  stands. **A 0.59.x daemon refuses the store once the family exists** (an
  unrecognized catalog), and the family is registered at 0.60.0's first
  open: rollback is the restore of the store copy taken before the deploy.
- **Deployment.** Every ordinary peer repins with the daemon in one switch:
  signal-flow 68's digest refuses a 67 peer at its greeting (the `flow`
  client and the hook of this package, and anything else speaking the
  ordinary Signal). The meta digest is unchanged, so a meta client on 89.0.0
  still greets; this package's `flow-meta` is rebuilt on 89.0.1.

# Flow 0.59.5: an arrival in an ended turn leaves the seat at its rest

A request's receipt settled after the rest of the turn that took it
recorded Arrived leading to Acting, so a seat at rest stood Acting and
every Soft sent to it queued for an idle event that had already come. It
happened at the Nexus's start, when a hand-over the seat took and finished
while the Nexus was down settled on its transcript; at a Codex turn's
completion, when the drain the rest allows settled the letter that turn
took; and at a Claude Stop, when the drain that rest runs settled a receipt
Claude wrote after the Stop's own settlement.

The fold holds the rule once (`LeadsToState for Arrival`): an arrival whose
receipt lies in a turn that has already ended records no Acting, and the
seat stays as it is. The Nexus reads the turn from the seat's native
history at the settlement (`ReadsReceiptTurn`): Ended when a Claude
transcript shows its main turn ended with no later prompt, or a Codex
thread's ledger shows it at rest; Running otherwise, which leads to Acting
as before. The 0.59.3 order, a Stop's arrivals before its rest, is kept.

transitions.ethos gains `ReceiptTurn` and `Arrival`; `arrivals` takes
Arrivals. Memory, families, schemas and wires are unchanged from 0.59.4: an
Arrived transition is stored as before, its state the one it leads to.
Only the flow-nexus crate moves to 0.59.5.

# Flow 0.59.4: a request wakes a sleeping permaflow by its kind

What wakes an Asleep metaflow is the request's kind, whatever its priority
(`request_waking`): an Order, Question, Task, Living, Result, Done or
Reminder wakes it, a fresh flow taking the whole queue, oldest first, and a
Notice alone waits in the queue for the next waking. In 0.59.3 only the
priority woke: a Soft Order to an Asleep metaflow was queued and nothing
woke it, while a MiddleAbrupt or HardAbrupt Notice woke it. Priority keeps
its meaning for an Awake seat: HardAbrupt interrupts, MiddleAbrupt arrives
at the next tool boundary, Soft at the seat's rest. A queue entry records
the decision as its Delivery, Wake or Queue. The owner's Deliver, the hand
override, still marks every entry Wake, so the metaflow it names is woken
whatever it holds; a Push follows the kinds, so a Push of a queue holding
Notices alone leaves an Asleep metaflow asleep, and a Push of one holding an
Order wakes it. A Reminder wakes, and a Soft Order to an Asleep metaflow is
answered Queued and then woken.

Entries queued before 0.59.4 keep the Delivery they were recorded with: an
abrupt Notice still waiting for an Asleep metaflow wakes it at the Nexus's
start, and a Soft Order still waiting wakes it there by its kind.

Memory, families, schemas and wires are unchanged from 0.59.3; only the
flow-nexus crate moves to 0.59.4.

# Flow 0.59.3: a Stop's arrivals precede its rest

A Claude flow's own Stop settles every hand-over its ended turn took whose
receipt its transcript shows before it records the Idle, so the flow's last
transition is its rest and a Soft Send to it is typed at once. In 0.59.2 the
Stop recorded Idle first and its settlement then recorded Arrived, leaving
the resting seat Acting until a hand Deliver.

Memory, families, schemas and wires are unchanged from 0.59.2; only the
flow-nexus crate moves to 0.59.3.

# Flow 0.59.1: recorded transitions on the live recovery lineage

Merges the gated0.59.0 behavior with live0.56.3 ancestry. The accepted0v72
once-only reminder implementation and fixtures are kept exactly. No cut of
existing harness-derived readings is made; no new harness reader is added.
The underlying0.57 override panel and0.58 root interface are included.

Memory and wires are those of0.59.0: ordinary64 and meta87. New panel
families are registered when absent and read normally.0.56.3's recovery-only
opaque-row fixtures and duplicate identity literals do not belong in this
active reader; its ancestor remains the compatible daemon for returning to
ordinary64/meta83 while retaining the same latest Memory. Never restore a
pre-switch copy.0.59.0/0.58.0 remain schema-compatible by source, but only
the deployed0.56.3 recovery contract is the approved fallback.

Only the changed flow-nexus crate moves to0.59.1; other members retain the
versions of the gated0.59.0 cohort. Whole configuration and protected Fable
preservation remain deployment preconditions owned by Field.

# Flow 0.59.0: a flow's state is a record of events

Contracts: signal-flow 64.0.0 (83c04fe) and meta-signal-flow 87.0.0
(51008bc), unchanged, on build-base `panel-root-f69b5c` (b192e96). Built on
0.58.0 (a73d5631). **Neither the wire nor the stored format changes.** The
Flow Nexus version 0 subversion 0-1, the panel's third release.

- **State.** Every report, Claude hooks and the Codex app-server alike, is
  typed into one Event (Started, Working, Idle, Compacting, Ended) and
  recorded as a transition with the cause `Reported` and the state it
  leads to; a delivered request is recorded with the cause `Arrived`. The
  state the Nexus decides by is the last transition: a Soft request is
  typed at once into a seat whose last transition is Resting, and waits for
  its rest otherwise. The transcript and the turn ledger are the evidence
  the events are typed from, no longer a state read beside them.
- **Memory: the same families and schemas.** At every open, each live flow
  whose transitions hold no `Reported` one is given the one its last
  recorded harness event maps to, with its held context size; a flow the
  panel recorded gets it first, at its first override's moment, so the
  owner's word stays its state. A 0.56.2 store opens as 0.57.0 opened it,
  the transitions and switch families registered empty, then seeded; a
  0.58.0 store opens as it stands, then seeded. Nothing is refused. A
  0.58.0 daemon opens a 0.59.0 store (the families are the same); rollback
  needs no restore.
- **Deployment.** The daemon alone; no client repins. A Codex flow running
  across the switch records Started then its state at its thread's next
  report (the responder's cut at start).

# Flow 0.58.0: the override panel at the root of the meta Signal

Contracts: signal-flow 64.0.0 (83c04fe), unchanged, and meta-signal-flow
87.0.0 (51008bc), on build-base `panel-root-f69b5c` (b192e96), which
registers 87.0.0. Built on 0.57.0 (21110db5). **The wire changes; the
stored format does not.** The Flow Nexus version 0 subversion 0-1, the
panel's second release.

- **Wire.** The `Override` wrapper is gone: `SetState`, `CrystallizeNow`,
  `Renew`, `Close`, `Deliver`, `Unlock`, `Forget`, `Hold` and `Resume` are
  meta inputs, answered `StateSet`, `Asked`, `Renewed`, `Closed`,
  `Delivered`, `Unlocked`, `Forgotten`, `Held` and `Resumed`.
  `flow-meta 'Override.Close.<flow>'` is `flow-meta 'Close.<flow>'`,
  answered `Closed.<flow>`.
- **The old meta `Deliver` is `TypeMessage`**, answered `MessageTyped`
  (was `Delivered.VisibleDelivery`); `Deliver` now hands a permaflow its
  queue. `DeliveryRejected` and `Vet` are unchanged.
- **`Refused` is one enum**: `UnknownFlow`, `UnknownAddress`, `Harnessed`,
  `Unharnessed`, `Restarting`, `CapsuleRefused` (was the panel's
  `HerdrRefused`), `Unrenewed.RefreshRejection` and
  `StoreRefused.StoreFailure` (was the meta `Refused.StoreFailure`).
- **Renew interrupts the old flow's turn.** At its fresh flow's `Started`,
  the old flow's running turn is interrupted and then its pane closed: a
  Claude flow Herdr shows Working or Blocked is pressed its harness's
  interrupt keys under its pane lease; a Codex flow's newest turn, while in
  progress, is interrupted in its app-server (`turn/interrupt`). No turn of
  it runs on against tool calls refused `FlowEnded`. The reap owed at that
  `Started` finds the pane gone and settles.
- **Memory: unchanged.** The flow's state type moves from
  `meta_signal_flow::panel::State` to `meta_signal_flow::State` with the
  same variants and layout; both families keep their schema labels. A
  0.57.0 store opens as it stands, and 0.57.0 opens a 0.58.0 store.
- **Deployment.** Every meta client repins to 87 in the same switch: the
  home's `flow-meta` (this package's) and Message (message-nexus types into
  panes through meta `Deliver`, which is now `TypeMessage`). Anything that
  runs `flow-meta 'Override.…'` drops the `Override.` head; the capsule's
  step 12 and its teardown do.

# Flow 0.57.0: the override panel on the meta socket

Contracts: signal-flow 64.0.0 (83c04fe), unchanged, and meta-signal-flow
86.0.0 (37e370c), on build-base `override-panel-f69b5c` (2a014b9), which
registers 86.0.0. Built on the 0.56.2 line at a044e39a. **Both the wire and
the stored format change.** The Flow Nexus version 0 subversion 0-1,
release 1.

- **Wire.** The meta input `Override` carries the override panel
  (meta-signal-flow `panel`): `SetState`, `CrystallizeNow`, `Renew`,
  `Close`, `Deliver`, `Unlock`, `Forget`, `Hold`, `Resume`, answered
  `Overridden`. **Meta `Retire` and meta `Refresh` are gone**:
  `Override.Close` takes Retire's place and `Override.Renew` Refresh's. The
  ordinary `Refresh` is unchanged. A meta-signal-flow 83 peer is refused at
  its greeting; every meta client repins to 86 in the same switch: the
  home's `flow-meta` (this package's) and, where it runs, Message
  (message-nexus speaks meta `Deliver`, which is unchanged, but the
  contract digest moves).
- **Hold** is the shutdown switch, held in Memory: while it stands the
  Nexus takes no act of its own (no reminder, handover reminder or
  heartbeat is sent; nothing queued is handed to a seat or wakes one; no
  seat is slept, refreshed or given its successor at its rest; a Send is
  queued, not typed) and answers everything. A Nexus started held stays
  held. `Resume` runs the start's recovery pass at once.
- **Every override is recorded** as a transition of the flow it acts on,
  the cause `Overridden` (memory.ethos `Flow.{ FlowId Address
  Vector<Transition> }`).
- **Memory: two new families, registered empty when absent**, the way
  0.56's ended-turn retention family was: `flow_nexus_flow_transitions`
  (`flow-nexus-flow-transitions-v1`, one `Flow` per FlowId) and
  `flow_nexus_hold` (`flow-nexus-hold-v1`, one row while held). No existing
  family changes and no row is rewritten; the open refuses nothing a 0.56.2
  store holds. A store opened by 0.57.0 starts Acting (no Hold row). An
  older daemon refuses the store once these families exist (an unrecognized
  catalog); rollback is the restore of the store copy taken before the
  deploy.
- **Deployment.** Anything that runs `flow-meta 'Retire.…'` or
  `flow-meta 'Refresh.…'` moves to `Override.Close.…` and
  `Override.Renew.…`; the capsule's step 12 and its teardown do.

# Integration 98df55 (unreleased): k7jy native rest and caller-bound Refresh, with the warning lane's recovery consumer

Contracts: signal-flow 64.0.0 (83c04fe) and meta-signal-flow 83.0.0 (06fff39),
on build-base `release-98df55`. **Both the wire and the stored format change.**
Not a release: no version is chosen and nothing is deployed.

- **Wire.** signal-flow 64 adds a caller-bound Refresh (`CallerNotCurrent`) and
  the two recovery refusals beside `HandoverUnreadable`:
  `RecoveryUnavailable.{ Address FlowId String }` and
  `RecoveryPredecessorMismatch.{ Address Address FlowId FlowId FlowId }`. Flow
  answers them from its composition error by one mapping, each named field
  written into its position (`From<CompositionError> for Failed_Data`).
  meta-signal-flow 80 to 83 add the context-warning policy, hook-event and
  successor-recovery-text Configure families, now held and reported by Flow,
  and `EndedTurnRetention`.
- **Stored formats, upgraded on open in one ordered chain**, each family's step
  reading only the format before it:
  - launch outcomes: v9 (0.54.6) to v10 in the reap step, then v10 (0.54.7 to
    0.56.x) to v11 in this release's step. v11 holds signal-flow 64's wider
    rejection; v10 is frozen with the rejection layout of signal-flow 51 to 63.
  - successor intents: v3 to v4, the cause gaining
    `EmergencyRefreshWithoutHandover.{ FlowId Option<TranscriptPath> }`; every
    v3 cause keeps its ordinary meaning.
  - successor intents: v4 to v5, the cause `Ordered` gaining the caller of the
    Refresh that ordered it. ordered replacements: v1 to v2, a queued Refresh
    gaining its caller (`ReplacementOrder::Refresh.RefreshCaller`). The caller
    is recorded bare, the one the Nexus read from the calling process
    (`AddressFlow.FlowId` or `Elsewhere.Origin`), and never defaulted; it is
    carried from the queued Refresh to its succession and across a restart.
    **The step refuses while a Refresh is open**: no caller can be invented
    for a queued Refresh (v1) or an ordered succession (v3 or v4), so the open
    refuses at once, before writing anything, naming each such row (its
    Address and predecessor, and for a succession its launch request). Close
    or settle every open Refresh before deploying; with none open the step
    upgrades and every other row carries over unchanged.
    The validated read-only recognition transaction performs this preflight
    before either configuration-only or running opens can register families,
    migrate earlier formats, or stage and clean up copies. A refusal leaves
    the whole store byte for byte unchanged, including on repeated opens.
  - handover configuration: v1 to v2 (the 60 s publication deadline seeded),
    then v2 to v3 (the approved recovery text seeded once; a configured text,
    the empty one included, is kept across reopens and other setters).
  - new families, registered empty when absent: the context-warning policy,
    hook-event and progress families, and the ended-turn retention family
    (absent row: 64).
  An older daemon is refused at open by the new identities; rollback is the
  restore of the store copy taken before the deploy.
- **Not yet in this integration:** nothing in the running Nexus records an
  `EmergencyRefreshWithoutHandover` cause; the emergency capture at rest is
  the warning lane's runtime step, still to land. Recovery composition,
  storage and its fixtures are in place for it.

# Unreleased (primary-pko0): the Nexus reads its place from its place file and holds no configuration

translator 0.6.0 (6892a15), on build base d58fa6f plus translator (79188c7). **The
daemon's and the CLIs' start change.**

- **The daemon is started with its place's name**, one datom:
  `flow-nexus-daemon main`, in place of the place datom. Before any socket
  opens it reads its place from `$XDG_CONFIG_HOME/nexus/<place-name>/flow-nexus.signal`
  (`$HOME/.config` when the variable is unset or empty), one framed signal
  holding the Place every Nexus shares, translator's placement. The place
  file is the only place: with no file, or one that is not one framed Place of
  this place's or holds a relative directory, the daemon is refused naming the
  file (`Missing.<path>` for a file that is not there). No place is resolved
  from `XDG_RUNTIME_DIR` or `XDG_STATE_HOME`. The place file is compiled from
  datom by translator's `nexus-configure`, the same tool for every Nexus, and
  in Nix is its own derivation, translator's `lib.<system>.mkPlaceFile`.
- **The CLIs read the same place file.** `flow` and `flow-meta`
  take the place name from their configuration, `flow-nexus.datom`
  (`CliConfiguration.{ PlaceName }`), as before, and find the sockets in the
  Runtime of that place's place file, `$XDG_CONFIG_HOME/nexus/<place-name>/flow-nexus.signal`.
  They no longer read `XDG_RUNTIME_DIR`, and with no place file they are
  refused, naming it, and send nothing. A deployment writes the place file for
  every place it starts, and the versioned clients' configuration home holds it
  beside `flow-nexus.datom`. The place is found in one new member, `flow-place`,
  shared by the daemon and both CLIs; flow-ethos keeps the CLI configuration
  and the socket names, and loses `RuntimeRoot`, `CliEnvironment` and
  `ResolvesCliPlace`.
- **The executable holds no configuration.** The
  `executable-default-configuration` feature, the configured package's
  recompiled daemon, `lib.<system>.mkFlowPackage` and `nix/mk-flow-package.nix`
  are gone; `packages.default` is Flow, built once. A new memory is made empty
  and the Nexus starts unconfigured: it binds, announces readiness, answers
  `Unconfigured`, and refuses what needs a configuration until the meta socket
  configures it. A release replays the configuration through `flow-meta`,
  `Configure.Nexus` first; a memory that exists keeps its configuration.
- Flow's own Place (`crates/flow-nexus/ethos/library.ethos`) is gone: the
  Place is translator's.

# Unreleased (branch w0f8-90d453): the Flow clients are `flow` and `flow-meta`

The clients' and the hook's names change; **neither the wire nor the stored
format changes** by this. The version is not bumped here; the release that
carries this change sets it.

- **The ordinary client is `flow`, the meta client `flow-meta`.** The Nexus is
  `flow-nexus`, its CLI the component name alone and its meta CLI the component
  name with `-meta`. Before, the clients were `flow-nexus` and
  `flow-nexus-meta`. The binaries, the usage line the clients print, the
  `--version` answer (`flow <version>`), the capsule, the tests and the README
  carry the new names, and no old name is left as an alias.
- **Hook:** the hook client `flow-nexus-hook` is `flow-hook`, and the hook
  command Flow writes into every Claude flow's settings names it; no alias.
- **Unchanged:** the daemon `flow-nexus-daemon`, the sockets, and the CLI configuration file
  `$XDG_CONFIG_HOME/nexus/flow-nexus.datom`.
- **To deploy:** everything that runs `flow-nexus` or `flow-nexus-meta` by name
  moves in the same switch: Home's `~/.local/bin` links and its versioned
  clients (`flow-<version>`, `flow-meta-<version>`), the generated skills and
  agent definitions (a Curriculum regeneration), CriomOS's notify command, and
  the Flow program the Energy Nexus is configured with
  (`Configure.Program.{ Flow /home/li/.local/bin/flow }`).

# Flow 0.56.2: Flow's external calls are typed Emissions generated from Ethos

Contracts: signal-flow 63.0.0 and meta-signal-flow 79.0.0, unchanged from
0.56.1. **Neither the wire nor the stored format changes**; clients need no
repin and no upgrade runs.

- **Seven external calls are typed Emissions.** Herdr's command line, the
  Curriculum query, the flow-id claim, the harness's own command line (Claude's
  or Codex's), the handover archive's Git commands, the prompt written on
  Herdr's socket and the line typed into a Claude pane before its harness are
  each a type generated from `crates/flow-nexus/ethos/emission.ethos`, and
  `crates/flow-nexus/src/emission.rs` runs them. Before, each was assembled
  from string literals where it was used.
- **Behaviour is unchanged.** The same commands, queries and prompts are issued
  as in 0.56.1; the gate and the capsule show no change in what any request
  answers.
- No stored format or wire changes.

# Flow 0.56.1: a Codex fresh wake carries its first prompt's batch; a Send whose wake kept its batch is accepted Uncertain

Contracts: signal-flow 63.0.0 and meta-signal-flow 79.0.0, unchanged from
0.56.0. **Neither the wire nor the stored format changes**; clients need no
repin and no upgrade runs.

- **A Codex fresh wake carries its batch.** The wake of a Codex flow that
  starts a fresh thread parks the requests its first prompt carries, as a
  Claude wake does, anchored at the thread's start (`CodexTurns(None)`). The
  first answer settles them on the launch's receipt. Before, the wake
  recorded the seat Awake but reported its batch unsettled
  (`AwakeNotRecorded`), the Send answered `Failed` `StoreRefused`, and the
  batch stayed queued to be typed a second time. A launch's batch is
  recognised by the anchor and by its brief ending with the rendered run.
- **A Send whose wake started its seat and kept its batch is accepted
  Uncertain.** When the wake answered `Failed` while its seat is Awake, the
  Send records the batch the first prompt carried as Uncertain in the
  store, so no drain types it again, and answers `SendAccepted` Uncertain
  with no retry cause. A refused record answers `Failed` `StoreRefused`. A
  request queued behind what the prompt carried is answered as admitted,
  with a pending Send.
- No stored format or wire changes.

# Flow 0.56.0: contracts on ethos-zero 27.0.0, Input and Output paired by position; Memory records generated from Ethos

Contracts: signal-flow 63.0.0 (4982eeb) and meta-signal-flow 79.0.0
(cdb4e7d), generated by ethos-zero 27.0.0 (8c95310), on build base
8aa29e1. **The wire contract changes; the stored format does not.** No
record of Flow's Memory holds either contract's Input or Output.

- **Clients that move with it.** Every client of Flow's sockets repins to
  signal-flow 63.0.0 and meta-signal-flow 79.0.0 in the same switch, or is
  refused at its greeting: message 0.25.0 (with signal-message 24.0.0 and
  meta-signal-message 4.0.3), energy-nexus 0.3.3 (its energy-translator
  observes turn ends), and the home that installs Flow 0.56.0 with them.
  The home's configure script and the versioned clients run this
  package's own `flow-nexus` and `flow-nexus-meta`, and match only
  `Configured`, which 79.0.0 keeps.
- **Memory records are generated.** flow-nexus's Memory records come from
  `crates/flow-nexus/ethos/memory.ethos`, each in its stored field order,
  in place of the hand declarations; every key body stays by hand. A
  record re-archives to the bytes the hand type wrote: a copy of a live
  0.55.0 store reads and digests identically under the hand and the
  generated types (`store::memory_digest`, an ignored test over a copy
  named in `FLOW_MEMORY_COPY`), and `store::memory_bytes` compares each
  record's archive through its frozen hand declaration. No upgrade runs.
- **Input and Output.** The contracts' `Query` and `Response` are `Input`
  and `Output`; every input, output and payload keeps its name and shape.
  The invocation edges' field is `input`.
- **The wire changes.** Each contract's outputs are reordered so the n-th
  answers the n-th input, so every output that moved has a new rkyv
  discriminant, and each contract's digest changes: a client built on
  signal-flow 62.0.0 or meta-signal-flow 78.0.0 is refused at its greeting.
  Every client repins with Flow.
- **Four inputs answer outputs of their own.** IdentifyThread answers
  `ThreadIdentified.Address` (was Identified), ObserveDeliveries opens with
  `DeliveriesObserved.VisibleSendObservation` (was SendsObserved; SendChanged
  follows as before), BindSeat answers `SeatBound.FlowId` (was Bound) and
  ClearAll answers `AllCleared.Vector<RequestId>` (was Cleared). A client
  that matched the old reply of one of these inputs matches the new one.
- **The Nexus answers through the generated dispatch.** A direct dispatch,
  ordinary or meta, is `input.answer(&call)`: `OrdinaryCall` (the Nexus and
  the caller's origin) implements `signal_flow::Answering` and `MetaCall`
  (the Nexus and the meta peer) `meta_signal_flow::Answering`, one
  capability per input. Each yields the output at its input's position and
  any other answer as its error arm. The connection's own dispatch, which
  streams, reads the peer and acts after its answer is written, stays by
  hand.

# Flow 0.55.0: a permaflow carries its leave-outs; one value of one permaflow changed alone

Contracts: signal-flow 62.0.0 (37e99d3) and meta-signal-flow 78.0.0
(ac7db8a), on build base 306abea. **The stored format changes.**

- **A Configure answers its change.** Every Configure answers
  `Configured.<the change it was given>`, echoed whole, whether or not
  anything was written: a change that changes nothing still writes nothing
  and answers the same echo,
  `Configured.Amend.{ { Psyche core Fable } Add.PromptModule.vision:energy-nexus:1 }`.
  `Configured.Replaced` and `Configured.Unchanged` are gone. A Remove
  answers `Removed.<the Removal it was given>`, echoed the same way. Every
  refusal is `ConfigureRefused.<refusal>`, with the variants
  `ConfigureRejected` had. A caller that matched `Configured.Replaced` or
  `Configured.Unchanged` matches `Configured.` (the CriomOS-home configure
  script does).
- **PromptModules.** The permaflow's first-prompt modules are
  `PromptModules` (signal-flow 62.0.0, renamed from `UserModules`), in
  the launch profile and the permaflow declaration alike, and
  `CompositionRefusal.InvalidUserModules` is `InvalidPromptModules`. The
  stored layout is unchanged; only the names move.

- **A permaflow is one definition.** `ConfigureMetaflow` carries its
  leave-outs after its workspace, and the leave-out family is gone:
  `Configure.LeaveOuts`, `ConfigureLeaveOut` and the snapshot's
  `DefaultLeaveOuts`. A Start naming no leave-outs takes its permaflow's,
  read from the declaration as it stands at its composition; a Start naming
  its own replaces them, as before; a Start on another harness than they
  are of is refused `LeaveOutRefused.NotForHarness`, where it took none.
- **A leave-out of another harness is an unknown feature.** A `Permaflow`,
  a `Metaflows` entry or an `Amend` naming a leave-out of another harness
  than its Address's Model runs on is refused
  `ConfigureRefused.UnknownFeature.<leave-out>`, nothing written. The
  harness is derived as a launch derives it: the native model `Models`
  names for the Model, on Codex when a declared Codex endpoint lists it, on
  Claude otherwise. While no native model is configured for the Model, or
  no Nexus is declared, the leave-outs are taken as declared and the launch
  checks them. `LeaveOutNotForHarness` is gone.
- **Configure.Amend.** `Configure.Amend.{ <Address> <Change> }` changes one
  value of one permaflow: `Workspace`, `Purpose`, `Kind` or `Continuity`
  replaced, or one `SystemModule`, `PromptModule` or `LeaveOut` appended
  (`Add`) or taken out (`Remove`). The permaflow is read by its key and
  written back by the single-entry commit `Configure.Permaflow` takes, so
  nothing else in the store changes; the read and the write are one turn
  of the meta socket, which serves one dispatch at a time under the
  dispatch gate. A change that changes nothing writes nothing and answers
  the same echo. Refusals: `UnknownPermaflow.<Address>`,
  `TopicRefused`, `UnknownFeature`, and for a module added,
  `UnknownModule.<identity>` (not `type:subject:version`, or Curriculum
  does not hold it, asked by `ResolveSources` through the configured
  Curriculum socket) or `CurriculumUnavailable`. A whole `Permaflow` or
  `Metaflows` is not module-checked. The change takes effect at the
  permaflow's next flow: a launch, a wake, a restart and a successor read
  the declaration at their composition; no running flow is touched.
- **Memory.** The permaflow family v6 -> v7, upgraded on both opens in one
  atomic evolution: each permaflow takes the retired entry of its Address
  for the harness its Model runs on; an entry with no permaflow, for the
  other harness, or whose permaflow's harness cannot be derived is dropped
  and named in the daemon's log (`flow-nexus: store upgrade: …`). The same
  commit retracts every row of the retired family, which stays in the
  catalog, empty and read by nothing; a new store never has it. 0.54.7
  refuses the upgraded store at open (the v7 identity); rollback is the
  restore of the pre-deploy copy.
- **Deployment.** The datom moves each `Configure.LeaveOuts` entry into its
  permaflow's declaration, the entry for the harness its Model runs on,
  and declares no LeaveOuts family. The capsule's `configure.datom` does so.
- The meta greeting test refuses a meta-signal-flow 77 peer (dev-dependency
  `meta-signal-flow-77` replaces `-76`).
- **A request a wake's first prompt carried is never typed again** (primary-2y7c; built as 0.54.8 on 0.54.7, folded here, never released alone). No stored format change of its own: an Uncertain attempt parked for a wake's batch is recognised from the session-start anchor already stored.

  - **A wake's first prompt is a hand-over awaiting its receipt.** A fresh
    wake's launch answers `Started` once Herdr has submitted the first prompt,
    which carries the queued batch; Claude can write that prompt to its
    transcript after `Started` (318 ms after, in primary-2y7c). The wake looked
    for the receipt once and, finding none, kept the batch queued and answered
    `AwakeNotRecorded` though the metaflow was recorded Awake. Now the batch
    leaves the queue as Uncertain attempts of the woken Claude session,
    anchored at the session's start, so it is never typed again, and the wake
    answers `Woken`. The launch's own receipt settles every request the prompt
    carried, on whichever event comes first: the session's first reported
    prompt (`PromptSubmitted`), the transcript showing the prompt and the
    flow's first answer (read by a waiting direct Send on the transcript's
    change, and at the seat's next rest), or the Nexus's start.
    `AwakeNotRecorded` now means the store refused.
  - **A direct Send uses its wake's answer.** A Send that wakes its recipient
    no longer drains what the first prompt carried: it waits for that
    prompt's receipt and answers `Sent.<RequestId>`, or `SendAccepted …
    Uncertain` when the receipt has not come within its wait; never
    `NotSent`. A wake that did not start the flow types nothing more, and the
    Send reports that wake's refusal. Before, the drain typed the request again
    into the busy new pane, Herdr refused it, the request ended
    `Failed.Direct` and a later `Done` for it was refused `Unresolved`.
  - **A due wake** (`wake_due`) leaves the carried batch out of the queue the
    same way, so the turn end after it types only what arrived since.
  - Codex wakes are unchanged: their first prompt's receipt is still awaited
    once.

  Witnesses (tests/waking.rs):
  `a_direct_send_its_wake_carried_is_sent_on_the_receipt_that_lands_after_the_wake`,
  `a_due_wake_whose_receipt_lands_late_never_types_its_carried_request_again`;
  the ordinary wake, its receipt observed in time, is
  `a_queued_order_wakes_fresh_then_drains_the_whole_queue`, unchanged.
- **A Codex turn Flow interrupts to deliver is no rest of its seat** (primary-oumv; built as 0.54.9, 12aa6cf8, on 0.54.7, folded here, never released alone). No stored format change of its own: the turn state is memory only.

  - **The turn a HardAbrupt cuts short ends late.** When Flow presses the
    interrupt keys into a working Codex seat and types a HardAbrupt, the turn
    the thread was in (the one its events showed when the keys were pressed)
    is recorded as cut. Its `turn/completed` is that turn's late end: it is
    still a turn end, but it neither rests the seat nor settles it, so an
    OnDemand seat is no longer put to sleep while the turn the letter started
    runs on in the shared app-server, and what that turn sends is sent as its
    Address rather than Unbound. The turn the delivery started is the one whose
    completion rests the seat, whether the cut turn's completion is read
    before or after its start (primary-oumv).
  - **A cut is told from a steer.** The cut turn ended before the letter when
    Flow saw the agent leave Working (`InterruptWitness::Observed`); for an
    interrupt not seen taking (`Unobserved`), only the turn's own completion
    status `interrupted` says it was cut, and a turn that ran to its end with
    the letter steered into it rests the seat. A Soft or MiddleAbrupt letter,
    which presses no interrupt, is steered into the running turn, whose
    completion rests the seat as before.
  - `turn/completed` is read with its turn's status: `interrupted` is
    `TurnEvent::Interrupted`, any other `TurnEvent::Completed`.

# Flow 0.54.7: every Codex rest settles; routing follows the succession; a reap is owed at once and finished outside the dispatch gate; every connection greets

Contracts: signal-flow 61.0.0 (4871bb8) and meta-signal-flow 77.0.0
(e72f555), on build base cd61cac. **The stored format changes.**

- **Every Codex rest settles.** A Codex thread's coming to rest settles its
  flow as a Claude Stop does, whatever is queued: an ordered replacement or a
  due refresh is carried out, a Maintained seat stays Awake, an OnDemand seat
  sleeps. The first authoritative `Resumed(Idle)` after a Nexus start settles
  once; a later one, after a reconnect, settles nothing unless a turn was seen
  running between. An OnDemand seat whose successor cannot be placed or
  composed is kept (`SleepUnplaceable`, `SleepUncomposable`), untold. Work
  typed into a Codex pane holds the seat in its turn (`InTurn`) until that
  turn's own events end it, whether or not its history shows it yet, so the
  rest that typed it (its handover warning, a Send handed over meanwhile)
  neither closes the seat nor hands it more. A replacement ordered while the
  seat worked and carried out at its rest with its successor started answers
  the rest `ReapPending`, as a threshold refresh does.
- **Routing follows the Address's succession.** Which flow an Address
  receives as is read from the metaflow row and its AddressHold alone. The
  successor's confirmation is the one commit that switches it; the
  predecessor is refused `Superseded.<successor>` (meta `DeliveryRejection`
  and `CommandRejection`), an unconfirmed launch `Unconfirmed`. No held
  successor remains (`held_successor` is gone).
- **A reap is owed at once.** A Replace, a replacing Launch and a Refresh
  whose successor starts answer
  `ReapPending.{ <Address> <Predecessor> <Launched> Owed }` as soon as the reap
  is durable (W3: the predecessor `Stopped`, the outcome `ReapPending`, a
  PendingReap). Its Herdr steps run outside the dispatch gate in its worker,
  which subscribes, snapshots, closes once and settles on Herdr's own event,
  revalidating under the gate first; the outcome then reads `Replaced`. A
  pane running another native session is never closed; a route not recorded
  settles nothing by itself. A pending reap is retried only at its successor's
  next rest (store only; it rearms the worker), the worker's own Herdr events
  and the Nexus start. Each worker announces its own completion as its thread
  leaves its body, by return or unwind, and the supervisor joins that worker
  on it, once, whether or not that pass can read the store; a lapsed worker
  so ends with no store change and is not armed again by its own completion.
- **A pending reap outlives its successor.** Who owes a reap is recorded on
  its row (`ReapResponsibility`: `LaunchSuccessor`, `TakenOver.<Flow>`,
  `AddressHeld`), chosen by W3 from the Address's current succession in the
  commit that writes the row, so a reap derived after its successor ended is
  born owed by the flow the Address receives as, or by the Address, never by
  that ended successor. It follows the Address's receiving flow. Every commit
  that changes it reassigns the reaps there: the successor's end (Stop,
  Retire, Exited by a delivery, a wake, a refresh or an observation), a later
  launch's settlement (W3, `StartedHandedOver`, `HandoverOwed`, revalidated
  against the Address's receiving flow in the same commit), an adoption, a
  Bind, a rebind, a wake's `Awoken`, a `Record.Asleep` and the forgetting of
  an ended binding. A row whose pane was witnessed gone (`SettleUnrecorded`,
  `HandoverRefused`) is finished in that commit, `Replaced`, with no Herdr
  call and no generation; a pane-owed or `PredecessorUnknown` row moves to the
  new owner and its worker is re-armed under it; a reassigned worker is
  cancelled (`ObligationReassigned`) or, revalidating first, ends `Stale`,
  writing nothing. A `LaunchSuccessor` row whose outcome is not `ReapPending`
  has a Missing owner: nothing moves, arms or settles it. The Nexus start
  settles a store-only row the Address holds and reads an unknown predecessor
  the Address holds once, with no Herdr call and no retry.
- **One close rule for every reap.** A predecessor's pane is closed only when
  a fresh read shows it `Owned` (its session, or a Codex foreground `resume`
  of its thread) or `Bare`; `Foreign`, `Unproven` and `Unidentified` are never
  closed; `Absent` settles only from a snapshot carrying its pane list, and a
  snapshot without one is `Unknown`, everywhere `PanePresence` is read too.
  The close is made on the read's evidence (the snapshot-to-close race), and
  a `Bare` pane at the predecessor's terminal is closed even when a person
  works in its plain shell (the Bare-shell boundary).
- **Stop records a positively gone pane.** A Stop of a live flow whose
  recorded pane a readable snapshot shows `Absent` records `Stopped` with no
  close, where it answered `RouteUnavailable`; a route not recorded, or a
  snapshot that proves nothing, still answers `RouteUnavailable`. Such a flow
  is recorded Stopped, not Exited, so a Maintained metaflow is owed no
  successor for it.
- **Two paths take the dispatch gate.** An ordered replacement started after
  its flow ended (`start_ordered`) starts and settles under the gate, as
  every other start does, and a kept Claude seat's compaction runs under the
  hold that drained it.
- **A fresh start's handover is an obligation.** A Start or fresh Launch
  whose handover cannot move answers `HandoverPending` and is taken up at its
  flow's next rest, its own `Keep`/`Drop`, or the start; a later launch at the
  Address supersedes it (`HandoverSuperseded`, final), while that launch's
  flow is the one the Address receives as: a stale settlement supersedes
  nothing. A missing owner or
  predecessor stands typed; no event retries it.
- **Inspect** lists each pending reap and handover at the Address (meta
  `Attempt.Reap`, `Attempt.Handover`), the derived ones included, Missing and
  Unknown typed.
- **The ordinary socket greets** through the Signal Handshake before any
  Query is decoded, as the meta socket has since 0.54.6. A signal-flow 60
  peer (its greeting, or its raw Query, as the 0.54.6 CLI and hook send it)
  is answered `GreetingRefused.ContractMismatch(<61 digest>)` and recorded in
  `Observe.Undecodable`, metadata alone; the meta socket now answers and
  records a first frame that is no Handshake the same way. The CLI, the hook
  and every in-repository ordinary peer greet.
- **The Message interoperability check is retired** with the dependency
  surface only it needed (message-nexus, signal-message, meta-signal-message,
  meta-signal-flow 75).

## Memory

| Family | Table | 0.54.6 | 0.54.7 |
|---|---|---|---|
| flow-nexus-launch-outcome | flow_nexus_launch_outcomes | v9 | v10: `ReapPending`, `HandoverPending`, `HandoverSuperseded`; no `ReapRefused` |
| flow-nexus-pending-reap | flow_nexus_pending_reaps | absent | v2: `ReapResponsibility` (a v1 store of an earlier 0.54.7 candidate build is refused at open) |
| flow-nexus-pending-handover | flow_nexus_pending_handovers | absent | v1 |
| flow-nexus-flow | flow_nexus_flows | v6 | v6; a refused reap's predecessor still live is recorded Stopped |

The open upgrades a 0.54.6 store in one atomic multi-family evolution, before
any family is registered: the outcome family v9 to v10, the two new families
registered, each live predecessor of a refused reap recorded Stopped. A v9
`ReplaceRejected(ReapRefused(r))` becomes `ReapPending` with a PendingReap
(`RouteUnavailable` to `HerdrUnavailable`, `CloseRefused` to `CloseRefused`,
any other to `Owed`), owed as its Address stands in the same evolution
(`LaunchSuccessor` when the metaflow is Awake as the successor, `TakenOver` by
another flow it is Awake as, `AddressHeld` when Asleep or absent); every other
outcome maps to itself; no PendingHandover
is written (one owed by derivation is taken up at its flow's first rest). A
refused reap whose launch has no attempt, binding or replacement refuses the
upgrade, typed (`ReapUpgrade`), and nothing is written. A v9 family holding
no row owes nothing: its identity alone is upgraded (an evolution of no row
would be an empty commit) and the two obligation families are registered
empty. The obligation families are not declared to the open, which would
register them before the evolution does. A 0.53.2-era store is evolved by its
request-id step, then by this one. A current or new store is idempotent.

**Rollback is the restore of the pre-deploy store copy.** 0.54.6 declares the
launch-outcome family at v9 and refuses a v10 store at open
(`FamilyIdentityMismatch`); a refused open, as in 0.54.6, is claimed to leave
the logical rows and the catalog unchanged, never the file's bytes.

## Deploy

The daemon, both clients, the hook and energy-nexus's translator move in one
generation: a 0.54.6 hook's raw Report is refused at the greeting by 0.54.7,
and 0.54.7's greeting is refused by 0.54.6. A Stop reported across the switch
is lost; that flow's rest is seen at its next Stop.

# 0.54.6: metadata-only harness events

The live meta contract is 76.0.0; old meta75 peers fail the contract greeting.
Ordinary signal60 Report and its hook transport are unchanged. Use the matching
0.54.6 meta client for ReadEvents and configuration. Each meta connection first
sends the existing Signal Handshake, receives its HandshakeReceipt, and sends
its Query only after Greeted names the matching digest. The server sends a
typed GreetingRefused to a meta75 greeting before decoding any Query. Legacy
raw-query connections fail greeting decoding and close. All in-repository meta
writers follow this sequence; the ordinary socket keeps its existing framing.

The flow-nexus-flow-events family keeps its table and original keys. Memory6
wraps those exact strings as FlowId and records only RecordedHarnessEvent.
A Stop carries session, transcript path and BackgroundWork, with no assistant
field or compatibility placeholder. Current meta ReadEvents projects this
Memory into the separately declared wire HarnessEventMetadata.

Before opening, the event descriptor declares both exact predecessor identities:
v5, flow-nexus-flow-events-v5; and v4, flow-nexus-flow-events-v4. The v5 decoder
freezes its String row key, six variant tags and original four-field Stop.
The typed v5 -> v6 upgrade removes the body and atomically replaces that event
family before registration or service. The existing complete v4-era evolution
now targets v6 directly in its atomic multi-family change. A current or new
store is idempotent; unsupported layouts refuse admission.

Only current logical row contents are removed. No physical page, historical
journal, transcript or backup erasure is claimed. Unrelated families and
metadata keep their existing meaning and order.

# Flow 0.54.5: connection-owned Agent and Launch subscriptions

Builds on 0.54.4 with unchanged wire contracts and stored format.

- Agent and Launch observations own a peer/stop watcher and a shared,
  typed cancellation. Quiet peer closure and Nexus stop wake Herdr's
  acknowledgement and event waits and pending Launch condition waits.
- Buffered upstream events yield to cancellation. Cancellation ends only
  the observation; actual upstream closure and Gone keep their witnessed
  exit semantics.
- Launch cancellation checks share the condition-variable notification
  mutex, and normal completion uses a separate event to join its watcher.

- Herdr subscription establishment makes one nonblocking Unix connect.
  A saturated backlog returns the distinct transport failure
  BacklogSaturated and closes that attempt; a new attempt needs a new
  caller action. Initial request writes retain an offset and wait on
  writable readiness together with the caller's cancellation/deadline.
  Cancellation causes remain typed through the transport interface.

Rollback to 0.54.4 opens the same memory. Retention policy is unchanged.

# Flow 0.54.4: a Codex proxy reader ends on its first failed read

Builds on 0.54.3, on the same contracts, build base and Message.

- The reader thread of a Codex app-server proxy (`codex.rs`,
  `SpawnsCodexProxy::spawn_proxy`) hands on a failed WebSocket read once
  and ends, as it ends on Close. A proxy that exited after its upgrade
  fails every later read at once, and the reader had sent each failure
  into the responder's unbounded channel, without end: the Nexus grew to
  25G on ouranos on 2026-11-11, from a Codex flow whose thread its
  app-server did not hold (primary `flows/5e88e5/leak-findings.md`). Every
  connection goes through this reader, so the send tool's reconnects, the
  launch-serving connection and each request session are covered alike.
  Witness: `a_proxy_exiting_after_its_upgrade_ends_its_reader_after_one_error`.

## Stored format

No stored format changes. Rollback to 0.54.3 is clean: 0.54.3 opens the
memory 0.54.4 wrote.

# Flow 0.54.3: answers routed, Living, Remind, a Report's harness birth, one Herdr session

Builds on 0.54.2, after Psyche core Fable's rulings on the 0.54.2 questions
(flows/8c218d/rulings/cgcz-questions.md). On signal-flow 60.0.0 (`04a72fd`)
and meta-signal-flow 75.0.0 (`e192c0d`), each on its branch
`0.54.3-5e88e5`, and build-base `57e8678` (branch `0.54.3-5e88e5`), whose set
holds flow-ethos 0.54.3, the new contracts, and Message 0.24.0
(`71b5ac0`) with signal-message 23.0.0 and meta-signal-message 4.0.2, so
Message and Flow speak one pair: the joint test runs Message 0.24.0, and
the 0.54.2 dev-dependencies on the earlier pair are gone.

- The living's words are `Living.{ Context Verbatim }`, in flow-ethos's
  Request and signal-flow's SendableRequest, DeliveredRequest
  (`Living.{ RequestId Context Verbatim }`) and VisibleRequest, and meta's
  `Content.Living`; `Psyche`, `Psyches` and `Said` are gone. Several of the
  living's sayings are several Sends.
- A Result or Done goes to the sender of the request it names, whatever
  Address its Send writes (`store::kept_answer::RoutesAnswers`). A request
  whose sender is no Address (Unbound, Flow, Unknown) keeps its answer: the
  Send answers `Sent.<RequestId>` of the request, nothing is queued, the
  request closes (a Task's reminder with it), and `Answer.RequestId` reads
  it, `Answered.{ <sender> <priority>.Result.{ … } }`, or
  `AnswerRejected.[ UnknownRequest Open Routed StoreRefused ]`. The Codex
  send tool routes alike and answers `Kept.{ SentBy RequestId }` for a kept
  one. The Address field stays in the answer's Send (see build-0543.md).
- The send tool's sender is a `SentBy`: a thread no live flow of an Awake
  metaflow runs sends as `Unbound` where it was refused `ThreadUnowned`,
  `FlowEnded` or `NotAwake` (kept in SendRefusal for recorded outcomes). An
  ordinary Send's outcome record carries its sender as `SentBy` too.
- `Report.{ FlowId Option<Process> Event }`: the hook names the birth of
  the harness that ran it, the nearest process above it whose command line
  names the event's session after `--session-id` or `--resume`, or whose
  Claude session record names it. The restart fence compares that birth
  with the bound seat's; the reporting process is no longer read. A hook
  built on signal-flow 59 is answered FrameRefused, so the stable hook path
  moves with the deploy.
- Every launch opens in the one Herdr session `Configure.Nexus` names
  (`ConfigureNexus` gains `HerdrSessionName`, last): Launch, Start,
  Replace, wakes, successors and a restart's resume. `mkFlowPackage`'s
  `defaultConfiguration` takes `herdrSession`.
- `Remind.{ Address Minutes String }`, answered `Reminded.RequestId`,
  sends the Address `MiddleAbrupt.Reminder.{ RequestId String }` from
  whoever asked when its minutes lapse; Cancel ends it before.
- `Queues` shows each queued message as it would land in the prompt, its
  sender and priority with it (`Queue.{ Address Vector<VisibleNativeInput> }`).
- Restart: a working seat answers `RestartQueued.FlowId`, the restart
  carried out at its next idle event, its background work ended; the last
  flow of an Asleep metaflow answers `RestartRefused.Asleep`. A Codex flow
  restarts: its TUI is resumed in a new pane with `resume <thread>` over
  `--remote`, the thread kept by its app-server.
- An ordered Refresh is carried out at the flow's next idle event whatever
  background work it reports (a comment watch's monitor at every Stop), as
  a refresh past the threshold is.
- A refused successor: the first time it stands, a Claude predecessor past
  its threshold is compacted, and a Codex one is sent a Soft Notice that it
  is kept.

## Stored format

Seven families change shape and are upgraded in place on open, from the
identity 0.54.2 wrote (`store::living_upgrade`): the metaflows (v8 to v9),
the address holds (v7 to v8), the queue-delivery requests (v8 to v9) and
attempts (v9 to v10), whose requests keep their kind, id and words, Psyche
becoming Living and a Psyches one Living of its sayings joined by blank
lines; the send calls (v8 to v9) and the send outcomes (v8 to v9), whose
sender Address becomes `Sender`, an absent one `Unknown`; and the meta
Nexus (v4 to v5), which takes Herdr's `default` session until the
deployment's `Configure.Nexus` names its own. Two families are new and
optional: `flow_nexus_kept_answers` and `flow_nexus_scheduled_reminders`. A
0.53.2 store still evolves, now to these shapes.

Rollback to 0.54.2 is not clean: 0.54.2 refuses the upgraded identities
(UnrecognizedMemory). Going back means restoring the memory 0.54.2 left,
taken before the switch.

The deployment's Configure.Nexus datom names the session
(CriomOS-home branch `flow-0543-5e88e5`: `herdrSession = "default"`), and
lands with the relock: 0.54.2 refuses the extra field.

# Flow 0.54.2: every caller is answered alike; queue and request operations

Builds on 0.54.1. Every query on either socket gives the same answer to
every caller, a flow, a subflow or the living at a shell; the calling
process is read only to fill in a message's sender. On signal-flow 59.0.0
(`d2a4ca5`) and meta-signal-flow 74.0.0 (`41063a9`), each on its branch
`0.54.2-5e88e5`, and build-base `bf2f67a` (branch `0.54.2-5e88e5`), whose
set holds them beside signal-flow 58.0.2 and meta-signal-flow 73.0.3, the
pair Message 0.23.1 speaks: the joint test writes Message's frames in that
pair (dev-dependencies `signal-flow-message`, `meta-signal-flow-message`).

- A caller in no flow sends as `Unbound` and is served: `SentBy` (flow-ethos)
  and `VisibleSender` gain `Unbound`, last. A request it sends is open until
  answered, and its Result goes to whom the answer names. A stored row is
  read unchanged; one naming Unbound is unreadable by 0.54.1.
- Gone: the meta socket's gate by aspect (`MetaRefused`; `MetaAspects` and
  `MessageNexusBinary` are configured and read by nothing); the protected
  address guard on Restart, Refresh, Replace, Launch, Stop and Retire (a
  protected Address is only never refreshed for its context); the refusal
  of a flow's own Restart; MetaBindExisting's owner check
  (`OwnerMismatch`); the Message-only and send-server checks on Bind,
  Identify, IdentifyThread, Lock, Deliver, Release, Acknowledge,
  ObserveSender and ObserveDeliveries; the Awake-sender check on Lock;
  the caller checks on Send, DeliverAll, ArchiveRequest, Keep, Drop and
  ResolveQueueDelivery (an unreadable peer is recorded as process 0); and
  the answering-address check on a Result or Done, admitted from any
  caller while the request is open. `ObserveSends` follows every send.
  Keep and Drop write the handover of the flow the named Address is Awake
  as (`HandoverRefusal.UnknownFlow` when it is Awake as none).
- `BindSeat.{ Address SeatPane }` and `Adopt.{ Address SeatPane
  NativeSessionId }` bind the seat in the Herdr pane they name, from any
  caller: `flow 'BindSeat.{ { Mind core Opus } { main w1:p3 } }'`.
  `BindSeat.Address` no longer reads; a flow binding its own seat names
  its pane (`$HERDR_SESSION`, `$HERDR_PANE_ID`).
- A retried LaunchRequestId is the same launch whatever its origin.
- A lengthened flow id (more than six hex characters) is titled.
- New on the ordinary socket (`queue_operations`): `Cancel.RequestId`,
  `Silence.RequestId`, `Clear.Address`, `ClearAll`, `Push.{ Address
  Priority }`, `Queues`, `Hot`; answers `Cancelled`, `CancelRejected`,
  `Silenced`, `SilenceRejected`, `Cleared`, `Pushed`, `Queues`, `Hot`.
  `Hot` reads a per-Address last turn end kept in the turn-end table beside
  each harness's; Observe.TurnEnds reads the harnesses' alone.
- New on the meta socket: `Configure.Permaflow`, `Configure.Harness` and
  `Configure.Refresh` change one metaflow declaration, harness profile or
  model threshold alone; `Remove.[ Permaflow.Address Harness.HarnessKind
  Refresh.ModelName ]` takes one away. The family-whole Configure stays.
- Kept, and listed as questions: the restart fence that tells an old
  harness's late hook events from the resumed one's by the reporting
  process; the Herdr session a Launch opens in, read from the caller's
  pane; the send tool's refusal of a thread no live flow owns.
- No stored family changes its label.

# Flow 0.54.1: a warned flow is refreshed at its next idle event

Builds on 0.54.0's handover warning (`handover_reminding`), its threshold
refresh at the idle event (`waking::settle_rested`) and its Refresh
mechanism (`refresh_successor_first`, `close_at_rest`).

- The handover warning goes as `MiddleAbrupt.Notice`, arriving at the flow's
  next tool boundary, and its text is the configured words, a newline, and
  `flows/<FlowId>/handover.md`. The `flow-nexus 'Keep…'` and
  `flow-nexus 'Drop…'` lines before the words are gone
  (`RendersHandoverCommands` became `RendersHandoverWarning`). A flow
  past its threshold is not warned at its idle event, which refreshes it.
- A flow is refreshed at its idle event (Claude Stop, Codex turn completed)
  once it is past its threshold, or once it was sent the warning before that
  event, or kept a handover qualified for the warning window. A Memory
  handover touch is no longer required past the threshold. The rest test is
  not applied to a seat due a refresh: Herdr showing it Working, its turn
  not ended, or its Stop naming background work no longer keeps it
  (`KeptAtStop::BackgroundWorkOpen` is gone). A protected Address is still
  never refreshed for its context.
- A successor whose predecessor kept no sections in Memory is given the
  predecessor's `flows/<FlowId>/handover.md` under the launch root; with
  neither, it starts from its definition and queue.
- No stored format or wire changes.

# Flow 0.54.0: one revision of each contract crate

Pins protos `c93b598`, datom-codec and datom-codec-derive `09a0526`,
ethos-zero `1976e45`, signal 11.0.0 (`6d4eb74`), signal-flow 58.0.1
(`6881724`) and meta-signal-flow 73.0.2 (`8d8a22e`), each by the string its
other consumers write, so the lock holds one source of each. The
message-joint test runs against Message 0.23.0 (`69a9eb7`) and
signal-message 22.0.0 (`2fed750`), both with datom as the build base's
set holds them. The flake's base is build-base `82d3c8e`, which Message follows. It includes 0.53.5.

- ethos-zero 22 makes a head over one type a newtype (`FlowId(String)`,
  `RequestId(String)`, `Path(String)`, …) and refuses a head over a named
  type. The Rust follows: `.0` where the inner value is read, the
  constructor where one is made. Flow's own ethos follows ethos-zero 22:
  `send_tool.ethos`'s outcomes carry the sender as `Address`
  (`Sender.Address` is gone), `operation.ethos` registers a
  `CallerIdentity`, its Awoken count is `DeliveredCount`, `landing.ethos`'s
  Landing holds three bare `Step` positions (deploy, retrain, implement),
  and `curriculum.ethos` writes `RolesDocument.[ Roles ]`. No stored format
  and no datom form changes: a struct's datom is positional and a newtype
  archives as its inner value.
- The snapshot crates `*-before-request-ids` take signal 11 and datom-codec
  `09a0526`; they use only signal's ByteViewable, Restorable, Signal and
  Signalizable.
- The workspace takes flow-ethos without default features, as signal-flow
  and meta-signal-flow do, so one flow-ethos build serves them all.
- The message-joint test follows Message 0.23.0's newtypes: the seed's
  Configuration paths are `Ordinary`, `Meta` and `Flow`, its
  `MetaConfigured` a newtype, and the acceptance cursor and store identity
  are read as their inner values. Its check runs Message's `message-nexus`
  build, whose binary is its own file rather than a link.
- The message-joint and request-id-migration process tests read the source
  revision at run time, from the environment their check sets, so one
  flow-nexus test build serves every check and a commit that changes no
  source rebuilds none.
- Repinned to signal-flow 58.0.2 (`15790be`), meta-signal-flow 73.0.3
  (`5f90d4c`), Message 0.23.1 (`c3d519d`, flake input and joint check),
  signal-message 22.0.1 (`2999252`) and meta-signal-message 4.0.1
  (`b9b6a5b`), each pinning flow-ethos at 0.54.0. The joint test expects
  the new Message revision; no API or behaviour change.

# Flow 0.53.5: a successor is told what its open requests are

- A successor's open requests are preceded, directly, by one line naming
  the predecessor that left them open, the same with or without a
  handover: «Flow abc123, which this flow succeeds, left these requests
  open; answer each by its id.» A successor with nothing open is given no
  line. The line lives in `handover::FramesOpenRequests`; the predecessor
  is the launch's own `flow_id_option`.
- No stored format or wire changes.

# Flow 0.53.4: a successor is given its permaflow's open requests

A request is open from its delivery until the Result or Done that answers
it, and it is the permaflow's, not the flow's.

- A successor (a refresh's, a Replace's, a waking's: any launch naming a
  predecessor) is given, after its predecessor's handover and last in its
  first prompt, every request delivered to the Address's flows and still
  open, oldest first, as one vector datom in the form a flow receives
  queued work, each under the id it was delivered with:
  `[ { Sender.{ Psyche core Opus } Soft.Task.{ k7ph 240 «…» } } … ]`.
  Open is an Order, Question or Task from a sender, delivered or
  Uncertain, its id still bound to it and not closed by a Result or Done
  (an archived request is not open). Requests still queued reach the
  successor through its queue as before.
- The same Result or Done answers it: admission already checks the
  Address the request was delivered to, not the flow, so the successor's
  answer is admitted as its predecessor's would have been, and only a flow
  of that Address answers.
- A Task's minutes are its own: its reminder is kept under the request in
  `flow_nexus_reminders`, due as admission set it, and a refresh neither
  restarts nor extends it.
- No stored format changes. Open requests are read from what Memory
  already holds (`flow_nexus_queue_delivery_requests`,
  `flow_nexus_logical_delivery_current`, `flow_nexus_request_ids`), so a
  0.53.3 store opens as it is, and the requests its flows hold open are
  carried to their successors.
- A flow's Result or Done to its own request whose hand-over is Uncertain
  is admitted: its admission takes the request out of the Address's queue
  and queues the answer in one write of the metaflow row. 0.53.3 wrote the
  row twice in one commit and answered
  `SendRefused.Store.«… duplicate key: flow_nexus_metaflows/…»`. A Result to
  a request still queued, never handed over, stays `SendRefused.Unresolved`.

# Flow 0.53.3: replacement waits for rest; a Stop carries its background work

Pins signal-flow 57.0.0 (`3d0a4cd`), meta-signal-flow 72.0.0 (`27d06b7`),
Message 0.22.1 (`f46b38e`), signal-message 21.0.1 (`998c824`) and
meta-signal-message 3.0.1 (`4d81b64`).

- The binaries are named after the Nexus (vision:nexus, vision:nexus-v1):
  the ordinary CLI `flow` is `flow-nexus`, the meta CLI `flow-meta` is
  `flow-nexus-meta`, the hook `flow-hook` is `flow-nexus-hook`, and the
  daemon, whose name the CLI now holds, is `flow-nexus-daemon`. The CLIs'
  configuration is `flow-nexus.datom`. The socket names are unchanged:
  `flow.sock`, `flow-meta.sock`. Every unit, wrapper and script that runs a
  0.53.3 binary names the new one; a 0.53.1 package keeps its own names.

- A Claude seat rests when its own last Stop names no background work and
  its turn is shown ended. Closing (a refresh, an OnDemand sleep) waits for
  that rest; Soft hand-over at a turn's end is unchanged.
- `Refresh.Address`, whoever asks, and a Launch or Replace naming a live
  flow, wait for the flow's rest: a working flow answers
  `RefreshQueued.{ Address FlowId }` or `LaunchPending`, the order recorded
  in `flow_nexus_ordered_replacements` and carried out at its idle event,
  also by a Nexus that starts again.
- The 0.53.2 -> 0.53.3 Memory upgrade evolves `flow-nexus-flow-events-v4`
  into v5 with the rest of the request-id evolution: every stored Stop
  carries no background work.
- `flow-nexus-hook` reads `background_tasks` from every Stop; a Stop without it,
  or with a task missing a field, is refused (stderr
  `Stop\t-\t-\tRefused.BackgroundTasksAbsent` or
  `Refused.BackgroundTaskMalformed.<place>`, exit 1) and reports nothing.
  Claude Code 2.1.294 or later gives the field.
- The hook command written into each Claude flow is the configuration's
  `HarnessHook` (`Configure.HarnessHook.<path>`, new) when it is an absolute
  path, else the `flow-nexus-hook` beside the Nexus; no environment is read for
  it. A flow running an earlier hook (a store path, the earlier contract)
  reaches no 0.53.3 Nexus: Restart each adopted flow onto the new hook at
  the cutover. `flow_nexus_meta_harness_hook_configuration` is new, empty
  in a 0.53.2 store.
- The Nexus starts in its place: `flow-nexus-daemon '{ <place-name>
  <runtime> <state> }'`, one datom, replacing the Start datom (sockets, store,
  landing watch). Its sockets are `<runtime>/flow.sock` and
  `<runtime>/flow-meta.sock`, its memory `<state>/flow.sema`; both
  directories are declared by the environment, and a Nexus whose place is
  absent does not start. `--configure-only` is gone: a fresh memory
  starts with the executable's built-in configuration, and every meta
  `Configure` is applied to the running Nexus at once, without a restart.
- `flow-nexus` and `flow-nexus-meta` take the Query alone:
  `flow-nexus 'Metaflows'`. The place is the configuration's, one datom at
  `$XDG_CONFIG_HOME/nexus/flow-nexus.datom`
  (`~/.config/nexus/flow-nexus.datom` when unset), `CliConfiguration.{ PlaceName }`, e.g. `{ main }`, resolved under
  `$XDG_RUNTIME_DIR/nexus/` to the place's socket. A configuration missing,
  unreadable or naming no place is a typed `ConfigurationRefusal` naming
  the file (exit 2); a second argument, a typed place, is refused. The
  Invocation argument and the `*-compose-invocation` binaries are gone.
  `flow-nexus-hook` calls its configured socket through the same client; its one
  argument stays the socket the launching Nexus wrote.
- `ObserveConfiguration` (meta) streams the configuration, then each change.
- A frame on the ordinary socket that decodes as no Query, an earlier
  hook's Report among them, is answered `FrameRefused.{ Option<FlowId>
  SeatEvidence }`, naming the flow bound to the caller's seat and the
  caller's seat and process, and recorded in `flow_nexus_undecodable_frames`
  (new, empty in a 0.53.2 store). `Observe.Undecodable` streams every record,
  then each new one.
- `Observe.TurnEnds` streams turn ends: `TurnEndsObserved` on open, the
  last turn end of each harness (Claude, then Codex), then one
  `TurnEnded.{ Address HarnessKind FlowId ObservedAt }` per turn end. A turn
  end is a Claude flow's Stop in its own session, whatever background work
  it names, or a Codex thread's turn completed, once per turn, for a flow a
  metaflow is Awake as. The last of each harness is kept in
  `flow_nexus_turn_ends` (new, empty in a 0.53.2 store).
- `Observe.Metaflows` streams the metaflows: `MetaflowsObserved` on open,
  the metaflows as `Metaflows` lists them, then at each commit that changes
  a metaflow's row or its declaration, `MetaflowChanged.Metaflow` for each
  one no longer as last sent and `MetaflowGone.Address` for each no longer
  listed. Memory announces those commits: the first subscriber registers
  two engine subscriptions (the metaflow table and the declarations), kept
  for the Nexus's life, so the store's subscription registry gains two rows
  per Nexus run that is subscribed to. `Metaflows` stays the one-shot read.
- The calls a Codex app-server replays on a resumed thread are taken up to a
  second `thread/resume` of the same thread, whose answer follows the replay
  (the app-server's thread listener answers each resume of a running thread
  only after the replay of the one before it), then answered, and the
  connection closes once a `thread/read`'s answer shows the answers read.
  No window is waited out.
- A socket appears at its name only once it listens: it is bound under
  `<runtime>/.<name>.<pid>`, its mode set to `0600`, made to listen, then
  renamed to its name (a stale socket there is replaced by the rename, a
  live one refused). A peer waits for a Nexus on its socket's name moved in,
  `IN_MOVED_TO`, and connects at once. Both sockets are placed before
  serving, and then the Nexus sends `READY=1` to `$NOTIFY_SOCKET` when set:
  its unit can be `Type=notify`.
- A text Flow types into a resting seat is seen submitted on the seat's
  own word, never on a composer read again: Claude Code's UserPromptSubmit
  (the hook's `PromptSubmitted` of the text's exact digest in the flow's own
  session) or a `turn/started` on a Codex flow's thread, read by every
  connection subscribed to it as it arrives. Presented is Herdr's reaction
  and that word; a text that left the composer with no word of the seat is
  Transported. A working seat, which announces nothing until it takes its
  input, and keys that submit nothing (a take-back, a retract) are read off
  the composer once, after one bounded wait.
- A Claude launch's title readback waits on Herdr's events of the pane
  (`pane.updated`, its agent's status, its agent detected), subscribed
  before the first read, instead of reading again every 250 ms.
- A send-tool responder connects again when the app-server's control
  socket appears at its name (inotify on its directory: `IN_CREATE` as
  Codex binds it in place, `IN_ATTRIB` as it sets its mode once it listens,
  `IN_MOVED_TO`), watched before every attempt; the 1 s to 60 s backoff is
  gone. An attempt that fails waits for the next appearance.
- The capsule (`flow-capsule`) waits on events, armed before it looks:
  metaflows on `Observe.Metaflows`, or on the store's writes for a Nexus
  without it; sockets, the store, the log and transcripts on inotify
  (`inotifywait`); process exits on the process's own waiter or its pidfd
  (util-linux `waitpid`); panes on Herdr's `events.subscribe`
  (`pane.output_matched`, `pane.created`, `pane.closed`). The once-a-second
  re-check, the 200 ms and 1 s pane pollers and the fixed 8 s and 75 s
  sleeps are gone; its launcher names the two programs
  (`FLOW_CAPSULE_INOTIFYWAIT`, `FLOW_CAPSULE_WAITPID`). Scenario 7 tags the
  successor's brief (`Tag s7`) and watches for it in the predecessor's pane.

# Flow 0.53.1

A Restart composes and validates its resume before it closes anything: the
launch composed from the Address's current declaration, its root and harness
flags read, and its title, hook settings and command line built and checked
as the spawn builds them. Only then is Closing written, the old harness
closed, and the same native session resumed with that launch. 0.53.0
composed only after the old harness was closed, so a refused composition
(`NotComposed`) left the flow with no harness until a retry.

- A refusal before the close answers `RestartRefused.ResumeRefused` with its
  category (`NotComposed`, `RootRefused`, `MalformedHarnessFlags`,
  `TitleRefused`, `CommandTooLong`, `ControlCharacter`, `CommandUnformed`,
  `HarnessMismatch`) and writes nothing: no record for a first restart, and
  a Failed record left as it was for a retry. The old harness runs on, its
  pane untouched, nothing typed.
- The composed launch is held in memory through Closing, Closed and
  Opening. A Nexus that takes up a restart left at Closing or Closed
  composes again by the same steps first; refused at Closing, the record is
  Failed and the old pane is not touched.
- A Failed record 0.53.0 left (the old harness closed, `NotComposed`) is
  retried as any Failed record: once composition works, the same session
  resumes.

## A failed resume reopens by itself

A resume that fails after the old harness is closed (the spawn refused, the
seat not bound, the session reported wrong) no longer leaves the flow with
no harness until the owner retries. Once its pane is discarded and the
record written Failed, the restart reopens the same session by itself,
`claude --resume <session>` with the launch it already composed.

- It reopens only once the seat is proven quiescent, under the gate: the
  record still the Failed one written, the harness the failed pane showed
  recorded and proven exited by its birth (given 3 seconds after the
  discard), the failed pane gone, and no pane of the old seat's, the flow's
  or the resume's Herdr session holding the session. Closed is written with
  the run counted, then Opening, Spawning and the bind as in any restart.
  See "A reopen needs the failed harness proven exited" below.
- A pane Herdr does not show closed is Interrupted, as before: a start may
  be in flight there, and nothing is respawned from an observed absence.
- The bound is a constant, `AUTOMATIC_REOPENS` = 1, in
  `crates/flow-nexus/src/restarting.rs`: a restart reopens by itself while
  its Attempts number no more than 1, so its first run gets one reopen.
  Every run counts, the owner's retries included, so a retry of a Failed
  restart (Attempts 2 or more) gets none. A configured bound needs a
  configuration family of its own (a ruling); none is added.
- The bound spent, the record is Failed as before: the session, the queue
  and the Address held, `RestartRefused.ResumeRefused` answered, an owner
  retry and the owner's Stop as before. Stopped is never reopened. A Stop
  while a reopen's spawn runs answers `Restarting`, as during any restart
  step.
- At its start a Nexus takes up a Failed record under the same bound and
  proof, read from the record, composing its launch again: a Nexus that
  died after a failure past the close reopens the flow by itself once the
  harness its record names is proven exited. A Failed record from before the
  close (0.53.0's `CloseRefused` or `CloseUnproven`) is taken up only once
  Herdr shows its old pane gone and its harness exited; until then it is
  left as it is, only reads reaching Herdr.
- A Working seat is still refused `RestartRefused.Unsupported`, unchanged.

## A reopen needs the failed harness proven exited

A harness can outlive its pane, so a pane's absence, or a pid, proves no
exit. Before a run's pane is abandoned, the record's `OldSeat` is rewritten
to that pane's route and the harness Flow saw running the session there,
`Process.{ pid started }`, or none when it saw none; the old harness was
proven exited before Closed was written, so the failed pane is now the seat
to reconcile. The Stop of an Interrupted restart rewrites it alike, to the
pane it quiesces and the harness it sees there, else the one recorded for
that pane. No Memory schema changes.

- A reopen by itself, after a failure in this Nexus or at a Nexus start,
  needs that harness recorded and proven exited by its birth, exactly as the
  old seat's exit is proven; see "An exit is proven, never assumed" below.
  The failed pane gone and no pane holding the session are needed as well,
  and never enough alone.
- A harness never seen is `ExitUnwitnessed`; one seen and still running is
  `ExitUnproven`. Either way the record stays Failed, logged with that word,
  the session, the queue and the Address held. A resume refused before any
  harness ran (`SpawnRefused` with nothing in the pane) is
  `ExitUnwitnessed` and is no longer reopened by itself.
- The owner's retry of a Failed record applies the same proof before it
  writes anything: refused `RestartRefused.ResumeRefused` with
  `ExitUnwitnessed`, or with `ExitUnproven` when the old seat's pane is gone,
  the record left as it was. A retry whose old seat's pane still stands
  closes it and proves the exit, as before. The owner's Stop stands, and
  Retire takes a Failed record as before. A record with no harness seen is
  never retried, after a Stop either; what frees it besides Retire is
  undecided.

## An exit is proven, never assumed

A recorded harness's exit is proven by three readings of the kernel, and by
nothing else: `/proc/<pid>/stat` not found; a parsed start time other than
the recorded birth; or a parsed state of Z or X with the recorded birth.
Until this change every failure to read was taken as an exit.

- Permission refused, any other I/O error, a stat with no state after its
  command, a start time that does not parse, a pid not positive or beyond
  the kernel's `pid_max` (or `pid_max` unread), and a negative recorded
  birth are unproven. A stat is used only when its state and its start time
  both parse; a Z or X with an unparseable start time is unproven. R, S, D
  or any other state with the recorded birth is running.
- The answer is a type, `ExitProof.[ Exited.ExitEvidence Running
  Unproven.ExitDoubt ]`, `ExitEvidence.[ Gone Reborn Defunct ]`,
  `ExitDoubt.[ InvalidPid BirthUnparsed PermissionDenied Unreadable
  Malformed StartUnparsed ]`, internal to `restarting.rs`. Only `Exited`
  lets a restart write Closed, reopen by itself, or retry. A reopen's wait
  ends early only on `Exited`.
- `/proc` is read through the `ReadsProcessStatus` seam: `ProcFs` in
  production, a fed kernel in tests.
- A first restart names its old harness before anything is written: the one
  the old pane shows running the session, else the birth a restart bound
  for the seat at the flow's current route (its `SeatBirth`, same Herdr
  session, pane and terminal). None is refused
  `RestartRefused.ResumeRefused` with `ExitUnwitnessed`, whatever the pane
  shows. With the old pane gone, that harness must already be proven
  exited, or the restart is refused with `ExitUnproven`. Either refusal
  writes no record and closes, opens and starts nothing.
- Closed is never written for an old seat with no harness recorded: a
  pane's absence alone proves nothing. 0.53.1 before this change closed a
  pane with no harness seen, or took a gone pane, as proof.
- A flow whose pane is gone and that was never restarted has no recorded
  harness, so its restart is now refused `ExitUnwitnessed`; the owner's
  Stop and Retire stand. What else frees it is undecided.
- The test `restart_harness_already_dead` and its check
  `flow-restart-harness-already-dead` are gone: their case is now refused.

## Curriculum 478c's schema

Pins signal-flow 51.0.0 (9f159d9) and meta-signal-flow 64.0.0 (efc0bf5); the
flake's Curriculum, which the capsule runs, is 478cbc5.

- `ethos/curriculum.ethos` is Curriculum 478cbc5's schema byte for byte
  (SHA-256 26011a94…48e28): its Outcome has five variants, the fifth
  `Rejected.String`. Flow's earlier copy carried a sixth, `ModuleMissing`,
  at that place, so it read 478c's `Rejected` as `ModuleMissing`.
- A `Rejected` answer is `ContextRefusal.ComposerRejected.String`, the text
  kept whole, as in `StartRejected.ContextRefused.ComposerRejected.«missing
  module knowledge:absent»`; one naming a remembered flow's records missing
  stays `RecordMissing`. A Restart whose resume is so refused still answers
  `ResumeRefused.{ <flow> NotComposed }`, and logs the text.

## protos 0.33, datom-codec 0.33, signal 10.3

Pins signal-flow 50.0.0 (8143240) and meta-signal-flow 63.0.0 (6fe04a7),
both rebuilt on signal 10.3.0 (7afb68b), datom-codec 0.33.0 (eabead4) and
protos 0.33.0 (3c7ade3). Flow pins datom-codec and protos by the revs signal
names, so a build holds one of each.

- A guillemet string is read by balance: `«Title «The Belief Nexus made
  small»»` is one string, its inner pair content; an unbalanced guillemet
  inside one is escaped, `«an unbalanced \» inside»`. Each goes from the
  flow CLI through the Nexus and back out of flow-meta byte for byte.
- A bare String prints bare: `«!»` prints `!`, `«Begin.»` prints `Begin.`;
  both forms read the same.

## A protected Address

Pins signal-flow 49.0.0 (3030a8c) and meta-signal-flow 62.0.0 (1d0b314).

- `Configure.ProtectedAddresses.[ { Psyche core Fable } ]` declares the
  Addresses whose flows Flow keeps, one entry per Address, none by default,
  read back in the Configuration snapshot before the counters and kept with
  the configuration.
- A protected Address's flow past its model's threshold stands `Protected`:
  none of the automatic refresh paths refreshes it, it is handed its
  messages, and a Compact of it is refused as below the threshold. Every
  other Address, a Fable one included, and every threshold are unchanged.
- On the ordinary socket a Restart, Refresh, Replace or Launch of a
  protected Address answers `Protected` unless the flow's own seat asks,
  read from the calling process as a restart's origin is; its Stop also
  from the owner, a process in no flow's pane. The restart's check is the
  first in `begun`, before anything is written. A self-asked Restart passes
  it and is still answered `Unsupported`, as this slice answers every
  restart a flow asks for itself.
- The meta socket takes `Restart.FlowId` and `Refresh.Address` from any
  peer it admits, a protected Address's included; a Refused answer there is
  `OrdinaryRefused`. Its Retire of a protected Address's flow by another
  flow answers `RetireRejected.Protected`.

Memory gains one family, the ProtectedAddresses configuration. 0.53.1 opens
the store 0.53.0 wrote: every other family as it was, that one registered
empty, so nothing is protected until it is declared. A 0.53.0 Nexus refuses
a store 0.53.1 has opened.

## A successor is given its predecessor's handover

A successor flow of a refresh, and a flow a waking starts after a
predecessor, is given the predecessor's handover file,
`flows/<predecessor FlowId>/handover.md`, resolved against the launch root
the flow runs in (the metaflow's declared root, else the Nexus's source
root). The file is placed whole, byte for byte, as the last bytes of the
successor's first prompt: after the brief, after a blank line.

- A refresh's successor (a Refresh, a Replace, a Launch to an Awake
  metaflow, the automatic refreshes) names the flow it replaces as its
  predecessor. A waking names the metaflow's last flow, and its launch
  profile now carries that flow in `flow_id_option`, as the Replace's does;
  its system prompt gains the `Predecessor:` line. The metaflow is Asleep
  then, so the predecessor takes no part in taking the Address.
- A predecessor that left no file, or an empty one, leaves the prompt as it
  was. Otherwise the handover is given whole or the launch is refused
  `CompositionRefused.HandoverUnreadable.{ <flow> <fault> }`, the fault one
  of `NotUtf8`, `Unreadable.«<path>: <error>»` (a permission refusal, an I/O
  error, not a file), `InvalidPredecessor` (the predecessor names no flow)
  or `RootUnresolved` (its launch root could not be resolved). Nothing is
  decoded lossily and nothing is dropped.
- A refused Refresh answers `SuccessorRefused.LaunchRefused` with it: the
  predecessor runs on, Awake and holding its Address, its pane and harness
  untouched, no successor owed. A refused waking leaves the metaflow Asleep
  with its queue, each request `Retryable.WakeRefused` with it. An OnDemand
  seat whose successor is so refused is not closed or put to sleep.
- A Restart resumes the same session and has no first prompt: it names no
  predecessor, reads none and is given none. A simplified flow with no
  first message is given none either, since the handover alone would be a
  context-only turn, and reads none.
- Pins signal-flow 52.0.0 (2f9e2bf) and meta-signal-flow 65.0.0 (baaa5bd),
  which add `CompositionRefusal.HandoverUnreadable` and `HandoverFault`. A
  rejection the store holds from before reads the same.
- A message too large for one part keeps the handover as a piece of its
  own, in the last part; one larger than a part refuses `ModuleTooLarge`
  as any module does.
- The source is one typed value in the composition:
  `composition::LaunchComposer` holds an `Arc<dyn handover::YieldsHandover>`,
  `handover::HandoverFile` by default, and
  `OpensLaunchComposer::with_handover_source` replaces it. The composer
  places whatever the source yields; where the text lives is the source's.

# Flow 0.53.0

Frozen 0.52.0 plus Restart. Pins signal-flow 46.0.0 and meta-signal-flow
58.0.0.

- `Restart.FlowId` closes a flow's harness and resumes the same native
  session in a new pane: the FlowId, session, model and transcript stay. No
  first prompt is typed. Answers `Restarted`, or a typed `RestartRefused`.
- The intent is durable Memory, a new family `RestartRecord`, written before
  each effect; while it stands the address is held and arrivals queue.
  `Bound` commits the new binding and removes the record in one write; the
  queue then drains through the existing delivery custody.
- A late event from the old seat is fenced by the bound seat's birth
  identity; the new seat's real exit ends the flow as before.
- A spawn whose outcome a Nexus death left unproven is `Interrupted`, never
  respawned; Stop clears it only once the spawn is proven quiet.
- Inspect shows the record, read-only.

0.53.0 opens no earlier store, as 0.52.0 does not; it starts from a new store.

# Flow 0.52.0

An Address names its Model: `Address.{ Aspect Topic Model }`,
`Model.[ Fable Opus Sonnet Haiku Astra Sol Luna Terra ]`, in place of its
Layer; any model stands in any aspect. No model ranks above another. Pins
signal-flow 45.0.0 (9abc022) and meta-signal-flow 57.0.0 (31e3979); the
capsule runs Curriculum 3f74f77, whose callers name their Model.

- A recipient is the Address a Send names: `Send.{ { Mind core Sol }
  Soft.Order.«…» }`. `Up` is gone, and with it `NoneAbove` and `NoLayer`; no
  route is inferred from the sender's model.
- A launch carries no power: `PowerLevel` leaves `Caller`, `FlowBinding` and
  the launch. A seat is bound only when its aspect is its Address's and its
  model is the native model configured for its Address's Model; otherwise
  `RoleMismatch`.
- No Start waits for another model's seat, and nothing starts first:
  `NoSecondary` is gone.
- A task's reminders, and with the last its failure, go to the sender Flow
  recorded when it admitted the task.
- A successor whose start is refused keeps its predecessor, its typed
  refusal standing as before; no flow is sent a notice of it.
- Effort is unchanged: low for Terra, medium for every other Model.
- `Configure.Models` holds one native model per Model, in every aspect:
  `{ Sol gpt-6.1-sol }`.
- The send tool's target names `model` in place of `layer`. A title is
  `{ <Aspect> <Topic> <Model> <FlowId> }`.

0.52.0 opens no earlier store. Its Memory is Flow Memory v3: a store any
earlier Flow wrote is refused `EarlierMemory` before anything is written, and
stays byte for byte as it was; a store holding a family under an earlier or a
later identity is refused `UnrecognizedMemory`. No family is upgraded on open.
0.52.0 starts from a new store; moving flows into it is a later release.

Live addresses move: `{ Psyche core Primary }` is `{ Psyche core Fable }`,
`{ Mind core Primary }` is `{ Mind core Astra }`,
`{ Mind versionZero Primary }` is `{ Mind versionZero Astra }`. Consumers
that write addresses or model configuration move with this release: the
deployment's `Configure.Models` datom, Curriculum role callers named by
Layer, the Message Nexus's `Bind` of `{ Field message Primary }` (now
`{ Field message Astra }`), and knowledge:flow-messaging.

# Flow 0.51.2

A flow past its model's refresh threshold is refreshed when its Stop hook
reports, whatever Herdr shows of its pane. 0.51 held the refresh while Herdr
showed the pane Working, so a busy flow, its background agents keeping the
screen Working, was never refreshed. The Stop hook is the idle fact; Herdr's
pane state neither waits for nor gates a refresh. No Memory family changes.

# Flow 0.51.0

An admitted Send whose native receipt remains uncertain answers with its same
durable acceptance and current Uncertain state. It is never submitted again;
only an exact native receipt answers Sent.

# Flow 0.50.0

No Memory family changes. An awake recipient receives every priority through
its native pane immediately; HardAbrupt alone interrupts a working recipient.
A Simplified recipient already answering its preceding input leaves later
messages durably queued and their Sends accepted until its turn is free.

# Flow 0.49.0

Adds the ordinary `Adopt.{ Address NativeSessionId }` operation. The Nexus
authenticates the Unix peer, locates its actual Herdr seat and native session,
and requires that session to equal the request before deriving its FlowId and
using the existing atomic running-seat adoption. It answers `Adopted.FlowId`
or the existing typed `Refused` response. `BindSeat` remains available.

No Memory family changes. A fresh 0.49 Memory can run beside 0.48; adoption
does not migrate or import the earlier store.

# Flow 0.48.0

Merges the complete 0.47.0 line with configured native harness arguments and
launch rehearsal. A `PaneLaunch` carries both its explicit `Root` working
directory and its parsed `HarnessArguments`: transport configuration and native
harness behavior remain separate typed values and each is read once before
launch effects. The same argv constructor serves launch and rehearsal.

The first open adds `flow_nexus_meta_harness_flags_configuration`, v1, alongside
the 0.47 families. Its per-metaflow `HarnessFlags.String` defaults to empty when
no row exists. A malformed quoted word or trailing escape is a typed refusal.

Take an immutable Memory snapshot before the first 0.48.0 open. Earlier Flow
versions do not recognize the combined families. Rollback restores that
snapshot before starting the earlier binary; it never opens the upgraded
Memory.

# Flow 0.47.0

Pins meta-signal-flow 51.0.0 (a39d9c8), signal-flow 39.0.0
(61bbf5d), and Curriculum d8aa45d. A missing-module context refusal now
carries `Some(ModuleIdentity)` when the current Curriculum or verification
path knows which module is absent. Historical refusals carry `None`; no
identity is inferred from their text.

On first open, `flow-nexus-launch-outcome` upgrades from v8 to v9. Its v8
Start and Replace rejection shapes are frozen, and every historical unit
`ModuleMissing` becomes `ModuleMissing.None`, including a Start rejection
nested in `ReplaceRejected.LaunchRefused`. The v7 predecessor is likewise
frozen before conversion, and the older predecessor chain continues through
its existing upgrades. Take an immutable Memory snapshot before the first
0.47.0 open. Earlier Flow versions do not recognize the v9 family; rollback
restores the snapshot before starting the earlier binary.

# Flow 0.46.0

Pins meta-signal-flow 50.0.0 (1214f7a) and signal-flow 38.0.0
(7b737d9). A metaflow declaration now carries `Option<Root>` immediately
after its Address. `None` runs new flows in the Nexus source root; `Some`
runs them in that absolute existing directory. The selected root is the
harness working directory only. Flow records, reservations and artifacts
remain under the Nexus source root.

On first open, `flow-nexus-meta-metaflow-configuration` upgrades from v4 to
v5. Every v4 declaration is preserved and receives `None`; the earlier v1,
v2 and v3 predecessors likewise default to `None` through their registered
upgrade paths. Take an immutable Memory snapshot before the first 0.46.0
open. Earlier Flow versions do not recognize the v5 family; rollback restores
the snapshot before starting the earlier binary.

# Flow 0.44.0

Pins signal-flow 38.0.0 (7b737d9) and meta-signal-flow 49.0.0
(9f56b26). The typed heartbeat configuration is disabled when its family has
no row. Deployment begins a new accepted-message count epoch whether or not
heartbeat is enabled; earlier deliveries have no purpose row and are not
reinterpreted.

The first open adds three v1 Memory families without changing existing rows:

- `flow_nexus_meta_heartbeat_configuration`, the optional period and recipient list;
- `flow_nexus_logical_delivery_purposes`, one `Ordinary` or `Heartbeat` purpose for each newly admitted logical delivery; and
- `flow_nexus_heartbeat_standings`, each recipient's durable baseline, latest evidence and outstanding heartbeat delivery.

Take an immutable Memory snapshot before the first 0.44.0 open. Earlier Flow
versions do not recognize these families. Rollback restores that snapshot
before starting the earlier binary; it never opens the upgraded Memory.

# Flow 0.43.0

Pins meta-signal-flow 48.0.0 (3e3696a). The Nexus configuration Memory family upgrades from v2 to v3 and the delivery configuration family from v1 to v2: the abandoned Message Nexus endpoint and executable identity become optional. Each empty historical value becomes absent; every named value and every other field is preserved exactly.

A Flow package built through `mkFlowPackage` carries one typed executable default Nexus configuration. A genuinely new Memory applies that value through canonical `Configure.Nexus`; an existing Memory is never seeded or overwritten. The public default package remains the immutable unconfigured 0.42.1 artifact until a production caller supplies its explicit instance data.

# Flow 0.42.1

Pins signal-flow 38.0.0 (7b737d9) and meta-signal-flow 47.0.0
(dba1e40). Lifecycle replies retain useful Flow identities; delivery and
request ledger identities stay private. Recipient-visible letters and native
inputs carry sender, priority and request without repeating the recipient.
The native send tool projects its durable acceptance without the logical
delivery id or sender Flow id.

Memory schemas are unchanged from 0.42.0; no store upgrade runs.

# Flow 0.42.0

Pins meta-signal-flow 45.0.0 (f5e1c9) and signal-flow 36.0.0 (a9ac37). Seven Memory families migrate in place on first open because their retained message values now distinguish an answered Result or Done from historical text and their failed-delivery state embeds the expanded typed refusal:

- `flow-nexus-logical-delivery-current` v4 to v5;
- `flow-nexus-logical-delivery-events` v4 to v5;
- `flow-nexus-metaflow` v5 to v6;
- `flow-nexus-address-hold` v4 to v5;
- `flow-nexus-queue-delivery-request` v5 to v6;
- `flow-nexus-queue-delivery-attempt` v6 to v7; and
- `flow-nexus-send-outcome` v5 to v6.

Each predecessor row is decoded by its frozen Flow 0.41 message shape. A historical `Result(String)` becomes `Result.Historical(String)` and a historical `Done.{ LogicalDeliveryId String }` becomes `Done.Historical.{ LogicalDeliveryId String }`; neither invents the typed Order or Task it answers. Every older registered predecessor continues through its existing upgrade chain. Internal delivery and run identifiers remain in Memory and routing. Ordinary Send, delivery, queue-observation and prompt projections omit them; the explicit meta `Debug` query is the sole output that exposes those private identifiers.

# Flow 0.41.1

Pins meta-signal-flow 43.0.0 (2f6cb4) and signal-flow 35.0.0 (09ad7a), as
0.41.0. No stored record or family changes shape.

- A Wake that starts an asleep metaflow fixes the queue batch under its wake
  lease and carries that oldest-first batch in the fresh flow's first prompt.
  Work admitted during the launch stays behind the fixed batch. Once the
  launch is accepted, exactly that prefix leaves the queue; a refusal leaves
  it ordered for retry. A Simplified flow selects its oldest request because
  its reply binding belongs to one input and one sender.

# Flow 0.41.0

Pins meta-signal-flow 43.0.0 (2f6cb4) and signal-flow 35.0.0 (09ad7a), as
0.40.11. No new store shape: the store 0.40.11 writes is the store 0.41.0
writes.

- A store written by 0.40.4 to 0.40.10 opens. Its
  `flow-nexus-logical-delivery-current` and
  `flow-nexus-logical-delivery-event` families are v3; 0.40.11 declared v3
  as their predecessor but tried only v2 and then v1, so such a store was
  refused at admission with `FamilyIdentityMismatch` (stored
  `flow-nexus-logical-delivery-current@42cf3d…`, the v3 identity). Each
  family now upgrades from v3, then v2, then v1, the first whose identity
  is the stored one; every row is carried to v4 as 0.40.11 describes.
  Operators take the usual store backup first; a store opened by 0.41.0
  is not opened by an earlier Flow.

# Flow 0.40.11

Pins meta-signal-flow 43.0.0 (2f6cb4) and signal-flow 35.0.0 (09ad7a). The
logical-delivery tables and the send-outcome table migrate in place on the
first open.

- An `Unidentified` refusal carries the raw evidence the Nexus read, typed,
  never an identity: `Refused.Unidentified.{ <pane> <label> <session>
  <observed at> <process> }`, with the Herdr session and pane the caller ran
  in, the label Herdr shows for it, the native session read there (each
  `None` when not read), when it was read, and the caller's process. A
  caller that is in no pane, or none Flow reads, has `None None None` for
  them. Every refusal site answers it; BindSeat fills the pane, label and
  session, the others the time and the process.
- Store migration. `flow-nexus-logical-delivery-current` and
  `flow-nexus-logical-delivery-event` go from v3 to v4, and
  `flow-nexus-send-outcome` from v4 to v5, because they archive a
  `Refusal`. Every row of the earlier version upgrades on open; a stored
  `Unidentified(process)` becomes the evidence with no pane, no label, no
  session, observed at 0, and that process. Rows of v1 and v2 (and v3 of
  the send outcomes) upgrade to the same current shape. Operators
  deploying this over a 0.40.10 store take the usual store backup first;
  a store written by 0.40.11 is not opened by an earlier Flow.

# Flow 0.40.10

Pins meta-signal-flow 42.0.0 (67deea) and signal-flow 34.0.0 (fb13fa), as
0.40.9. No store migration: every stored record keeps its shape and no
table is added.

- BindSeat adopts a Claude seat on an empty store. The caller's pane, the
  Claude agent Herdr records in it, and the pane's foreground Claude
  process the caller is or was started under make the seat; its session is
  the one Herdr's agent record reports and Claude's session file for that
  process (`sessions/<pid>.json` under Claude's home, read at the process's
  current start) names, either alone when the other is silent. Where the
  harness assigned the session id, Flow learns it here. The seat is bound
  to the given address under the Flow ID the `flow-id` helper claims for
  the session. Before, a Claude pane was found only when the store already
  knew it, and answered `Unidentified` on an empty store.
- MetaBindExisting and BindSeat accept a Claude pane that reports no
  session when Claude's session file for the bound process names it.
- A BindSeat that names no seat still answers `Refused.Unidentified` with
  the caller's process, and logs what the pane showed: the pane, the label
  Herdr shows for it, the native session read there, and the time.

# Flow 0.40.9

Pins meta-signal-flow 42.0.0 (67deea) and signal-flow 34.0.0 (fb13fa), as
0.40.8. No store migration: every stored record keeps its shape and no
table is added.

- A Simplified seat's answer no longer depends on the order its prompt
  hook, its transcript's user row and its Stop arrive in. The answer is
  read from the seat's own transcript: the text of the `end_turn`
  assistant row that ended the turn its bound input opened. It is queued
  to the sender, and the binding completed, at the seat's Stop once the
  payloads typed into it have settled, and again at every rest and every
  drain of the seat, so a Stop that found the user row or the answer not
  yet written is made good at the next drain. Before, a prompt hook that
  reported before Claude wrote the user row left the input not yet
  Delivered at the Stop; the answer was dropped without a log, the binding
  stayed incomplete, and every later Order, Question, Psyche, Psyches or
  Task to the seat stayed queued as `DrainRefused(WaitingForTurn(...))`,
  with an OnDemand seat never sleeping.
- The Stop's `last_assistant_message` no longer decides the answer.
- A tool's result in the turn continues it; a later prompt closes it and
  keeps its answer.
- A Stop that queues no answer the seat owes logs why (`not yet
  Delivered`, `no ended answer`, the store refusing).

# Flow 0.40.8

Pins meta-signal-flow 42.0.0 (67deea, branch flow-ethos-76e6eb) and
signal-flow 34.0.0 (fb13fa). No store migration: every stored record keeps
its shape and no table is added.

- `Configure.Counters.{ <logical delivery> <queue attempt> <send outcome> }`
  on the meta socket declares the next id each family allocates, so a new
  store continues the ids of the store it replaces:
  `Configure.Counters.{ 120 45 300 }` makes the next logical delivery
  `logical-delivery-00000000000000000120`, the next queue attempt
  `queue-attempt-000000000000002d` and the next send outcome
  `send-outcome-000000000000012c`. The logical delivery counter is the
  delivery cursor every lifecycle event of a logical delivery draws from,
  so logical delivery ids rise by more than one between admissions.
- It is taken only on an empty store: one whose logical-delivery events
  and current tables, queue-delivery attempts table and send-outcome table
  hold no row. Otherwise it answers `ConfigureRejected.CountersRefused.NotEmpty`.
  A value below its family's counter answers
  `ConfigureRejected.CountersRefused.Lowered.{ … }`, carrying the counters
  as they stand. A Counters equal to the counters answers
  `Configured.Unchanged`. A refused Counters changes nothing.
- `Configuration` ends with the counters, `{ 1 3 1 }` on a store that has
  allocated nothing: read them from the old store, then declare them, or
  higher, on the new one before anything is sent to it.
- The configuration-only Nexus (`flow-nexus` started to take one Configure)
  holds no counters: it answers `ConfigureRejected.CountersRefused.NotRunning`.
- The capsule's witness root defaults to `$HOME/witnesses/<flow id>`, the
  flow id `FLOW_ID`, else the name of the calling flow's `FLOW_DIRECTORY`.
  `FLOW_CAPSULE_WITNESS_DIR` still names it outright; without a home or a
  flow id the capsule starts nothing.
- The Nexus logs each Send it admits, on the ordinary socket and through
  the send tool: `flow-nexus: admitted <id> <kind> at <unix seconds.ms>`,
  and for a Task `flow-nexus: admitted <id> Task minutes <m> deadline
  <unix seconds> at <unix seconds.ms>`, the deadline its first reminder is
  due at (`None` when Flow holds no reminder for it: a Task whose sender
  it does not know, or one the send tool admits).
- Capsule scenario 17 reads the Task's logged deadline and asserts its
  first reminder's transcript stamp lies 0 to 30 s after it. Scenario 20
  queues two requests to the asleep Quaternary, the second waking it, and
  asserts its first turn holds one vector of both, oldest first, each with
  its own id, sender and priority, and its pane shows both ids in that
  order; the pane text is kept as `scenario-20-pane.txt`.

# Flow 0.40.7

Pins signal-flow 34.0.0 (fb13fa, branch flow-ethos-76e6eb) and
meta-signal-flow 41.0.0 (34adbb, branch flow-ethos-76e6eb). DefaultMinutes
is seeded (30) and idle; the Order-to-Task store migration will read it. The store
gains the `flow_nexus_meta_default_minutes_configuration` table, added
empty; the `flow_nexus_reminders` family moves to
`flow-nexus-reminder-v2`. Flow 0.40.4 holds no reminders table, so its
store upgrades unchanged; a store written by 0.40.5 or 0.40.6 holds a v1
reminders family and is not carried.

- `Remind.{ Instant Body }`, `Reminded` and `Refused.InstantUnreadable` are
  gone from the ordinary socket and the CLI. A reminder is a Task with its
  Minutes: `Send.{ <recipient> Soft.Task.{ 30 «…» } }` reminds its sender
  when the Minutes lapse with no Done, four reminders in all. A stored
  reminder holds its task's recipient and Minutes directly.
- `Configure.DefaultMinutes.<Minutes>` on the meta socket sets the default
  Minutes, kept in Memory; a new Memory holds 30 until one is declared.
  `Configuration` ends with it. The rule a Task's Minutes meets at
  admission refuses a zero, negative or unreachable default as
  `ConfigureRejected.MinutesRefused.[ Zero Negative Unreachable ]`,
  changing nothing. Nothing reads the default yet: it is the Minutes the
  store migration gives an Order that carries none.
- A hand-over holding a HardAbrupt or MiddleAbrupt message types every
  queued message as its own `NativeInput` in one top-level vector, oldest
  first, each naming its own sender: a Task, the reminder Flow raised for
  it and a Done each read as from who sent them. Before, the cohort was
  folded into one Notice credited to the oldest message's sender, and its
  Claude receipt could never match. The meta Letter carries a
  `Content.Waking.Vector<NativeInput>`.
- The capsule keeps its raw Nexus log and every flow transcript past
  teardown, in `<root>/capsule-<flow version>-<timestamp>/`, the root
  `FLOW_CAPSULE_WITNESS_DIR`, else `$FLOW_DIRECTORY/witnesses`; with
  neither it starts nothing. Scenarios 15 and 16 exercise a Task's Minutes
  at admission and a Task reminder held across a Nexus restart; the
  capsule configures `DefaultMinutes.30`.

# Flow 0.40.6

Pins signal-flow 33.2.0 (5c301a, branch flow-ethos-76e6eb) and
meta-signal-flow 72c414 (branch flow-ethos-76e6eb). No store migration:
every stored record keeps its shape.

- flow-ethos carries the ruled message contract (bie3-1) as
  `flow_ethos::message`: `Minutes`, `Sender.[ Flow.{ Address FlowId }
  Living Nexus ]`, `Request` with `Order.{ Minutes String }` and
  `Result.{ LogicalDeliveryId String }`, `Message`, `NativeInput`,
  `Waking`, `QueueEntry`, `HeldId`, `HeldFamily`. The Nexus does not use
  it yet; the store migration moves the queue onto it.
- A Task's Minutes is ruled at admission: zero is refused
  `MinutesRefused.Zero`, below zero `MinutesRefused.Negative`, and Minutes
  whose last reminder's deadline overflows the clock
  `MinutesRefused.Unreachable`. A refused Task is never queued. Minutes 0
  no longer means "no reminder".

# Flow 0.40.5

Pins signal-flow 33.1.0 (7fcb86, branch remind-2a9116) and meta-signal-flow
44f75f (branch signal-flow-33.1-2a9116). The store gains the
`flow_nexus_reminders` table, added empty to a store that lacks it.

- A seat owed a successor is closed only once its successor composes: an
  OnDemand seat, at its sleep or its threshold refresh, composes its
  successor first and stays Awake when that is refused
  (`SuccessorUncomposable`). A seat kept because its successor was refused
  (`RefreshUnplaceable`, `RefreshLaunchRefused`, `SuccessorUncomposable`) is
  handed its queue, soft requests included, though past its threshold, and
  the refusal is told once as `Soft.Notice` with `Wake` to the metaflow's Up
  (Psyche core Secondary for a Primary). Its successor is tried again at its
  next rest.
- An adopted seat (BindSeat, meta BindExisting) resting at its adoption is
  handed its queue at once.
- `Remind.{ Instant Body }` on the ordinary socket holds a reminder in the
  store for the caller's metaflow; at its RFC 3339 instant Flow queues
  `Soft.Notice.Body` with `Wake`. It answers `Reminded`, or
  `Refused.InstantUnreadable`.
- flow-ethos `Request` appends `Task.{ Minutes String }` and
  `Done.{ LogicalDeliveryId String }`; archived requests read unchanged. A
  Task is held under its logical delivery id; when its minutes lapse with no
  Done its sender is reminded, then every Minutes, four reminders in all,
  the last copied to the sender's Secondary as a failure. A Done naming no
  open task is refused `NoOpenTask`. Minutes 0 sets no reminder.
- A delivered message is typed as its `NativeInput` datom (logical delivery
  id, sender, request under its priority), and a cohort as one vector of
  them, for Claude panes and Codex turns alike.

# Flow 0.40.0 (unreleased, branch flow-0.40)

Pins signal-flow 32.0.0 (e5e9d5) and meta-signal-flow 40.0.0 (f0f214), both
on their `flow-0.40` branches, and Curriculum 91acf29 on its `flow-0.40`
branch, whose schema it carries. Every ordinary and meta peer repins, and
Curriculum serves that schema.

- A Send is never refused for the seat's state or its route. A Wake Send to
  a seat with a queue, an outstanding delivery, a hold or a passed context
  threshold is queued and answers `SendAccepted.{ ... Queued }`; the route
  rule and `OffRoute` are gone, from the ordinary refusals and the Codex
  send tool's. Pins signal-flow 33.0.0 (ddf27d) and meta-signal-flow
  c58cef. The logical-delivery, send-outcome and send-call tables upgrade
  one version, with frozen signal-flow 32 shapes: a stored `OffRoute` reads
  as `Direct.«off route»` (the send tool's, as `Malformed`) and a stored
  `RecipientBusy` as `NotSent.«recipient busy { <address> }»`.
- Flow passes no tool restriction of its own: a seat declared `Regular
  Default` launches with no `--tools` and no `--disallowedTools` flag; a
  declared tool set is passed exactly as declared, a Simplified flow's
  included; Artifact tools are no longer disallowed and
  `CLAUDE_CODE_ARTIFACT` is no longer set. A Simplified flow is no longer
  refused for a tool set other than `Explicit.[]` and no longer gets
  `--strict-mcp-config` or `ENABLE_CLAUDEAI_MCP_SERVERS=false` of its own:
  both come only from configured leave-outs.
- `Restart.FlowId` is gone: `Refresh.{ Psyche core Primary }` ends the flow
  the metaflow is Awake as, without a turn, under the metaflow's lock; a
  Send arriving under the lock queues. It answers `Refreshed.{ Address
  FlowId }`, naming the flow that ended, or `RefreshRejected.[ NotAwake
  Locked CloseRefused PersistenceRefused HerdrUnavailable
  SuccessorRefused.ReplaceRejection Undeclared SuccessorUnconfirmed ]`. A
  Maintained metaflow, or one whose queue holds a waking request, has its
  successor started and confirmed before the ending flow is reaped, and the
  queue goes to it; any other is left Asleep. A Launch addressed to a
  metaflow Awake as a live flow is such a Refresh, its successor the
  Launch's, and answers `Replaced`.
- A Replace whose metaflow a refresh or a waking holds is refused
  `ReplaceRejected.Locked`. A refresh's or a replace's successor is owed in
  the store until it is confirmed, and a Nexus that starts with one owed
  starts it.
- A launch profile names its `Remembering` (`Predecessors.<depth>` or
  `Custom.[ FlowId … ]`) in place of its remembered-flow list; `Launch` is
  `Launch.{ Address Remembering InstructionPrompt }`. Stored launch
  attempts upgrade v3 to v4; an archived list becomes `Custom` of its flows.
- A metaflow declaration appends `Continuity.[ OnDemand Maintained ]`,
  `Purpose` and `Records`. Stored declarations upgrade v1, v2 and v3 to
  v4: { Psyche core Primary }, { Psyche core Secondary }, { Psyche core
  Tertiary }, { Psyche core Quaternary }, { Mind core Primary }, { Mind
  core Secondary }, { Mind core Tertiary }, { Field core Primary }, { Field
  core Secondary } and { Field core Tertiary } open Maintained, every other
  Address OnDemand, whatever a v3 row named; v1 and v2 rows open with no
  purpose and no records. Initializers supply the new positions.
- An OnDemand seat whose turn ends with nothing queued has its harness and
  pane closed and sleeps; a Maintained one keeps its pane and is always
  followed by a successor when refreshed or ended by an exit. The store
  gains `flow_nexus_successor_intents`.
- The meta socket answers `Inspect.Address` with the metaflow whole
  (`Inspected`: its state, Past and queue, the row of its current flow and
  the process bound to its Address, its sender locks, every outstanding
  attempt); `Rebind.{ Address Pane.HerdrPaneId }` records the pane its
  current flow lives in and `Rebind.{ Address Flow.FlowId }` makes that
  flow current, answered `Rebound.Address` or `RebindRejected.[
  UnknownAddress PaneAbsent FlowUnknown NotAwake HerdrUnavailable
  FlowTaken.Address ]`; `Withdraw.{ Address LogicalDeliveryId }` takes one
  request out of the queue, answered `Withdrawn.LogicalDeliveryId` or
  `WithdrawRejected.[ UnknownAddress NotQueued ]`, and its sender sees it
  end `DeliveryState.Withdrawn`. None touches a harness.
- Every stored family whose record shape changed opens under a new label,
  each older row carried into the current shape: launch outcomes v6 to v7
  (signal-flow 30 rejections; a `ContextRefusal` archived before
  `RecordMissing` keeps its meaning, in every older outcome too), flow
  events v3 to v4 (`Ended`, `Cleared`, and `Started` naming its session;
  an older start reads `Started.None`), successor intents v1 to v2
  (`Ordered`, `Replace`), logical deliveries' current and event rows v1 to
  v2, send outcomes v2 to v3 and send calls v4 to v5
  (`DeliveryState.Withdrawn`, `RetryCause.WakeRefused`,
  `Refusal.TopicRefused`, the send tool's `TopicRefused`).
- `Configure.Nexus` names the Curriculum socket in `CurriculumNexusPath`,
  after `MessageNexusBinary`; the Nexus composes every launch's context
  through that socket, read when it opens, and no longer derives it from
  its environment. The stored Nexus family upgrades v1 to v2: an archived
  declaration keeps every value and names
  `$XDG_RUNTIME_DIR/curriculum/curriculum.sock` of the process that opens
  the store, the socket Curriculum serves by default.
- `StartRejected.CompositionRefused` carries its reason
  (`CompositionRefusal`): a profile field that is not
  well formed names itself (`InvalidRemembering` for a `Custom.[]`), a
  model no harness launches exactly is `InexactModel`, a wake whose seat
  has no configured model `Unconfigured`, an unreadable presentation prompt
  `PresentationUnavailable`. A store-refused read of the flows a launch
  remembers answers `LaunchPersistenceRefused`. Launch outcomes upgrade v7
  to v8; a composition refusal archived without its reason reads
  `Unrecorded`, in every older outcome too.
- Locks held by a sender whose flow ends are retracted with the end.
- No pane outlives its flow: `Retire` and a recorded exit close the flow's
  pane where it is still there, as `Stop`, a refresh and a replacement's
  reap do; `Stop` also closes a pane that shows no agent. A Retire whose
  close Herdr refuses answers `RetireRejected.CloseRefused` and records
  nothing; an exit is recorded all the same.
- `flow-hook` reports Claude's SessionStart as
  `Started.Option<NativeSessionId>` and SessionEnd as
  `Ended.Option<NativeSessionId>`; a flow whose own session ended is
  recorded Exited. A SessionEnd with reason `clear` reports `Cleared`: the
  flow has not exited and its pane stays, and the Started after it rebinds
  the flow, its FlowId kept, to the new session.
- A new Primary whose declared Secondary is not Awake has that Secondary
  started first.
- A caller's Start, Replace or Launch with a topic that is not camelCase is
  refused `TopicRefused`, as is a Configure naming one, a Send to one
  (`Refused.TopicRefused`) and a Codex send tool call to one
  (`Refused.TopicRefused.«topic»`); a topic's capitals are never lowered. A
  new Primary needs its Secondary Awake (`NoSecondary`).
- A simplified Claude flow always starts with an explicit empty tool set.
- Curriculum is asked for the remembered flows' raw records; a remembered
  flow that logged none contributes nothing and refuses nothing, and a
  module's dependencies read as `type:subject` or `type-subject`, one ID.
  Deploy the Curriculum Flow pins with it.
- A wake whose start is refused leaves the queue as it was and marks each
  waiting request's delivery `Retryable.WakeRefused.<StartRejection>`, e.g.
  `Retryable.WakeRefused.ContextRefused.RecordMissing`, which the sender's
  `ObserveSends` shows; the next waking request retries the start.
- `Retire` of the flow a Maintained metaflow is Awake as answers
  `RetireRejected.Maintained` and changes nothing. Change that metaflow's
  declaration to `OnDemand` (`Configure.Metaflows`) before retiring it.

# Flow 0.39.1 (unreleased)

- A HardAbrupt reads the recipient's composer before it presses any key.
  A draft there refuses it as `ComposerOccupied` with no interrupt, so the
  recipient's turn goes on; formerly every queued HardAbrupt cancelled the
  recipient's newest turn and was refused all the same, and its next Send
  cancelled the next turn. A prompt the interrupt puts back into a composer
  that was blank is the cancelled turn's own: it is submitted again, never
  deleted, and the letter follows it. Formerly it held the composer, and
  every later letter to the pane was refused.
- Released alone on 0.39.0's contracts as 0.39.2, from the `release-0.39`
  branch.

# Flow 0.39.0

Pins signal-flow 28.0.0 and meta-signal-flow 37.0.0. Every ordinary and meta
peer repins: launch profiles carry FlowKind and ToolSet, metaflow
declarations carry both, and NativeStop carries an optional final answer.

- Declare a simplified Claude judgment with `Simplified Explicit.[]` after
  its system and user module lists. It starts idle with its own system
  prompt and an explicit empty tool set; the queued request is its first
  submitted turn. Its final answer returns as a Result to that request's
  sender, tied to the consumed native request rather than a later sender.
- Existing stored launch profiles and metaflow declarations upgrade to
  `Regular Default`. Event records retain their former data with no final
  answer attached. The reply binding and its completion are durable.
- Claude artifact tools are enabled only for `Psyche book Tertiary`.
- `Psyche core Primary` admits only its own Secondary. Its simplified
  presentation source goes unchanged to `Psyche book Tertiary`, with only
  a notification to Secondary; no duplicate generic result is sent.
- Declare `FLOW_CORE_PRESENTATION_PROMPT` in the service environment for
  core Primary's final literal authored role. Other addresses do not read
  it. Missing or empty content refuses the core presentation launch.
- Initializers must supply the new declaration positions. The managed
  initializer renders regular declarations as `Regular Default` and reads
  `:flow-kind :Simplified :tools []` for a tool-free judgment.

# Flow 0.38.1

Pins signal-flow 26.0.0 (10bc29be) and meta-signal-flow 33.0.0
(2e71b900). Every ordinary-socket peer repins because `Send` gains its
delivery position.

- **The sender chooses whether queued work wakes its recipient.**
  `flow 'Send.{ Address.{ Mind core Secondary } Wake Soft.Order.«...» }'`
  durably queues the request and schedules its recipient. `Queue` in the
  same position leaves the request queued. Priority still controls how a
  message is delivered to an already-live recipient; it does not decide
  whether a queued message wakes one.
- **A sender can deliver everything already queued.**
  `flow 'DeliverAll.{ Mind core Secondary }'` hands over the durable queue
  oldest first. It sends nothing when the queue is empty. `Delivered`
  means the queue is empty afterward; `Queued` means work remains held.
- **Fresh-flow startup contains no queued requests.** A wake composes the
  new flow from its modules with an empty instruction prompt. The durable
  queue remains in Flow and is handed over afterward through the ordinary
  delivery path, one sender-bearing datom at a time.

- **A Codex flow binds its seat from any of its own threads.** A command a
  Codex subagent runs carries the subagent's thread; BindSeat reads that
  thread's rollout, whose `session_meta` names the root thread of its
  session, and binds the seat running the root, under the root's FlowId
  claim. The seat is the one Herdr agent that reports the root as its
  session, or a Codex agent that reports none and whose pane's
  foreground process resumes it (`resume <thread>`, as Herdr's
  `pane process-info` lists the pane's processes). Two such agents, or
  none, leave the caller `Unidentified`.

# Flow 0.38.0

Pins signal-flow 25.0.0 (c67e561f) and meta-signal-flow 32.0.0 (c494af46);
flow-ethos `SentBy` is `[ Sender Unknown Flow ]`. Every peer that reads a
queued request repins. The store moves `flow-nexus-metaflow` to v4,
`flow-nexus-address-hold` to v4, `flow-nexus-queue-delivery-request` to v3
and `flow-nexus-queue-delivery-attempt` to v5 at the first open, each row
carried unchanged; a Flow before 0.38.0 refuses the store from then on.

- **A request Flow raised is sent by Flow.** A landing's orders, its
  result and its failures, and a compaction's investigation, are queued
  with `SentBy.Flow` and read `{ Flow Order.«…» }` in the seat's prompt.
  The landing's report and failures still go to Psyche core Secondary.
- **A seat knows its own FlowId from its first turn.** A Claude launch's
  system prompt ends with its launch section opening `Flow: <id>`, the
  FlowId Reserve claimed before the harness started. A Codex seat is
  given `Flow: <id>` as one developer item (`thread/inject_items`) after
  Bind claims it and before its first turn; the first USER message is
  unchanged for both.
- **`flow-store-check` judges a store before a deploy activates this
  Flow.** `flow-store-check '{ /home/li/.local/state/flow-03521/flow.sema
  }'` opens a private copy of the store as the Nexus would, upgrades
  included, and answers `Opens.<path>`, `Absent.<path>` or
  `Refused.{ <path> «reason» }`, exiting non-zero only on a refusal. The
  store itself is never opened, so a running Nexus is not disturbed.

# Flow 0.37.2

No contract, store or deployment change.

- **A Codex usage with no input is not a measurement.** Codex reports a
  `thread/tokenUsage/updated` whose last call has no input as its thread
  compacts; Flow recorded it as the flow's context, so the investigation of
  that compaction said it happened "at 0 tokens". Such a usage is now
  ignored, and the flow keeps its last real measurement.

# Flow 0.37.1

No contract, store or deployment change.

- **A Codex thread is resumable before its first turn.** codex
  0.161.0-alpha.2 writes a thread's rollout only at its first turn, and a
  TUI's `resume` of a thread with no rollout fails "invalid paginated
  history lineage ... missing source rollout", so Herdr's start timed out
  and every Codex start was refused. After naming the thread and reading
  the name back, Flow sends `thread/section/move` with a null section,
  which materializes the rollout with no turn; the TUI then resumes the
  idle thread.

# Flow 0.37.0

Pins signal-flow 24.0.0 (8796628) and meta-signal-flow 31.0.0 (a5ba4abe).
signal-flow only appends, so a Message built against signal-flow 23.0.0
keeps its wire; meta-signal-flow changes `ConfigureThreshold`, so every
meta-socket peer repins. The store gains
`flow_nexus_meta_metaflow_configuration`,
`flow_nexus_meta_model_threshold_configuration`,
`flow_nexus_meta_investigation_configuration` and `flow_nexus_compactions`
at the first open, and drops `flow_nexus_meta_threshold_configuration`.

- **A flow sends through Flow.** `flow 'Send.{ Address.{ Mind core Secondary }
  Soft.Order.«...» }'` queues a request for the metaflow, named by the
  calling process: the flow bound in its Herdr pane, or, for a command a
  Codex app-server started, the flow of the thread the app-server named in
  that command's environment (the SendServers family names the
  app-servers). `Up` names the layer above. A HardAbrupt or MiddleAbrupt
  message for a live Awake flow is typed into its pane under the lease;
  refused there, it is queued. A Send leaving the routes between aspects is
  `Refused.OffRoute`: across aspects only the same topic at the same layer,
  and Field reaches Psyche only after Psyche sent to it while this Nexus
  runs.
- **A flow is launched from its declaration.** `flow-meta
  'Configure.Metaflows.[ { { Psyche core Secondary } None [ ... ] [ ... ] } ]'`
  declares each metaflow's system and user modules; `flow 'Launch.{ {
  Psyche core Secondary } «brief» }'` starts it at the model configured for
  its layer and aspect, at medium effort (low for an OpenAI Quaternary),
  with its default leave-outs; a Launch from the flow the Address is Awake as
  replaces it. An undeclared Address is `StartRejected.Undeclared`. A wake
  of a declared metaflow composes its declaration.
- **A seat binds with its real id.** `flow 'BindSeat.{ Mind tools Secondary
  }'`, run in a seat, reads the seat's harness and native session from
  Herdr, claims its FlowId through `flow-id` (the claim a launch makes; an
  existing claim answers its alias), records the flow live in its pane and
  the metaflow Awake as it: `Bound.47d946`. No synthetic `flow-…` id is
  minted for it.
- **A refresh threshold belongs to the model.** `Configure.Thresholds` holds
  one `{ ModelName Refresh }` per model:
  `Configure.Thresholds.[ { claude-opus-5-5 200000 } { gpt-6.1-sol 150000 } ]`.
  The layer-keyed `{ Layer Handover Refresh }` no longer reads, and its table
  `flow_nexus_meta_threshold_configuration` is dropped at the first open; a
  deployment declares the model thresholds again.
- **A flow past its model's threshold is refreshed.** It is told nothing and
  writes no handover. It is given no new message: a Drain hands it nothing,
  and a meta Deliver into it is refused `DeliveryRejected.PastThreshold`;
  what is queued stays for the metaflow's next flow. At its rest it is ended
  as a seat due a refresh is (0.36.0): its pane closed, the flow Stopped and
  its metaflow Asleep in the same event, and queued work wakes a fresh flow.
- **A Codex flow's context is measured.** Its app-server's
  `thread/tokenUsage/updated` (the last model call's input tokens) is
  recorded as a Claude flow's transcript reading is, so Compact and refresh
  judge both harnesses.
- **A start is one model call.** When the USER modules and the brief do not
  fit one message, the leading modules join the end of the system prompt
  until the rest fits; the system prompt travels in no argument and is no
  longer refused `SystemTooLarge`. A brief that alone does not fit one
  message refuses `ModuleTooLarge`.
- **A presentation is asked for.** Every first prompt, and queued work that
  carries the living's words (`Psyche`, `Psyches`), ends with: "End this
  turn with a presentation: a response that could fit into a book, taking
  its form from your belief modules and this prompt."
- **A compaction during continuous work is investigated.** A Claude
  `compact_boundary` with trigger `auto`, or a Codex `contextCompaction` no
  Compact asked for, is recorded once (`flow_nexus_compactions`), logged at
  warning priority, and given as an Order to the seat
  `Configure.Investigation.{ Psyche compaction Tertiary }` names: launched
  from its `Metaflows` declaration with it as its brief, or queued for it
  when it is Awake (sender `Unknown`). With none configured the warning is logged only.
  A transcript first read in a Nexus's run raises only compactions from ten
  minutes before the Nexus started on.

# Flow 0.36.0

The contracts are unchanged: signal-flow 23.0.0 (c7dcc074) and
meta-signal-flow 29.0.0 (2b03b506). The store gains two tables; the Start
datom gains a position.

- **The Start datom names the landing watch.** `Start` is
  `{ OrdinarySocketPath MetaSocketPath StorePath Option<LandingWatch> }`,
  with `LandingWatch.{ ContextRepository DeployBinary }`. Every caller writes
  the fourth position: `None` runs no approval pipeline (the configure-only
  start writes `None`), and
  `Some.{ /git/github.com/LiGoldragon/psyche-belief /nix/store/…/bin/context-deploy }`
  watches that checkout's `main`. A three-position Start is refused
  `Arity { expected: 4, found: 3 }`.
- **The approval pipeline.** Every commit on the context repository's main
  that the context composer does not serve is a landing, recorded in
  `flow_nexus_landings`. Flow runs the deploy executable with
  `Deploy.{ Repository Commit }` for the newest landing and witnesses the
  deploy only by the composer serving a revision that includes it; then it
  marks every live flow whose launch modules (with their dependency closure)
  include a changed path due a refresh (`flow_nexus_refresh_due`), queues
  each changed module as an Order to Mind `<subject>` Secondary (else Mind
  core Secondary) carrying the commit and its changed lines, and queues a
  Result to Psyche core Secondary; a failed step is an Order to Psyche core
  Secondary, and is tried again at the next change of main or the next start.
- **A seat due a refresh is ended at its rest.** At its rest (Herdr shows a
  Claude seat Idle or Done; a Codex thread rests) its pane is closed under
  its lease, it is recorded Stopped and its metaflow Asleep, and work queued
  for the metaflow wakes a fresh flow composed from the deployed modules.
  Its queued work is never typed into it.
- The flow-nexus checks need `git` (the pipeline's tests read a real
  repository); the Nexus's own `git` comes from its PATH.

# Flow 0.35.25

The contracts are unchanged from 0.35.22: signal-flow 23.0.0 (c7dcc074) and
meta-signal-flow 29.0.0 (2b03b506). No store change.

- **A caller in Herdr's default session is named by the socket its server
  serves.** A process marked only with `HERDR_PANE_ID` is placed in the
  one listed session whose socket an ancestor listens on; the Herdr server
  is the process serving that socket, whatever binary it runs and
  whatever `herdr` `PATH` names.
- **A binding ends with its process.** A metaflow Awake as a process
  binding (an id that names no flow row, as `Bind` writes for a peer that
  runs in no flow Flow launched) whose process no longer runs is ended:
  when nothing is queued and no flow row was ever at the Address, the
  metaflow, its binding and any lock are forgotten, so `Current` answers
  `Unknown`; otherwise it is recorded Asleep with its work kept. `Current`
  applies this before it answers, and the Nexus applies it to every
  metaflow at its start.

# Flow 0.35.24

The contracts are unchanged from 0.35.22: signal-flow 23.0.0 (c7dcc074) and
meta-signal-flow 29.0.0 (2b03b506). No store change.

- **A Codex TUI attaches to an idle thread; the first turn starts after.**
  Herdr 0.8.2's `agent start` returns only once a Codex pane is at rest,
  which it is not while a turn runs, so a first turn longer than the start's
  30 s refused the spawn and archived the thread mid-turn. Spawn now opens
  the thread through the app-server, records it, claims its Flow ID and
  names it with its title (read back), then attaches the TUI with
  `resume <thread>`; Submit starts the first part as the thread's first
  turn after the exclusions are applied again and read back, as it does
  every later part. The naming is what stores the thread: codex
  0.161.0-alpha.2 refuses `thread/resume` of a thread with nothing written
  ("no rollout found"), and accepts it once the thread is named. A Codex
  start Herdr refuses archives a thread that had no turn.
- **A pane label is set when Herdr answers it with no output.** Herdr
  0.8.2 answers `pane report-metadata` with an empty reply; the Nexus
  reads its exit status instead of parsing JSON, so a Start no longer ends
  `NativeLaunchRefused.{ Naming PaneLabelRefused }`.

# Flow 0.35.23

The contracts are unchanged: signal-flow 23.0.0 (c7dcc074) and
meta-signal-flow 29.0.0 (2b03b506).

- **An idle flow keeps its pane.** A flow whose turn ends with nothing
  queued stays in its pane and its metaflow stays Awake, whatever its layer
  and harness. Work queued for an Awake seat known resting (a Claude
  transcript whose main turn ended, a Codex thread its app-server shows
  resting) is handed into its live pane at once; a seat in a turn takes it
  at that turn's end.
- **A metaflow is Asleep only once its pane is gone.** Work queued for an
  Awake seat whose pane Herdr shows gone (closed by the living, crashed,
  or replaced) records its flow Exited, which puts the metaflow Asleep, and
  the work wakes a fresh flow as before. No wake resumes a session.
- The Nexus's internal `Operation.Sleep` and `Outcome.Slept` are gone; no
  store family changes.

# Flow 0.35.22

Pins signal-flow 23.0.0 (c7dcc074, contract digest 32765a41a9454b06) and
meta-signal-flow 29.0.0 (2b03b506, contract digest 73ce9b26e5cd4583): every
ordinary- and meta-socket peer repins.

- **Every idle metaflow sleeps.** When a flow's turn ends with nothing
  queued, its metaflow sleeps whatever its layer and harness: a Primary as
  a Secondary, a Codex seat as a Claude seat. A Claude seat's turn end is
  its `Stopped` report; a Codex seat's is its app-server thread coming to
  rest. Sleep closes the pane, records the flow Stopped and the metaflow
  Asleep; the flow's row and native transcript stay.
- **Every wake is fresh.** An Order, a Question or the living's words queued
  for an Asleep metaflow of any layer start a new flow, composed from the
  configured layer model and the modules the metaflow's last launch named,
  on a new native session (Claude) or thread (Codex), its first prompt
  carrying the whole queue oldest first. A sleeping session is never
  resumed; a Result or a Notice still waits for a wake. `Refresh`,
  `Refreshed`, `RefreshRejected` and `RefreshRejection` are gone from the
  meta contract.
- **A topic never dies; it goes idle.** flow-ethos `State` is
  `[ Awake.FlowId Asleep ]`. `Query.End`, `Response.Ended`, `Current.Ended`,
  `Refusal.Ended`, `Refusal.OffRoute`, `StartRejection.AddressEnded` and the
  send tool's `RecipientEnded` are gone: `End.{ Psyche flow Primary }` no
  longer reads.
- **A Primary starts after its Secondary.** A Start whose Address is a
  Primary is refused `StartRejected.NoSecondary`, before anything is
  written, claimed, composed or opened, unless a metaflow is recorded, Awake
  or Asleep, at the Secondary of its aspect and topic.
- **Compaction is refused below the Refresh threshold.** `Command.Compact`
  is refused, before anything reaches the pane, unless the flow's context at
  its last Stop reached the Refresh threshold of its layer, the `Refresh` of
  that layer's `Configure.Thresholds` entry, still one per layer:
  `CommandRejected.CompactionRefused.BelowThreshold.{ 120000 200000 }`,
  `.Unmeasured`, `.NoThreshold`. The context size is still written at each
  Claude Stop; a Codex flow records none, so its Compact answers
  `Unmeasured`.

The store changes, carried in one open by the Nexus: the metaflow family
`flow-nexus-metaflow` v2 (and v1) to v3 and the Address-hold family
`flow-nexus-address-hold` v2 (and v1) to v3, an Ended metaflow carried
Asleep with its past and queue; the launch-outcome family
`flow-nexus-launch-outcome` v5 (and v4, v3, v2) to v6; the send-call family
`flow-nexus-send-call` v1 to v2. A kept launch outcome refused
`AddressEnded`, or a kept send call refused `RecipientEnded`, refuses the
open, naming its key: no current refusal says what it said. Such a row
exists only where a metaflow was once Ended. The same open drops the
fresh-wake marks, `flow_nexus_metaflow_refreshes`
(`flow-nexus-metaflow-refresh` v1), rows and registration; the context
sizes, `flow_nexus_flow_context_sizes`, stay.

# Flow 0.35.21

No contract, store or deployment change.

- **A title shows its topic exactly.** A title is
  `{ <Aspect> <Topic> <Layer> <FlowId> }` with the topic as the metaflow's
  Address holds it; the lowercase coercion is gone, so `flowNexus` and
  `PrimaryCommitting` are shown as written.
- **A Claude seat is titled before its agent runs.** Spawn knows the Claude
  Flow ID, so it sets the pane label, the pane's displayed agent and the
  workspace label to the title before the harness starts; Herdr never shows
  the internal `claude-<hex>` agent name. Herdr 0.8.2 accepts `--label` at
  `workspace create` and `pane report-metadata --display-agent` on a pane
  with no agent. A Codex seat is titled once its thread is named, as before.

# Flow 0.35.20

No contract, store or deployment change.

- **A Claude seat's Remote Control name is its title.** A Claude launch
  passes `--remote-control` the same title it passes `--name`,
  `{ <Aspect> <topic> <Layer> <FlowId> }`, so the Remote Control session list
  shows the flow's title where it showed `flow-` and sixteen hex digits. The
  Flow ID is known before the harness starts because Reserve claims it for
  the session id Flow chooses (`--session-id`). A Claude start without a
  reserved Flow ID has no title and is refused before Herdr is called.

# Flow 0.35.19

Pins signal-flow 22.0.0 (e6ccbddb, contract digest 5aa2992669c14992) and
meta-signal-flow 28.0.0 (efccfb5c, contract digest 809506754cfaf73d): every
ordinary- and meta-socket peer repins. Claude seats launched from this
release carry a UserPromptSubmit hook beside SessionStart, PostToolUse and
Stop.

The store changes, all carried in one open of a 0.35.11 store, by the Nexus
or the configuration-only listener, in this order: the model family
`flow-nexus-meta-model-configuration` v1 to v2, the leave-out family
`flow-nexus-meta-leave-out-configuration` v1 to v2, then the events family
`flow-nexus-flow-events` v1 to v2, each older `Stopped` read as
`Stopped.{ None None }`. The tables `flow_nexus_meta_send_server_configuration`
and the queue-delivery counter (v1), request (v2) and attempt (v4) families
are added holding none; Sema registers each and redb creates its table at
the first row written to it. The whole open lands at once: it runs on a copy
beside the store, which replaces the store by one rename only once every
family is carried. A leave-out default that cannot be carried, any other
failure, or a crash before the rename leaves the 0.35.11 store byte for
byte as it was, every family at v1, so 0.35.11 still opens it.

- **A Herdr workspace is labelled with its flow's title.** A started flow's
  workspace is created unlabelled and, once its Flow ID is claimed, takes the
  title `{ <Aspect> <topic> <Layer> <FlowId> }` beside the pane label; the
  pane's displayed agent is reported as the title, so Herdr never shows the
  internal agent name. Each surface is read back before any prompt. A
  workspace label Herdr refuses is
  `StartRejected.NativeLaunchRefused.{ Naming WorkspaceLabelRefused }`.
- **A launch names an exact native model.** A launch's receipt compares the
  model the native transcript records with the model the launch named,
  string for string, and Claude Code resolves an alias (`haiku`) to a full
  name (`claude-haiku-5-5`) without exposing the resolution. A Start,
  Replace or fresh wake whose model is not exact on its harness is now
  refused at composition, `StartRejected.CompositionRefused`, before any pane
  is opened or prompt typed: a Codex model is exact when a configured
  endpoint lists it; a Claude model is exact when it is `claude-` then
  lowercase letters, digits and hyphens. A fresh wake from such a layer Model
  leaves the metaflow Asleep with its work queued.
- **A model is configured per layer and aspect.** `Configure.Models` holds
  one entry per Layer and Aspect: `{ Secondary Psyche claude-opus-5-5 }`,
  `{ Secondary Mind gpt-6-sol }`. A declaration naming one layer and aspect
  twice is `ConfigureRejected.DuplicateEntry`.
- **A Start naming another model is refused.** A Start, or the successor of
  a Replace, whose model is not the one configured for its Address's layer
  and aspect, compared name for name, is
  `StartRejected.ModelRefused.Differs.<configured>`, or
  `StartRejected.ModelRefused.Unconfigured` when that layer and aspect has
  none (`ReplaceRejected.LaunchRefused.ModelRefused...` for a Replace). It is
  refused before the Nexus writes the store, claims a FlowId, composes, or
  calls Herdr; a Replace is refused before its replacement is recorded. A
  launch request already reserved resumes as it was.
- **A fresh wake takes its seat's model.** A fresh wake launches on the
  model configured for the metaflow's layer and aspect, and with none it
  opens nothing and leaves the metaflow Asleep with its work queued.
- **Store.** The model family moves from v1 (one row per Layer) to v2 (one
  row per Layer and Aspect) when the store opens, by the Nexus or the
  configuration-only listener. Every v1 row was a Claude model, and only
  Psyche runs on Claude, so each is carried whole as that layer's Psyche
  model and re-keyed under its Layer and Aspect in one commit; a crash
  between the upgrade and the re-key is finished at the next open. No Mind
  or Field row is made: until one is declared, every Mind and Field Start
  is `ModelRefused.Unconfigured` and a Mind or Field fresh wake opens
  nothing.
- **A Start takes the default of its own harness.** A Start naming no
  leave-outs takes its metaflow's default for the harness its model derives,
  and none when that harness has no default for its Address. A Codex Start
  of a metaflow with only a Claude default is no longer refused
  `LeaveOutRefused.NotForHarness`. A Start naming its own leave-outs is
  checked against its harness as before, at composition, before any launch
  is reserved or any pane opened.
- **A declared default belongs to its harness.** `Configure.LeaveOuts`
  holds one entry per Address and harness. An entry naming a leave-out of
  another harness than its own is refused `LeaveOutNotForHarness` and the
  whole declaration writes nothing. `recommended_plugins` stays outside the
  leave-out vocabulary.
- **Each stored default is carried under its harness.** Opening a store,
  the full Nexus or the configuration-only listener, carries each v1
  default, kept under its Address alone, whole under the harness every one
  of its leave-outs belongs to, and re-keys it by its Address and that
  harness. A default whose leave-outs belong to both harnesses, or that
  names none, refuses the open with
  `the leave-out default of <Aspect:len:topic:Layer> cannot be carried under
  one harness`, and the store is left unchanged.

- **A Codex thread's send server identifies the flow it serves.** On a shared
  app-server a Codex tool command runs as the app-server's child, in no pane,
  so `Identify` finds no flow. Codex stamps every MCP tool call's `_meta`
  with the calling thread's `threadId`; an MCP send server reads it, and
  Message, which reads that server's process from its socket, asks
  `IdentifyThread.{ Process NativeSessionId }`. Flow answers it only for the
  bound Message process, and only when the kernel reports the process running
  a configured `McpSendServerBinary` whose parent runs the paired
  `CodexAppServerBinary`: else `Refused.NotSendServer.Process`, or
  `Refused.NotConfigured` while no send server is configured. The thread then
  names `Identified.Address`, the metaflow Awake as the one live Codex flow
  whose thread Flow recorded at its Start; an unknown thread, or one whose
  metaflow is not Awake, is `Refused.Unidentified.Process`.
- **Configure the trusted pairs before Message asks.** Each path is the
  executable the kernel reports for the running process, never a wrapper
  script that execs it:
  `flow-meta 'Configure.SendServers.[ { /nix/store/…-codex/bin/codex /nix/store/…/bin/<send-server> } ]'`.
- **An Awake Codex seat’s queue drains on its app-server’s turn completion.** Each connection Flow keeps on a Codex thread reads the thread’s `turn/started`, `turn/completed` and `thread/status/changed`, and a responder’s `thread/resume` answers the thread’s status. When a confirmed seat’s thread rests with work queued, or work is queued for a seat whose thread rests, the oldest request is typed as a Stop would type it, and the next waits for a turn that begins after it. A completion read twice types once; one that arrives while the launch is unconfirmed is settled at confirmation. A seat its app-server shows in a turn is kept (`KeptAtStop::InTurn`) whatever Herdr’s screen shows.
- A Bind that leaves a seat Awake asks the same question a queued request does, so a resting Codex seat drains what waits for it.
- **A Claude launch receipt rebuilds the native paste element.** Claude Code records a pasted part with its native wrapper and exact newline framing. A recorded user turn matches only the exact part bytes or the exact rebuilt element under the turn’s identifier. A different identifier, newline count, or escaping is refused.
- **A resting Codex thread receives queued work through its app-server.** Flow records distinct request, attempt, and JSON-RPC identities before `turn/start`. The exact app-server response is recorded before the queued request is removed. A restart settles a receipt-recorded attempt without another native submission; a receipt-less attempt becomes Uncertain and blocks automatic redelivery until reconciled. The native call and local store are explicitly not one atomic transaction.
- **Turn completion remains the drain trigger.** Duplicate or unrelated events do not repeat delivery, completion during registration is retained until confirmation, and queued sender and order are preserved. Flow never falls back to a pane prompt for this Codex drain.
- **A Claude seat drains on its own turn end.** `flow-hook` reports a Stop
  with the `session_id` and `transcript_path` Claude Code gave it, and Flow
  acts on it only when they are the flow's registered session and that
  session's transcript. The transcript's main `end_turn` confirms it, so a
  seat whose main turn ended while background agents run (Herdr: Working) is
  handed its oldest request. It still sleeps only when Herdr shows it Idle or
  Done. A Stop of another session is recorded and acts on nothing.
- **A typed request settles on its exact receipt.** `flow-hook` reports
  UserPromptSubmit as the SHA-256 of the prompt Claude Code took, its paste
  wrapper taken off, with the session and prompt id. A hand-over settles when
  that digest is exactly its request in the flow's own session, or when the
  transcript after the stored cursor holds the one main user row or
  `queued_command` attachment that took it. A task notification is no
  receipt. The next request is handed over at the next turn end.
- **A Codex seat drains on its app-server's rest, not Herdr's.** Before
  `turn/start` Flow records the thread's newest turn as the attempt's anchor.
- **An Uncertain hand-over is reconciled, never resent.** At each turn end
  and at the Nexus's start Flow reads native history after the anchor. If the
  exact request is found it settles. If history proves it absent, the attempt
  ends Absent with that proof, and a new attempt is authorised. That proof is
  an idle Codex thread with no turn after the anchor carrying it, or a pane
  hand-over Herdr refused before input. Otherwise the attempt stays Uncertain
  and names why. Claude absence after typing is never proven.
  `ReadQueueDeliveries` lists every unsettled attempt with its standing.
- **A Claude turn end recorded before confirmation is honoured.** At
  confirmation the flow's last own Stop or prompt is read, or its transcript's
  main `end_turn`, as a Codex thread's rest already is.
- **The owner resolves a stuck hand-over.** A Claude hand-over whose absence
  cannot be proven stays Uncertain and blocks its address's queue. The owner
  names it by its attempt id: `Delivered` settles it and the request leaves
  the queue; `Absent` authorises a new attempt, which the next turn end hands
  over. Flow records the outcome, the requesting meta peer (its process and,
  when it runs in one, its flow), the reason and the time in the commit that
  settles or authorises. Only an Uncertain attempt that is still the
  address's oldest request resolves; a resolution is never automatic.
- **Deploying.** Declare the Models family whole, every aspect's model for
  every layer by its full native name, before the new Nexus serves Mind or
  Field:
  `Configure.Models.[ { Secondary Psyche claude-opus-5-5 } { Secondary Mind gpt-6-sol } { Secondary Field gpt-6-sol } ]`;
  an entry left out is removed. A declarer of `Configure.LeaveOuts` names
  each entry's harness:
  `Configure.LeaveOuts.[ { { Psyche flow Secondary } Claude [ SkillTool WorkflowTool ] } { { Mind core Primary } Codex [ CodexAgentsMd ] } ]`.
  Configure the trusted send-server pairs before Message asks
  `IdentifyThread`.

# Flow 0.35.11

No wire change. The store adds one table, `flow_nexus_launch_cleanups`; a
store written before opens with it added and holding none.

- **A Codex launch a Nexus left mid-way is reconciled at the next start.**
  Nothing replays such a launch, and its registration waits on a seat at
  rest that a first turn pending on a send call never reaches. Before it
  serves anything, the Nexus takes each unsettled Codex launch whose thread
  is recorded and whose phase is NativeLaunchIntentRecorded or NativeBound.
  It records the launch's cleanup (a thread step and a pane step, both
  Pending), then settles it `NativeLaunchRefused.{ Spawn Unclassified }`.
  The thread step answers the calls the app-server replays on the thread:
  one the earlier Nexus committed is answered from its record, its one
  request left queued from the launch's Address and its target due the wake
  `recover_wakes` takes; any other is refused (`ThreadUnowned`) and nothing
  is queued. It then archives the thread and is Done only once the archive
  succeeded. The pane step takes down its pane and any flow it registered
  and is Done only once nothing of it is left running. A step still Pending
  is taken again at the next start. A launch past its acknowledgement, or
  settled with its cleanup complete, is left alone and is never a sender
  here.
- **A pane is closed only when Herdr shows it the Flow's own.** Every close
  requires the agent at the recorded pane and terminal to report the
  recorded native session, or, for a Codex agent reporting none, a
  foreground process of the pane running `resume <thread>` for the recorded
  thread; a pane with no agent is closed too. A pane running another
  session, one nothing proves, or a Flow with no recorded session is left
  open, and a refused launch's pane so left stays recorded.

# Flow 0.35.10

No wire change and no store change: signal-flow 20.0.0 and meta-signal-flow
24.0.1 stay pinned; no table or family changes (the opened-thread row is
written earlier and also read by thread).

- **A Codex launch serves its first turn's send call.** Herdr's `agent
  start` returns only once the agent is idle or done and interactively
  ready, and a first turn waiting on a send call is neither until the call is
  answered. A Codex launch now records the thread it opened as its own before
  starting the first turn, and keeps the connection that started the thread,
  which is subscribed to its server requests (a `thread/resume` before the
  first turn is refused by the app-server). While it waits for Herdr's start
  and for the bind's rest wait (holding the dispatch gate, as every launch
  does), it reads that connection and answers each call as the gate's
  holder; the connection is closed when the launch ends, whatever it came
  to. When the record fails, no first turn is started and the thread is
  archived.
- **A call before the flow is bound is sent from the launching metaflow.**
  A call's sender is the metaflow Awake as the thread's one live flow, as
  before; failing that, while the Codex launch that opened the thread is
  unsettled and no other flow or launch holds its Address, the launch's
  Address. A thread no flow holds and no unsettled launch opened is
  ThreadUnowned, a refused launch's included.
- Targets a launch's calls queued work for are woken once the launch has
  given the gate back.

# Flow 0.35.8

No wire change and no store change: signal-flow 20.0.0 and meta-signal-flow
24.0.1 stay pinned, no table or family changes.

- **A queued request wakes its Asleep target whether or not the answer is
  written.** A metaflow is due a wake when it is Asleep, not a Primary, and
  holds an Order, a Question or the living's words (or its last flow is still
  live). That is read from the store after every commit that queues a
  request, a send-tool call's or a Deliver's, and after a replayed send call
  is answered from its record; the wake runs after the answer is attempted,
  never only after it succeeded. The Nexus's start wakes every metaflow so
  due. A second ask while a wake runs, or once the target is Awake, wakes
  nothing more.
- A Deliver's connection is closed before the recipient's wake runs.
- The internal `SendAnswer` type is removed: handling a send call yields its
  `SendOutcome`.

# Flow 0.35.7

Wire change on both sockets. Ordinary: signal-flow 20.0.0 (6a496646); its
contract digest changes from baa84beb4f2cc84b to 5bf78e23e2f14c52, so every
ordinary-socket peer (Message, signal-message) repins. Meta:
meta-signal-flow 24.0.1 (a918b7db) only repins signal-flow 20.0.0; its source
and digest 7bbc37359da8843c are unchanged, but a meta-wire peer rebuilds
against it so the shared types have one identity. flow-ethos (this
repository, 9e417bb) changes `Metaflow`'s queue. The store upgrades two
families and adds one table.

- **A queued request carries its sender.** A metaflow's queue holds
  `QueuedRequest.{ SentBy Request }`, `SentBy.[ Sender Unknown ]`. A Deliver
  queues with its Lock's Sender, a send-tool call with the metaflow it is
  attributed to. The metaflows family upgrades v1 to v2, and the Address
  holds family, which keeps a metaflow as found, v1 to v2; every stored
  queued request reads `SentBy Unknown`, every other value as it was. A
  woken or drained flow's prompt shows each request with its sender, one
  datom per line under "Work queued for this metaflow while no flow of it was
  running, oldest first, each with who sent it:", e.g.
  `{ Sender.{ Mind alpha Tertiary } Order.«Carry on.» }` or
  `{ Unknown Notice.kept }`. `Drained` carries `QueuedRequest`.
- **Every Codex thread Flow opens declares the send tool.** `thread/start`
  carries `dynamicTools: [ send ]` on a connection initialized with
  `capabilities.experimentalApi`. Before that connection is opened the
  app-server is probed: a `thread/start` declaring the tool on a connection
  without the experimental API must be refused with -32600 naming
  `dynamicTools` and `experimentalApi`. Any other answer refuses the launch
  `NativeLaunchRefused.{ CodexThread SendToolUnsupported }` (appended last to
  `NativeLaunchFailure`, so stored outcomes read as they were), and a thread
  the probe started is archived at once. No thread is opened without the
  tool. Each Codex launch makes one more app-server connection, the probe.
- **The Nexus answers send-tool calls.** One connection per live Codex flow's
  thread, resumed at start, on each store change that brings a thread, and
  after each reconnect, answers `item/tool/call`: the sender is the metaflow
  Awake as the thread's one live flow, read at handling time; the request is
  queued under the Lock and Deliver rules; the answer is
  `Queued.{ Sender Target }` or `Refused.SendRefusal` as a datom.
- **`flow_nexus_send_calls`** (family `flow-nexus-send-call`, schema
  `flow-nexus-send-call-v1`) records each handled call, keyed by thread, turn
  and call id, with its content digest and outcome; a queued call's row is
  written in the commit that queues it. A store written before 0.35.7 opens
  with the table added and empty.
- A flow that ends or resumes announces a launch change, so watchers re-read.
- The Codex adapter's unused `start_codex`, `start_codex_observed` and
  `resume_codex` paths are removed: they opened threads without the tool.
- A server request whose id equals a pending client request's id is no
  longer taken for its answer; the WebSocket reader answers pings and reads an
  oversized frame through before refusing it.

# Flow 0.35.6

Wire change on both sockets. Ordinary: signal-flow 19.0.0 (37a41014); its
contract digest changes from c573701bba34c200 to baa84beb4f2cc84b, so every
ordinary-socket peer (Message, signal-message) repins it before it can greet
this Flow. Meta: meta-signal-flow 24.0.0 (a0f8d075, pins signal-flow 19.0.0);
its digest changes from 371d348ad5b3fbad to 7bbc37359da8843c, so every
meta-wire peer repins it. The store upgrades its launch outcomes and adds one
table.

- **A refused registration names its stage on the wire.**
  `StartRejected.RegistrationRefused.RegistrationRefusal`: `RouteUnverified`
  (the Herdr route was not verified under the FlowId claim), `RoleConflict`,
  `RoleUnrecorded`, then the stages `accept_registration` names:
  `PaneBindingForeign`, `AcknowledgementMismatch`, `PromptNotCanonical`,
  `NativeTarget.[ HerdrUnreadable PaneMismatch NoNativeSession
  IdentityInexact ]`, `TranscriptBoundary`, `ThreadNotNamed`.
- **A refused native step names its stage and category on the wire.**
  `StartRejected.NativeLaunchRefused.{ NativeLaunchStage NativeLaunchFailure }`,
  stage `Open`, `CodexThread`, `Spawn` (a start Flow did not attempt),
  `Bind`, `Naming`, `Receipt` or `Confirm`; the category is the fixed one the
  Nexus log already printed, no adapter text. The receipt's own:
  `BoundaryMismatch`, `ThreadNotNamed`, `PartDiffers`, `LeaveOutShown`,
  `ModelOrEffortDiffers`; the confirmation's `SessionUnrecorded`. The
  operation outcome is `Failed.LaunchRefused.NativeLaunchRefusal` for Open, a
  Codex thread's opening, an unattempted Spawn, Bind and Title. LaunchStatus
  and a `ReplaceRejected.LaunchRefused` carry the same value.
- **The launch-outcome family upgrades v4 (and v3, v2) to v5.** A stored
  unit `NativeLaunchRefused` reads `{ Unclassified Unclassified }`, a stored
  `RegistrationRefused` reads `RegistrationRefused.Unclassified`; every other
  outcome reads as it was.
- **A Codex launch recovered after its start binds to its thread.** Spawn
  records the thread it opened in `flow_nexus_launch_opened_threads` (keyed by
  launch request) before the TUI attaches; a Start that resumes a Codex
  attempt left at its native intent binds through the recorded thread, the
  recognized pane and the claim, as Bind does. Without a recorded thread it
  is refused `NativeLaunchRefused.{ Bind NativeSessionMissing }`.
- **The wake pane check is Codex-aware.** `holds_native_session` takes the
  flow: a pane whose agent reports the flow's session holds it; for Codex,
  the pane Flow recorded for the flow, in that Herdr session, with Herdr
  recognizing a Codex agent in it and no session reported, holds the opened
  thread; a reported session must equal the thread. A wake of such a flow is
  refused `ConflictingBinding` rather than starting a second seat.
- **The live-seat check is typed.** `own_session` answers `Runs`,
  `NoRecordedPane`, `Unclaimed`, `HerdrUnreadable`, `PaneGone` (the recorded
  pane is gone from Herdr), `OtherSession` or `SessionUnreported` (a Claude
  pane reporting none); a wake adopts a live last flow only on `Runs` and
  logs the reason otherwise. A Codex pane reporting no session runs its
  thread.
- **MetaBindExisting verifies each binding with Herdr.** The pane must be in
  the container's Herdr session with the binding's harness at its workspace,
  pane and terminal (`PaneAbsent`); `herdr pane process-info --pane` must list
  the binding's process in the pane's foreground (`ProcessMismatch`); a session
  Herdr reports must be the binding's (`SessionMismatch`); a Claude pane must
  report one (`SessionUnreported`); a Codex pane reporting none is proven only
  by a rollout whose first record is the `session_meta` naming the session
  (`SessionUnproven`); an unreadable snapshot or process list is
  `HerdrUnreadable`. A refused binding stores nothing.
- **A Codex TUI's terminal title is the thread title alone.** The TUI starts
  with `-c tui.terminal_title=["thread-title"]`; codex-tui 0.161.0-alpha.2
  names its title items in `[tui].terminal_title` (`project-name`,
  `current-dir`, `run-state`, `thread-title`, ...), and its default appended
  the project name (" | primary"). The title check for Codex reads the thread
  name and the exact Herdr pane label, not the terminal title.
- A Start applied to the store alone answers `LaunchPersistenceRefused`.

# Flow 0.35.5

No protocol change; no wire, contract or store change.

- **A Claude launch receipt reads the native paste element.** Claude Code
  2.1.294 records a long submitted message as one user turn of exactly
  `"\n\n<pasted_content id=\"ID\">\n" + part + "\n</pasted_content id=\"ID\">\n"`,
  the part unescaped and the closing tag repeating the opening `id`. A
  recorded user turn matches a part when it is exactly the part's bytes, or
  exactly that element holding exactly the part's bytes. Nothing is trimmed;
  any other wrapper, extra text, a differing closing `id`, a second element or
  other content does not match. The 0.35.4 rule expected a different wrapper
  form and refused the real one (`StartRejected.NativeLaunchRefused`).
- **A Codex registration names its stage and needs no Herdr session.** A
  remote-resumed Codex TUI reports no `agent_session`. The Codex target is
  the thread Flow opened plus the recognized pane (agent, workspace, pane and
  terminal exact); a session Herdr does report must equal that thread
  (`IdentityInexact` otherwise); Claude must still report one. The transcript
  is the authority for the thread: the rollout's first record must be the
  `session_meta` whose `payload.id` is the opened thread, at registration and
  again in the receipt read, and the receipt still matches the first user
  turn's part hashes in that same transcript. `runs_own_session` accepts a
  Codex pane reporting none. `accept_registration` refuses with a typed
  `RegistrationRefusal` (pane binding, acknowledgement, prompt, native target,
  transcript boundary, thread not named) that Nexus logs on stderr; the wire
  answer is still `StartRejected.RegistrationRefused` because signal-flow
  18.0.0 carries no reason there.

# Flow 0.35.4

Wire change on the meta socket only: meta-signal-flow 23.0.0 (dacb3fdd)
makes `Configure` declare one configuration family whole and removes
`Reconfigure`; its contract digest changes from 7d19286cad9199bd to
371d348ad5b3fbad, so every meta-wire peer repins it before it can greet this
Flow. The ordinary socket is unchanged (signal-flow 18.0.0, 59aab725). The
store's tables are unchanged.

- **Each configuration family is its last declaration.**
  `Configure.Models.[ … ]`, `Configure.Thresholds.[ … ]`,
  `Configure.LeaveOuts.[ … ]` and `Configure.Nexus.{ … }` replace that
  family's committed value in one commit; an entry the declaration leaves out
  is removed. The answer is `Configured.Replaced`, or `Configured.Unchanged`
  when nothing differs. `ConfigureRejected.DuplicateEntry` (one Layer or
  Address named twice) and `ConfigureRejected.CodexModelsOverlap` change
  nothing. A declarer sends one `Configure.LeaveOuts` holding every
  metaflow's default leave-outs instead of one `Configure.LeaveOut` per
  metaflow, and treats both `Configured` answers as success; a changed
  default no longer answers `Conflict`. `Reconfigure` is gone:
  `Configure.Nexus` sets or replaces the Nexus, on the configure-only
  listener and on the running Nexus alike.
- **A Claude session is named at launch.** A reserved Claude start passes
  `--name <title>`; `/rename` is a slash command, which a launch leaving out
  the Skill tool (`--disable-slash-commands`) cannot run. The title is read
  back from the terminal title Herdr reports, and the latest transcript title
  record, once written, must equal it. Nothing is typed to title a pane. The
  `rename-refused` title category is gone.
- **A remote-resumed Codex TUI binds to the thread Flow opened.** Herdr
  reports no agent session for it, and the app-server names no client
  attached to a thread, so the pane binds to that thread once Herdr
  recognizes the pane's Codex agent, exact and interactively ready; a session
  Herdr does report must be the thread.

# Flow 0.35.3

Wire change on the ordinary socket: signal-flow 18.0.0 (59aab725) appends
`StartRejection.HarnessSpawnRefused.HarnessSpawnRefusal`, so the ordinary
contract digest changes and every ordinary-socket peer repins it. The meta
socket is unchanged: meta-signal-flow 22.0.1 (5d1ac92f) only repins
signal-flow, and its digest is the same. Store change: the launch-outcome
family upgrades from v3 to v4 (and from v2 to v4) on the first open.

- **A Claude system prompt is never typed.** The composed system text is
  written into an in-memory file (memfd) the Nexus holds, and Claude is
  started with `--system-prompt-file /proc/<nexus pid>/fd/<n>`. The file is
  closed once the session's binding has been observed, or at once when the
  start is refused. Herdr 0.8.2 refuses any `agent start` argument holding a
  control character, so the multiline `--system-prompt` argument Flow 0.35.2
  passed was refused before the pane was touched.
- **A Codex TUI is not given the system prompt.** The thread already holds it
  as its base instructions (given at `thread/start`, given again after the
  TUI attaches), and a TUI remote resume keeps them. The `-c instructions=`
  argument made a typed command of tens of kilobytes; Herdr types the command
  into the pane's shell, a line over about 16 KiB arrived cut short, the
  shell waited at its continuation prompt, and Herdr's readiness wait timed
  out.
- **Flow refuses a command no shell line holds before calling Herdr.** An
  argument holding a control character, or a typed command longer than 4095
  bytes as Herdr quotes it, refuses the start as
  `HarnessSpawnRefused.{ ControlCharacter … }` or `{ CommandTooLong … }`.
- **A refused start keeps Herdr's own words.** `HarnessSpawnRefused` carries
  `Herdr.{ Option<code> message }`: the code and message of Herdr's JSON
  error body, or no code and its whole printed text. LaunchStatus answers the
  same. `NativeLaunchRefused` now names only a failure after the harness
  started.
- **A Codex thread opened before a refused start is accounted for.** The
  refusal carries `Some.{ thread FirstTurn ThreadArchive }`: the first turn
  read once through `thread/turns/list` (`Answered`, `InProgress`,
  `Unanswered`, `Unread`), then the thread archived with `thread/archive`
  (`Archived` or `ArchiveRefused`).
- **`CodexDeveloperInstructions` also removes the multi-agent messages.** The
  leave-out sets `features.multi_agent_v2.root_agent_usage_hint_text` and
  `features.multi_agent_v2.multi_agent_mode_hint_text` to `""` at
  `thread/start`, `thread/resume` and on the TUI, which removes the
  `<multi_agent_role>` and `<multi_agent_mode>` developer messages, and the
  Codex receipt refuses a request carrying either while it is left out. The
  `<recommended_plugins>` message has no witnessed per-thread removal and is
  not part of the leave-out.

# Flow 0.35.2

Wire change on the meta socket only: meta-signal-flow 22.0.0 (4ccf6f0d)
adds `Refresh.Address`, answered `Refreshed.Address` or
`RefreshRejected.[ Unknown Awake Ended NoLaunchProfile StoreRefused ]`. The
ordinary socket is unchanged (signal-flow 17.0.0, b619ea08). The new
variants change meta-signal-flow's contract digest, so every meta-wire peer
must repin it (Message pins e9ec03d) before it can greet this Flow.

- **A Refresh makes one metaflow's next wake fresh.** `flow-meta
  'Refresh.{ Mind flow Secondary }'` is accepted only for an Asleep
  metaflow whose last flow has a recorded launch profile; the wake then
  composes a new native session from that launch's module identities and
  leave-outs instead of resuming, whatever the context size. Models,
  thresholds, the queue and the past are untouched. A repeat while marked
  answers the same `Refreshed`. The queued requests are delivered once, by
  the fresh wake.
- **The mark is a table of its own.** `flow_nexus_metaflow_refreshes`, one
  row per Address, written by `Record.Refresh`; `Record.Awoken` retracts it
  in the write that records the wake, so it governs one wake. A store from
  before opens with the table added and holds no marks.

# Flow 0.35.1

No wire change. Store change: the launch-attempt family upgrades from v1 to
v2 on the first open, so a store Flow 0.34 wrote opens with every row.

- **A 0.34 launch attempt is carried, not set aside.** Each row reads in
  0.34's shape and is written in the current one: what the current shape
  names goes into it (its profile names no module and leaves nothing out,
  its native intent names no system-prompt hash, its one first message is
  its one part, and its Stop count reads 0, which 0.34 did not keep); what
  it named instead is kept beside it as `LaunchContext.BeforeModules`: the
  skill sources, the skill names, the power, the harness, the bundle file,
  the origin clue whole, the native launch intent's skill names, and the
  native skill selections of its delivery intent and receipt. No later seat
  is composed from such a row: a metaflow whose last flow was launched by
  one is not woken from it (its wake is Unplaceable) until a Start names
  its modules. A row older than 0.34's shape is still moved
  whole into the quarantine table. The Flow 0.34.4 production store was
  opened in a disposable copy with this code: every row of every table read,
  and every table held as many rows after as before.
- **A Codex thread is opened lean and given its first turn before its TUI
  attaches.** The Nexus opens the thread through the app-server
  (`thread/start` with the composed system prompt as `baseInstructions` and
  the launch's exclusions in `config`), checks the answer (thread, model,
  reasoning effort, and no `instructionSources` when `CodexAgentsMd` is left
  out), submits the first part as the thread's first turn, and only then
  starts the TUI in the pane as `codex --remote … resume <thread>`. Bind
  requires the session Herdr reports to be that thread.
- **After the TUI attaches, the exclusions are applied again and read
  back.** Before a part is counted delivered, `thread/resume` sends the base
  instructions, the exclusions, the effort and the flow's `FLOW_ID` and
  `FLOW_DIRECTORY` again, and the same readback refuses a differing answer.
- **A Codex receipt refuses a request that carried a left-out block.** The
  receipt reads a Codex thread from its start; an AGENTS.md body, a skill
  listing, permissions, collaboration-mode or environment-context block in a
  request, while its leave-out is in force, refuses the launch.
- `packages.store-proof` is the flow-nexus library test executable, so the
  ignored `a_0_34_4_store_opens_and_every_row_of_every_table_reads` runs by
  name with `FLOW_0_34_STORE` naming a store copy.

# Flow 0.35.0

Wire change: signal-flow 17.0.0, meta-signal-flow 20.0.0. Store change:
launch attempts written before 0.35.0 are set aside as `BeforeModules`; the
flows family upgrades from v5 to v6 and the launch outcomes from v2 to v3,
each carrying its origin as derived; the `flow_nexus_meta_module_configuration`
and `flow_nexus_start_bundles` tables are dropped, rows and registrations, on
the first open.

- **A Start names its context by module identity, and nothing else.**
  `LaunchProfile` carries `SystemModules` and `UserModules`; there is no
  source path, skill name or system-prompt bundle file. A Start datom reads
  `Start.{ id [ spirit-core intent-flow ] [ operation-main-flow ] { Field
  flow Quaternary } haiku medium None [] session None «brief» }`. The `flow`
  CLI takes that one datom; its `--system-modules` flag and its Curriculum
  `ResolveSkills` call are gone.
- **A Start names no origin, power or harness; the Nexus derives them.**
  `Start.LaunchProfile`, `Replace.LaunchProfile`, `Restart.FlowId`. The
  origin is read from the calling process as Identify reads a caller: the
  one flow bound in its Herdr pane, with that flow's native session, is
  `Origin.Flow.{ FlowId SessionId }`; any other caller is `Origin.Unbound`,
  recorded and not refused. `FlowNode`, `Launched` and `LaunchAttempt`
  carry `Origin`. A flow's power is its Address layer's (Primary High,
  Secondary Medium, Tertiary Low, Quaternary UltraLow). Its harness is
  Codex when a configured Codex endpoint serves its model, else Claude;
  `ComposedLaunch` carries that `HarnessKind`.
- **Flow has Curriculum compose the context.** At Start (and at a fresh
  wake and a resume) the Nexus sends `ComposeStartup.{ CallerMetaflow Target
  SystemModules UserModules }` to the Curriculum Nexus at
  `$XDG_RUNTIME_DIR/curriculum/curriculum.sock` (schema
  `crates/flow-nexus/ethos/curriculum.ethos`, Curriculum main
  691852aa), and verifies the answer before any of it reaches a prompt: both
  payload SHA-256s, every requested identity present at its placement, and
  each text exactly the rendering of its modules, each module's slice at its
  rendered SHA-256. A refusal answers `StartRejected.ContextRefused.<why>`.
  Nothing composed is written to disk: the per-launch bundle copies and
  their directory are gone, and so is the Prune operation.
- **The system prompt travels as one argument.** Claude gets
  `--system-prompt <text>`; Codex gets `-c instructions=<text>`. A system
  prompt past 131071 bytes refuses the Start as `SystemTooLarge`.
- **The first USER message is the modules, then the brief, once.** No
  slash command, no Skill-tool instruction, no Codex typed skill item. A
  Claude part is typed through Herdr's socket API (`agent.prompt`, one JSON
  request line of at most 1 MiB), never as a process argument; a Codex part
  is one text item of `turn/start` (at most 1048576 characters), sent in one
  WebSocket frame whose length may take the 64-bit form.
- **A message too large for one part goes in parts.** It is split where
  modules begin; each part opens `Startup message, part k of n.` and every
  part but the last tells the flow to wait for the last; the brief is in the
  last part. The next part is sent once the flow answered the one before
  (Claude: a Stop reported after it and Herdr showing the pane at rest;
  Codex: the turn completed), recorded submitted before it is typed, never
  typed twice. A module that cannot fit one part refuses as
  `ModuleTooLarge`.
- **The receipt is every part, then the first answer.** Each part is seen
  in order as a user turn (Claude's pasted-content wrapper is taken off),
  then the flow's first answer at the intended model and effort. The
  durable intent holds every part's SHA-256 and how many were submitted.
- **Started names the pane.** `Launched` carries the flow's
  `HerdrRouteSelection` (session, agent, pane, terminal), read from the
  flow's row when the reply is made; the outcome row keeps its shape.
- **A fresh wake composes the last launch's identities.** A wake that does
  not resume launches with the module identities and leave-outs the
  metaflow's last launch named, its system prompt composed again; a
  metaflow with no launch of record is `Unplaceable`. 0.34.6's kept Start
  bundle and `Failed(StartBundleMissing)` are gone. `Configure.Module` is
  gone from the meta socket.
- **A Start can leave parts of its harness start out.** `LaunchProfile`
  carries `Option<LeaveOuts>`; `Configure.LeaveOut.{ Address LeaveOuts }`
  names a metaflow's default, which a Start naming its own replaces. Each
  `LeaveOut` becomes the harness's own switch: Claude `--disallowedTools`
  (Agent, Read/Edit/Write, Workflow, ScheduleWakeup, ReportFindings,
  ListAgents, WebFetch/WebSearch, the deferred tools, Skill),
  `--disable-slash-commands`, `--strict-mcp-config`, `--setting-sources
  project`, an exported `ENABLE_CLAUDEAI_MCP_SERVERS=false` or
  `CLAUDE_CODE_DISABLE_{EXPLORE_PLAN_AGENTS,WORKFLOWS,CRON,BUNDLED_SKILLS,CLAUDE_MDS,GIT_INSTRUCTIONS}=1`,
  and empty attribution in the flag settings; Codex `-c` overrides
  (`skills.include_instructions`, `project_doc_max_bytes`,
  `include_collaboration_mode_instructions`, `include_environment_context`,
  `include_permissions_instructions`, `developer_instructions`). Leaving out
  `ToolSearch`, `BashTool` or `UserSettings` (whose settings carry Herdr's
  SessionStart hook, which Flow's binding relies on), `SkillTool` or
  `BundledSkills` with Workflow
  kept, or a part of the other harness answers
  `StartRejected.LeaveOutRefused.<why>`. A Claude receipt is refused when
  the session uses a tool its leave-outs removed or shows a skill listing
  with the Skill tool left out.
- ethos-zero is pinned at 07714b0 (17.0.0); the starter's types and traits
  are generated from `crates/flow-nexus/ethos/starter.ethos`. Every value a
  starter capability reads reaches it through an Ethos trait the concrete
  type implements (`crates/flow-nexus/src/values.rs`); `VerifiedContext`
  alone stays a Rust type, so that its fields stay private.

# Flow 0.34.6

No wire change. The store gains the `flow_nexus_start_bundles` table; a
store written before it opens with the table added and holds no bundles.

- **A fresh wake keeps the metaflow's system prompt.** At Start, Flow records
  the caller's system-prompt bundle bytes for the launch's Address. A fresh
  wake writes exactly those bytes, without any Predecessor or Remembered
  line, as the woken flow's system prompt, so the spirit and intent modules
  the launcher put there survive every wake. The line naming the metaflow and
  why this flow started opens the first prompt instead.
- **A wake without a Start bundle is refused.** An Address no Start kept a
  bundle for is not woken fresh: the wake logs `FreshNotStarted` and answers
  `Failed(StartBundleMissing)`, the work stays queued and the metaflow
  Asleep. There is no one-line fallback.

# Flow 0.34.5

No wire change; no store change.

- **A native title has a lowercase topic.** The title Flow renders for a pane, tab or
  flow is `{ <Aspect> <topic> <Layer> <FlowId> }` with the topic lowercase, e.g.
  `{ Psyche core Tertiary 7c89aa }`. The typed Address and registry keys are
  unchanged. A resumed session whose latest title record is the old
  capitalized spelling is renamed once on its next wake (a `/rename`, no model
  turn); the old spelling is no longer accepted.

# Flow 0.34.4

No wire change; no store change.

- **A resumed session keeping its title is not renamed.** When the
  session's latest `custom-title` transcript record already is the canonical
  title, the title step types no `/rename`; the new pane is still labelled.
- **A rename is read back from its own record.** A typed `/rename` passes
  only when the terminal title shows it and the transcript holds one more
  title record than before the command was typed, the last naming the
  title. A record from the session's first life no longer passes it before
  Claude has taken Herdr's Enter.
- **The work waits for the resumed pane.** Before a wake types its queue,
  Herdr's `agent wait <pane> --until idle --until done` runs, then the
  composer is read until it holds no text (bounded, as a submission read).
- **Refusals say why.** A wake that does not leave its seat Awake logs
  `flow-nexus: wake of <aspect> <topic> <layer> refused: <reason>` with one
  of `StoreUnreadable`, `NotAsleep`, `NothingQueued`, `SessionLive`,
  `HerdrUnreadable`, `Unplaceable`, `BundleMissing`, `PaneNotOpened`,
  `HarnessNotResumed`, `BindingUnread`, `BindingDiffers`,
  `ResumeNotRecorded`, `NotResting`, `HandOver(<reason>)`,
  `FreshNotStarted` or `AwakeNotRecorded`. Work not typed into a pane logs
  `flow-nexus: work not typed into flow <id>: <reason>`, the reason
  `Target(..)`, `Pane(..)` (`ComposerOccupied` among them) or `Refused`.
  The wire answers are unchanged.
- **A seat left live by a failed wake is woken as it is.** When the last
  flow of an Asleep metaflow is Pending or Active and the pane Flow
  recorded for it runs its own native session under its claim, a wake
  records it Awake taking nothing from the queue, and the queue is then
  typed in oldest first; it is no longer refused `ConflictingBinding`. The
  Nexus does this at its start too, for every such metaflow, so a store a
  0.34.3 wake left so needs no hand edit.
- **A wake failing after its pane opened leaves nothing running.** The
  pane is closed and the flow recorded Stopped; the work stays queued and
  the metaflow Asleep for a clean next wake. A pane that cannot be closed
  is logged and its flow left as it is.

# Flow 0.34.3

No wire change; no store change.

- **A default-session pane is found.** Herdr's default session exports
  `HERDR_PANE_ID` and no `HERDR_SESSION`, so a seat Flow launched there was
  answered `Unidentified` by Identify, and ResolveCaller, ResolvePeer and
  Bind did not find its flow. For a process whose nearest mark is the pane
  ID alone, the Nexus walks its ancestry on to the Herdr server: the
  ancestor whose `/proc/<pid>/exe` is the Herdr binary (the `herdr` on the
  Nexus's `PATH`, canonical). The session is the one whose socket in `herdr
  session list --json` that server listens on, read from the server's open
  descriptors and `/proc/<pid>/net/unix`. A server on the sockets of more
  than one session, a different pane ID on the way up, or no such server
  names no pane. Every later check is unchanged.
- **A Herdr server running a replaced binary names no pane.** When the
  `herdr` on `PATH` has moved to a new store path since the default-session
  server started, the server's executable no longer matches and its panes
  are not found until that server restarts.
- **Session sockets are read from JSON.** The agent observer locates a
  session's socket through `herdr session list --json`.
- **Configuration-only startup is unchanged.** It still treats a peer as in
  a pane only when it or an ancestor carries both marks.

# Flow 0.34.2

No wire change; no store change.

- **A Stop waits for the seat to rest.** Before taking the dispatch gate,
  the settling of a `Stopped` report runs Herdr's `agent wait <pane> --until
  idle --until done --timeout 15000`. Claude runs its Stop hook while its
  spinner is on screen, so Herdr showed the seat working at the Stop and it
  never slept.
- **The hook's connection closes first.** A Report is answered and its
  connection closed before what it sets going runs, so no Herdr wait begins
  while the hook is still connected.
- **A Stop before confirmation is settled.** When a launch is confirmed and
  the last event its harness reported is `Stopped`, the Stop is settled once
  the dispatch gate is released and the confirming answer is written.
- **A flow's end puts its metaflow to sleep.** Stop, Retire or Exit of the
  confirmed flow a metaflow is Awake as records the metaflow Asleep in the
  same write, the flow joining Past. A queued request wakes it as usual. The
  Sleep operation now reads that write instead of recording Asleep itself.
- **A retired seat wakes fresh.** A last Past flow that is Retired or Exited
  is never resumed; its seat wakes fresh. Exited is a pane that went away
  without Flow closing it, which `record_resumed` already refused to resume.
- **A metaflow left Awake as an ended flow is Asleep.** Start, Wake,
  Deliver and Identify, and the Nexus at its start, record such a metaflow
  Asleep (`Record.Asleep`) before reading it, logging `flow-nexus: metaflow
  Awake as ended flow <id> was recorded Asleep`. A store an older Nexus
  left needs no hand edit. A metaflow Awake as a Bind flow with no flow row
  is left as it is.
- **A seat kept awake says why.** Every early exit of the Stop settling logs
  `flow-nexus: flow <id> kept at its Stop: <reason>`, the reason one of
  `StoreUnreadable`, `NotAwake`, `Unconfirmed`, `LayerNeverSleeps`,
  `Waking`, `UnknownFlow`, `NotResting(<pane agent>)`, `DrainRefused`,
  `NotResumable`, `LockHeld` or `SleepRefused`.

# Flow 0.34.1

No wire change; no store change.

- **A launch whose flow ended is settled.** A launch attempt with no
  outcome no longer refuses a Start at its Address as `AddressAwake` once
  the flow its native launch bound is Stopped, Retired or Exited. An attempt
  not yet bound, or bound to a flow not yet registered, still refuses it.
  Such an attempt is no longer watched for its receipt.
- **A stale Address hold is given back at Start.** Before reading its
  Address, Start gives back every hold there whose flow has ended, restoring
  the metaflow the hold found. A store that carries such a hold, or an
  unsettled attempt behind a Stopped flow, needs no hand edit.
- **A contradicting receipt rejects the launch.** When the first-turn
  receipt read fails (another model or effort, another first input, an
  unreadable transcript), Start and the ambiguous-launch promotion answer
  `StartRejected.NativeLaunchRefused`, close the pane, record the flow
  Stopped and give back its Address, instead of `StartAmbiguous`. The log
  line is `flow-nexus: launch <request> refused by its receipt: <reason>`.

# Flow 0.34.0

No wire change; no store change.

- **A bind waits for the harness.** Before reading the agent, Bind runs
  Herdr's `agent wait <pane> --until idle --until done --timeout 30000`; it
  no longer checks `interactive_ready` once. A timeout is refused as
  `not-ready` (`flow-nexus: herdr stage=bind category=not-ready`).
- **The first prompt waits for the rename.** After the title (`/rename`
  accepted and read back) and before the first prompt is typed, Flow runs the
  same Herdr wait. A timeout types nothing and is refused as `not-ready`.
  The title step shares this wait.
- **A pane whose harness never appeared is closed.** When Herdr's snapshot
  shows the launch pane and terminal with no agent on it, a refused launch
  closes it (and a Replace's reap closes it) instead of only marking it
  orphaned.

# Flow 0.33.0

No wire change; no store change.

- **A seat's title is its Address and Flow ID.** The native title, set
  before the first prompt, is the Datom `{ <Aspect> <Topic> <Layer>
  <FlowId> }`, e.g. `{ Field flow Quaternary 2712d3 }`. The model no longer
  enters it, so a launch whose model is an alias such as `haiku` is titled;
  the model display table is gone.
- **Claude is waited for before its title.** The title step runs Herdr's
  `agent wait <pane> --until idle --until done`, then reads the agent until
  Herdr reports its official native session and interactive readiness,
  before `/rename`.
- **A refused title is logged by its reason.** The Title stage returns a
  typed refusal; the Nexus log line is
  `flow-nexus: herdr stage=title category=<reason>` (`not-ready`,
  `native-session-missing`, `title-readback-differs`, `herdr-unreadable`, and
  the rest), never adapter text. Herdr's "no official native session" is
  classified `native-session-missing` at every stage.
- **A launch refused after its pane exists leaves nothing running.** Start
  closes the pane and records the flow it registered Stopped (which gives
  back the Address its acknowledgement held), then releases the FlowId
  claim. A created pane with no registered flow is closed when Herdr shows
  its harness there.
- **Stop closes a Pending flow's live pane.** Stop and every pane close now
  require only that a fresh Herdr snapshot shows the flow's recorded binding
  (pane, terminal, harness), not prompt readiness or a FlowId claim. A
  Pending flow left by a refused launch, such as `2712d3`, is stopped with
  `Stop.<flow>`; a pane Herdr does not show still answers
  `StopRejected.RouteUnavailable`.

# Flow 0.32.1

No wire change; no store change.

- **A Claude seat's first prompt no longer tells it to Read its bundle.** The
  bundle already reaches Claude as `--system-prompt-file`, so the line
  «Read <bundle> for your launch mode» is gone from both Claude renderers.
  The first prompt is the stacked `/skill` commands, the skills past the
  stack (or, in the direct form, «Load these skills through the Skill tool
  in this order: …»), then the brief and its sources. Codex is unchanged: its
  first turn never named the bundle. The first-turn digest is taken over the
  new text, so launch confirmation matches as before.

# Flow 0.32.0

No wire change. The store gains one table; every store opens.

- **A launched seat is registered before its first prompt.** The write that
  journals a launch's registration acknowledgement, made once the seat's
  native binding is witnessed (Bind) and its flow registered in its pane,
  records the profile's Address Awake as the launched FlowId, by the same
  rules confirmation used. The first prompt is typed after it, so a seat
  whose first tool call runs `message 'Send.{ … }'` is identified and its
  request delivered, though no answer of the seat is recorded yet.
- **Until confirmation the Address is held.** A row in the new
  `flow_nexus_address_holds` table keeps the metaflow as the launch found
  it. Confirmation keeps the Address and drops the hold in the write that
  makes the flow Active; LaunchStatus and confirmation are otherwise as
  before.
- **A launch that comes to nothing gives the Address back.** A launch
  settled `StartRejected` (or `ReplaceRejected.LaunchRefused`), or a flow
  recorded Stopped, Retired or Exited while it holds its Address, returns a
  metaflow still Awake as it to what the hold kept (Asleep with its Past, a
  replaced predecessor Awake again), keeping requests queued meanwhile; one
  the launch created is removed, or left Asleep when requests were queued.
  No Awake registration of an unconfirmed flow outlives it.
- **A held seat neither sleeps nor drains at a Stop** until confirmation.
- **An Address taken meanwhile** refuses the acknowledgement, and Start
  answers `StartRejected.AddressAwake` or `.AddressEnded`.

To deploy: install 0.32.0 and restart the Nexus. A store written by 0.31.0
opens and gains the table at its first full open. Clients are unchanged.

# Flow 0.31.0

The ordinary wire changes: signal-flow 16.0.0 (229933d9) and
meta-signal-flow 19.0.1 (b6f86546). The Flow CLI and Nexus are rebuilt and
restarted together; an older peer is refused at the greeting.

- **A launch names its seat's Address.** `LaunchProfile` carries the
  `Address` (`{ Aspect Topic Layer }`) where it carried the `Aspect`:
  `Start.{ { id [] [ skills ] { Field flow Quaternary } UltraLow Claude
  haiku medium None [] session bundle «prompt» } { origin session turn } }`.
- **The launch enters the registry.** When a launch is confirmed (its
  receipt observed in the native transcript), the Nexus records that
  Address's metaflow Awake as the launched FlowId in the same write that
  makes the flow Active. A metaflow Awake as a live flow, or bound to a
  live process, is refused; an Ended one is refused; an absent or Asleep
  one, or one Awake as a flow no longer live, is taken, a displaced flow
  joining Past. A replacement takes over its predecessor's metaflow. The
  seat can now sleep at its Stop and be woken by a queued request.
- **A held Address refuses the Start.** A Start whose Address is Awake as a
  live flow, or named by another launch not yet settled, answers
  `StartRejected.AddressAwake`; one whose Address was ended answers
  `StartRejected.AddressEnded`. Nothing is launched.
- **Wakes take the Address the same way.** A fresh wake's launch takes it
  at its confirmation; a resume takes it with `Record.Awoken`, in the write
  that removes the handed-over requests from the queue.
- **A launched seat is identified.** `Identify` names a process bound by
  `Bind`, or descended from one, as before; otherwise a process in the pane
  of a launched flow (found from the Herdr marks it or its nearest marked
  ancestor carries, with the registry and the live Herdr snapshot agreeing
  on the pane's one flow) names the Address that flow is Awake at. Such a
  seat sends through Message:
  `message 'Send.{ Address.{ Mind flow Secondary } Order.«…» }'`.
- **Old launch attempts are set aside.** A launch-attempt row archived
  before 16.0.0 names no topic or layer, so it cannot read as a current
  row. At open it is moved whole into the quarantine table under its shape
  (`BeforeAddress`, or `BeforeSystemPromptBundle` for older rows), logged
  `LaunchAttemptSetAside.{ id Shape }`, and no longer answers LaunchStatus.
  A flow such a launch bound keeps its role: a store written before roles
  adopts it from the kept row. Rows earlier releases carried forward from
  `BeforeSystemPromptBundle` are now set aside as `BeforeAddress`. Every
  store opens; nothing else in it changes.

To deploy: install 0.31.0, restart the Nexus, and rebuild every client of
signal-flow (Message, its CLI and signal-message) against 16.0.0. Seats
launched before this release hold no metaflow until they Bind or are
launched again.

# Flow 0.30.1

No wire or store change.

- **Stop closes the store.** `flow-nexus`, daemon and `--configure-only`,
  takes SIGTERM and SIGINT as a stop: it accepts no new connection, lets
  the requests in flight finish, ends launch and agent subscriptions, removes
  its socket files, and closes the store, so redb's recovery flag is clear
  after `systemctl stop`.
- **A flagged store opens.** A store whose writer was killed carries redb's
  recovery flag, which a read-only open refuses. Recognition now repairs a
  temporary copy beside the store, runs the same checks on it and deletes
  it; only a recognized store reaches the writer open, which repairs the
  original. A flagged foreign or invalid store is refused unchanged.
- **Sockets.** After recognition, the daemon and `--configure-only` remove a
  stale socket file at their socket paths and refuse one that accepts a
  connection; the daemon no longer unlinks a live listener.

To deploy: install 0.30.1 and start the Nexus; a store left flagged by an
earlier kill opens without hand repair.

# Flow 0.30.0

No wire or store change (signal-flow d1358d3 and meta-signal-flow cd8d5ec
unchanged). The Nexus Operation root loses `Continue.FlowId` and its
`Continued` outcome; that root is the Nexus's own and crosses no wire.

- **The first prompt is the brief.** A launched seat's first prompt carries
  the brief and ends with it, and the seat's first answer performs it. The
  composed `first_prompt_text` is `first_prompt_body` exactly, and
  `prompt_sha256` is the digest of the text the harness receives.
- **The receipt is the native transcript.** The watched transcript of the
  bound session shows the launch took: the first turn authenticated by its
  digest, every selected skill loaded in order, and, for Claude, the seat's
  first answer after them, at the intended model and effort. Codex records
  its turn's model and effort before the input, so its confirmed skill loads
  are the receipt. `NativeTargetReceipt.native_turn_id` is the Codex turn or
  the Claude assistant row's uuid; `receipt_sha256` is the SHA-256 of the
  transcript record that completed the receipt, newline included.
- **Started is the end of a launch.** Settling a launch Started, or a
  Replace Replaced, types nothing into the seat's pane.

To deploy: let every launch in `PromptAmbiguous` settle, install 0.30.0 and
restart the Nexus. A launch composed by 0.29.0 and still ambiguous at the
restart is not promoted: its typed text no longer hashes to its stored
body digest.

# Flow 0.29.0

Wire change: meta-signal-flow 19.0.0 (cd8d5ec) adds `Reconfigure`; the meta
contract digest changes, so `flow-nexus`, `flow-meta` and every meta client
move together and an 18.0.0 peer is refused at the greeting. No store
change: no table, family or record shape is added, and a 0.28 store opens
as it is.

- **Reconfigure.** `Reconfigure.ConfigureNexus` replaces the stored Nexus
  value as a whole in one commit. Models, thresholds, modules, flows,
  metaflows, Message's binding and locks are kept. It answers
  `Reconfigured`, or `ReconfigureRejected.Unconfigured` (no Nexus value yet;
  first setup stays `Configure.Nexus`) or
  `ReconfigureRejected.CodexModelsOverlap` (one model names both Codex
  endpoints), and then nothing changed. `Configure.Nexus` still answers
  `ConfigureRejected.Conflict` for a differing value. `flow-nexus
  --configure-only` accepts one `Configure` or one `Reconfigure`.
- **When it applies.** The running Nexus reads `MessageNexusBinary`,
  `MetaAspects`, `Lease`, `HarnessProfiles` and `MessageNexusPath` from the
  store at each use, so those apply at once. `SourceRoot`, `StableCodex` and
  `NextCodex`, the Codex model lists included, are read when the Nexus
  opens: restart the Nexus to serve them.

To deploy: install 0.29.0, restart the Nexus, read the stored value with
`flow-meta Configuration`, send the whole edited value with
`flow-meta 'Reconfigure.{ ... }'`, then restart the Nexus again so it opens
with the replaced Codex endpoints.

# Flow 0.28.1

No wire or store change. Terra is not offered: the stable Codex line is
`gpt-5.6-sol` and `gpt-5.6-luna`, and `gpt-5.6-terra` has no title mapping.
Terra is not used until Terra 6.

# Flow 0.28.0

No wire change (signal-flow d1358d3 and meta-signal-flow 6d07b7b unchanged).
The store gains one table, `flow_nexus_flow_context_sizes`: a 0.27.0
running store is recognized and its first open adds the table; no other
table, family or record shape changes. Rebuild and restart the Nexus;
`flow`, `flow-meta` and `flow-hook` come from the same package.

- **Context size.** When a flow's hook reports `Stopped`, the Nexus reads
  the flow's Claude transcript once (`<claude home>/projects/*/<session>.jsonl`)
  and writes the last main-thread usage entry's `input_tokens +
  cache_read_input_tokens + cache_creation_input_tokens` for that FlowId
  (`Record.Context.{ FlowId Tokens }`). Nothing polls the transcript.
- **Resume or fresh.** A wake resumes the last flow's session when its
  recorded size is under the layer's configured `Threshold` refresh value,
  and launches fresh when the size is at or over it. With no recorded size
  or no configured threshold it resumes.
- **Only a resumable seat sleeps.** A seat sleeps only when it can be
  resumed: a Claude flow with a native session. A Codex seat, or a seat
  without a native session, stays awake whatever it reports. A seat too big
  to resume still sleeps and wakes fresh.
- **Idle drain.** A seat whose Stop finds it resting with work queued is
  handed the oldest request, which then leaves the queue, and stays awake;
  it sleeps at a later Stop with nothing queued. A Primary is unchanged:
  it neither sleeps nor drains.
- **Durable wake.** A wake reads the queue without taking it. The requests
  it handed over leave the queue in the same write that records the
  started flow Awake (`Record.Awoken.{ Address FlowId Delivered }`). A wake
  that fails leaves the queue as it was. At start the Nexus wakes every
  Asleep, non-Primary metaflow whose queue holds an Order, Question, Psyche
  or Psyches.
- **Duplicate guard.** A wake is refused (`Failed.ConflictingBinding`)
  while a pane in the Herdr session it would use, or the last flow's
  session, already runs the last flow's native session; an unreadable
  Herdr refuses it (`Failed.HerdrRefused`).
- **Drain.** `Drain.Address` types the oldest queued request and answers
  it; the drain after a wake repeats it until the queue is empty.

# Flow 0.27.0

No wire change (signal-flow d1358d3 and meta-signal-flow 6d07b7b unchanged).
The store opens as 0.26.0 left it: no table, family or record shape
changes. Rebuild and restart the Nexus; `flow`, `flow-meta` and `flow-hook`
come from the same package.

- **Sleep.** When a flow's Claude Stop hook reports `Stopped`, the Nexus
  answers the hook first, then puts the metaflow Awake as that flow to
  sleep if Herdr shows the seat Idle or Done, its queue is empty, no sender
  holds a lock on it, no wake holds it, and it is not a Primary. Sleeping
  closes the pane (the flow is recorded Stopped), records the metaflow
  Asleep and appends the flow to Past. The flow's row keeps its native
  session and its launch bundle copy, so it can be resumed.
- **Wake.** A Deliver that queues an Order, Question, Psyche or Psyches for
  an Asleep metaflow that is not a Primary wakes it after Message has its
  `Queued` answer, off the dispatch gate. The whole queue goes to the seat,
  oldest first, in one prompt, each Request as its datom. A Claude flow
  with a native session is resumed: a new pane runs Claude with
  `--resume <session>` and FLOW_ID set to the same FlowId, and the binding
  must show the same session and claim or the wake fails. Otherwise the
  seat is launched fresh through Start, from the layer's configured Model
  and the topic's configured modules (as launch sources), in the Herdr
  session the last flow ran in. Results and Notices wait queued. A failed
  wake puts the work back at the head of the queue and the metaflow stays
  Asleep.
- **Drain.** Requests queued while a wake runs are typed into the woken
  flow's pane once it is up; a second request starts no second wake.
- **Bind.** A peer that runs in a flow Flow launched binds its Address
  Awake as that flow's FlowId, instead of an invented `flow-…` id, so that
  flow's Stop can put the seat to sleep.
- **Operations.** `Sleep.{ Address FlowNode }`, `Wake.Address` and
  `Drain.Address`, answered `Slept`, `Woken.FlowId` and
  `Drained.Vector<Request>`; `Record.Asleep` and `Record.Awoken`; `Failed`
  gains `NotAsleep`, `NotAwake` and `NothingQueued`.
- **Unchanged.** Codex flows get no FLOW_ID and send no Stop report, so they
  never sleep; an Asleep Codex flow is not resumed but woken fresh. A wake
  in flight when the Nexus stops is not resumed on restart; its taken
  queue is lost only if the Nexus dies between taking it and handing it
  over or putting it back.
- **Deploy.** `deployment/flow-nexus.service` now passes the one unheaded
  Start argument the binary requires.

# Flow 0.26.0

No wire change from the paired contracts named here: signal-flow
d1358d396e96934795a5b2ae2192499b3eaff9c3 and meta-signal-flow
6d07b7bb077da8755eae7d1146d9dfd64d7b7d7c, with Flow patching the shared
`flow-ethos` leaf to its own workspace definition.

- **Start argument.** Flow Nexus requires one unheaded struct argument,
  `'{ «ordinary-socket» «meta-socket» «store-path» }'`. A `Start.` head is
  refused. `--configure-only` with the same value opens only a recognized
  or fresh store, serves one typed `Configure.Nexus`, and exits.
- **Configuration.** `Configure.Model`, `.Threshold` and `.Module` join
  `.Nexus` in one typed configuration family; an identical value is
  idempotent and a conflicting replacement is refused. Production startup
  requires the Nexus snapshot and uses the explicit store and sockets;
  there is no HOME store fallback.
- **Metaflows.** The ordinary socket carries `Bind`, `Identify`, `Lock`,
  `Deliver`, `Release`, `End`, `Current` and `Metaflows`. `Deliver` queues
  durably and consumes the lock atomically; 0.26.0 neither drains the
  queue nor wakes a seat.
- **Aspect.** One shared `Aspect` type serves addresses, launch profiles
  and meta configuration.

# Flow 0.25.0

The Signal wire and the launch-outcome archive change. Rebuild and restart
the Flow Nexus, its CLI, flow-meta, and flow-hook from one immutable package
closure; an older Signal peer is refused at the contract greeting.

- `signal-flow` is 11.0.0. `LaunchStatus` now returns a `LaunchInspected`
  record with the attempt, optional settled outcome, and current recorded
  `FlowNode` or absence. `Observe.Launch` sends these inspections as phases
  change and sends the settled inspection last. `LaunchPending` remains a
  possible `Start` reply while its original launch runs.
- A view whose database markers changed returns `ReadViewChanged`. An outcome
  without an attempt, or a settled success that disagrees with its recorded
  native binding, returns `InconsistentRecords`. The read is marker-checked,
  not a storage transaction.
- The launch-outcome family advances from v1 to v2. It preserves every v1
  outcome written against `signal-flow` 10.0.0 at
  `f95034de0b203d886ba574fcb513c691c64b8498`. Its source
  `ethos/signal.ethos` declared `BindingRefused` as a unit variant; that
  value becomes typed `BindingRefused.Unclassified` because the stored
  outcome did not retain whether Reserve, Bind, or Title refused. Corrupt
  v1 rows refuse the upgrade without rewriting the predecessor family.
- `StartRejection.BindingRefused` now carries a `BindingRefusal`. A Reserve
  claim refusal is `ClaimUnavailable`; aggregate Bind and Title failures keep
  the broader `NativeLaunchRefused` classification.

Pin `signal-flow` 11.0.0 with `signal` 8.0.0 e0e3c055. Deploy `flow`,
`flow-meta`, and `flow-hook` together, then restart the Nexus before using
the changed CLI.

# Flow 0.24.0

No wire change (signal-flow and meta-signal-flow unchanged). The store opens
as it is: sema-engine moves from 0.16.0 to 0.18.0, whose changes are
additive for Flow (Flow declared no `with_prior`), and a copy of the
production store taken 2026-10-03 opened under 0.24.0 with its
configuration and 26 flow rows read back. Rebuild and restart the Nexus;
`flow`, `flow-meta` and `flow-hook` come from the same package.

- **Session id per Nexus.** The Claude session id Flow chooses for a
  launch is now the SHA-256 of the Nexus's own ordinary socket path and the
  launch request id (`flow-claude-session-v2`), UUIDv5-shaped as before.
  Two Nexuses sharing one `~/.claude` (a sandbox beside production) serve
  different sockets, so one request id never names one session twice, and
  their `flow-id` claims never meet. One Nexus still names one session per
  request, across restarts, as long as its configured socket is unchanged.
- **Refused launches give back what Reserve took.** A Claude launch refused
  after Reserve performs the new Operation `Release.FlowId` (answered
  `Released`): the flow held in Memory is let go (its events row retracted
  unless the flow was registered), and the `flow-id` claim is given back
  under the claim's lock: the empty lane `flows/<FlowId>/` and the marker
  `.<FlowId>.flow-id` are removed. A lane something wrote into keeps its
  claim. A hook `Report` for a released FlowId is refused `UnknownFlow`.
  Reserve also releases its own claim when it cannot hold the flow.
- **Deploy.** Let in-flight Claude launches settle before the restart: a
  launch reserved under 0.23.0 that resumes under 0.24.0 expects a session
  id derived the new way and its Bind is refused. Settled launches and
  running flows are untouched. Held records and claims left by launches
  refused under 0.23.0 are not swept; they stay until removed by hand.
- **Unchanged.** Codex launches still get neither FLOW_ID nor FLOW_SOCKET:
  Codex names its thread inside its app server at thread/start, and a
  Herdr-launched Codex runs its tools in that remote app server, not in the
  pane, so a pane export would not reach them.

# Flow 0.23.0

No wire or storage change. Rebuild and restart the Nexus; `flow`,
`flow-meta` and `flow-hook` come from the same package.

- **FLOW_SOCKET at launch.** Spawn now types `export FLOW_SOCKET=<path>`
  into every Claude launch pane, after unsetting the inherited identity and
  before `FLOW_ID`. The path is the ordinary socket this Nexus serves, read
  from its store's configuration when the Nexus opens (a meta `Configure`
  of the sockets takes effect on restart, as before). The harness and every
  hook it runs inherit it, and `flow-hook`'s `flow` already reads
  `FLOW_SOCKET` before its default, so a launched flow's `Report`s reach the
  Nexus that launched it, whatever `XDG_RUNTIME_DIR` the pane's shell has.
  Until 0.22.0 they went to `$XDG_RUNTIME_DIR/flow/flow.sock` under the
  pane's runtime directory: on a host whose next-slot Nexus serves
  `$XDG_RUNTIME_DIR/flow-next/flow/`, that is the stable Nexus, or nothing.
  The path is exported for an unreserved launch too; it is single-quoted
  for the shell.
- **Unchanged.** A harness started by hand, with no FLOW_SOCKET, reaches the
  default socket under its own runtime directory, as before. Codex panes get
  no FLOW_SOCKET (Codex runs no `flow-hook`). A seat's own `flow` calls now
  also reach its launching Nexus.
- **Deploy.** Install the 0.23.0 package and restart the Nexus. Flows
  launched before the restart keep the environment they started with: their
  hooks report as under 0.22.0 until they are relaunched.

# Flow 0.22.0

Rebuild and restart the Nexus, `flow` and `flow-meta` together. The wire is
unchanged from 0.21.0 (the contracts' generated modules are byte-identical),
and a 0.21.0 store opens unchanged: no table or row format changes.

- **Contracts.** signal-flow 10.0.0 (f95034de) and meta-signal-flow 14.0.0
  (54eb5618), on signal 8.0.0 (f35460de), where 0.21.0 pinned signal-flow
  9.0.0 and meta-signal-flow 13.0.0 on signal 7.0.0. The build reads the
  Operation ethos with ethos-zero 16.0.0 at c2653dd8. The graph holds one
  datom-codec and one protos, 0.32.2.
- **FLOW_ID at launch.** A Claude launch's FlowId is claimed at Reserve,
  before any harness: Flow chooses the Claude session id from the launch
  request id, runs `flow-id claude --flows-root <root> --parent-session
  <session>`, and holds the flow in Memory (its empty events row). Spawn
  exports `FLOW_ID=<FlowId>` in the launch pane and passes `--session-id
  <session>` to Claude, so `flow-hook`'s `Report`s carry the FlowId from
  `SessionStart` on and are answered `Reported`. Bind refuses a harness that
  came up as another session or a claim naming another FlowId
  (`BindingRefused`). A claim that fails at Reserve refuses the launch with
  `StartRejected.BindingRefused` before any pane is opened.
- **Operation root.** `Reserved` carries `{ LaunchAttemptReservation
  Option<FlowId> }`, `PaneLaunch` carries `Option<FlowId>`, `Failed` gains
  `ClaimRefused`. These are the Nexus's own types, not on the wire.
- **Unchanged.** A Codex launch reserves no FlowId and binds as before. A
  harness started without FLOW_ID reports nothing, as before.
- **Deploy.** Install the 0.22.0 package (it carries `flow-hook` next to
  `flow-nexus`) and make sure `flow-id` is on the Nexus's PATH, as Bind
  already required; restart the Nexus. Launches in flight across the
  restart: an attempt reserved by 0.21.0 holds no FlowId and is resumed or
  reported pending as before, never respawned.

# Flow 0.21.0

Wire and storage change. Rebuild and restart the Nexus, `flow` and
`flow-meta` together; an older client and a 0.21.0 Nexus do not read each
other's frames. A 0.20.0 store opens unchanged: the events live in a new
table, and every flow it holds starts with none.

- **Contracts.** signal-flow 9.0.0 (2cc48792) and meta-signal-flow 13.0.0
  (dd7b7df7), still on signal 7.0.0 (66e7b153), where 0.20.0 pinned
  signal-flow 8.0.0 and meta-signal-flow 12.0.0. signal-flow 9.0.0 renames
  the Start reply's payload type `Started` to `Launched` (and
  `Replaced.started` to `launched`); the datom text and archive of each
  8.0.0 value are unchanged.
- **Report.** `Report.{ FlowId Event }` (`Event.[ Started ToolUsed.String
  Stopped ]`) is `Operation::Record(Record.Harness.{ FlowId Event })`, which
  appends the event to the flow's events in the Nexus's Memory (table
  `flow_nexus_flow_events`, one `FlowEvents.{ flow_id event_vector }` row per
  flow, appended under one hold so concurrent tool uses are not lost). A
  held flow answers `Reported`; a FlowId with no flow row answers
  `Refused.UnknownFlow.<FlowId>`, and no row is made for it. A store
  failure is answered the same way and logged: 9.0.0 names no persistence
  refusal for Report. Report does not wait behind a running launch.
- **ReadEvents.** meta `ReadEvents.FlowId` answers `EventsRead.{ FlowId
  [ events, oldest first ] }`, or `ReadEventsRejected.UnknownFlow`.
- **QueueTurnEnd** stays refused (`TurnEndRejected.QueueRefused`).
- **The harness hook.** A new executable, `flow-hook`, beside `flow`: it
  reads a Claude Code hook event on stdin and calls `flow` with
  `Report.{ «FLOW_ID» Started }` (SessionStart), `Report.{ «FLOW_ID»
  ToolUsed.«tool» }` (PostToolUse) or `Report.{ «FLOW_ID» Stopped }` (Stop),
  taking the FlowId from `FLOW_ID` in its environment; with none it sends
  nothing. It always exits 0. Every Claude flow Flow launches now gets it
  in its `--settings` flag settings, on those three events, at the
  `flow-hook` beside the running `flow-nexus`; and the pane preparation now
  unsets an inherited `FLOW_ID`, so a launched flow never reports as
  another. A launched flow does not yet have its own `FLOW_ID` in its
  harness environment (Flow claims the id after the harness starts), so
  until a launch carries it the hook reports nothing there.

# Flow 0.20.0

No wire, storage or deployment change; the Nexus's library surface changes.

- **The Operation root.** `crates/flow-nexus/ethos/operation.ethos` is
  generated by ethos-zero 16.0.0 (0edfc0c3, a new build-dependency) into
  `src/generated/operation.rs`; the build script fails when the committed
  module is stale. Every effect the launch, stop, retire and lifecycle-record
  paths perform is one `Operation`, performed through the new `Performs`
  trait on `RunningNexus` and answered by one `Outcome`.
- **Replaced.** `launching::ContinuesIntoBrief` is gone: the brief
  continuation is `Operation::Continue`, and its line is
  `Performs::BRIEF_CONTINUATION`. `PrunesLaunchBundles::prune_launch_bundle`
  is gone: pruning one launch's copy is `Operation::Prune`.
- `store::LaunchOutcome` and `store::Replacement` derive `Hash` and are
  re-exported at the crate root, where the Operation root imports them as
  `flow_nexus:[ LaunchOutcome Replacement ]`. Their archives are unchanged.

# Flow 0.19.0

Wire change, no storage change. Rebuild and restart the Nexus, `flow` and
`flow-meta` together; an older client and a 0.19.0 Nexus do not read each
other's frames.

- **Contracts.** signal-flow 8.0.0 (c297d987) and meta-signal-flow 12.0.0
  (69f9c146), generated by ethos-zero 16.0.0 and built on signal 7.0.0,
  where 0.18.0 pinned signal-flow 7.0.0 (1c9e4b30) and meta-signal-flow
  11.0.0 (2ac045c2). signal-flow 8.0.0 carries 7.1.0's vocabulary: the
  ordinary `Query` gains `QueueTurnEnd`, the `Response` gains `TurnEndQueued`
  and `TurnEndRejected`. Archives of `Query` and `Response` change; no
  stored record holds either, so the store opens unchanged.
- **QueueTurnEnd is refused.** Flow holds no turn-end queue, so it answers
  `TurnEndRejected.QueueRefused` and enqueues nothing.
- **One-line text.** protos and datom-codec are 0.32.2. The CLIs print
  replies, and the Nexus types a `Message` into a pane, through
  `Compactable::compact`; protos 0.32's `textualize` prints vertically.
- **Not adopted: the exchange layer.** signal 7.0.0's greeting and
  exchanges (`Contracted`, `Handshake`, `Dispatch`, `Delivery`) are not yet
  spoken on Flow's sockets; the frames are 0.18.0's `Signal` frames.
- sema-engine stays at 0.16.0 (516f01fe): the build does not require 0.18.0.

# Flow 0.18.0

Deploy beside Message 0.17.0, or do not deploy at all. No wire or storage
change; deployment and client behaviour change.

- **Configuration reaches the Nexus only over its meta socket.** The
  `FLOW_SOURCE_ROOT` and `FLOW_CODEX_{STABLE,NEXT}_{CLIENT,SOCKET,HOME,MODELS}`
  variables are no longer read. A store that adopted them earlier keeps the
  adopted values; a new store seeds its defaults from `HOME` and must be sent
  `Configure` for anything else. A next-slot Nexus started under
  `HOME=~/.local/state/flow-next` from a fresh store therefore needs a
  `Configure` carrying the real source root and Codex endpoints.
- **One home for the defaults.** The new `flow-defaults` crate derives the
  store, socket, source-root and Codex paths from `HOME` and
  `XDG_RUNTIME_DIR`; the Nexus seeds from it and the clients reach
  `$XDG_RUNTIME_DIR/flow/flow.sock` and `flow-meta.sock` through it, no
  longer the hard-coded `/run/user/1001/flow/`. `FLOW_SOCKET` and
  `FLOW_META_SOCKET` still name another Nexus's socket. `flow-meta
  register-codex` without an endpoint uses the default stable Codex control
  socket under `HOME`, not `/home/li/.codex`.
- **Claude daemon readiness follows Claude's home.** The jobs directory and
  roster are read under `CLAUDE_CONFIG_DIR` (else `$HOME/.claude`), not
  `/home/li/.claude`.
- **Traits first.** Every production method lives in a trait and `fn main()`
  is the only free function; the `no-free-functions` and
  `no-inherent-methods` checks hold both.

# Flow 0.17.4

Deploy beside Message 0.17.0, or do not deploy at all.

- **Plain direct Claude Start prompts are attested.** Claude Code may record
  the composer-selected direct Skill-tool prompt as a plain user row. Flow
  accepts it only when its exact server-composed text matches the persisted
  prompt SHA-256, then still requires every selected Skill call, successful
  result, and source expansion in order before the receipt.

# Flow 0.17.3

Deploy beside Message 0.17.0, or do not deploy at all.

- **Long Claude Start prompts are durable direct Skill-tool prompts.** A
  startup text that Claude Code will represent as pasted content no longer
  fails composition at 800 UTF-16 units. It names every selected skill for
  the Skill tool, and the observer accepts the native wrapper only after its
  unwrapped text matches the persisted prompt SHA-256 and every selected
  skill has been confirmed in order. The native launch intent, transcript
  boundary, and one-shot prompt-delivery intent remain unchanged.
- **Pasted-content parsing is exact.** `<pasted_content` must end at `>` or
  whitespace; near tags such as `<pasted_contention>` and
  `<pasted_content-id>` cannot be normalized as a Claude wrapper.

# Flow 0.17.2

Gate only: no wire, storage or behavior change (meta-signal-flow 11.0.0).
Deploy beside Message 0.17.0, or do not deploy at all.

- **`tests::a_process_in_a_pane_is_found_by_its_own_marks_or_its_ancestors`
  is deterministic.** It spawned its marked sleeper as `sh -c "exec sleep
  30"`, waited for that shell's Herdr marks, and then read them again after
  the shell had `exec`ed. `/proc/<pid>/environ` reads back empty for the
  width of an `execve`, so `caller_pane()` intermittently found no marks and
  walked to an ancestry that has none in a Nix builder: `None`. The sleeper
  is now spawned directly, so the process whose marks were settled never
  execs again. `caller_pane()` itself was not at fault and is unchanged.
- **The Claude retract path has a fixture test.** `Retraction::Key("ctrl+c")`
  was covered only by a live witness. Two fixture tests now drive a Claude
  composer — `❯` and the non-breaking space it renders after the glyph —
  through `esc esc`: a restored letter is emptied by one `ctrl+c` and the
  HardAbrupt lands; a person's draft is left alone and the delivery is
  refused. Both are named Nix checks, as is the deflaked test.

# Flow 0.17.1

A non-breaking fix on the same wire (meta-signal-flow 11.0.0); deploy beside
Message 0.17.0.

- **A letter an interrupt puts back is taken out, and the HardAbrupt lands.**
  In the e167d8 sandbox (fms-9a3e2b, fms-d70a61), a HardAbrupt's `esc esc`
  was pressed before Claude Code's first response to the Soft letter just
  Presented. Claude cancelled that turn and put the letter back into the
  composer. With vim editing, the second `esc` also left the composer in
  NORMAL mode. The transcript holds the letter as submitted. Flow then
  refused the HardAbrupt as `ComposerOccupied`. Message parked it, and the
  restored letter held the pane against every later letter. After an
  interrupt, a composer holding text that opens with a letter head is now
  emptied: one `ctrl+c` for Claude (it works in either vim mode and is
  pressed only onto held text), and line by line for Codex. The HardAbrupt
  is then typed. A person's draft is never touched.
- **Presented only when the letter is seen leaving the composer.** Herdr's
  `agent prompt --wait` answers `agent_prompted` on any lifecycle change, and
  it sends the submitting CR 300 ms after the text. Every placed letter is
  now read out of the composer (twelve reads, 350 ms apart). If it stays,
  the submit key is pressed once, and the letter is graded Transported,
  since no reaction to it was witnessed. If it still stays, it is taken back
  with `ctrl+u` and `backspace` per line, which interrupt nothing. The
  Deliver is then refused `ComposerOccupied`, which Message parks and
  retries under the same DeliveryId. A letter that can be neither submitted
  nor taken back settles `Uncertain`. The pane lease is let go on every path.

# Flow 0.17.0

A breaking release on meta-signal-flow 11.0.0 (2ac045c) that clears three
faults the e167d8 sandbox suite found in 0.16.0. Deploy with Message 0.17.0
(481b579): an older Message cannot decode the new refusals.

- **Start witnesses the receipt of a Claude model that takes no effort.**
  Claude Code 2.1.280 records no `effort` (and `perTurnEffort: null`) for
  Claude Haiku 4.5. The receipt check demanded the requested effort on the
  row, so a seat that answered exactly `FLOW_LAUNCH_RECEIPT_V2` left Start
  `StartAmbiguous`, the promoter never settled it, and the brief continuation
  was never typed. A row that names no effort now passes; a row that names a
  different one is still refused.
- **HardAbrupt and Command.Interrupt press again while the agent works.**
  Claude ignores `esc esc` pressed as its turn begins; the letter then queued
  behind the running command. The interrupt keys are pressed up to three
  times, each given 3 s to show the agent leaving Working, and only while it
  is still seen Working.
- **A gone flow is refused by who ended it.** Deliver and Command to an Exited
  flow answered `FlowStopped`; they now answer `FlowExited`, and a Retired
  flow `FlowRetired`. Stopped stays Flow's own act.

# Flow 0.16.0

A breaking release on meta-signal-flow 10.0.0 that clears the three faults
found in 0.15.0 before it was deployed.

- **A Letter names its MessageId.** The pane text was
  `Soft.{ Flow.e167d8 Text.«…» }`, which told the recipient everything except
  which message it was reading, so it could not `message 'Acknowledge.…'` at
  all. `Letter` gains `MessageId` as its first position and the pane text is
  now `Soft.{ m-7f3a2c Flow.e167d8 Text.«…» }` — one bare token wider. Flow
  never interprets the id; Message mints it and Flow types it. Every consumer
  must repin: `meta_signal_flow::Letter` gained a field, and signal-message
  7.0.0 imports `MessageId` from it rather than declaring a second one.
- **Presented no longer depends on the recipient's agent name.** A delivery
  seen reacting was re-checked against a fresh Herdr snapshot through
  `current_route`, which re-reads the agent's `name` — a label Herdr omits for
  panes that were never named, among them every pane imported with
  `MetaBindExisting`. Those deliveries settled `Uncertain` however plainly the
  recipient reacted. The grade now rests on the observation itself: Herdr's
  own `agent_prompted` reply, after it waited for the reaction, naming the
  pane and terminal the route names. The name was never the evidence.
- **The meta-gate tests are correct in a build sandbox.** Two of them spawned a
  marked process and read its `/proc/<pid>/environ` at once. glibc's
  `posix_spawn` wakes the vfork parent from inside the child's `execve`, before
  the kernel has laid the new environment into the new address space, so for a
  few dozen microseconds the environ reads back *empty* — indistinguishable
  from a scrubbed one, which makes a flow read as the owner. On a loaded
  machine the parent was descheduled past that window and the tests passed
  under plain cargo; in the Nix sandbox they failed every time. Fixture peers
  now wait for their own marks before they are used as peers. The Nexus needs
  no such wait: its peers have already connected to it.

# Flow 0.15.0

A breaking release on signal-flow 7.0.0 and meta-signal-flow 9.0.0: Flow is
the only pane writer (stage S1 of flows/e167d8/reports/message-through-flow-design.md).

- **Ordinary `Send` is removed.** Nothing on the ordinary socket types into a
  pane. `flow 'Send.…'` no longer parses; use
  `flow-meta 'Deliver.{ <id> <flow> MiddleAbrupt.{ Owner Text.«…» } }'`.
  signal-flow 7.0.0 renumbers the variants after the removed ones, so every
  consumer (today: message) must repin before it talks to Flow 0.15.
- **`Deliver`, `Vet`, `Command`, `ResolvePeer`** on the meta socket; see the
  README. The pane lease, the body refusal and the tier preconditions apply
  to every write, including the brief continuation.
- **`Observe.Agent`** on the ordinary socket streams a flow's Herdr agent
  state (Herdr `events.subscribe`), ending on `Gone`.
- **The meta socket is gated.** A flow outside `MetaAspects` (default
  `[ Psyche ]`) is answered `MetaRefused.PeerNotAuthorized`; the owner and
  the configured Message Nexus executable are admitted. Field and Mind seats
  that call `flow-meta` today will be refused.
- `Configuration` gains the harness profiles (command sigils, interrupt and
  submit keys), `MetaAspects` and `MessageNexusPath`. They live in a new
  store record seeded with defaults, so a 0.14 store opens unchanged. Two
  more new tables hold settled deliveries and lease rows.

# Flow 0.14.0

A minor release on signal-flow 6.2.0 and meta-signal-flow 8.0.2: the ordinary
wire gains `Exited` and `Retired` flow lifecycles, the privileged wire gains
`Retire`, and the witnessed faults on the Start and List path are fixed
(flows/e167d8, with evidence from flows/88475f and Field Luna).

- A `LaunchSource.SourcePath` is accepted written absolute or relative. One
  rule holds for both: an absolute path is taken as written, a relative one
  under `FLOW_SOURCE_ROOT`, and a source is read exactly when the path it
  resolves to lies inside that root. Anything outside, by `..` or by symlink
  or by absolute spelling, is still `SourceOutsideRoot`. Start no longer
  refuses a profile whose source path is spelled the way
  `system_prompt_bundle_file` requires.
- Once a launch receipt is witnessed, Flow itself continues the seat into its
  brief. The receipt footer asks for the marker and nothing else, which is
  what makes it verifiable and also what ends the seat's first turn: the brief
  the same prompt carries used to sit there until a human sent a second
  prompt. Flow now types one line, "Launch receipt confirmed. Begin the brief
  in your first prompt now.", into the seat's bound pane as soon as the launch
  is Started (or Replaced, once the successor is routable). Receipt
  verification is untouched, and the first prompt is never re-sent. A
  continuation that cannot be typed is logged; the flow is Started either way.
- `List` reports each flow's true lifecycle. A listed flow that is still live
  is reconciled against Herdr: its bound pane present, the route is refreshed
  and the flow is reported `Active`; its bound pane gone, the flow is reported
  `Exited`, a new lifecycle for the seat whose pane went away without Flow
  closing it, with no route and no endpoint. Its row, origin and history stay.
  A Herdr that cannot be read changes nothing either way.
- **`List` writes nothing.** It is a query, and a query does not change what it
  is asked about. Reading the truth and recording it are separate: only a
  command that witnesses a pane's fate persists an ended lifecycle — `Stop` and
  a replacement's reap record `Stopped`, `Retire` records `Retired`, and a
  `Send` whose bound pane Herdr says is gone records `Exited` at the point the
  observation is made.
- **A pane going away never retires a flow.** An exit retains the flow's record
  and says only that the seat is no longer there; `Retired` comes from
  authority — the privileged `Retire` — and no observation ever produces it.
  The three ended states each name who ended the flow: Flow itself (`Stopped`),
  the seat (`Exited`), an owner (`Retired`). None is a deletion.
- `Send`, `ResolveRecipient`, `Stop` and `Replace` treat all three as gone:
  `FlowStopped`, `FlowUnavailable`, `AlreadyStopped` and `PredecessorStopped`.
- `Retire` is new on the privileged contract: one `FlowId`, answered with
  `FlowRetired` carrying the whole row, or `RetireRejected` naming
  `UnknownFlow`, `AlreadyGone` or `StoreRefused`. It is how a seat Flow lost —
  retired elsewhere, or gone without Flow closing it — leaves Flow's receiving
  without its row, origin or history being dropped, and without pretending
  Flow stopped it. Flow had no such verb at all, which is why d8df70 and
  e51411 stayed listed Pending after messenger-clj had retired them
  (flows/88475f, Field Luna's audit).
- A Pending flow becomes Active when it is witnessed live, which is now a
  Presented Send *or* List finding its bound pane present in Herdr. Only a
  Presented Send promoted one before, so a seat bound through
  `MetaBindExisting` or started before Flow Nexus stayed Pending for as long
  as it lived: of fifteen listed flows only four read Active while every Mind
  and Field seat was running. The Send path itself is unchanged — it still
  promotes only on Presented.
- A plain `Start` answers `Started` for a launch that succeeds. It used to
  answer `StartAmbiguous` the instant the first prompt was submitted, leaving
  0.12.2's watcher to promote it later, so every caller of a working launch
  had to handle a non-failure. The ambiguity is not intrinsic — the Nexus is
  already watching the seat's transcript — so Start waits for the launch to
  settle and answers the settled outcome. It waits on the settlement, never on
  a timer; the dispatch gate is released throughout, so the promoter and every
  other query run meanwhile. A seat that never answers at all still reaches
  the bound (three minutes) and is answered `StartAmbiguous`, which the
  watcher and `Observe.Launch` handle as before.

# Flow 0.12.2

A patch: no wire or contract change. A binding of a flow Flow already holds
can give that flow its role.

- `MetaBindExisting` of a FlowId already in the store is no longer refused
  outright. When the stored flow is that binding (not Stopped; the same native
  thread and harness; a route on the same Herdr session, pane and terminal,
  whatever the agent is now named), the binding's role is recorded if the flow
  has none. Nothing else is written: lifecycle, endpoint, route and origin stay
  as stored, and a repeat changes nothing. The reply is
  `Bound.{ <flow> RegisteredUnconfirmed }`, the only bound form the meta
  contract has; for a flow that was already Active it confirms nothing new.
  This lets a roleless registered flow such as 5f38bc (meta `RegisterFlow`)
  take a role without disturbing its binding.
- Any other binding of a held FlowId, or a role different from one already
  recorded, is still refused as `DuplicateFlowId` and writes nothing.
- Stated, with fixtures, not changed: an imported Codex flow is routed through
  its Herdr pane alone. `MetaBindExisting` stores its Codex endpoint as
  `Unavailable`; nothing on the ResolveRecipient or Send path consults the
  endpoint or the Codex runtime configuration. ResolveRecipient reports the
  Herdr route and the endpoint as separate facts, Send types into the pane when
  the route is Available, and a Presented Send promotes Pending to Active with
  the endpoint left `Unavailable`.

# Flow 0.12.1

A patch: no wire or contract change. Opening the store no longer depends on
every launch-attempt row reading in the current shape.

- Each `flow_nexus_launch_attempts` row is read by itself when the store
  opens. A row that does not read in the current shape is moved aside whole
  (stored key, original archive bytes, the shape it was found to have) into the
  new `flow_nexus_quarantined_launch_attempts` table, in one commit with its
  retraction. Nothing is dropped and opening never fails on such a row.
- A row archived before signal-flow 3.0.0 added `SystemPromptBundleFile`
  (Flow 0.6 and earlier) is carried forward into the current shape with an
  empty `SystemPromptBundleFile` and logged as
  `LaunchAttemptMigrated.{ <launch-request> BeforeSystemPromptBundle }`. A carry
  interrupted after the move aside completes at the next open.
- A row no known shape reads stays only in quarantine and is logged as
  `LaunchAttemptQuarantined.{ <launch-request> «<decode error>» }`.
- With every row readable, role adoption reads the launch profiles again: a
  flow bound by a launch takes its role from that launch's profile. On a copy
  of the live store (2026-09-25) the one earlier row
  (`flow06-luna6-20260924-2305`, a Flow 0.6 acceptance launch) is migrated,
  88475f resolves `CallerResolved.{ 88475f Psyche Medium claude-opus-5-5 }`,
  and the ambiguous-launch scan reads again. 5f38bc stays without a role: it
  was registered through the meta `RegisterFlow` and no launch in the store
  bound it.
- The rows that failed were never a 0.10 → 0.11 change: signal-flow 4.0.1 and
  5.x archive `LaunchAttempt` identically, and 0.10.7 logs the same decode
  failure on the live store.

# Flow 0.12.0

An additive wire change through signal-flow 5.1.0 (74a47ed) and
meta-signal-flow 6.0.4 (fbfe897), and a new store table: Flow knows the caller.

- `ResolveCaller.Option<FlowId>` answers `CallerResolved.{ FlowId FlowAspect
  PowerLevel ModelName }`, or `CallerResolutionRejected` with `CallerUnknown`
  or `CallerMismatch.Caller`. The caller is the peer process of the ordinary
  connection (`SO_PEERCRED`), never a field of the request; its Herdr pane is
  read from `HERDR_SESSION` and `HERDR_PANE_ID` in its `/proc` environment,
  or its nearest ancestor's. That pane must hold exactly one routable flow
  whose binding the live snapshot still shows. The optional FlowId is the
  caller's claim; a different one is `CallerMismatch`, carrying the true
  Caller.
- The store keeps each flow's role in a new `flow_nexus_roles` table, written
  by MetaBindExisting (from the binding's aspect, power and model) and by
  Start (from the launch profile). A flow registered through the meta
  `RegisterFlow` has no role and resolves `CallerUnknown`.
- On open, a store written before roles adopts them: from the launch profile
  of the launch that bound the flow, else from the `<aspect>:<power>:<model>`
  flow type MetaBindExisting wrote. The live Pending flows bound by
  MetaBindExisting therefore resolve without rebinding. The live store's
  launch attempts do not decode under the current contract (read on a copy,
  2026-09-25), so adoption reads the flow types alone there; the two flows
  launched by Start (5f38bc, 88475f) keep no role and resolve
  `CallerUnknown` until they are bound again.
- `flow 'ResolveCaller.None'` run inside a bound pane names that pane's flow.
  Send does not use it yet.

# Flow 0.11.0

A wire change through signal-flow 5.0.0 (cf3648f) and meta-signal-flow 6.0.3
(5926ae7): Send's grades are exact, and no marker is typed.

- `SendRejected` always means nothing was typed. `DeliveryRefused` is
  replaced by `NotDelivered`: Herdr refused before any input reached the pane
  (`agent_blocked`, `agent_not_found`, `agent_not_ready`,
  `agent_target_ambiguous`, `empty_agent_prompt`, `agent_prompt_failed`), or
  the prompt could not be spawned.
- `Sent.Uncertain` is new: the input may have been typed but its reaction was
  not observed (a stalled or timed-out wait, a reply naming another pane, or
  any unrecognised failure). It is answered once and never retried.
- `Sent.Presented` now means Herdr's `agent prompt --wait` saw the settled
  (idle or done) recipient react on the exact pane. The receipt is
  `{ FlowId HerdrPaneId PresentationObservedUnixMilliseconds }`; the marker
  and the pane read are gone.
- `Sent.Accepted` answers a prompt queued to a working agent.
- No presentation marker is appended to any prompt: the pane text is
  the `BareInput` byte for byte. A Pending flow becomes Active only on a
  Presented Send. A Send to a working Pending flow is Accepted and leaves it
  Pending, where 0.10.x refused it.
- A Send to a settled Active flow now waits up to five seconds for the
  reaction and answers Presented instead of Accepted.

# Flow 0.10.7

A patch release with no wire or storage change. Three faults of the first
real Claude Start (successor 88475f, launched through 0.10.5):

- A receipt that arrives after `StartAmbiguous` now promotes the launch with
  no subscriber and no second Start. The Nexus runs its own watch over every
  ambiguous launch (on startup too, so a launch left ambiguous by an older
  Nexus is picked up): each launch's transcript is watched, and each change
  re-observes the receipt. It waits on announced changes, never on a timer.
- The Claude receipt observer stops checking once the first turn and every
  selected skill are confirmed. An instruction that loads further skills
  through the Skill tool (88475f loaded thirteen), a harness notice, or plain
  work before the receipt no longer refuses it as "Skill invocation order
  differs from intent". An `isMeta` user row with plain text (the rename
  reminder) is never read as typed input.
- A Herdr route is keyed on the session, pane id and terminal id. The agent
  name is re-read from the snapshot (ResolveRecipient, Send and Stop report
  the current one) and never matched, so a flow that renames its agent
  (88475f: `claude-86b6e54c…` to `psyche-opus-88475f`) stays routable. The
  receipt observer's `agent get` targets the pane id for the same reason.
- Claude's argv no longer carries `--dangerously-skip-permissions` from Flow:
  the installed `claude` wrapper already execs `.claude-wrapped
  --dangerously-skip-permissions "$@"`, and the pane showed it twice. The
  launch's mode is still set by `--settings
  '{"permissions":{"defaultMode":"bypassPermissions"}}'`. A host whose
  `claude` does not add the flag runs in that settings mode without it.

# Flow 0.10.6

A patch release with no wire, storage or argv-shape change. The Herdr route
rule changes:

- A bound agent (name, pane, terminal and harness matching the binding, as
  before) is routable when its Herdr `agent_status` is `idle`, `done` or
  `working`, and presentable (a Send that waits for its marker) when it is
  `idle` or `done`. Herdr 0.8.2 reports a harness at rest after a turn as
  `done`; Flow now treats it exactly as `idle`.
- `interactive_ready` gates the route only when Herdr reports it: an absent
  (or null) flag permits, `true` permits, any other value refuses. Herdr 0.8.2
  omits the flag for every rested Codex pane observed and for some Claude
  panes, so 0.10.5 resolved every such Codex binding `Unavailable`.
- A binding whose agent is missing from the roster, or whose status is
  anything else (`waiting`, …), stays `Unavailable`. Launch-time readiness
  checks for new panes are unchanged.

# Flow 0.10.5

A patch release with no wire, storage or argv-shape change.

- Codex's `# Flow launch` record no longer repeats `Predecessor:` and
  `Remembered flows:`; the bundle text's trailing section, which opens the
  same block, is their one home.
- A per-launch bundle copy is removed when its launch is refused and the
  outcome is stored, or when the Flow the launch bound is stopped (`Stop`, or
  the reap of a `Replace`). A Started Flow keeps its copy while it runs.
- The launch request short form grows from eight to sixteen hex digits of the
  SHA-256, so the remote-control name is `flow-<16 hex>` and the copy is
  `launch-<16 hex>.md`. Eight digits already collided (`launch-4646` and
  `launch-72333`). Copies written by 0.10.4 under eight-digit names are not
  pruned; remove them by hand from `~/.local/state/flow/launch-bundles/`.

# Flow 0.10.4

A patch release with no wire, storage or argv-shape change. A launch's
predecessor and remembered flows move into the system-prompt bundle, which is
per launch. At Start the Nexus writes each Claude launch its own copy of the
caller's bundle under `~/.local/state/flow/launch-bundles/launch-<short>.md`
(the caller's bytes unchanged, then, when set, a blank line and
`Predecessor: <flow-id>` and `Remembered: <ids>`), passes that copy as
`--system-prompt-file`, and names it in the one-line prompt. Codex receives
the same lines at the end of the bundle text in its first block. The caller's
bundle is never edited. A copy that cannot be written refuses Start as
`CompositionRefused`.

# Flow 0.10.3

A patch release with no wire or storage change. `Replace` tells an unreadable
Herdr from an absent pane. A failed or roster-less snapshot of the
predecessor's session, or its pane ID shown under another binding, refuses the
reap as `ReapRefused.RouteUnavailable` (retryable, nothing closed, successor
held); only a readable snapshot without the pane counts as reaped. 0.10.1
counted a failed snapshot as reaped and could leave the old pane open.

# Flow 0.10.2

The Claude first prompt becomes one line; no wire, storage or argv change.

- A Claude first prompt is one line of at most 800 characters with no line
  break: up to five stacked `/name` commands in profile order, then one
  sentence naming the system-prompt bundle to read, any skills past the fifth
  for the Skill tool, the goal and any source paths, then the receipt request.
  The multi-line `# Flow launch` block is gone from Claude's prompt; it stays
  for Codex. Claude Code wraps a longer line, or four or more lines, as pasted
  content, and a wrapped block expands no command.
- A profile whose Claude line would break or pass 800 characters is refused
  at composition (`ClaudeFirstLineBroken`, `ClaudeFirstLineTooLong`), which
  Start answers as `CompositionRefused`.
- The observer refuses a Claude first turn that arrived as pasted content or
  as plain text with no stacked command loaded. A 0.10.1 journaled Claude
  attempt no longer matches the observer's footer; let it settle before
  upgrading.

# Flow 0.10.1

A patch release with no wire or storage change. `Replace` now treats a
predecessor whose pane is already gone from Herdr as already reaped: the
predecessor is recorded `Stopped`, `Replaced` is recorded, and the successor
routes. `ReapRefused` remains for a close that fails on a pane that exists; a
request refused as `ReapRefused.RouteUnavailable` earlier settles as
`Replaced` when it is sent again. `signal-flow` is pinned at 4.0.1 and
`meta-signal-flow` at 6.0.2, both regenerated on ethos-zero 13.0.0 with the
wire unchanged.

# Flow 0.10.0

The Claude launch shape changes; no wire or storage change.

- A Claude first prompt stacks up to five `/name` commands at its head, in the
  launch profile's skill order, and names any skill beyond the fifth for the
  Skill tool. Claude Code loads at most five stacked commands and passes the
  rest as argument text. The observer accepts up to five command records,
  each with its expansion and the same argument, before the body. A 0.9
  journaled Claude attempt with more than one skill no longer matches the
  observer's reconstruction; let it settle before upgrading.
- Start sets the canonical native title `<Aspect>.{ <Model> <FlowId> }`
  and the Herdr pane label after the claim and reads both back before any
  prompt. The model display name comes from a fixed copy of the workspace
  model-display map; an unmapped model refuses the Start (`BindingRefused`).
- The Claude pane drops inherited `CLAUDE_JOB_DIR`, `CLAUDE_CODE_SESSION_ID`
  and `CLAUDE_CODE_SESSION_KIND` besides `CLAUDE_CODE_CHILD_SESSION`.
- Claude starts with `--settings '{"permissions":{"defaultMode":"bypassPermissions"}}'`,
  which suppresses the "make auto mode your default permission mode" offer.

# Flow 0.9.0

Flow 0.9.0 speaks `signal-flow` 4.0.0 and `meta-signal-flow` 6.0.0. Both wires
change: upgrade `flow`, `flow-meta`, and `flow-nexus` from one package closure.

- `Replace` launches a successor with its predecessor named. The predecessor
  is recorded `Stopped` and its pane closed before the successor is routable.
- `LaunchStatus` answers a launch request's outcome or its pending phase.
- `Observe.Launch` streams one `LaunchPending` frame per phase change and ends
  with the outcome. The `flow` CLI prints each frame until the Nexus closes.
- `ResolveRecipient` now refuses a `Stopped` flow with `FlowUnavailable`.
- Meta `Configure` carries the source root and both Codex endpoints, and
  `flow-meta` takes it as one inline datom (`flow-meta 'Configure.{ … }'`);
  the two-argument `configure` word command is gone. The `FLOW_SOURCE_ROOT`
  and `FLOW_CODEX_*` deployment overrides still apply at start.

Storage: two new tables (launch outcomes, replacements) are created on open.
The stored socket record keeps its former archive, so an existing store opens
unchanged. A launch settled before 0.9.0 has no stored outcome; its
`LaunchStatus` answers `LaunchPending` with its last phase.

# Flow 0.8.1

A Codex main Flow now receives its system-prompt bundle's text at the top of
its first block, above the `$name` skill lines, in place of the line
`System prompt: read <bundle>`. Codex keeps its stock base instructions, and
native Codex descendants never see the block. The bundle must be non-empty
UTF-8 for a Codex launch.

The Claude remote-control name is now unique per Flow: `flow-` and the first
eight hex digits of the SHA-256 of the launch request ID, instead of the role.
No wire or storage change; a 0.8.0 journaled attempt keeps its stored prompt
digest and is promoted as before.

# Flow 0.8.0

A fresh Flow now receives one prompt. The native harness starts with no
positional startup block; the composed first prompt carries the native skill
invocation (Claude `/name` at its head, Codex `$name` lines beside the typed
skill inputs) and then the body.

The composed prompt carries no launch request ID, hash, or inlined source
text. The receipt line is now `FLOW_LAUNCH_RECEIPT_V2`, with no fields. A
launch attempt journaled by 0.7.x asked for the old receipt line and cannot be
promoted by 0.8.0; resolve or discard such attempts before upgrading. The
Claude remote-control name is now the role, such as `flow-field-high`, instead
of `flow-<launch request ID>`.

# Flow 0.4.0

Flow 0.4.0 adds the privileged `MetaBindExisting` request from
`meta-signal-flow` 4.0.0 while retaining the deployed ordinary
`signal-flow` 2.0.0 contract.

The privileged wire is not archive-compatible with Flow 0.3.0. Upgrade the
`flow`, `flow-meta`, and `flow-nexus` binaries from one package closure. Do not
mix an older meta client with the 0.4.0 server.

This release intentionally has no migration for pre-live Flow rows. Before the
first bootstrap, the authorized executor removes the explicitly selected old
Flow stores and starts Flow 0.4.0 with a fresh store. A privileged caller then
submits one verified `FlowContainer` and its ordered vector of existing typed
flows. Accepted bindings enter the ordinary v2 store as `Pending`; the meta
reply reports `RegisteredUnconfirmed`. No native receipt is inferred, and no
binding becomes `Active` through this request.

The first bootstrap may be assembled by hand. A collector/import tool is a
later change and is not part of this release.
