//! Exact ordinary 0.81, the ordinary contract Flow 0.78 spoke, and its
//! tagged entrance: the flow CLI, the hooks and the flow MCP built with 0.78
//! greet with it. Its greeting selects its own reader and writer.
//!
//! Ordinary 0.81 is built on the frozen flow-ethos of Flow 0.79
//! (`flow-ethos-before-harness-features`), so each of its types is a
//! different Rust type from the current one, even where the two declare it
//! identically. Its Ethos text is the current one's but for four
//! declarations: the leave-out, which was a closed enum and is a feature name
//! now; its refusal, which had three words and has one; and the send
//! acceptance and its visible form, which named the cursor of their admission
//! where the current ones name their delivery id. A payload whose whole type
//! tree is declared identically at both pins crosses by its archive, variant
//! by variant, whatever flow-ethos type it holds, since an archive is the
//! layout of the declaration alone. A payload whose tree reaches one of the
//! four is projected, field by field and variant by variant, down to the
//! changed type and no further:
//!
//! - inputs: StartProfile and Replace, which carry a launch profile that
//!   names leave-outs;
//! - outputs: SendAccepted; LaunchInspected, LaunchPending and StartAmbiguous,
//!   which carry a launch's profile, intent or status; StartRejected,
//!   RehearseRejected, RefreshRejected and ReplaceRejected, whose rejections
//!   reach the refusal of a leave-out; and SendsObserved, SendChanged,
//!   DeliveriesObserved and SendsSnapshotted, whose delivery states can hold
//!   a retry whose cause is such a rejection.
//!
//! The old wire's leave-out is read by name: an old variant's own name is the
//! feature name, with the `Codex` prefix of the six Codex leave-outs dropped.
//! A current name no old variant is written for has no old spelling, and the
//! reply that holds it is not written. A current unknown feature is the old
//! wire's refusal of a leave-out of the other harness, NotForHarness. The old
//! refusals Indispensable and NeedsWorkflowLeftOut are carried by no input of
//! ordinary 0.81, and a current Nexus never answers them. The send
//! acceptance's old cursor is its delivery id, the cursor its admission
//! always had. All of these projections are in `signal_types`, which meta
//! 0.118 reads its replies through as well, so each rule is written once.
//!
//! The test `the_ordinary_0_81_entrances_differ_only_in_the_declared_changes`
//! pins the two texts to exactly those declarations, so a later change to
//! either is seen before any payload is misread.

use crate::incumbent_meta::translate_variants;
use crate::retained_ordinary::{ProjectsToCurrent, ProjectsToOld, WordsProjectionFailure};
use rkyv::rancor::Error;
use signal_flow as current;
use signal_flow_081 as old;

/// The tagged request a flow MCP built with Flow 0.78 sends: its own
/// FlowId, which is this Nexus's flow-ethos FlowId, and an ordinary 0.81
/// Input.
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
pub(super) struct FromFlowId {
    pub(super) flow_id: current::FlowId,
    pub(super) input: old::Input,
}

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
#[allow(clippy::large_enum_variant)]
pub(super) enum Reply {
    Answered(old::Output),
    UnknownFlow(current::FlowId),
}

impl signal::Contracted for FromFlowId {
    // The tagged ordinary source 0.76, 0.79 and 0.81 shipped alike; the
    // greeting differs by the ordinary ethos beside it.
    const CONTRACT_SOURCE: &'static str = include_str!("../ethos/ordinary-076-tagged.ethos");

    fn greeting() -> signal::Handshake {
        signal::Handshake::of_source(&format!("{}\n{}", Self::CONTRACT_SOURCE, old::ETHOS))
    }
}

pub(super) trait ReadsInput081 {
    fn current_input(&self) -> Result<current::Input, String>;
}

impl ReadsInput081 for old::Input {
    fn current_input(&self) -> Result<current::Input, String> {
        use current::Input as To;
        use old::Input as From;
        Ok(
            translate_variants!(self, From => To via to_current in "ordinary 0.81";
                empty: [
                    Metaflows, ClearAll, Queues, Hot, MetaflowsWithIds,
                ];
                typed: [StartProfile, Replace];
                payload: [
                    Refresh, ResolveRecipient, Stop, LaunchStatus, Observe,
                    ResolveCaller, Report, Lock, Bind, Identify, Deliver, Acknowledge, ArchiveRequest,
                    Release, Current, IdentifyThread, Send, ObserveSends, ObserveSender,
                    ObserveDeliveries, DeliverAll, Launch, Rehearse, BindSeat, Adopt, Restart, Keep,
                    Drop, Glance, Read, Cancel, Silence, Clear, Push, Remind, Answer, CloseRequest,
                    SnapshotSends, Start, TakeDown, SendSeveral, Interrupt,
                ];
                absent: [];
            ),
        )
    }
}

pub(super) trait ProjectsOutput081 {
    fn output_081(&self) -> Result<old::Output, String>;
}

impl ProjectsOutput081 for current::Output {
    fn output_081(&self) -> Result<old::Output, String> {
        use current::Output as From;
        use old::Output as To;
        Ok(
            translate_variants!(self, From => To via to_old in "ordinary 0.81";
                empty: [
                    Reported, Acknowledged, Released, DeliverKeyReused,
                ];
                typed: [
                    SendAccepted, LaunchInspected,
                    LaunchPending, StartAmbiguous, StartRejected, RehearseRejected,
                    RefreshRejected, ReplaceRejected,
                ];
                payload: [
                    Started, Refreshed, RecipientResolved, Stopped, Replaced,
                    AgentObserved, CallerResolved, Locked, Bound, Identified, RequestArchived, Current,
                    Listed, ThreadIdentified, Sent, Drained, Rehearsed, SeatBound, Adopted,
                    Restarted, Kept, Dropped,
                    Glanced, Handover, Cancelled, Silenced, Cleared, AllCleared, Pushed, Hot,
                    Reminded, Answered, RequestClosed,
                    RecipientResolutionRejected, StopRejected,
                    LaunchStatusRejected, CallerResolutionRejected,
                    RetirementObserved, RetirementChanged, RetirementObservationFailed, Woken, Refused,
                    SendRefused, Failed, RestartRefused, KeepRefused, DropRefused, GlanceRefused,
                    ReadRefused, ArchiveRejected, RefreshQueued, FrameRefused, UndecodableObserved,
                    TurnEndsObserved, TurnEnded, MetaflowsObserved, MetaflowChanged, MetaflowGone,
                    CancelRejected, SilenceRejected, AnswerRejected, CloseRequestRejected,
                    RestartQueued, ReapPending, HandoverPending, HandoverSuperseded, Down, TakenDown,
                    TakeDownRejected, StartedDry, SentSeveral, UnknownFaculty, ListedWithIds,
                ];
                absent: [Queues, SendsObserved, SendChanged, DeliveriesObserved, SendsSnapshotted, HandoverFileRefused];
            renamed: [QueuesAtAddresses => Queues, SendsObservedAtAddresses => SendsObserved, SendChangedAtAddresses => SendChanged, DeliveriesObservedAtAddresses => DeliveriesObserved, SendsSnapshottedAtAddresses => SendsSnapshotted];
            ),
        )
    }
}

/// The signal-flow 0.81 types whose tree holds a changed declaration, and the
/// current ones, down to the leave-out and the send acceptance. Meta 0.118,
/// which is built on the same signal-flow 0.81, reads its replies through
/// these too.
pub(crate) mod signal_types {
    use crate::retained_ordinary::{
        ProjectionFailure, ProjectsToOld, cross, project_crossing, project_type,
    };
    use crate::retained_signal_types::{
        project_feature_name, project_leave_out, project_leave_out_refusal,
    };
    use signal_flow as current;

    project_leave_out!(signal_flow_081; [ClaudeAiConnectors, ConfiguredMcpServers, AgentTool, ExplorePlanAgents, FileTools, WorkflowTool, ScheduleWakeupTool, ReportFindingsTool, ListAgentsTool, CronTools, WebTools, DeferredTools, SkillTool, BundledSkills, ClaudeMd, GitInstructions, AttributionReminder, UserSettings, ToolSearch, BashTool, CodexSkillListing, CodexAgentsMd, CodexCollaborationMode, CodexEnvironmentContext, CodexPermissions, CodexDeveloperInstructions]);
    project_leave_out_refusal!(signal_flow_081);
    project_feature_name!(signal_flow_081);
    project_type!(both; newtype signal_flow_081::LeaveOuts => signal_flow::LeaveOuts);

    project_crossing!(outputs; struct signal_flow_081::LaunchAttempt => signal_flow::LaunchAttempt {
        typed: [launch_profile, prompt_delivery_intent_option, prompt_delivery_result_option];
        crossed: [
            launch_request_id, prompt_sha256, origin, launch_attempt_phase,
            native_launch_intent_option, native_launch_binding_option,
            registration_acknowledgement_option
        ];
    });
    project_crossing!(both; struct signal_flow_081::LaunchProfile => signal_flow::LaunchProfile {
        typed: [leave_outs_option];
        crossed: [
            launch_request_id, system_modules, prompt_modules, remembering, address, model_name,
            effort, flow_id_option, herdr_session_name, flow_kind, tool_set, instruction_prompt
        ];
    });
    project_crossing!(outputs; struct signal_flow_081::PromptDeliveryIntent => signal_flow::PromptDeliveryIntent {
        typed: [leave_outs];
        crossed: [
            launch_request_id, prompt_sha256, flow_id, native_session_id, harness_kind,
            model_name, effort, prompt_sha256_vector, parts_submitted, stops_reported,
            herdr_pane_binding, native_transcript_boundary
        ];
    });
    project_crossing!(outputs; enum signal_flow_081::PromptDeliveryResult => signal_flow::PromptDeliveryResult {
        unit: [];
        typed: [Ambiguous];
        crossed: [Observed];
        old_only: [];
        cur_only: [];
    });
    project_crossing!(outputs; struct signal_flow_081::Queue => signal_flow::Queue {
        typed: [];
        crossed: [address, visible_native_input_vector];
    });
    project_crossing!(outputs; struct signal_flow_081::DeliverySnapshot => signal_flow::DeliverySnapshot {
        typed: [delivery_state];
        crossed: [delivery_cursor, delivery_id, request_id, sent_by, address];
    });
    project_crossing!(outputs; enum signal_flow_081::DeliveryState => signal_flow::DeliveryState {
        unit: [Queued, Attempting, Uncertain, Read, Withdrawn, Archived, Abandoned];
        typed: [Retryable];
        crossed: [Delivered, Failed];
        old_only: [];
        cur_only: [];
    });
    project_crossing!(outputs; enum signal_flow_081::RetryCause => signal_flow::RetryCause {
        unit: [HistoryAbsent, HandOverRefused, OwnerResolvedAbsent];
        typed: [WakeRefused];
        crossed: [];
        old_only: [];
        cur_only: [];
    });
    project_crossing!(outputs; enum signal_flow_081::RefreshRejection => signal_flow::RefreshRejection {
        unit: [NotAwake, Locked, CloseRefused, PersistenceRefused, HerdrUnavailable, Undeclared, SuccessorUnconfirmed];
        typed: [SuccessorRefused];
        crossed: [CallerNotCurrent];
        old_only: [];
        cur_only: [];
    });
    project_crossing!(outputs; enum signal_flow_081::ReplaceRejection => signal_flow::ReplaceRejection {
        unit: [PredecessorAbsent, UnknownPredecessor, PredecessorStopped, Locked];
        typed: [LaunchRefused];
        crossed: [];
        old_only: [];
        cur_only: [];
    });
    project_crossing!(outputs; enum signal_flow_081::StartRejection => signal_flow::StartRejection {
        unit: [
            LaunchRequestConflict, LaunchPersistenceRefused, IntentPersistenceRefused,
            OriginUnavailable, AddressAwake, Undeclared, ParkedLaunchDropped, StartRequired
        ];
        typed: [LeaveOutRefused];
        crossed: [
            CompositionRefused, MalformedHarnessFlags, NativeLaunchRefused, BindingRefused,
            RegistrationRefused, ContextRefused, HarnessSpawnRefused, ModelRefused, TopicRefused,
            ToolCatalogRefused
        ];
        old_only: [];
        cur_only: [];
    });
    project_crossing!(outputs; enum signal_flow_081::VisibleDeliveryState => signal_flow::VisibleDeliveryState {
        unit: [Queued, Attempting, Uncertain, Delivered, Read, Withdrawn, Archived, Abandoned];
        typed: [Retryable];
        crossed: [Failed];
        old_only: [];
        cur_only: [];
    });

    project_crossing!(outputs; struct signal_flow_081::LaunchInspection => signal_flow::LaunchInspection {
        typed: [launch_attempt, launch_status_outcome_option];
        crossed: [flow_node_option];
    });
    project_crossing!(outputs; enum signal_flow_081::LaunchStatusOutcome => signal_flow::LaunchStatusOutcome {
        unit: [];
        typed: [StartRejected, ReplaceRejected];
        crossed: [Started, Replaced, ReapPending, HandoverPending, HandoverSuperseded];
        old_only: [];
        cur_only: [];
    });
    project_crossing!(outputs; struct signal_flow_081::VisibleSendObservation => signal_flow::VisibleSendObservation {
        typed: [visible_delivery_snapshot_vector];
        crossed: [store_identity, delivery_cursor];
    });
    project_crossing!(outputs; struct signal_flow_081::VisibleDeliverySnapshot => signal_flow::VisibleDeliverySnapshot {
        typed: [visible_delivery_state];
        crossed: [request_id, delivery_cursor, visible_sender, address];
    });

    /// The old acceptance answered with the cursor of the delivery's
    /// admission, and the delivery id is that cursor: the old cursor is the
    /// current delivery id, as it always was. This is the one place the rule is
    /// written; ordinary 0.81 answers SendAccepted through it and meta 0.118
    /// answers an accepted send outcome through it.
    impl ProjectsToOld<signal_flow_081::VisibleSendAcceptance> for signal_flow::VisibleSendAcceptance {
        fn to_old(&self) -> Result<signal_flow_081::VisibleSendAcceptance, ProjectionFailure> {
            Ok(signal_flow_081::VisibleSendAcceptance {
                request_id: cross!(&self.request_id),
                delivery_cursor: signal_flow_081::DeliveryCursor(self.delivery_id.0),
                visible_delivery_state: ProjectsToOld::to_old(&self.visible_delivery_state)?,
            })
        }
    }
}
