# 0.147.0: an effort is the harness's spelling; the remembering depth is configuration

`Effort` is `[ Default Native.String ]`: a level as the harness spells it,
passed to the harness as written and judged by it alone. The per-model
level enums (`FableEffort` … `TerraEffort`) are gone, and so is every
answer that rested on them: the input `InspectModelEffort`, its output
`ModelEffortInspected`, `ModelEffortRange`, and the refusals
`EffortModelMismatch` and `UndeclaredModelRange`. Flow holds no list of
levels and no model id in code: `Models` is the one list of native ids, and
a model's effort, or a permaflow's, is whatever spelling was declared.
Rewrite every typed effort in a declaration as its spelling: `Opus.ExtraHigh`
becomes `Native.xhigh`, and Low, Medium, High, ExtraHigh, Max and Ultra are
`low`, `medium`, `high`, `xhigh`, `max` and `ultra`.

`ConfigurationChange` appends `RememberingDepth`, how many of its
permaflow's last flows a refresh's successor remembers, one value that
replaces the committed one. `ConfigurationSnapshot` appends
`ConfiguredRememberingDepth.RememberingDepth` after
`ConfiguredFlowMcpServerName`, and `ConfigureRefusal` appends
`RememberingDepthRefused`, for a depth below 0. A new Memory holds 1 until
one is declared. Two variants left the middle of `ConfigureRefusal` and two
the inputs and outputs, so later ordinals move. The Ethos text changes, so
the greeting digest does: use matched callers.

```datom
Configure.ModelEffort.{ Sol Native.xhigh }
Configure.Amend.{ { Code flowNexus } Effort.Native.high }
Configure.RememberingDepth.1
Configured.RememberingDepth.1
```

# 0.146.0 — the Signal 13 train

The lists of added roles and domains take the codec's `CamelId`. A fixed
capital is refused as input, before configuration runs; the old
`VariantFixed` answer is therefore gone. Minted words in faculty values
use the same lowercase spelling as the ordinary contract. Rebuild the
meta client with the new contract.

## 0.145.0: the Curriculum answer limit and the name of Flow's own MCP server are configuration

`ConfigurationChange` appends `CurriculumAnswerLimit.ByteBound`, the length,
in bytes, past which one Curriculum answer frame is refused, and
`FlowMcpServerName.McpServerName`, the name Flow's own MCP server stands
under in a thread's MCP configuration, each one value that replaces the
committed one; `ByteBound.Integer` is new. The `ConfigurationSnapshot`
appends `ConfiguredCurriculumAnswerLimit.ByteBound` and
`ConfiguredFlowMcpServerName.McpServerName` after
`ConfiguredCodexAppServerTimeout`, and `ConfigureRefusal` appends
`CurriculumAnswerLimitRefused`, for a limit below 1, and
`FlowMcpServerNameRefused.FlowMcpServerNameFault`, with
`FlowMcpServerNameFault.[ Empty HeldByFurtherServer ]`: an empty name, or one
a configured further MCP server holds. `McpServerFault.NameIsFlows` now names
the name Flow's own server stands under as configured when the further server
is declared. A new Memory holds 67108864 bytes and `flow` until one is
declared. Each is added at the end of its type, so no earlier ordinal moves.
The Ethos text changes, so the greeting digest does: use matched callers.

```datom
Configure.CurriculumAnswerLimit.134217728
Configured.FlowMcpServerName.flowNexus
ConfigureRefused.FlowMcpServerNameRefused.HeldByFurtherServer
```

## 0.144.0: a Codex restart's resumes and poll and the app-server timeout are configuration

`ConfigurationChange` appends `CodexColdResumes.ResumeBound`, the times a
restart resumes a Codex thread cold before its configuration is called
unapplied, `CodexChildPoll.Duration`, how often the app-server's children are
read while the resumed thread's servers start, and
`CodexAppServerTimeout.Duration`, how long one exchange with a Codex
app-server is waited on, each one value that replaces the committed one;
`ResumeBound.Integer` is new. The `ConfigurationSnapshot` appends
`ConfiguredCodexColdResumes.ResumeBound`, `ConfiguredCodexChildPoll.Duration`
and `ConfiguredCodexAppServerTimeout.Duration` after
`ConfiguredMcpServers`, and `ConfigureRefusal` appends
`CodexColdResumesRefused`, `CodexChildPollRefused` and
`CodexAppServerTimeoutRefused`, each for a value below 1. A new Memory holds
3 resumes, 100 milliseconds and 10000 milliseconds until one is declared.
Each is added at the end of its type, so no earlier ordinal moves. The Ethos
text changes, so the greeting digest does: use matched callers.

```datom
Configure.CodexAppServerTimeout.20000
Configured.CodexColdResumes.5
ConfigureRefused.CodexChildPollRefused
```

## 0.143.0: further MCP servers are configuration

Every thread can be given further MCP servers beside Flow's own. Appended
only: no variant, field or type is removed or moved.

- `McpServer.{ McpServerName McpServerCommand McpServerArguments
  McpServerEnvironment }`: the server's name, the key it stands under in a
  thread's MCP configuration; its command, an absolute path; its arguments,
  in order; and the names of the environment variables it is given from the
  thread's environment, which Codex forwards (`env_vars`) and Claude, which
  gives a server its whole environment, does not read. Each field is its own
  type: `McpServerName.String`, `McpServerCommand.String`,
  `McpServerArguments.⟦ String ⟧`, `McpServerEnvironment.⟦ String ⟧`.
- `ConfigurationChange` appends `McpServer`, one server whole, added or
  replaced under its name; `Removal` appends `McpServer.McpServerName`.
- `ConfigureRefusal` appends `McpServerRefused.McpServerFault`, with
  `McpServerFault.[ CommandNotAbsolute NameIsFlows ]`: a command that is not
  an absolute path, or the name Flow's own server has (`flow`).
- `ConfigurationSnapshot` appends `ConfiguredMcpServers.⟦ McpServer ⟧`, in
  the order of their names, empty until one is configured: a snapshot's text
  gains a final vector.

The contract's text changes, so its greeting changes, and with it the tagged
meta entrance's, which fingerprints this text: use matched callers (flow-meta
and flow-meta-mcp). The ordinary contract is unchanged.

## 0.142.0: the faculty name replaces the address

A flow is reached by its faculty name, `{ Role Domain }`, alone. The
three-field Address `{ Aspect Topic Model }` and `Target` are gone from this
contract, and a `Faculty` stands wherever either stood. The contract nests
signal-flow 0.92.0 and flow-ethos 0.61.0, so the greeting changes: use matched
callers. The Nexus greets this contract alone; no earlier contract is kept.

- Every input, output, refusal and record that held an Address holds a
  `Faculty`: `ReadQueueDeliveries`, `Debug`, `Inspect`, `Rebind`, `Withdraw`,
  `Renew`, `Unlock`, `HoldPermaflow`, `ReleasePermaflow`, `ForceAssign`,
  `Register`, `RegisterVisitor`, `Rebound`, `Unlocked`, `PermaflowHeld`,
  `PermaflowReleased`, `QueueDeliveriesRead`, `QueueDeliveryResolved`,
  `QueueDeliveryAbandoned`, `ForceAssigned.Vacated`, `ParkedLaunchRelease`,
  `ParkedLaunchReleaseRejected`, `CallerOnlyIdentity`, `ConfigureHarnessFlags`,
  `HeartbeatRecipients`, `Investigation`, `MetaBindExisting`, `RestartRecord`,
  `LegacyArchiveEntry`, `SendOutcomeRecord`, `VisibleMetaflow`,
  `VisibleLegacyArchiveEntry`, `DebugSnapshot` and the configuration snapshot's
  investigation.
- `ConfigureMetaflow.{ Faculty Model ... }`: the `Model` stands where the
  Address stood, and the faculty is held once.
- `Rename.{ Faculty Faculty }`, `NextModel.{ Faculty Model }` and
  `NextCodexServer.{ Faculty Option<CodexServer> }` take a faculty in place of
  a `Target`.
- `FlowBinding` holds a `Faculty` in place of its `Aspect`; `ConfigureNexus`
  and `NexusRuntimeSettings` hold `MetaFaculties` in place of `MetaAspects`.
- `DeclaredNameDiffers` loses its Address.
- Renamed: `Refused.UnknownAddress` to `UnknownFaculty`;
  `ReadQueueDeliveriesRejected`, `RebindRejected`, `WithdrawRejected` and
  `ForceAssignRejected` likewise; `ConfigureRefusal.UnknownFaculty` carries a
  `Faculty`; `ProtectedAddresses` to `ProtectedFaculties`;
  `ConfiguredProtectedAddresses` to `ConfiguredProtectedFaculties`;
  `FlowBindingRefusalReason.AddressOwnerLive` and `AddressOwnerUnknown` to
  `FacultyOwnerLive` and `FacultyOwnerUnknown`.
- Where a faculty-named twin already stood, the address variant is removed
  and the twin takes its place: `DeliverAtAddress` (use `Deliver.Faculty`),
  `DeliveredAtAddress`, `PermaflowAtAddress` in `ConfigurationChange` and in
  `Removal` (use `Permaflow`), `AmendAtAddress` (use `Amend`), and
  `UnknownPermaflowAtAddress` (use `UnknownPermaflow`). (Corrected in 0.143.0:
  this entry first named them as renamed with the suffix `Faculty`.)
- signal-flow 0.92.0 no longer has `VisibleSender` or `VisibleNativeInput`.
  `Letter` and the legacy queue evidence carry the library's `MessageSender`
  (`{ Design System }`, `Flow`, `Unbound` or `Unknown`; the former
  `Notification` is `Flow`). `VisibleNativeInput` is this contract's own:
  `[ HardAbrupt.Reading MiddleAbrupt.Reading Soft.Reading ]`.
- Removed: `Readdress`, `Readdressed`, `ReaddressRefused`, `ReaddressRefusal`,
  `ReaddressPending`, and `ConfigureRefusal.TopicRefused`; `Rename` now moves
  every record to the new name.
- Added at the end of `ConfigureRefusal`: `FacultyActing.Faculty`. A Rename
  (or an Amend of a name) is refused, naming the faculty, while an effect is
  under way at the name it leaves or the name it takes.
- A harness's workspace trust is configuration. `ConfigurationChange` appends
  `WorkspaceTrust.{ HarnessKind TrustFileLocation TrustKey TrustValue
  TrustRootRule }`, one harness's declaration whole, keyed by its kind;
  `Removal` appends `WorkspaceTrust.HarnessKind`; `ConfigureRefusal` appends
  `WorkspaceTrustRefused.WorkspaceTrustDeclarationFault`; and the
  `ConfigurationSnapshot` appends `ConfiguredWorkspaceTrusts`, empty until a
  harness is declared. Before every start of a declared harness the Nexus
  writes the value at the key for the launch's trust root and reads it back;
  signal-flow 0.92.0's `SpawnRefusalCause.WorkspaceUntrusted` refuses a start
  whose key does not read back.
- Added at the end of `FlowBindingRefusalReason`: `UnknownFaculty.Faculty`.
  A MetaBindExisting into a faculty with no declaration is refused so, where
  it read as `RoleMismatch`.
- Request tracking is gone from the Nexus (signal-flow 0.92.0): removed are
  `ConfigurationChange.DefaultMinutes` and `.TaskReminderText`, the snapshot
  fields `ConfiguredDefaultMinutes` and `TaskReminderText`, the type
  `TaskReminderText`, and `ConfigureRefusal.MinutesRefused`. A Waking's Task
  carries no minutes.

Variants are removed, so ordinals move: use matched callers. The contract of
0.141.0 is not kept.

## 0.141.0: the nested ordinary Current takes a faculty's name

The meta Ethos text is unchanged. The ordinary source it nests, signal-flow
0.91.0, makes the input `Current.Address` a `Current.Target`. The greeting is
the digest of both sources, so it changes: use matched callers. The contract
of 0.140.0 stays whole as `meta-signal-flow-140`, on `signal-flow-090`, for the
meta peers built on Flow 0.97.0 to 0.97.3.

## 0.140.0: Readdress, and the task reminder's text is configuration

- `Readdress.{ Target Address }` moves a faculty to another Address in one
  commit, with its flow held and at rest. It is answered
  `Readdressed.{ Faculty Address Address }`, naming the faculty, the Address
  it left and the Address it is at, or `ReaddressRefused.ReaddressRefusal`
  with its cause.
- `ConfigurationChange` appends `TaskReminderText`, the text a Task's sender
  is reminded with. `{faculty}` in it stands for the recipient's faculty name,
  and `{minutes}` for the minutes since the Task was sent. The
  `ConfigurationSnapshot` appends the value.

Every new variant is appended, so no earlier ordinal moves. The contract of
0.139.0 stays whole as `meta-signal-flow-139`, for the peers built on Flow
0.96.

## 0.138.0: six more waits and the readiness line window are configuration

`WaitName` gains `HerdrReply`, `CurriculumExchange`, `PaneTitle`, `AgentRest`,
`PromptSubmission` and `PaneRender`, after `AgentStart` and `PaneReady`, so
`Configure.Wait` sets each. `Configure.ReadinessLines` replaces the recent
lines of a launch pane read for its readiness marker. The `Configuration`
snapshot ends with `ConfiguredReadinessLines`, and `ConfigureRefused` ends with
`ReadinessLinesRefused`, for a negative value, as `WaitRefused` is for a
negative wait. Each is added at the end of its type, so no earlier ordinal
moves. The Ethos text changes, so the greeting digest does: use matched
callers.

## 0.137.1: the build script names its one source

The contract is as 0.137.0 was. The build script checks the one generated
module without a loop over a single name.

## 0.137.0: the nested ordinary refusal names a held address

The meta Ethos text is unchanged. The ordinary source it nests, signal-flow
0.88.0, appends `HeldElsewhere.Address` to `Refusal` and `VisibleRefusal`,
which `OrdinaryRefused` and the send outcomes carry. The greeting is the digest
of both sources, so it changes: use matched callers.

## 0.136.0: the start-path waits and the ancestry limit are configuration

`Configure.Wait` replaces the wait of one step of a launch, a `StepWait` of a
`WaitName` (`AgentStart`, `PaneReady`) and its milliseconds, and
`Configure.AncestryLimit` the ancestors of a calling process that are read.
The `Configuration` snapshot ends with `ConfiguredWaits` and
`ConfiguredAncestryLimit`, and `ConfigureRefused` gains `WaitRefused`, naming
the step, and `AncestryLimitRefused`, for a negative value. The Ethos text
changes, so the greeting digest does: use matched callers.

## 0.135.1: built in the repository workspace

The contract is as 0.135.0 was. The crate is a member of the repository's one
Cargo workspace and takes its dependencies from it.

## 0.122.0: edit and drain by faculty

A named `Configure.Permaflow` replaces an existing faculty's definition
with its next model, and `Configure.Amend` and `Remove.Permaflow` name a
faculty. `PermaflowDefinitions` reads definitions by current name.
`Deliver.Faculty` drains only the existing running seat. The legacy
address-based payloads remain distinct for configuration bootstrap and
retained entrances. This version greets with the new ordinary vocabulary;
it is not the 0.118 contract.

## 0.119.0: the greeting fingerprints the nested ordinary source

- The meta Ethos text is unchanged, but the send acceptance a send outcome
  nests (signal-flow 0.82.0) carries its delivery id and no cursor, so
  `SendOutcomesRead` has a new layout. The greeting is now the digest of this
  Ethos source and signal-flow's together, so a 0.118 peer greets with
  another digest and is never read as this one. Flow 0.79 keeps a retained
  0.118 entrance that answers it in its own layout.

## 0.111.0 — SocketLink launch settings

`ConfigureSocketLink` sets one optional absolute path: the shared link
directory or the ordinary MCP executable. `SocketLinkConfiguration` reads
back both. This changes the meta greeting; use matched callers. The existing
`Configure` and `Configuration` payloads are unchanged.

# Upgrades

## 0.108.0: declare a Herdr configuration root

- Append required `HerdrConfigRoot` after `HerdrSessionName` in
  `Configure.Nexus` and its configurations on readback. This names an
  absolute Herdr configuration root, not the Herdr API socket.
- Use the matched meta client and Nexus together. The ordinary Signal is
  unchanged; the new meta contract has its own digest.

## 0.107.0: typed ExtraHigh effort

- Append `ExtraHigh` to the meta effort choices, for model defaults and
  permaflow overrides. The four prior archive discriminants and defaults
  are unchanged. The ordinary Signal and its native effort text are unchanged.
- Meta client and Nexus greet with the new contract digest together. An
  older meta client does not silently fall back. Do not open a store
  containing `ExtraHigh` rows under the older implementation.

## 0.93.0: decide what happens to parked launches before releasing a hold

- Pin signal-flow 0.70.0 (`5c858a1`), including the terminal
  `StartRejection.ParkedLaunchDropped` used for a dropped launch.

- `ReleasePermaflow.Address` retains its spelling and success reply when
  no launches are parked. Otherwise it answers `ParkedLaunchReleaseRejected`
  with the address and the actual parked launch request IDs; nothing changes.
- `ReleaseParkedLaunches.{ Address Start|Drop [ launch-request-ids ] }`
  names the exact cohort. Compare the complete set while the hold is locked.
  Reject duplicate, missing or unexpected IDs without changing the hold or
  any launch. Both decision and actual IDs are returned in
  `ParkedLaunchesReleased`; a Start reply means permission has been
  recorded, not that a native process has started. Follow LaunchStatus
  for each original ID, including refusal and ambiguity.
- A release must commit the decision before draining. Start resumes only
  the original launch IDs; Drop records terminal outcomes before the hold
  clears. Neither disconnect, repeated release, nor restart can mint another
  launch or revive a dropped one. Queued ordinary sends keep their normal
  release behavior; their IDs are not launch request IDs.
- Keep clients and Nexus on the same meta digest. The new input's paired
  success output precedes the refusal tail, changing affected archive tags.
  A peer presenting the frozen 0.92 digest is refused before dispatch.

## 0.92.0: permaflow RefreshMode

`ConfigureMetaflow` now places `Automatic` or `Manual` after Continuity.
`Configure.Amend.{ Address RefreshMode.Manual }` changes the setting alone;
the configuration snapshot returns it. Manual preserves the current seat
at rest and leaves explicit Refresh available. Flow migrates existing
declarations to Automatic. The meta peers must repin together; ordinary
Signal is unchanged.

## 0.91.0: AbandonQueueDelivery; an attempt may be Abandoned

Built on 0.90.0 (`e613711`), on signal-flow 0.69.0 (`da01bb0`) and the same
ethos-zero 29.0.0 (`f23eacf`). Flow Nexus 0.60.5, bead 76bv.

- The meta Signal appends one input, `AbandonQueueDelivery.{ QueueAttemptId
  QueueResolutionReason }`, answered at its position
  `QueueDeliveryAbandoned.{ Address AbandonmentRecord }`, or
  `AbandonQueueDeliveryRejected.[ UnknownAttempt AlreadyFinished
  EmptyReason ]`, appended last. It gives up one attempt in any unfinished
  phase, parked or not: the attempt is finished and authorises no new
  one, its delivery ends Abandoned, and its request stays open.
- `AbandonmentRecord.{ AbandonmentCause QueueResolutionReason UnixSeconds }`
  records who gave an attempt up and why: `AbandonmentCause.[
  Owner.ResolverIdentity FlowRetired.FlowId RequestEnded.RequestId ]`, a
  meta peer, or the Nexus itself when the attempt's flow left its Address
  or a Cancel or CloseRequest closed its request.
- `QueueDeliveryStanding` appends `Abandoned.AbandonmentRecord`.
  `VisibleQueueDeliveryStanding` appends `Abandoned.VisibleAbandonmentRecord`:
  its owner is named by process, and retirement is recorded without a flow ID.
- **Output discriminants move.** `QueueDeliveryAbandoned` stands after
  `PermaflowReleased`, so every output from `ConfigureRefused` on moves one
  rkyv discriminant. Both ends of the meta socket repin together.
- The generated `Answering` gains `abandon_queue_delivery`.
- signal-flow 0.69.0 is imported: `RequestRejection.NotYet` names its
  `ArchiveHold`, and `DeliveryState` appends `Abandoned`.
- The contract digest changes: a 0.90 peer is refused with 0.91's digest
  (tests/fixtures/meta-signal-flow-0.90.ethos). `WIRE_VERSION` reads 0.91.0.

## 89.0.1: signal-flow 0.68.0

The imported signal-flow types are pinned at 0.68.0 (`319e3c3`), which
appends CloseRequest to the ordinary Signal. No type this contract imports
changed and its own source is unchanged, so its digest is the same and no
meta-wire peer repins for it; Flow repins it with signal-flow 0.68.0 so
the workspace holds one signal-flow. `WIRE_VERSION` reads 89.0.1.

## 87.0.0: the override panel stands at the root of the meta Signal

Built on 86.0.0 (`37e370c`), on signal-flow 64.0.0 (`83c04fe`) and the same
ethos-zero 29.0.0 (`f23eacf`), for the Flow Nexus version 0 subversion 0-1,
release 2 of the panel.

- **The Override wrapper goes.** `ethos/panel.ethos` and
  `meta_signal_flow::panel` are gone; the panel's inputs and outputs are
  meta inputs and outputs, as the vision writes them: `SetState.{ FlowId
  State }`, `CrystallizeNow.FlowId`, `Renew.Address`, `Close.FlowId`,
  `Deliver.Address`, `Unlock.Address`, `Forget.FlowId`, `Hold`, `Resume`,
  answered `StateSet`, `Asked`, `Renewed`, `Closed`, `Delivered`,
  `Unlocked`, `Forgotten`, `Held`, `Resumed`. `flow-meta 'Override.Hold'`
  is now `flow-meta 'Hold'`, answered `Held`. `State.[ Acting Resting
  Crystallizing Asleep ]` is `meta_signal_flow::State`.
- **The old meta `Deliver` is `TypeMessage`**, answered `MessageTyped`
  (was `Delivered.VisibleDelivery`): it types one Message into a flow's
  pane, where `Deliver` now hands a permaflow its queue.
  `DeliveryRejected`, `Vet` and the delivery types keep their names.
- **`Refused` is one enum**: `Refused.[ UnknownFlow.FlowId
  UnknownAddress.Address Harnessed.FlowId Unharnessed.FlowId
  Restarting.FlowId CapsuleRefused.FlowId Unrenewed.RefreshRejection
  StoreRefused.StoreFailure ]`. The old `Refused.StoreFailure` is
  `Refused.StoreRefused.StoreFailure`; the panel's `HerdrRefused` is
  `CapsuleRefused`; the panel's bare `StoreRefused` carries Memory's words.
- flow_ethos's `State`, a metaflow's, is imported as `MetaflowState`:
  `VisibleMetaflow`'s field is `metaflow_state`. Its wire form is unchanged.
- The contract digest is taken over `signal.ethos` alone (`CONTRACT`); an 86
  peer is refused (tests/fixtures/meta-signal-flow-86.ethos). Every output
  after `Removed` moves eight discriminants; consumers repin together.

## 86.0.0: the override panel; Close and Renew take the place of Retire and Refresh

Built on 83.0.0 (`06fff39`), on signal-flow 64.0.0 (`83c04fe`) and the same
ethos-zero 29.0.0 (`f23eacf`), for the Flow Nexus version 0 subversion 0-1,
release 1. 84.0.0 and 85.0.0 are parallel candidates on other branches;
this release does not carry them.

- `ethos/panel.ethos` is the override panel, its own Signal, generated into
  `meta_signal_flow::panel`: `SetState.{ FlowId State }`,
  `CrystallizeNow.FlowId`, `Renew.Address`, `Close.FlowId`,
  `Deliver.Address`, `Unlock.Address`, `Forget.FlowId`, `Hold` and
  `Resume`, answered `StateSet`, `Asked`, `Renewed`, `Closed`,
  `Delivered`, `Unlocked`, `Forgotten`, `Held`, `Resumed`, or
  `Refused.[ UnknownFlow UnknownAddress Harnessed Unharnessed Restarting
  HerdrRefused Unrenewed.RefreshRejection StoreRefused ]`. `State.[ Acting
  Resting Crystallizing Asleep ]` is a flow's state.
- The meta Signal carries the panel as its last input,
  `Override.PanelInput`, answered `Overridden.PanelOutput`:
  `flow-meta 'Override.Hold'` answers `Overridden.Held`.
- **Retire and Refresh leave the meta Signal**, with `FlowRetired`,
  `RetireRejected`, `RetireRejection`, `Refreshed`, `RefreshRejected`,
  `RefreshQueued` and `ReapPending` as meta outputs: `Override.Close` takes
  the place of Retire and `Override.Renew` the place of Refresh. The
  ordinary Refresh (signal-flow) is unchanged.
- The contract digest is taken over `signal.ethos` then `panel.ethos`
  (`CONTRACT`); an 83 peer is refused (tests/fixtures/meta-signal-flow-83.ethos).
  Every output after `Removed` moves one discriminant. Consumers repin
  together.

## 83.0.0: ended-turn retention is configuration; signal-flow 64

Built on 82.0.0 (`570b173`, recovery text), on signal-flow 64.0.0
(`83c04fe`) and the same ethos-zero 29.0.0 (`f23eacf`), for bead
primary-k7jy.

- `TurnRetentionBound.Integer` is the ended Codex turn ids one thread's
  turn ledger keeps. `Configure.EndedTurnRetention.TurnRetentionBound` sets
  it and `Configured` echoes the change whole; `ConfigurationSnapshot`
  carries it as its final position, `ConfiguredEndedTurnRetention`; a
  negative bound is refused `EndedTurnRetentionRefused`. A new Memory seeds
  64. Every bound is correct: a turn at or below a ledger's watermark that
  it does not hold leaves it unreconciled, never at rest.
- signal-flow 64.0.0 is re-exported: `RefreshRejection` gains
  `CallerNotCurrent.{ FlowId Option<FlowId> }`, `CompositionRefusal` gains
  `RecoveryUnavailable` and `RecoveryPredecessorMismatch`, and the archived
  rejection widens (see signal-flow's UPGRADES).
- The contract digest changes: an 82 peer is refused with 83's digest
  (tests/fixtures/meta-signal-flow-82.ethos). Consumers repin together.

## 82.0.0: configured emergency successor recovery text

Built on published 81.0.0 (`cf65bbd7a3829d0f18438b8538128ca7242f659f`).

- `SuccessorRecoveryText.String` is one scalar newtype. The meta input
  `Configure.SuccessorRecoveryText` sets it and `Configured` echoes that
  same change. `ConfigurationSnapshot` carries its current value as the
  final `SuccessorRecoveryText` position. This added snapshot position and
  configuration variant change the binary wire contract.
- Empty text is representable; this vocabulary applies no runtime policy.
  The approved new initial wording, store migrations and emergency-cause
  provenance belong to the Flow consumer release, not this wire library.
- Existing configuration variants and their payloads are preserved.
  Consumers must update alongside this incompatible contract release.

## 81.0.0: typed per-model context warnings with limit provenance and hook events; an enum of one variant is that variant

Built on the accepted, immutable 80.0.0 (`1c7597e`, the context-warnings
commit, published, registered and consumed) with the warning-provenance
commit (`8930ed7`, branch `warning-provenance-6be617`), retaining the 79.0.0
(`cdb4e7d`) migration fixture, for Flow on ethos-zero 29.0.0
(`f23eacf`), on signal-flow 63.0.0 (`4982eeb`) and flow-ethos 0.54.3
(`062ef9e1`).

- Context warnings (`1c7597e`): `ContextWarningPolicy`, `HarnessHookEvents`
  and `Removal.ContextWarning` configure per-model warning policy and the
  installed hook events; `ConfigurationSnapshot` carries
  `ConfiguredContextWarningPolicies` and `ConfiguredHarnessHookEvents`;
  `ConfigureRefusal.ContextWarningConfigurationRefused` refuses a bad policy.
- Warning provenance (`8930ed7`): `ContextWarningPolicy` carries
  `ContextWarningLimit`, one record of `LimitBasis`, `WarningTokens` and
  `ContextBoundaryEvidence`; `LimitBasis` is `NativeEffectiveLimit` (a
  limit the native source establishes) or `ProvisionalPolicy` (an explicitly
  provisional policy choice). The datom is
  `{ NativeEffectiveLimit 200000 { Codex ... } }` where a limit was
  `NativeEffectiveLimit.{ 200000 { Codex ... } }`; the generated
  `ContextWarningLimit` is a struct with `limit_basis`, and
  `NativeEffectiveLimit_Data` and `ProvisionalPolicy_Data` are gone. The
  policy also carries `ContextUsageProjection` (`CodexLastTotal` or
  `ClaudeCompletedInputWithCache`) in place of `NativeCompactionMeasurement`;
  `ContextWarningConfigurationRefusal.InvalidCompactionTokens` is
  `InvalidWarningTokens`.
- ethos-zero 29.0.0 refuses an enum of one variant, so each Output that was
  one carries what its one variant carried:
  - `ReadSendOutcomesRejected` and `InspectRejected` carried nothing, so
    they are bare Output variants: the datom is `InspectRejected` where it
    was `InspectRejected.UnknownAddress`, and
    `ReadSendOutcomesRejected` where it was
    `ReadSendOutcomesRejected.StoreRefused`. The generated
    `ReadSendOutcomesRejected_Data` and `InspectRejected_Data` are gone.
  - `StoreRefusal.[ Store.String ]` is renamed and becomes `StoreFailure.String`, a newtype
    `StoreFailure(String)`. `Refused` and `ObserveLegacyArchiveRejected`
    carry it as before; the datom is `Refused.«text»` where it was
    `Refused.Store.«text»`.
- Output positions are unchanged. Both ends of the meta socket repin
  together: the datom and the rkyv bytes of these three Outputs change, and
  the contract digest changes, so a 79 peer is refused with 81's digest
  (tests/fixtures/meta-signal-flow-79.ethos).
- Consumers: `Output::InspectRejected(InspectRejected_Data::UnknownAddress)`
  becomes `Output::InspectRejected`; `Output::ReadSendOutcomesRejected(..)`
  becomes `Output::ReadSendOutcomesRejected`; `StoreFailure::Store(text)`
  becomes `StoreFailure(text)`; every use of the type `StoreRefusal` is `StoreFailure`.
  A match on `ContextWarningLimit::NativeEffectiveLimit(limit)` or
  `ContextWarningLimit::ProvisionalPolicy(limit)` becomes a read of
  `limit.limit_basis` (`LimitBasis::NativeEffectiveLimit` or
  `LimitBasis::ProvisionalPolicy`) with `limit.warning_tokens` and
  `limit.context_boundary_evidence` on the one struct.

## 79.0.0: Input and Output, paired by position

Built on 78.0.0 (ac7db8a), for Flow on ethos-zero 27.0.0 (`8c95310`), on
signal-flow 63.0.0 (`4982eeb`) and flow-ethos 0.54.3 (`062ef9e1`).

- The contract is generated by ethos-zero 27.0.0: the implied enums are
  `Input` and `Output`, where 78.0.0 had `Query` and `Response`. Every
  name, payload and input is as it was.
- The outputs are reordered so the n-th answers the n-th input, and the
  outputs after the 24th answer no input by position. Every output that
  moved has a new rkyv discriminant: both ends of the meta socket repin
  together.
- The generated `Answering` holds one capability per input, and
  `impl Answerable for Input` answers an input through it:
  `input.answer(&nexus)`.
- Configuration and ObserveConfiguration both answer `Configuration`:
  Configuration has it at its position, and ObserveConfiguration has there
  `Unconfigured`, a reply of its own.
- signal-flow 63.0.0: Input and Output, its outputs reordered likewise;
  IdentifyThread, ObserveDeliveries, BindSeat and ClearAll answer
  ThreadIdentified, DeliveriesObserved, SeatBound and AllCleared.
- The contract digest changes, so a 78 peer is refused with 79's digest
  (tests/fixtures/meta-signal-flow-78.ethos). Repin Flow and every client:
  `Query` becomes `Input` and `Response` becomes `Output`.

## 78.0.0: a permaflow carries its leave-outs; one value of one permaflow changed alone; a Configure answers its change

Built on 77.0.0 (e72f555), for Flow 0.55.0, on signal-flow 62.0.0
(`37e99d3`) and flow-ethos 0.54.3 (`062ef9e1`).

- signal-flow 62.0.0: the permaflow's first-prompt modules are
  `PromptModules` (renamed from `UserModules`), so `ConfigureMetaflow`'s
  field is `prompt_modules`; the import list names `PromptModules`.
- A Configure answers `Configured.ConfigurationChange`: the change it was
  given, echoed whole, whether or not anything was written.
  `ConfigureOutcome.[ Replaced Unchanged ]` goes; a change that changes
  nothing still writes nothing and still answers the echo:
  `Configured.Amend.{ { Psyche core Fable } Add.PromptModule.vision:energy-nexus:1 }`.
- `ConfigureRejected.ConfigureRejection` becomes
  `ConfigureRefused.ConfigureRefusal`, with the same variants:
  `ConfigureRefused.UnknownPermaflow.{ Mind atomicTrialGamma Luna }`.
- A Remove answers `Removed.Removal`, a Response appended last: the
  Removal it was given, echoed whole, whether or not an entry of that key
  was held: `Removed.Harness.Codex`.

- `ConfigureMetaflow` gains `LeaveOuts` right after `Option<Root>`: a
  permaflow is one definition and carries the leave-outs its flows start
  without when a Start names none, of the harness its Model runs on:
  `{ { Psyche core Fable } None [ ClaudeMd GitInstructions ] [ spirit:core:0 ] [] Regular Default Maintained «» [] }`.
- The leave-out family goes, with every consumer: `ConfigureLeaveOut`,
  `ConfigurationChange.LeaveOuts` and the snapshot's `DefaultLeaveOuts`
  (the snapshot moves up one position after `ConfiguredPublicationDeadline`).
- `ConfigurationChange` gains `Amend.{ Address Change }`, last: one value of
  one permaflow changed alone. `Change.[ Workspace.Option<Root> Purpose
  Kind.FlowKind Continuity Add.Element Remove.Element ]`, and
  `Element.[ SystemModule.ModuleIdentity PromptModule.ModuleIdentity LeaveOut ]`:
  `Configure.Amend.{ { Psyche core Fable } Add.PromptModule.vision:energy-nexus:1 }`.
  It answers `Configured` with the Amend echoed, as every Configure
  does. A Change naming the harness is held back, pending a
  ruling on whether a permaflow names its harness.
- `ConfigureRefusal` (formerly `ConfigureRejection`) loses `LeaveOutNotForHarness` and gains, last,
  `UnknownPermaflow.Address`, `UnknownFeature.LeaveOut`,
  `UnknownModule.ModuleIdentity` and `CurriculumUnavailable`: a leave-out of
  another harness than the permaflow's is now `UnknownFeature`, naming it.
- The import list adds `ModuleIdentity`, `LeaveOut` and `LeaveOuts` from
  signal-flow.
- A peer built on 77.0.0 is refused with 78's digest
  (tests/fixtures/meta-signal-flow-77.ethos replaces the 76 fixture).
- A deployment's datom moves each `Configure.LeaveOuts` entry into its
  permaflow's declaration, the entry for the harness its Model runs on,
  and declares no LeaveOuts family. The names are tentative.

## 77.0.0: Inspect lists pending reaps and handovers; Superseded and Unconfirmed; ReapPending

Built on 76.0.0 (3b1f6f0), for Flow 0.54.7, on signal-flow 61.0.0
(`4871bb8`, branch 61.0.0-5e88e5) and flow-ethos 0.54.3 (`062ef9e1`).

- signal-flow 61.0.0: `RefreshRejection.SuccessorRefused` carries the
  `ReplaceRejection` without `ReapRefused`. The import list adds
  `ReapPending` and `HandoverPending`.
- `Response` gains `ReapPending`, last: a meta Refresh whose successor
  started answers as the ordinary one does, `ReapPending.{ { Psyche core
  Fable } c1a0de { 908786 session-2 Unavailable Unbound } Owed }`.
- `Attempt` and `VisibleAttempt` gain, last, `Reap.ReapPending` and
  `Handover.HandoverPending`: Inspect lists each reap owed at the Address
  and the handover owed at it, with where each stands, those whose own
  record a refused commit left unwritten among them. A predecessor or an
  owner no flow row names is `PredecessorMissing` or `Owner.Missing`, one
  whose row could not be read `PredecessorUnknown` or `Owner.Unknown`.
- `DeliveryRejection` and `CommandRejection` gain, last, `Superseded.FlowId`
  (the Address receives as that later flow) and `Unconfirmed` (the flow's
  launch holds its Address unconfirmed).
- A first frame on the meta socket that is not this contract's greeting
  is answered `GreetingRefused.ContractMismatch` with 77's digest and
  recorded as an `UndecodableFrame`, metadata alone. A peer built on 76.0.0
  is refused so (tests/fixtures/meta-signal-flow-76.ethos replaces the 75
  fixture).
- The crate re-exports `Contracted`, `ContractDigest`, `Handshake`,
  `HandshakeReceipt` and `HandshakeRejection` from signal 11.0.0.
- On build-base 896f2fb (branch 61-77-5e88e5), whose set holds signal-flow
  61.0.0. The names are tentative.

## 75.0.0: a configured Herdr session, Living, a Send's sender

Built on 74.0.0, for Flow 0.54.3, on signal-flow 60.0.0 (`04a72fd`) and
flow-ethos 0.54.3 (`062ef9e1`).

- `ConfigureNexus` gains `HerdrSessionName`, last: the one Herdr session
  every launch opens its pane in. A `Configure.Nexus` without it is
  refused by the reader; the deployment's datom adds it.
- `Content.Living.{ Context Verbatim }` takes `Content.Psyche`'s place, the
  same bytes; `PsycheContext` and `PsycheVerbatim` are gone.
- `SendOutcomeRecord` and `VisibleSendOutcomeRecord` carry the sender as
  `SentBy`, where they carried `Option<Address>`: an Address, `Unbound`
  for a caller in no flow, `Unknown` for one not kept.
- `Response` gains `RestartQueued.FlowId`, last: the meta Restart of a
  working flow answers as the ordinary one does.
- signal-flow 60.0.0 moves `DeliveredRequest`, `VisibleRequest` and the
  queue types this contract carries: Psyches is gone and Living stands in
  Psyche's place.

## 74.0.0: every peer answered alike; one declaration changed alone

Built on 73.0.3 (5f90d4c), for Flow 0.54.2, on signal-flow 59.0.0
(d2a4ca5).

- `MetaRefused` and `MetaRefusal` are gone: every query on this socket
  gives the same answer to every peer. `MetaAspects` and
  `MessageNexusBinary` stay configured and are read by nothing.
- `OwnerMismatch` leaves `BindExistingRejection`: MetaBindExisting is taken
  from any peer, and `MetaFlowOwnerId` is checked against nothing.
  `Protected` leaves `RetireRejection`.
- `ConfigurationChange` gains, last, `Permaflow.ConfigureMetaflow`,
  `Harness.HarnessProfile` and `Refresh.ConfigureThreshold`: one
  declaration added or replaced alone, keyed by its Address, its harness
  or its model name. `Query` gains `Remove.Removal`, last, with
  `Removal.[ Permaflow.Address Harness.HarnessKind Refresh.ModelName ]`.
  Both answer `Configured.[ Replaced Unchanged ]`. The names are
  tentative.
- A queue resolution whose peer could not be read records process 0.
- The Response variants after `PeerResolutionRejected` move up one place,
  so a meta client is rebuilt on this revision.

## 73.0.3: flow-ethos 5c61d666 (0.54.0) and signal-flow 15790be

The flow-ethos pin moves from d1effd4b to flow main 5c61d666 (0.54.0, the
flow-ethos source unchanged) and signal-flow to 15790be, which pins the same.
The contract and every datom form are unchanged.

## 73.0.2: Sent carries VisibleSendReceipt again

73.0.0 changed the Sent arm of VisibleOrdinarySendOutcome to carry a
NativeReceipt. 73.0.2 restores Sent.VisibleSendReceipt, the signal-flow
6881724 type that holds the request id; the datom form is Sent.<id> again.
A consumer of 73.0.0 or 73.0.1 reads the request id from the arm.

## 73.0.1: signal 6d4eb74 (11.0.0) and signal-flow 6881724, on build-base d5ad91d

The signal pin moves from d77169d to 6d4eb74 and signal-flow to 6881724, which
pins the same signal. The contract and every datom form are unchanged.

## 73.0.0: ethos-zero 1976e45, signal-flow 0d515ed, flow-ethos d1effd4b, datom-codec 09a0526, protos c93b598, signal d77169d

Built on 72.0.0. Every datom text form is unchanged.

- ethos-zero 22 makes each one-type head a newtype, so a consumer wraps a
  value with the constructor and reads it with `.0`.
- StableCodex and NextCodex are gone: ConfigureNexus and NexusRuntimeSettings
  hold CodexEndpoint twice (first_codex_endpoint, second_codex_endpoint).
- Names that collided with a variant of the same name are renamed:
  HarnessCommand is HarnessCommandKind, HarnessFlags is HarnessFlagText, the
  Refresh integer is RefreshThreshold, and the configuration snapshot's field
  types carry a Configured prefix (ConfiguredNexus, ConfiguredModels, ...).
  VisibleSendReceipt is NativeReceipt; Caller is CallerIdentity.
- Built on build-base 9ee222c: one derivation per crate from the committed
  Cargo.nix.

How to deploy each breaking change of meta-signal-flow.

## 72.0.0: signal-flow 57; a Refresh of a working flow is queued

Built on 71.0.0 (1d3ebf0).

- `ConfigurationChange` gains `HarnessHook.Path`, last: the hook command a
  Claude flow is launched with, declared through the meta surface (a
  deployment's stable path) rather than read from the Nexus's environment.
  `ConfigurationSnapshot` gains `HarnessHook.HarnessHookConfiguration`
  (`Configured.Path` or `Unconfigured`), last.
- `Query` gains `ObserveConfiguration`, last: the configuration as
  `Configuration` answers it on open, then again each time a Configure
  replaces a family, until the peer goes. A running Nexus takes a replaced
  configuration at once.
- signal-flow 57.0.0: `Event`'s `Stopped` carries `BackgroundWork`, so
  `EventsRead` shows it, as in `Stopped.{ Some.s1 None None [] }`.
- `Response` gains `RefreshQueued.RefreshQueued`, last: `Refresh.Address`
  of a working flow waits for its idle event, as the ordinary one does.
- signal-flow 57.0.0 at 3d0a4cd: a frame on the ordinary socket that
  decodes as no Query is answered `FrameRefused` and recorded, and
  `Observe.Undecodable` shows the records; `Observe.TurnEnds` shows the last
  turn end of each harness, then each one; `Observe.Metaflows` shows the
  metaflows, then each change. The meta contract is unchanged by any.
- Every consumer moves to 72.0.0 with signal-flow 57.0.0.

## 65.0.0: a handover that cannot be read refuses the launch

Built on 64.0.0.

- `signal-flow` moves to 52.0.0 (2f9e2bf): `CompositionRefusal` gains
  `HandoverUnreadable.{ FlowId HandoverFault }`. The meta contract's own
  generated code is unchanged.
- Every producer and consumer moves to 65.0.0 together.

## 64.0.0: a composer's rejection carries its text

Built on 63.0.0.

- `signal-flow` moves to 51.0.0 (9f159d9): `ContextRefusal.ComposerRejected`
  carries the text Curriculum answered `Rejected` with.
- Every producer and consumer moves to 64.0.0 together.

## 63.0.0: protos 0.33, datom-codec 0.33, signal 10.3

Built on 62.0.0. The contract is unchanged; its stack moves.

- `signal-flow` moves to 50.0.0 (8143240); `signal` 10.3.0 (7afb68b),
  `datom-codec` 0.33.0 and `protos` 0.33.0 by the revs signal names
  (`eabead4`, `3c7ade3`); `flow-ethos` 5ea2aa4. The generator stays
  ethos-zero 17.0.0 (07714b0).
- A guillemet string is read by balance, and a bare String prints bare.
- `ReaderBudget` is built by `ReaderBudget::try_from(n)`.
- Every producer and consumer moves to 63.0.0 together, on this stack.

## 62.0.0: a protected Address

Built on 58.0.0; 59.0.0 to 61.0.0 are other lines.

- `signal-flow` moves to 49.0.0 (3030a8c): the `Protected` refusals.
- `ConfigurationChange` gains `ProtectedAddresses.Vector<Address>`, one
  entry per Address; `ConfigurationSnapshot` gains the same field, before
  `Counters`. A snapshot text gains one vector there, `[]` when none is
  protected.
- `Query` gains `Restart.FlowId` and `Refresh.Address`; `Response` gains
  `Restarted.FlowId`, `RestartRefused.RestartRefusal`,
  `Refreshed.Refreshed`, `RefreshRejected.RefreshRejection` and
  `OrdinaryRefused.Refusal`, a Refused answer of either.
- `RetireRejection` gains `Protected`.
- Every producer and consumer moves to 62.0.0 together.

## 58.0.0: Inspect shows a restart under way

- `signal-flow` moves to 46.0.0: `Restart.FlowId` and its answers.
- `Inspected` gains `Option<RestartRecord>`: the restart of the flow the
  metaflow is Awake as, while one is recorded, with its phase (`Closing`,
  `Closed`, `Opening`, `Spawning.HerdrPaneBinding`,
  `Failed.RestartFailure`, `Interrupted.Option<HerdrPaneBinding>`), the old
  seat's route and harness birth, and the count of its runs.
- `RetireRejection` gains `RestartUnresolved`: a flow whose restart record
  is not Failed is not retired.
- Every producer and consumer moves to 58.0.0 together.

## 57.0.0: a binding carries no power

- `signal-flow` moves to 45.0.0: a `Recipient` is an `Address`, `Up` and
  `PowerLevel` leave, and `Caller` is `{ FlowId Aspect ModelName }`.
- `FlowBinding` is `{ FlowId Aspect ModelName HarnessKind … }`: its power
  leaves. A binding is refused `RoleMismatch` when its aspect is not its
  Address's or its model is not the one configured for its Address's Model.
- Pins flow-ethos 9644e01. Every producer and consumer moves to 57.0.0
  together.

## 56.0.0: a model is configured per Model

- `signal-flow` moves to 44.0.0: an `Address` is `{ Aspect Topic Model }`.
- `ConfigureModel` is `{ Model Native.String }`: one native model per Model,
  in every aspect, in place of one per Layer and Aspect.
  `Configure.Models.[ { Fable claude-fable-5-1 } { Opus claude-opus-5-5 }
  { Sonnet claude-sonnet-5-5 } { Haiku claude-haiku-5-5 } { Astra gpt-6-astra }
  { Sol gpt-6.1-sol } { Luna gpt-6-luna } { Terra gpt-6-luna } ]`.
- Every producer and consumer moves to 56.0.0 together.

## 54.0.0: share the ordinary running-seat adoption contract

- The `signal-flow` dependency moves to 42.0.0 so the Nexus has one ordinary
  Query and Response type containing `Adopt` and `Adopted`.
- The meta signal itself is unchanged.

## 53.0.0: a Nexus declaration carries its presentation prompt

- `ConfigureNexus` appends `Option<PresentationPrompt>` after `Lease`. The
  prompt is preserved exactly, including leading and trailing whitespace and
  line breaks. `None` carries declarations upgraded from the prior archive.
- Major: configuration Datom and rkyv archive shapes change. Update every
  producer and consumer together.

## 52.0.0: workspaces, harness flags and heartbeat compose

- `ConfigureMetaflow` carries its optional `Root`.
- `ConfigureHarnessFlags` configures native arguments per metaflow.
- `ConfigurationSnapshot` carries both configured harness flags and heartbeat.
- Major: configuration datom and rkyv archive shapes change. Update every producer and consumer together.

## 50.0.0: each metaflow declaration carries its workspace

- `ConfigureMetaflow` carries `Option<Root>` immediately after its `Address`.
  `Some.Root` names the workspace for that metaflow's flows; `None` takes the
  Nexus source root when a flow launches.
- Major: every `Configure.Metaflows` declaration and every `Configuration`
  snapshot changes positional datom and rkyv archive shape. Consumers update
  together; no compatibility path is part of this contract.

## 48.0.0: Message Nexus executable identity is optional

- `ConfigureNexus.message_nexus_binary` and
  `NexusRuntimeSettings.message_nexus_binary` carry
  `Option<MessageNexusBinary>`. `None` declares that the Flow Nexus does not
  own a Message Nexus executable.
- Major: both record archives change. Update their producers and consumers
  together.

## 47.0.0: lifecycle replies retain their run identities

- Meta lifecycle replies again carry their useful Flow ids. Version 46
  removed them too broadly while projecting delivery-ledger ids away.
- A recipient-visible `Letter` carries its sender and content. Its recipient
  is routing state inside the Nexus, not envelope data repeated to that
  recipient.
- Pins signal-flow 38.0.0.

## 46.0.0: lifecycle replies projected run identities away

- This release removed Flow ids from lifecycle replies. Version 47 restores
  them while retaining the operational delivery projections from version 45.

## 45.0.0: Inspect projects queued delivery attempts

- `Inspected` carries `VisibleMetaflow` and `VisibleAttempt`: the metaflow's
  queue and the queued-delivery attempt omit private delivery keys while
  preserving sender, recipient, priority, request, native session, harness
  and standing. Its lifecycle Flow ids and launch branch remain for the
  separately versioned lifecycle projection.
- Major: the `Inspected` response archive changes. Consumers pin
  meta-signal-flow 45.0.0 with signal-flow 36.0.0.

## 44.0.0: operational replies hide private run and delivery ids

- The pane `Letter` carries a typed sender metaflow, recipient metaflow and
  content. Its `MessageId` and `Sender.Flow.FlowId` positions leave; waking
  content is a vector of public native inputs without logical delivery ids.
- Delivery, queue, send-outcome and archive replies use public projections
  without `FlowId` or `LogicalDeliveryId`. The private types used by the
  Nexus's existing stored families remain unchanged.
- `Debug.Address` is the one explicit meta query that answers the Address's
  run ids and logical delivery ids. No operational response exposes them.
- Major: Query, Response and Letter archives change shape. Consumers pin
  meta-signal-flow 44.0.0 with signal-flow 36.0.0 and update every producer
  and consumer together.

## 43.0.0: signal-flow 35.0.0; a refused Unidentified carries its seat evidence

- Pins signal-flow 09ad7a (35.0.0), where `Refusal.Unidentified` carries
  `SeatEvidence` instead of `Process`. meta-signal-flow declares no type of
  its own for it, but `OrdinarySendOutcome.Refused.Refusal` and
  `Failed.SendFailure` hold a `Refusal`, so `SendOutcomesRead` and every
  record `SendOutcomeRecord` shapes change in datom and rkyv archive:
  `Refused.Unidentified.{ Some.{ herdr-1 w1-2 } Some.«Claude research» None
  1761800000 { 4242 987654 } }`. Re-exports follow signal-flow.
- Major: a consumer built against 42.0.0 cannot read these records.
  Consumers pin meta-signal-flow 43.0.0 together with signal-flow 35.0.0; no
  compatibility path.

## 42.0.0: Configure.Counters; the snapshot ends with the counters

- `ConfigurationChange` appends `Counters.ConfigureCounters`, its own
  family: `Configure.Counters.{ 120 45 300 }` names the next logical
  delivery, the next queue attempt and the next send outcome a Nexus
  allocates. A store that has allocated nothing reads `{ 1 3 1 }`.
- `ConfigurationSnapshot` appends `Counters.ConfigureCounters`, so a
  snapshot ends with it: `Configuration.{ … None 45 { 120 45 300 } }`.
  An operator reads an old store's counters there before carrying them to
  a new one.
- `ConfigureRejection` appends `CountersRefused.CountersRefusal`:
  `NotEmpty` (the store has recorded a logical delivery, a queue attempt
  or a send outcome), `Lowered.ConfigureCounters` (a value is below its
  family's counter; it carries the counters as they stand), `NotRunning`
  (a Nexus opened for configuration only holds no counters).
- Major, not minor: the appended snapshot field changes the shape of
  every `Configuration` answer, positional in its datom and in its rkyv
  archive, so a consumer built against 41.0.0 cannot read a 42.0.0
  snapshot. The appended variants alone would be additive. Consumers pin
  42.0.0; no compatibility path.

## 41.0.0: variants removed; signal-flow 34.0.0

- Pins signal-flow fb13fa (34.0.0), the release that marks the removal of
  variants. Consumers pin meta-signal-flow 41.0.0 together with
  signal-flow 34.0.0; no compatibility path.

## 40.1.0: Configure.DefaultMinutes; a Letter carries a Waking; signal-flow 33.3.0

- `ConfigurationChange` appends `DefaultMinutes.Minutes`, its own family:
  `Configure.DefaultMinutes.45`. `ConfigurationSnapshot` appends
  `DefaultMinutes.Minutes`, so a snapshot ends with it:
  `Configuration.{ … None 45 }`. `ConfigureRejection` appends
  `MinutesRefused.MinutesRefusal` (signal-flow), answered when the declared
  Minutes is zero, negative, or gives a deadline the clock cannot hold.
- `Content.NativeInput.NativeInput` is replaced by
  `Content.Waking.Vector<NativeInput>`: what one hand-over types, every
  queued input under its own id, sender and priority, oldest first. A
  single input is a Waking of one. Consumers building a Letter build the
  vector; no compatibility path.
- Pins signal-flow c73ac8 (33.3.0): `Remind`, `Reminded` and
  `InstantUnreadable` are gone.

## 40.0.0: a metaflow declares its continuity, purpose and records; Inspect, Rebind and Withdraw repair one

- `ConfigureMetaflow` appends `Continuity.[ OnDemand Maintained ]`,
  `Purpose.String` and `Records.Vector<RecordPath>`:
  `{ { Psyche core Primary } [ spirit:core ] [] Regular Default Maintained
  «…» [ flows/a68420/vision/flow.md ] }`. A Maintained metaflow is never
  without a running flow; an OnDemand one has its harness and pane closed
  when its turn ends with nothing queued. A store keeping archived
  declarations upgrades them.
- `ConfigureRejection` appends `TopicRefused.Topic`.
- `ConfigureNexus` gains `CurriculumNexusPath.String` after
  `MessageNexusBinary`: the socket of the Curriculum Nexus that composes
  every launch's context, read when the Nexus opens. `Configure.Nexus.{ …
  /run/user/1001/message.sock /etc/profiles/per-user/li/bin/message-nexus
  /run/user/1001/curriculum/curriculum.sock 60 }`. A store's archived Nexus
  configuration upgrades with `$XDG_RUNTIME_DIR/curriculum/curriculum.sock`
  of the process that opens it.
- `Query` appends `Inspect.Address`, answered `Inspected.{ Metaflow Binding
  Vector<Lock> Vector<Attempt> }` or `InspectRejected.UnknownAddress`: the
  metaflow whole, its binding `Binding.{ Option<FlowNode> Option<Process> }`
  (the row of the flow it is Awake as, and the process bound to its
  Address), the sender locks held on it, and every attempt outstanding for
  it, `Attempt.[ Queued.QueueDelivery Launch.LaunchAttempt ]`. It changes
  nothing.
- `Query` appends `Rebind.{ Address Rebinding.[ Pane.HerdrPaneId
  Flow.FlowId ] }`, answered `Rebound.Address` or `RebindRejected.[
  UnknownAddress PaneAbsent FlowUnknown NotAwake HerdrUnavailable
  FlowTaken.Address ]`: `Rebind.{ { Mind flow Secondary } Pane.w7B }`
  records the pane the current flow lives in; `Rebind.{ { Mind flow
  Secondary } Flow.f1c841 }` makes that flow current, the one before it
  joining Past. No harness is touched.
- `Query` appends `Withdraw.{ Address LogicalDeliveryId }`, answered
  `Withdrawn.LogicalDeliveryId` or `WithdrawRejected.[ UnknownAddress
  NotQueued ]`: the request leaves the queue, and one that never reached
  the seat ends `Withdrawn` for its sender.
- `RetireRejection` appends `CloseRefused`: a Retire whose flow's pane is
  still there and whose close Herdr refuses records nothing and answers
  `RetireRejected.CloseRefused`. A Retire closes the flow's pane where it
  is still there.
- `RetireRejection` appends `Maintained`: a Retire of the flow a Maintained
  metaflow is Awake as changes nothing and answers
  `RetireRejected.Maintained`; its declaration's continuity is changed to
  `OnDemand` first.
- Pins signal-flow 32.0.0 (`Refresh.Address`, `DeliveryState.Withdrawn`,
  `Event.Started.Option<NativeSessionId>`, `Event.Cleared`,
  `StartRejection.CompositionRefused.CompositionRefusal`,
  `RetryCause.WakeRefused.StartRejection`): `EventsRead` carries
  `Started.Some.«session»`.

## 34.0.0: every ordinary Send outcome is durably countable

- `ReadSendOutcomes` returns each completed ordinary Send's server-minted
  record ID, caller when known, sender and recipient when known, request
  digest and typed response. The request body is not stored. Each response is
  committed before emission. The contract digest changes; every meta-wire
  peer repins.

## 32.0.0: a request Flow raised itself is sent by Flow

- Pins signal-flow 25.0.0 and flow-ethos (flow dc2cba6), whose `SentBy` is
  `[ Sender Unknown Flow ]`. A queue delivery read through
  `ReadQueueDeliveries` may carry `{ Flow Order.«…» }`. The variant is
  appended; every meta-socket peer repins with signal-flow 25.0.0. The
  contract digest is unchanged.

## 31.0.0: a refresh threshold per model; the Investigation seat; PastThreshold

- `ConfigureThreshold` is `{ ModelName Refresh.Integer }`, one per model:
  the context, in tokens, past which a flow running that model is
  refreshed. `Layer` and `Handover` are gone; a refreshed flow writes no
  handover. `Configure.Thresholds.[ { claude-opus-5-5 200000 } { gpt-6.1-sol
  150000 } ]`. A layer-keyed entry no longer reads. Compaction is judged
  against the flow's model's threshold.
- `ConfigurationChange` appends `Investigation.Address`: the seat Flow
  launches, from its `Metaflows` declaration, to investigate a flow that
  compacted while it kept working. `Configure.Investigation.{ Psyche
  compaction Tertiary }`. `ConfigurationSnapshot` appends
  `Investigation.Option<Address>`.
- `DeliveryRejection` appends `PastThreshold`: a Deliver into a flow whose
  last measured context is at or past its model's threshold is refused
  before anything reaches the pane.
- The contract digest changes: every meta-wire peer repins.

## 30.0.0: a metaflow is declared in Flow's configuration

- `ConfigurationChange` appends `Metaflows.Vector<ConfigureMetaflow>`,
  `ConfigureMetaflow.{ Address SystemModules UserModules }`: one declaration
  per Address, the modules an ordinary `Launch.{ Address InstructionPrompt }`
  (signal-flow 24.0.0) composes. `Configure.Metaflows.[ { { Psyche core
  Secondary } [ spirit-core ] [ compensation-truth ] } ]`.
- `ConfigurationSnapshot` appends its `Metaflows` vector: a peer reading
  `Configuration` rebuilds.
- Pins signal-flow 24.0.0 (8796628).

## 29.0.0: no Refresh; compaction refused below the Refresh threshold; no Ended metaflow

- `Query::Refresh`, `Response::Refreshed`, `Response::RefreshRejected` and
  `RefreshRejection` are gone: every wake of an Asleep metaflow starts a
  fresh flow composed from its modules (flow 0.35.22), so a mark asking for
  a fresh wake has nothing to change. A peer that sent `Refresh.{ ... }`
  drops the call.
- `CommandRejection` appends `CompactionRefused.CompactionRefusal`,
  `CompactionRefusal.[ BelowThreshold.ContextBelowThreshold Unmeasured
  NoThreshold ]`, `ContextBelowThreshold.{ ContextTokens RefreshTokens }`.
  Compaction is an emergency measure: `Command.{ 7d41e0 Compact }` is
  refused, before anything reaches the pane, unless the flow's context at
  its last Stop was at or above the Refresh threshold configured for its
  layer, the `Refresh` of that layer's `ConfigureThreshold` declared by
  `Configure.Thresholds`, which keeps its shape:
  `CommandRejected.CompactionRefused.BelowThreshold.{ 120000 200000 }`,
  `CommandRejected.CompactionRefused.Unmeasured` (no context size is
  recorded for the flow), `CommandRejected.CompactionRefused.NoThreshold`
  (no Refresh threshold applies to its layer). Appended last, it leaves
  every earlier discriminant unchanged.
- The imported types are pinned at signal-flow 23.0.0 (c7dcc07) and flow
  06171a5, whose `State` is `[ Awake.FlowId Asleep ]`: no metaflow is
  Ended.
- The contract digest changes from 809506754cfaf73d to 73ce9b26e5cd4583:
  every meta-wire peer repins (Flow, the Message Nexus).

## 28.0.0: models by layer and aspect, leave-outs by harness, send servers, queue deliveries

- `ConfigureModel` is `{ Layer Aspect Native.String }`: the Models family
  holds one entry per Layer and Aspect, so one layer runs a Claude model for
  Psyche and a Codex model for Mind and Field. A declaration naming one
  layer and aspect twice is `ConfigureRejected.DuplicateEntry`. A model
  declared without its aspect no longer reads:

  ```
  Configure.Models.[ { Secondary Psyche claude-opus-5-5 } { Secondary Mind gpt-6-sol } { Secondary Field gpt-6-sol } ]
  ```

  `Configuration` answers the same rows. The Nexus refuses a Start whose
  model is not the one configured for its Address's layer and aspect
  (signal-flow 22.0.0, `StartRejected.ModelRefused`).
- `ConfigureLeaveOut` is `{ Address HarnessKind LeaveOuts }`: the default
  leave-outs of one metaflow started on one harness. `Configure.LeaveOuts`
  holds one entry per Address and HarnessKind, so one metaflow may carry a
  Claude default and a Codex default, and a Start takes only the default of
  its own harness. `ConfigureRejection` appends `LeaveOutNotForHarness`: an
  entry naming a leave-out of another harness is refused and nothing is
  written:
  `Configure.LeaveOuts.[ { { Psyche flow Secondary } Claude [ SkillTool ClaudeMd ] } { { Mind core Primary } Codex [ CodexAgentsMd ] } ]`.
- `ConfigurationChange` appends `SendServers.Vector<ConfigureSendServer>`,
  `ConfigureSendServer.{ CodexAppServerBinary McpSendServerBinary }`, one
  entry per Codex app-server executable; each path is the executable the
  kernel reports for the running process:
  `Configure.SendServers.[ { /nix/store/…-codex/bin/codex /nix/store/…/bin/flow-send-mcp } ]`.
  signal-flow 22.0.0's `IdentifyThread` is accepted only from a process
  running a configured `McpSendServerBinary` whose parent runs the paired
  `CodexAppServerBinary`. `ConfigurationSnapshot` appends
  `SendServers.Vector<ConfigureSendServer>`; a store with none configured
  reads `[]`.
- `Query` appends `ReadQueueDeliveries.Address`; `Response` appends
  `QueueDeliveriesRead.{ Address Vector<QueueDelivery> }` and
  `ReadQueueDeliveriesRejected.[ UnknownAddress StoreRefused ]`. A
  `QueueDelivery` is `{ QueueAttemptId FlowId NativeSessionId HarnessKind
  QueuedRequest QueueDeliveryStanding }`, its standing `Prepared`,
  `Uncertain.Option<Undecided>`, `ReceiptRecorded`, `Absent.AbsenceProof`
  or `Resolved.QueueResolutionRecord`.
- `Query` appends `ResolveQueueDelivery.{ QueueAttemptId
  [ Delivered Absent ] QueueResolutionReason }`. `Delivered`: the request
  reached the seat and leaves the queue. `Absent`: it did not, and a new
  attempt is authorised. Flow records the outcome, the requesting meta
  peer's `ResolverIdentity.{ ProcessIdentity Option<FlowId> }`, the reason
  and the time (`UnixSeconds`) in the commit that settles or authorises.
  `Response` appends `QueueDeliveryResolved.{ Address
  QueueDeliveryResolution }` and `ResolveQueueDeliveryRejected.[
  UnknownAttempt NotUncertain NotOldest EmptyReason StoreRefused ]`.
- Appended variants leave every earlier discriminant unchanged.
- The imported signal-flow types are pinned at 22.0.0 (e6ccbddb), whose
  `Event.Stopped` carries `NativeStop` and which appends
  `Event.PromptSubmitted`: `EventsRead.{ f1c841 [ Started ToolUsed.Bash
  Stopped.{ Some.s1 None } ] }`.
- The contract digest changes from 7bbc37359da8843c to 809506754cfaf73d:
  every meta-wire peer repins (Flow, the Message Nexus), and every declarer
  of `Configure.Models` and `Configure.LeaveOuts` names each entry's aspect
  and harness.

## 24.0.1: pin signal-flow 20.0.0

The imported signal-flow types are pinned at 20.0.0 (6a496646) and flow-ethos
at flow 9e417bb. This contract's own source is unchanged, so its digest stays
7bbc37359da8843c; a peer rebuilds against signal-flow 20.0.0 so the shared
types have one identity.

## 24.0.0: MetaBindExisting verifies each binding against Herdr

`FlowBindingRefusalReason` appends `PaneAbsent`, `ProcessMismatch`,
`SessionMismatch`, `SessionUnreported`, `SessionUnproven` and
`HerdrUnreadable`; the existing variants keep their discriminants. The Nexus
refuses a binding whose pane its Herdr session does not show for the
binding's harness, whose pane does not run the binding's process, or whose
native session Herdr or (for a Codex pane that reports none) a rollout's
`session_meta` does not prove:
`Refused.{ codex-flow SessionUnproven }`.

The imported signal-flow types are pinned at 19.0.0 (37a41014). The contract
digest changes from 371d348ad5b3fbad to 7bbc37359da8843c: every meta-wire peer
repins.

## 23.0.0: Configure declares a whole family; Reconfigure is gone

`ConfigurationChange` is `Models.Vector<ConfigureModel>`,
`Thresholds.Vector<ConfigureThreshold>`, `LeaveOuts.Vector<ConfigureLeaveOut>`
or `Nexus.ConfigureNexus`. Each declaration replaces its family's committed
value whole in one atomic commit, so the effective family is always its last
declaration and an entry left out of it is removed. `Configured` carries
`ConfigureOutcome.[ Replaced Unchanged ]`. `ConfigureRejection` is
`[ StoreRefused DuplicateEntry CodexModelsOverlap ]`: one key named twice in a
declaration, or one model under both Codex endpoints of a Nexus.
`Query::Reconfigure`, `Response::Reconfigured`, `ReconfigureRejected` and
`ReconfigureRejection` are removed; `Configure.Nexus` is the one way to set or
replace the Nexus. The contract digest changes, so an older peer is refused at
the greeting. A declarer sends one `Configure.<Family>` with the whole
declared vector instead of one `Configure.LeaveOut` per metaflow, and reads
`Configured.Replaced` or `Configured.Unchanged`. Repin it in Flow (0.35.4)
and in every meta-wire peer.

## 22.0.1: signal-flow 18.0.0

The imported signal-flow types are pinned at 18.0.0 (59aab725). No type this
contract imports changed and its own source is unchanged, so its digest is the
same and no meta-wire peer repins.

## 22.0.0: Refresh(Address)

`Query::Refresh(Address)` marks one Asleep metaflow so its next wake starts a
fresh native session composed from its last launch's recorded module
identities and leave-outs, instead of resuming. It answers
`Response::Refreshed(Address)` (a repeat while marked answers the same), or
`Response::RefreshRejected(RefreshRejection)`: `Unknown`, `Awake`, `Ended`,
`NoLaunchProfile`, `StoreRefused`. A new variant changes the contract digest,
so an older peer is refused at the greeting. 21.0.0 is held by the unmerged
`SubagentRoles` branch; this is the next free major on main. Repin it in Flow
(Flow 0.35.2).

## 20.0.0: no configured modules; signal-flow 17.0.0

`ConfigureModule` and `ConfigurationChange.Module` are removed, and
`ConfigurationSnapshot` no longer carries `Modules`: a seat's context is
named by its launch's module identities (signal-flow 17.0.0), never
configured on the meta socket. `Configure.LeaveOut.{ Address LeaveOuts }` names the
default leave-outs of one metaflow, which a Start naming its own
replaces; `ConfigurationSnapshot` carries them as `DefaultLeaveOuts`. `Key` and `Source` are no longer imported.
The contract digest changes, so an older peer is refused at the greeting.
The build generates with ethos-zero 17.0.0 at 07714b0, whose output for
this source is byte-identical to 16.0.0's. Repin it in Flow together with signal-flow 17.0.0 (b619ea08); a
`Configure.Module` caller must stop sending it.

## 19.0.1: signal-flow 16.0.0

meta-signal-flow pins signal-flow 16.0.0 (229933d9), whose `LaunchProfile`
names an `Address`. The types this contract imports from signal-flow are
unchanged, and so is its own Ethos source and contract digest: a 19.0.0
peer still greets this one. Repin it in Flow together with signal-flow
16.0.0, so the workspace holds one signal-flow.

## 19.0.0: Reconfigure replaces the whole Nexus value

`Query::Reconfigure(ConfigureNexus)` replaces the committed Nexus value of a
configured store in one atomic commit and keeps every other row. It answers
`Response::Reconfigured`, or `Response::ReconfigureRejected` with
`ReconfigureRejection::Unconfigured` (no Nexus value yet; first setup stays
`Configure.Nexus`) or `ReconfigureRejection::CodexModelsOverlap` (one model
names both Codex endpoints), and then nothing changed. `Configure.Nexus`
still refuses a differing value as `Conflict`. A Nexus reads its Codex
endpoints when it opens, so a replaced endpoint is served from its next
start. The contract digest changes: repin this release in Flow and its meta
clients together; an 18.0.0 peer is refused at the greeting.

## 18.0.0: one shared Aspect type

`FlowBinding` and the imported `Caller` now use the Library's `Aspect`
directly; `FlowAspect` is removed. Regenerate and pin this release with the
matching `signal-flow` and `flow-ethos` sources, then rebuild Flow consumers
together. The contract digest changes, so an older peer is refused at the
greeting.

## 17.0.0: explicit store refusals

`Response::Refused.Store` carries the store's own error text when a meta
query cannot read or commit its requested state. `Configure.Module` now
contains the shared `flow_ethos::Key` and `flow_ethos::Source` types, so its
identity and source have the same nominal shapes as Flow's Library. Consumers
must regenerate and repin meta-signal-flow 17.0.0 with the matching Flow
Nexus; store failures must not be converted to an empty configuration or a
successful response.

## 14.0.0: signal 8.0.0, signal-flow 10.0.0

What breaks:

- meta-signal-flow depends on signal 8.0.0 (f35460de) and signal-flow
  10.0.0 (f95034de), where it depended on signal 7.0.0 and signal-flow
  9.0.0. The signal-flow types it imports and the `signal::Contracted` its
  `Query` implements are now those releases', so a crate holding the older
  ones alongside sees two distinct sets.
- The `datom` feature also enables `signal/datom`: signal 8.0.0 binds the
  same datom-codec and protos 0.32.2, so the graph holds one codec.
- The build reads the ethos with ethos-zero 16.0.0 at c2653dd8. The
  generated module is byte-identical (the build script asserts it), so
  `ETHOS`, the contract digest and every archive are unchanged from 13.0.0.

To deploy, in each consumer (signal-message, meta-signal-message, flow,
message): repin meta-signal-flow, signal-flow 10.0.0 and signal 8.0.0 in
one change. The wire is unchanged; a 13.0.0 peer still greets this one.

## 13.0.0: signal-flow 9.0.0; ReadEvents

What breaks:

- meta-signal-flow depends on signal-flow 9.0.0 (2cc48792), where it
  depended on 8.0.0. The signal-flow types it imports (`FlowNode`, `FlowId`,
  `Caller` and the rest) are now 9.0.0's, so a crate holding both versions
  sees two distinct sets. signal-flow 9.0.0 renamed its `Started` payload
  type `Launched`; meta-signal-flow names neither.
- New query `ReadEvents.FlowId`, answered `EventsRead.{ FlowId
  Vector<Event> }` (signal-flow's `Event`, imported) or
  `ReadEventsRejected.[ UnknownFlow StoreRefused ]`: the owner reads the
  harness events Flow recorded from `Report`s for one flow. `Query` and
  `Response` gain variants, so the contract digest changes and a 12.0.0
  peer is refused at the greeting.
- The ethos body is reprinted vertically by ethos-zero 16.0.0's `Printable`
  (every section was one line). No other declaration changed; the
  generated Rust differs only by the three new items, and the rkyv archive
  of every 12.0.0 value is unchanged.
- signal stays at 7.0.0 (66e7b153): signal main has no newer version.

To deploy, in flow: repin meta-signal-flow and signal-flow 9.0.0 together,
answer `ReadEvents` from the events Flow's Memory holds, then rebuild and
restart the Nexus and both CLIs together.

## 12.0.0: ethos-zero 16.0.0, signal 7.0.0, signal-flow 8.0.0, protos and datom-codec 0.32.2

What breaks:

- meta-signal-flow depends on signal 7.0.0 (the exchange layer) and
  signal-flow 8.0.0 (c297d987), where it depended on signal 5.0.0 and
  signal-flow 7.0.0. `Query` implements `signal::Contracted` over `ETHOS`;
  its digest differs from signal-flow's, so a peer greeting the meta socket
  with the ordinary contract is refused.
- The `datom` feature pins protos 0.32.2 (15b41da8) and datom-codec 0.32.2
  (4dff16b4) and no longer enables `signal/datom`. The unused signal-flow
  build-dependency is gone.
- protos 0.32's `textualize` prints vertically; one-line text, including a
  `Message` typed into a pane, is `Compactable::compact`.
- The generated Rust is byte-identical to 11.0.0's; the ethos source and the
  vocabulary are unchanged.

To deploy, in flow: repin meta-signal-flow and signal-flow together, repin
protos and datom-codec to 0.32.2, replace `.textualize()` with `.compact()`
where one line is meant, rebuild and restart the Nexus and both CLIs
together. The rkyv archive of every value is unchanged.

The ordinary Send ledger names only Send outcomes (Queued, Delivered, or its typed refusal). The owner socket's former Refusal type is named StoreRefusal so it is distinct from the imported ordinary Refusal.
# 49.0.0: per-metaflow harness flags

- `HarnessFlags.String` and `ConfigureHarnessFlags.{ Address HarnessFlags }`
  add one typed native-argument string per metaflow.
- `ConfigurationChange.HarnessFlags` replaces that family whole and
  `ConfigurationSnapshot.ConfiguredHarnessFlags` reads it. An older Flow store has an
  empty family.
- The ordinary contract is signal-flow 39.0.0, which adds Rehearse.

Flow and both clients must move with this contract.
# 68.0.0: ordinary retirement observation dependency

Pin signal-flow 55.0.0, whose ordinary Observe subscription exposes ephemeral
handover-retirement state and FIFO changes. The privileged wire is unchanged.
