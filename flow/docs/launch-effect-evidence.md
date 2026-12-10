# Launch effect evidence

The launch request, its durable native intent, and its recorded pane identity
are separate from the native seat. After durable native intent, a terminal
refusal does not by itself release `Down.Starting` or let a failed
replacement's original queue settle. Recovery requires affirmative proof
before handing back custody:

- `LaunchNoPaneRecord` proves Open never issued workspace creation. It names
  the exact request, native intent, and expected Start or Replace refusal.
  No pane is invented or closed. Boot, Resume and Release can settle the
  recorded refusal under exact launch ownership without repeating Open.
- `NativeAbsence` proves no Claude Agent.Start or no Codex thread creation
  where a pane was already recorded. Its separate pane step requires the
  exact Bare pane to be closed and read back gone, or positive absence in
  a complete Herdr v0.9.5 inventory (protocol 22). Both reads require all
  five inventory arrays. The workspace, tab, pane and layout rows must
  agree on membership and counts, and global focus must agree with the
  active workspace, tab and its local focus. Layout focus is local even
  when Herdr has no globally focused workspace. A target found in focus
  or a layout cannot be absent, and a present Bare pane needs a matching
  layout leaf. Both reads also reject contradictory envelopes, incomplete
  PaneInfo/AgentInfo identities, and disagreeing terminal or native
  evidence. An agent or native session on the target pane defeats Bare
  even if the agent list omits it.
  Duplicate JSON member detection applies to Herdr CLI stdout. The pinned
  CLI decodes and reserializes replies from the typed producer before Flow
  reads them; this is not a check of the original server wire.
  Only certified pane absence can settle the original refusal. Missing
  Binding or opened-thread rows do not prove native absence.
- Before invoking Claude's claim helper, Reserve records the exact request,
  absolute flows root and native session. A successful claim stores its alias
  and hook lane together. Recovery of a lost helper reply requires one
  canonical marker for that session under the recorded root, rechecked
  under the alias lock. No marker or ambiguous inventory leaves custody
  fenced; only a typed process-spawn failure proves the helper never ran.
- A historical Reserved attempt may prove Open was never issued, but its
  original refusal cannot settle until the claim is accounted for. Under the
  alias lock, the lane and alias owner are retracted in the same commit that
  records the return in progress. After marker removal a request-only commit
  finishes the return. If that last commit is interrupted, an absent or
  rebound marker can finish the staged request without touching the new
  owner. Only then can the exact refusal and its permit settle and Down
  custody return. A newly parked or ordered launch has positive Memory
  provenance before its permit can execute. An old permitted Reserved
  row without that provenance does not prove the helper never ran: it is
  fenced, even when no claim or owner row survived. Recovery does not
  re-claim or replay Open.
- Superseding or forgetting a positively untouched current order retires
  its exact launch proof, permit and matching owed successor together.
  After predecessor loss, a plain Reserved attempt with the same positive
  proof settles as `StartRequired` in that commit. Its attempt remains as
  history; an actual Held disposition or ambiguous legacy or begun custody
  does not become an untouched reservation. No other request's successor
  is retracted. Recovery takes the address admission and exact launch-effect
  lease before retiring. Address-scoped Release.Start applies the same
  checks for that address, without starting an abandoned order. It can
  settle an exact predecessor whose durable seat is Ended even if the
  metaflow still reads Awake. At release-local seat normalization it
  evaluates the captured order under the seat transition lock and
  commits eligible retirement with the exact Ended seat's normalization.
  Missing or unreadable evidence does not establish an end.
  The fenced owed decision also reconciles its matching order when the
  exact seat is Ended or already Asleep as that predecessor. Retirement
  leaves its successor obligation until the proved-down queue is rejected.
  At Reserve, Park and Claude Begin, an ordered request needs the exact
  order, proof, permit and running predecessor. Intent checks the
  predecessor again, including after a Claude claim begins. Persisted
  provenance also identifies ordered replays without an in-memory
  order. The checks and durable writes share dispatch and the seat
  transition lock; neither is held over the external claim or native Open.

| Boundary and source | Result | Evidence and custody |
| --- | --- | --- |
| Both, `launching.rs::launch_reserved`, authorization / recording native intent | Affirmative pre-native state | No Open or Spawn was issued. For Claude, the original request stays pending until its exact reservation return is durable. |
| Both, `herdr/launch.rs::open_launch_pane`, before workspace-create process starts | Invalid/non-UTF-8 root, or OS process spawn failure | **Definite unissued Open.** Persist no-pane proof after durable intent, then settle its exact refusal. Failure to persist the plan leaves the launch pending. Completed proof can release exact Down or failed-Refresh custody without a pane. |
| Both, same workspace-create after process spawn | Non-success, lost/unreadable reply, or missing/empty workspace, pane, or terminal ID | A workspace or pane may exist. No no-pane proof, guessed identity, or retry; fresh inventory without that identity cannot prove creation did not happen. |
| Both, `launching.rs::launch_reserved`, after Open returns an exact identity but before Spawn | Pane record or start-request write refused | This invocation did not issue Spawn, but Open was issued. An unrecorded exact reply does not authorize closing a guessed pane or prove no pane was created. A refused start-request write is not affirmative no-pane evidence or a reason to reissue the launch. |
| Claude, `herdr/launch.rs::spawn_native_harness`, identity checks | Pane mismatches launch, missing reserved identity, or invalid FlowId in title | Refusal stays fenced: conflicting/inexact identity is not a cleanup authority. Label display failure is nonterminal. |
| Claude, same, environment setup, system-prompt FD, final local argv | Environment command/marker refusal (including lost environment response), local FD create/write/hold failure, or local command refusal | Affirmative no Claude submission. Environment setup runs only the fixed unset/export/marker shell and its readback, not Agent.Start. The exact separately recorded pane must still be proved gone. |
| Claude, `emission.rs::Emittable<HerdrCli>` and `herdr/launch.rs::run_agent_start` | Actual Herdr command process spawn fails | Affirmative no Agent.Start submission. Post-spawn pipe/wait errors, process error replies, malformed success, timeout or cancellation are not affirmative. |
| Claude, after Agent.Start / Bind / registration / Ack / title / submit / receipt / confirm | Success or an unsuccessful/ambiguous observation or store commit | A native session may exist. Trust exact established binding/lifecycle only; never manufacture no-session proof from a declined Bind or terminal refusal. |
| Codex, `performing.rs` adapter selection and `codex.rs::open_thread_with_progress` before probe or thread/start | Adapter/root/preflight refusal; connection setup failure before dispatch | Affirmative no thread only while neither the ephemeral probe nor durable open could have started one. |
| Codex, `codex.rs::probe_send_tool_with_progress` | Exact, correlated experimental dynamic-tool gate | The expected pre-dispatch denial lets the probe advance to connection setup for the next stage. Probe transport, arbitrary refused response, or an executed probe even with best-effort archive do not yield no-thread proof. |
| Codex, actual `thread/start` exchange | Exact, correlated experimental dynamic-tool gate | Only the typed `-32600` denial with the documented gate message is affirmative. Reject contradictory result/error envelopes, malformed or uncorrelated replies, and lookalike messages. A well-formed `-32601` is also not proof: Codex can map an unsupported operation during thread creation to this code. Other RPC errors, disconnect, missing thread ID or malformed success, and rejected readback before durable mapping are not no-thread proof. |
| Codex, opened thread mapped to exact launch | Naming/readback/archive, attach, Bind/record Binding, or later registration/prompt/confirmation fails | The existing exact thread and pane cleanup owns the effects; it must not be replaced by absence proof. If the thread opened but the mapping was not stored, custody remains unresolved. |

## Offline witnesses

- The pre-Intent Claude fixtures simulate an Intent-write refusal combined
  with a release error, and crashes after Reserve, after the helper but
  before its Memory hold, and after marker removal but before finishing the
  return. Recovery retains the old request, spares competing aliases, and
  only a separate explicit Start can issue Open.
- `unspawned_herdr_create_gives_back_exact_down_start_custody` and
  `root_disappearing_after_reserve_proves_no_workspace_was_created` stop Open
  after Reserve and durable intent, without a pane. Exact refusal and proof
  survive reopen, Resume and Release do not launch, and only a separately
  explicit Start opens a workspace. The reservation fixture also checks that
  the unspent Claude identity is given back.
- `herdr_create_with_missing_terminal_keeps_unknown_workspace_effect_fenced`,
  `unreadable_herdr_create_reply_keeps_unknown_workspace_effect_fenced`, and
  `unrecorded_herdr_pane_keeps_known_workspace_effect_fenced` actually run
  workspace creation. In the last case Herdr returns the exact identity, but
  its store write is refused. The original owner stays fenced even if a later
  inventory is empty. Neither replay nor recovery creates another workspace
  or issues a guessed close.
- The environment-readiness and system-prompt memfd refusal fixtures
  establish no Agent.Start submission, then require independent exact pane
  proof before a fresh Start. The unreadable Agent.Start reply fixture
  instead records actual fake submission and stays fenced.
- The Codex initialization refusal and exact correlated thread/start gate
  fixtures prove no thread, separately from their pane proof. Contradictory,
  malformed, uncorrelated, and lookalike replies stay fenced on both the
  ephemeral probe and the durable thread/start; so does a well-formed method-not-found.
  Generic RPC refusal and disconnect after dispatch do not prove absence.
  The exact opened-thread fixtures retain archive and pane custody as a
  separate path.
- Historical failed-Refresh fixtures retain the original ordinary and tool
  Send IDs and settle those same IDs only on completed exact proof, never by
  inventing a pane. A terminal refusal alone leaves both entries queued.

These are deterministic local-adapter/store witnesses, not provider
reproductions or populated-incumbent rehearsals.
