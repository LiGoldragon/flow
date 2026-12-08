//! The direct meta entrance for the incumbent 0.109 contract. Its greeting
//! selects its own reader and writer. Neither root enum is wire-compatible
//! by assumption: each variant is named on both sides of the boundary.
//!
//! The incumbent is built on ordinary 0.76's signal-flow and the frozen
//! flow-ethos, so every type it names that is, or holds, a flow-ethos type
//! is a different Rust type from the current one. Each crosses by its own
//! named projection (`retained_ordinary::ProjectsToCurrent` for a request,
//! `ProjectsToOld` for a reply), field by field and variant by variant; the
//! signal-flow types of the incumbent are projected by the impls of the
//! ordinary 0.76 module. The old delivery id has no projection: Withdraw, and
//! the Debugged and DeliveryDebugged replies that carry it, are refused
//! before any effect.

use crate::retained_ordinary::{
    ProjectsToCurrent, ProjectsToOld, WordsProjectionFailure, project_type,
};
use ::incumbent_meta as incumbent;
use meta_signal_flow as current;
// Each crate root re-exports flow-ethos's Path over its generated Path; the
// Configuration Path is named explicitly on both sides.
use ::incumbent_meta::generated::signal as incumbent_signal;
use meta_signal_flow::generated::signal as current_signal;
use rkyv::rancor::Error;

// Where the two generated crates each declare a payload, the conversion is of
// that named variant's payload alone, and a failure is worded in the retained
// contract's name. The retained meta 0.118 entrance crosses by the same arms. A typed arm projects its whole body by
// the trait method named after `via`; a payload arm is archived only where
// its whole type tree is declared identically at both pins and holds no
// flow-ethos type. Never pass the bytes of an Input or Output through as
// another root enum, and keep no clone of one crate's type as the other's.
macro_rules! translate_variants {
    ($value:expr, $from:ident => $to:ident via $via:ident in $contract:literal;
        empty: [$($empty:ident),* $(,)?];
        typed: [$($typed:ident),* $(,)?];
        payload: [$($payload:ident),* $(,)?];
        absent: [$($absent:ident),* $(,)?];
        $(renamed: [$($new:ident => $old:ident),* $(,)?];)?
    ) => {
        match $value {
            $($from::$empty => $to::$empty,)*
            $($from::$typed(body) => $to::$typed(
                body.$via().map_err(|error| error.worded($contract))?,
            ),)*
            $($($from::$new(body) => $to::$old(
                body.$via().map_err(|error| error.worded($contract))?,
            ),)*)?
            $($from::$payload(body) => {
                let bytes = rkyv::to_bytes::<Error>(body).map_err(|error| error.to_string())?;
                $to::$payload(rkyv::from_bytes::<_, Error>(&bytes).map_err(|error| error.to_string())?)
            },)*
            $($from::$absent { .. } => return Err(concat!(
                $contract, " contract's ", stringify!($absent), " has no current counterpart"
            ).to_owned()),)*
        }
    };
}
pub(crate) use translate_variants;

pub(super) trait ReadsIncumbentRequest {
    fn read_incumbent_request(&self) -> Result<current::Input, String>;
}

impl ReadsIncumbentRequest for [u8] {
    fn read_incumbent_request(&self) -> Result<current::Input, String> {
        use current::Input as To;
        use incumbent::Input as From;
        let input = rkyv::from_bytes::<From, Error>(self).map_err(|error| error.to_string())?;
        // A permaflow declaration carries its faculty's name since Meta
        // 0.118; the incumbent's carries none, so its layout is not this
        // one and no faculty may be declared without a name. Refused before
        // any effect.
        if let From::Configure(
            incumbent::ConfigurationChange::Permaflow(_)
            | incumbent::ConfigurationChange::Metaflows(_),
        ) = &input
        {
            return Err(
                "incumbent meta contract declares no faculty name: its Configure.Permaflow and Configure.Metaflows are refused"
                    .to_owned(),
            );
        }
        // Withdraw names the delivery it withdraws by the old delivery id,
        // and every positive answer to Debug and DebugDelivery (Debugged,
        // DeliveryDebugged) carries it; the old id has no current spelling
        // and is never parsed or converted: all three are refused before any
        // effect. Configuration and ObserveConfiguration are answered only by
        // a Configuration, which holds every declaration with its faculty's
        // name and so has no incumbent spelling; ObserveConfiguration would
        // also open a watcher. Both are refused here, before any dispatch or
        // subscription. The incumbent has no typed word for it: the
        // connection closes after the request frame, with no reply frame,
        // as for Withdraw.
        Ok(
            translate_variants!(&input, From => To via to_current in "incumbent meta";
                empty: [ReadSendOutcomes, ObserveLegacyArchive, Hold, Resume];
                typed: [
                    InspectModelEffort, Configure, RegisterFlow, MetaBindExisting, Restart, TypeMessage,
                    Vet, Command, ReadEvents, ReadQueueDeliveries, Inspect, Rebind,
                    Remove, SetState, CrystallizeNow, Renew, Close, Unlock, Forget,
                    HoldPermaflow, ReleasePermaflow, ReleaseParkedLaunches,
                ];
                payload: [ConsumeReset, ResolvePeer, ResolveQueueDelivery, AbandonQueueDelivery];
                absent: [Withdraw, Debug, DebugDelivery, Configuration, ObserveConfiguration];
                renamed: [Deliver => DeliverAtAddress];
            ),
        )
    }
}

pub(super) trait EncodesIncumbentReply {
    fn incumbent_reply(&self) -> Result<Vec<u8>, String>;
}

impl EncodesIncumbentReply for current::Output {
    fn incumbent_reply(&self) -> Result<Vec<u8>, String> {
        use current::Output as From;
        use incumbent::Output as To;
        let reply = translate_variants!(self, From => To via to_old in "incumbent meta";
            empty: [
                Vetted, Withdrawn, Unconfigured, Held, Resumed, ReadSendOutcomesRejected, InspectRejected,
            ];
            typed: [
                ModelEffortInspected, Configured, FlowRegistered, BoundExisting, Restarted, Commanded,
                PeerResolved, EventsRead, QueueDeliveriesRead, SendOutcomesRead, LegacyArchiveObserved,
                QueueDeliveryResolved, Inspected, Rebound, Removed, StateSet, Asked, Renewed, Closed,
                Unlocked, Forgotten, PermaflowHeld, PermaflowReleased, QueueDeliveryAbandoned,
                ParkedLaunchesReleased, ConfigureRefused, RestartRefused, OrdinaryRefused,
                DeliveryRejected, CommandRejected, PeerResolutionRejected, Refused, RebindRejected,
                RestartQueued, ParkedLaunchReleaseRejected,
            ];
            payload: [
                ResetConsumed, MessageTyped, ResetRejected, FlowRegistrationRejected,
                BindExistingRejected, ReadEventsRejected, ReadQueueDeliveriesRejected,
                ObserveLegacyArchiveRejected, ResolveQueueDeliveryRejected, DebugDeliveryRejected,
                WithdrawRejected, AbandonQueueDeliveryRejected,
            ];
            // Configuration holds every declaration with its faculty's name,
            // a layout the incumbent does not read. Debugged and
            // DeliveryDebugged carry the delivery id, which the incumbent
            // names by the old id and the current Nexus by its own: neither
            // is converted, so neither reply is written.
            absent: [
                Configuration, Debugged, DeliveryDebugged, ForceAssigned, ForceAssignRejected,
                SocketLinkConfigured, SocketLinkConfiguration, SocketLinkRefused, Registered,
                FacultyDirectory, HarnessDeclarations, PermaflowDefinitions, Delivered, DeliveryFacultyUnknown,
                CallerOnlyAdmitted, CallerOnlyRemoved, CallerOnlyRejected,
                DatabaseExported, DatabaseExportRefused, VisitorRegistered,
            ];
            renamed: [DeliveredAtAddress => Delivered];
        );
        rkyv::to_bytes::<Error>(&reply)
            .map(|bytes| bytes.to_vec())
            .map_err(|error| error.to_string())
    }
}

// The types the incumbent declares itself, and the current ones of the
// declaration, projected in the direction its arms need. The signal-flow and
// flow-ethos types they name are projected where those are declared
// (`ordinary_076`, `retained_ordinary`).
project_type!(outputs; enum incumbent::AbandonmentCause => current::AbandonmentCause { unit: []; tuple: [Owner, FlowRetired, RequestEnded]; old_only: []; cur_only: []; refused: []; });
project_type!(outputs; struct incumbent::AbandonmentRecord => current::AbandonmentRecord { abandonment_cause, queue_resolution_reason, unix_seconds });
project_type!(outputs; enum incumbent::AbsenceProof => current::AbsenceProof { unit: [HandOverRefused, HistoryAbsent]; tuple: []; old_only: []; cur_only: []; refused: []; });
project_type!(both; struct incumbent::Amend_Data => current::AmendAtAddress_Data { address, change });
project_type!(both; enum incumbent::AstraEffort => current::AstraEffort { unit: [Low, Medium, High, ExtraHigh, Max, Ultra]; tuple: []; old_only: []; cur_only: []; refused: []; });
project_type!(outputs; newtype incumbent::Attempts => current::Attempts);
project_type!(outputs; struct incumbent::Binding => current::Binding { flow_node_option, process_option });
project_type!(outputs; enum incumbent::BodyRefusal => current::BodyRefusal { unit: [EmptyBody]; tuple: [HarnessCommand, ControlCharacter]; old_only: []; cur_only: []; refused: []; });
project_type!(outputs; struct incumbent::BoundExisting => current::BoundExisting { flow_container, flow_binding_result });
project_type!(outputs; struct incumbent::BoundFlowBinding => current::BoundFlowBinding { flow_id, flow_lifecycle });
project_type!(both; newtype incumbent::BoundaryIdentity => current::BoundaryIdentity);
project_type!(outputs; newtype incumbent::ByteOffset => current::ByteOffset);
project_type!(both; enum incumbent::Change => current::Change { unit: []; tuple: [Workspace, Purpose, Kind, Continuity, Effort, Add, Remove, RefreshMode]; old_only: []; cur_only: [Model, Name]; refused: []; });
project_type!(both; newtype incumbent::CodexAppServerBinary => current::CodexAppServerBinary);
project_type!(outputs; enum incumbent::CommandGrade => current::CommandGrade { unit: [Transported, Observed, Uncertain]; tuple: []; old_only: []; cur_only: []; refused: []; });
project_type!(outputs; newtype incumbent::CommandLine => current::CommandLine);
project_type!(outputs; struct incumbent::CommandOutcome => current::CommandOutcome { flow_id, harness_command_kind, command_grade });
project_type!(outputs; enum incumbent::CommandRejection => current::CommandRejection { unit: [UnknownFlow, FlowStopped, RouteUnavailable, RecipientBlocked, UnsupportedForHarness, NotDelivered, FlowRetired, FlowExited, Unconfirmed]; tuple: [CompactionRefused, Superseded]; old_only: []; cur_only: []; refused: []; });
project_type!(inputs; struct incumbent::CommandRequest => current::CommandRequest { flow_id, harness_command_kind });
project_type!(outputs; enum incumbent::CompactionRefusal => current::CompactionRefusal { unit: [Unmeasured, NoThreshold]; tuple: [BelowThreshold]; old_only: []; cur_only: []; refused: []; });
project_type!(both; enum incumbent::ConfigurationChange => current::ConfigurationChange { unit: []; tuple: [ModelEffort, Models, Thresholds, HandoverPolicies, HandoverArchive, HandoverCount, PublicationDeadline, Nexus, SendServers, HarnessFlags, Investigation, DefaultMinutes, Heartbeat, ProtectedAddresses, Counters, RequestIdDraws, AnnouncementTries, HarnessHook, ContextWarningPolicy, HarnessHookEvents, Refresh, SuccessorRecoveryText, EndedTurnRetention]; old_only: [Permaflow]; cur_only: [Rename, NextModel, NextCodexServer, DefaultCodexServer, Roles, Domains, Harness, PlainSendPriority, PermaflowAtAddress, Permaflow, Amend, Wait, AncestryLimit, ReadinessLines]; refused: [Metaflows]; renamed: [Harness => HarnessProfile, Amend => AmendAtAddress]; });
project_type!(both; struct incumbent::ConfigureCounters => current::ConfigureCounters { logical_delivery, queue_attempt, send_outcome });
project_type!(both; struct incumbent::ConfigureHarnessFlags => current::ConfigureHarnessFlags { address, harness_flag_text });
project_type!(both; struct incumbent::ConfigureModel => current::ConfigureModel { model, native });
project_type!(both; struct incumbent::ConfigureNexus => current::ConfigureNexus { source_root, first_codex_endpoint, second_codex_endpoint, harness_profiles, meta_aspects, message_nexus_path_option, message_nexus_binary_option, curriculum_nexus_path, lease, presentation_prompt_option, herdr_session_name, herdr_config_root });
project_type!(outputs; enum incumbent::ConfigureRefusal => current::ConfigureRefusal { unit: [StoreRefused, DuplicateEntry, CodexModelsOverlap, RequestIdDrawsRefused, AnnouncementTriesRefused, CurriculumUnavailable, EndedTurnRetentionRefused]; tuple: [ContextWarningConfigurationRefused, HandoverConfigurationRefused, TopicRefused, MinutesRefused, CountersRefused, UnknownFeature, UnknownModule, EffortModelMismatch, UndeclaredModelRange]; old_only: []; cur_only: [UnknownFaculty, NameTaken, NameUnregistered, NameDiffers, VariantFixed, UnknownPermaflow, WaitRefused, AncestryLimitRefused, ReadinessLinesRefused]; refused: []; renamed: [UnknownPermaflow => UnknownPermaflowAtAddress]; });
project_type!(both; struct incumbent::ConfigureSendServer => current::ConfigureSendServer { codex_app_server_binary, mcp_send_server_binary });
project_type!(both; struct incumbent::ConfigureThreshold => current::ConfigureThreshold { model_name, refresh_threshold });
project_type!(inputs; enum incumbent::Content => current::Content { unit: []; tuple: [Text, Living]; old_only: []; cur_only: []; refused: [Waking]; });
project_type!(outputs; struct incumbent::ContextBelowThreshold => current::ContextBelowThreshold { context_tokens, refresh_tokens });
project_type!(both; struct incumbent::ContextBoundaryEvidence => current::ContextBoundaryEvidence { harness_kind, harness_version, transcript_path, boundary_identity, coverage_gap });
project_type!(outputs; newtype incumbent::ContextTokens => current::ContextTokens);
project_type!(both; enum incumbent::ContextUsageProjection => current::ContextUsageProjection { unit: [CodexLastTotal, ClaudeCompletedInputWithCache]; tuple: []; old_only: []; cur_only: []; refused: []; });
project_type!(outputs; enum incumbent::ContextWarningConfigurationRefusal => current::ContextWarningConfigurationRefusal { unit: [InvalidWarningTokens, InvalidRemainingPercent, DuplicateStage, MissingStage, InvalidStageOrder, WarningTextRefused, DuplicateHookEvent]; tuple: []; old_only: []; cur_only: []; refused: []; });
project_type!(both; struct incumbent::ContextWarningLimit => current::ContextWarningLimit { limit_basis, warning_tokens, context_boundary_evidence });
project_type!(both; struct incumbent::ContextWarningPolicy => current::ContextWarningPolicy { model_name, context_warning_limit, context_usage_projection, warning_boundary_vector });
project_type!(both; enum incumbent::Continuity => current::Continuity { unit: [OneShot, Maintained]; tuple: []; old_only: []; cur_only: []; refused: []; });
project_type!(outputs; enum incumbent::CountersRefusal => current::CountersRefusal { unit: [NotEmpty, NotRunning]; tuple: [Lowered]; old_only: []; cur_only: []; refused: []; });
project_type!(both; newtype incumbent::CoverageGap => current::CoverageGap);
project_type!(both; newtype incumbent::CurriculumNexusPath => current::CurriculumNexusPath);
project_type!(inputs; newtype incumbent::DeliveryId => current::TypingIdempotencyKey);
project_type!(outputs; enum incumbent::DeliveryRejection => current::DeliveryRejection { unit: [UnknownFlow, FlowStopped, RouteUnavailable, RecipientWorking, RecipientBlocked, ComposerOccupied, NotDelivered, PersistenceRefused, FlowRetired, FlowExited, PastThreshold, Unconfirmed]; tuple: [BodyRefused, Superseded]; old_only: []; cur_only: []; refused: []; });
project_type!(inputs; renamed incumbent::DeliveryRequest => current::DeliveryRequest { delivery_id => typing_idempotency_key, flow_id => flow_id, message => message });
project_type!(both; newtype incumbent::DrawBound => current::DrawBound);
project_type!(both; newtype incumbent::Duration => current::Duration);
project_type!(both; enum incumbent::Effort => current::Effort { unit: [Default]; tuple: [Fable, Opus, Sonnet, Haiku, Astra, Sol, Luna, Terra]; old_only: []; cur_only: []; refused: []; });
project_type!(both; enum incumbent::Element => current::Element { unit: []; tuple: [SystemModule, PromptModule, LeaveOut]; old_only: []; cur_only: []; refused: []; });
project_type!(outputs; struct incumbent::EventsRead_Data => current::EventsRead_Data { flow_id, harness_event_metadata_vector });
project_type!(both; newtype incumbent::EveryMinutes => current::EveryMinutes);
project_type!(both; enum incumbent::FableEffort => current::FableEffort { unit: [Low, Medium, High, ExtraHigh, Max]; tuple: []; old_only: []; cur_only: []; refused: []; });
project_type!(inputs; struct incumbent::FlowBinding => current::FlowBinding { flow_id, aspect, model_name, harness_kind, native_session_id, herdr_workspace_id, herdr_pane_id, herdr_tab_id, herdr_terminal_id, herdr_agent_name, process_identity, working_directory });
project_type!(outputs; enum incumbent::FlowBindingRefusalReason => current::FlowBindingRefusalReason { unit: [AmbiguousPane, DeadProcess, DuplicateFlowId, AnatomyMismatch, PaneAbsent, ProcessMismatch, SessionMismatch, SessionUnreported, SessionUnproven, HerdrUnreadable, RoleMismatch, AddressOwnerLive, AddressOwnerUnknown, NativeIdentityMismatch]; tuple: []; old_only: []; cur_only: []; refused: []; });
project_type!(outputs; enum incumbent::FlowBindingResult => current::FlowBindingResult { unit: []; tuple: [Bound, Refused]; old_only: []; cur_only: []; refused: []; });
project_type!(both; struct incumbent::FlowContainer => current::FlowContainer { herdr_session_name, herdr_server_socket_path, process_identity, meta_flow_owner_id });
project_type!(outputs; enum incumbent::FlowLifecycle => current::FlowLifecycle { unit: [RegisteredUnconfirmed, AdoptedActive]; tuple: []; old_only: []; cur_only: []; refused: []; });
project_type!(both; enum incumbent::HaikuEffort => current::HaikuEffort { unit: [Low, Medium, High, ExtraHigh, Max]; tuple: []; old_only: []; cur_only: []; refused: []; });
project_type!(outputs; enum incumbent::HandoverConfigurationRefusal => current::HandoverConfigurationRefusal { unit: [InvalidWarningShareLeft, InvalidEveryMinutes, InvalidHandoverCount, NegativeHandoverCount, InvalidPublicationDeadline, DuplicatePolicy, DuplicateArchive, StoreRefused]; tuple: []; old_only: []; cur_only: []; refused: []; });
project_type!(both; struct incumbent::HandoverPolicy => current::HandoverPolicy { model_name, warning_share_left, reminder_text, every_minutes });
project_type!(both; enum incumbent::HarnessCommandKind => current::HarnessCommandKind { unit: [Compact, Interrupt]; tuple: []; old_only: []; cur_only: []; refused: []; });
project_type!(outputs; enum incumbent::HarnessEventMetadata => current::HarnessEventMetadata { unit: []; tuple: [Started, ToolUsed, Stopped, PromptSubmitted, Ended, Cleared]; old_only: []; cur_only: []; refused: []; });
project_type!(both; newtype incumbent::HarnessFlagText => current::HarnessFlagText);
project_type!(both; enum incumbent::HarnessHookEvent => current::HarnessHookEvent { unit: [SessionStart, PostToolUse, UserPromptSubmit, Stop, SessionEnd]; tuple: []; old_only: []; cur_only: []; refused: []; });
project_type!(both; newtype incumbent::HarnessVersion => current::HarnessVersion);
project_type!(both; struct incumbent::HeartbeatConfig => current::HeartbeatConfig { heartbeat_period_seconds, heartbeat_recipients });
project_type!(both; newtype incumbent::HeartbeatPeriodSeconds => current::HeartbeatPeriodSeconds);
project_type!(both; newtype incumbent::HeartbeatRecipients => current::HeartbeatRecipients);
project_type!(both; newtype incumbent::HerdrConfigRoot => current::HerdrConfigRoot);
project_type!(both; newtype incumbent::HerdrServerSocketPath => current::HerdrServerSocketPath);
project_type!(inputs; newtype incumbent::HerdrTabId => current::HerdrTabId);
project_type!(outputs; struct incumbent::Inspected_Data => current::Inspected_Data { visible_metaflow, binding, lock_vector, visible_attempt_vector, restart_record_option, permaflow_hold });
project_type!(inputs; struct incumbent::Letter => current::Letter { visible_sender, content });
project_type!(both; enum incumbent::LimitBasis => current::LimitBasis { unit: [NativeEffectiveLimit, ProvisionalPolicy]; tuple: []; old_only: []; cur_only: []; refused: []; });
project_type!(inputs; struct incumbent::Living_Data => current::Living_Data { context, verbatim });
project_type!(both; newtype incumbent::LogicalDelivery => current::LogicalDelivery);
project_type!(both; enum incumbent::LunaEffort => current::LunaEffort { unit: [Low, Medium, High, ExtraHigh, Max]; tuple: []; old_only: []; cur_only: []; refused: []; });
project_type!(both; newtype incumbent::McpSendServerBinary => current::McpSendServerBinary);
project_type!(inputs; enum incumbent::Message => current::Message { unit: []; tuple: [HardAbrupt, MiddleAbrupt, Soft]; old_only: []; cur_only: []; refused: []; });
project_type!(inputs; struct incumbent::MetaBindExisting => current::MetaBindExisting { flow_container, address, flow_binding });
project_type!(both; newtype incumbent::MetaFlowOwnerId => current::MetaFlowOwnerId);
project_type!(both; struct incumbent::ModelEffort => current::ModelEffort { model, effort });
project_type!(outputs; struct incumbent::ModelEffortRange => current::ModelEffortRange { model, native, effort_vector });
project_type!(both; newtype incumbent::Native => current::Native);
project_type!(outputs; struct incumbent::OldSeat => current::OldSeat { herdr_route, process_option });
project_type!(both; enum incumbent::OpusEffort => current::OpusEffort { unit: [Low, Medium, High, ExtraHigh, Max]; tuple: []; old_only: []; cur_only: []; refused: []; });
project_type!(both; enum incumbent::ParkedLaunchDisposition => current::ParkedLaunchDisposition { unit: [Start, Drop]; tuple: []; old_only: []; cur_only: []; refused: []; });
project_type!(both; struct incumbent::ParkedLaunchRelease => current::ParkedLaunchRelease { address, parked_launch_disposition, launch_request_id_vector });
project_type!(outputs; struct incumbent::ParkedLaunchReleaseRejected_Data => current::ParkedLaunchReleaseRejected_Data { address, launch_request_id_vector });
project_type!(both; newtype incumbent_signal::Path => current_signal::Path);
project_type!(outputs; enum incumbent::PermaflowHold => current::PermaflowHold { unit: [Held, Released]; tuple: []; old_only: []; cur_only: []; refused: []; });
project_type!(both; newtype incumbent::PresentationPrompt => current::PresentationPrompt);
project_type!(outputs; enum incumbent::PriorSendOutcome => current::PriorSendOutcome { unit: [Queued, Delivered]; tuple: []; old_only: []; cur_only: []; refused: []; });
project_type!(both; newtype incumbent::ProcessId => current::ProcessId);
project_type!(both; struct incumbent::ProcessIdentity => current::ProcessIdentity { process_id, process_user_id, process_start_token });
project_type!(both; newtype incumbent::ProcessStartToken => current::ProcessStartToken);
project_type!(both; newtype incumbent::ProcessUserId => current::ProcessUserId);
project_type!(both; newtype incumbent::Purpose => current::Purpose);
project_type!(both; newtype incumbent::QueueAttempt => current::QueueAttempt);
project_type!(outputs; struct incumbent::QueueDeliveriesRead_Data => current::QueueDeliveriesRead_Data { address, visible_queue_delivery_vector });
project_type!(outputs; struct incumbent::QueueDeliveryAbandoned_Data => current::QueueDeliveryAbandoned_Data { address, abandonment_record });
project_type!(outputs; struct incumbent::QueueDeliveryResolved_Data => current::QueueDeliveryResolved_Data { address, visible_queue_delivery_resolution });
project_type!(outputs; enum incumbent::QueueResolutionOutcome => current::QueueResolutionOutcome { unit: [Delivered, Absent]; tuple: []; old_only: []; cur_only: []; refused: []; });
project_type!(outputs; newtype incumbent::QueueResolutionReason => current::QueueResolutionReason);
project_type!(outputs; enum incumbent::RebindRejected_Data => current::RebindRejected_Data { unit: [UnknownAddress, PaneAbsent, FlowUnknown, NotAwake, HerdrUnavailable]; tuple: [FlowTaken]; old_only: []; cur_only: []; refused: []; });
project_type!(inputs; struct incumbent::Rebind_Data => current::Rebind_Data { address, rebinding });
project_type!(inputs; enum incumbent::Rebinding => current::Rebinding { unit: []; tuple: [Pane, Flow]; old_only: []; cur_only: []; refused: []; });
project_type!(both; enum incumbent::RefreshMode => current::RefreshMode { unit: [Automatic, Manual]; tuple: []; old_only: []; cur_only: []; refused: []; });
project_type!(both; newtype incumbent::RefreshThreshold => current::RefreshThreshold);
project_type!(outputs; newtype incumbent::RefreshTokens => current::RefreshTokens);
project_type!(outputs; struct incumbent::RefusedFlowBinding => current::RefusedFlowBinding { flow_id, flow_binding_refusal_reason });
project_type!(outputs; enum incumbent::Refused_Data => current::Refused_Data { unit: []; tuple: [UnknownFlow, UnknownAddress, Harnessed, Unharnessed, Restarting, CapsuleRefused, Unrenewed, StoreRefused, PermaflowHeld]; old_only: []; cur_only: []; refused: []; });
project_type!(both; newtype incumbent::RemainingPercent => current::RemainingPercent);
project_type!(both; newtype incumbent::ReminderText => current::ReminderText);
project_type!(both; enum incumbent::Removal => current::Removal { unit: []; tuple: [Refresh, ContextWarning]; old_only: []; cur_only: [Harness, Permaflow]; refused: []; renamed: [Harness => HarnessProfile, Permaflow => PermaflowAtAddress]; });
project_type!(outputs; newtype incumbent::RequestDigest => current::RequestDigest);
project_type!(outputs; struct incumbent::ResolverIdentity => current::ResolverIdentity { process_identity, flow_id_option });
project_type!(outputs; enum incumbent::RestartFailure => current::RestartFailure { unit: [CloseRefused, CloseUnproven, BindMismatch, Stopped]; tuple: [ResumeRefused]; old_only: []; cur_only: []; refused: []; });
project_type!(outputs; enum incumbent::RestartPhase => current::RestartPhase { unit: [Closing, Closed, Opening]; tuple: [Spawning, Failed, Interrupted]; old_only: []; cur_only: []; refused: []; });
project_type!(outputs; struct incumbent::RestartRecord => current::RestartRecord { flow_id, native_session_id, address, old_seat, restart_phase, attempts });
project_type!(both; newtype incumbent::Root => current::Root);
project_type!(both; newtype incumbent::SendOutcome => current::SendOutcome);
project_type!(inputs; struct incumbent::SetState_Data => current::SetState_Data { flow_id, state });
project_type!(both; enum incumbent::SolEffort => current::SolEffort { unit: [Low, Medium, High, ExtraHigh, Max, Ultra]; tuple: []; old_only: []; cur_only: []; refused: []; });
project_type!(both; enum incumbent::SonnetEffort => current::SonnetEffort { unit: [Low, Medium, High, ExtraHigh, Max]; tuple: []; old_only: []; cur_only: []; refused: []; });
project_type!(both; enum incumbent::State => current::State { unit: [Acting, Resting, Crystallizing, Asleep, Down]; tuple: []; old_only: []; cur_only: []; refused: []; });
project_type!(outputs; struct incumbent::StateSet_Data => current::StateSet_Data { flow_id, state });
project_type!(outputs; struct incumbent::StopMetadata => current::StopMetadata { native_session_id_option, transcript_path_option, background_work });
project_type!(outputs; newtype incumbent::StoreFailure => current::StoreFailure);
project_type!(both; newtype incumbent::SuccessorRecoveryText => current::SuccessorRecoveryText);
project_type!(both; enum incumbent::TerraEffort => current::TerraEffort { unit: [Low, Medium, High, ExtraHigh, Max, Ultra]; tuple: []; old_only: []; cur_only: []; refused: []; });
project_type!(both; newtype incumbent::TryBound => current::TryBound);
project_type!(both; newtype incumbent::TurnRetentionBound => current::TurnRetentionBound);
project_type!(outputs; enum incumbent::Undecided => current::Undecided { unit: [HistoryUnreadable, HistoryReplaced, PendingInHarness, Ambiguous, SeatNotResting, AbsenceUnprovable]; tuple: []; old_only: []; cur_only: []; refused: []; });
project_type!(outputs; newtype incumbent::UnixSeconds => current::UnixSeconds);
project_type!(outputs; enum incumbent::VisibleAbandonmentCause => current::VisibleAbandonmentCause { unit: [FlowRetired]; tuple: [Owner, RequestEnded]; old_only: []; cur_only: []; refused: []; });
project_type!(outputs; struct incumbent::VisibleAbandonmentRecord => current::VisibleAbandonmentRecord { visible_abandonment_cause, queue_resolution_reason, unix_seconds });
project_type!(outputs; enum incumbent::VisibleAttempt => current::VisibleAttempt { unit: []; tuple: [Queued, Launch, Reap, Handover]; old_only: []; cur_only: []; refused: []; });
project_type!(outputs; struct incumbent::VisibleLegacyArchiveEntry => current::VisibleLegacyArchiveEntry { address, visible_queue_evidence });
project_type!(outputs; struct incumbent::VisibleMetaflow => current::VisibleMetaflow { address, metaflow_state, flow_id_vector, visible_native_input_vector });
project_type!(outputs; enum incumbent::VisibleOrdinarySendOutcome => current::VisibleOrdinarySendOutcome { unit: []; tuple: [Accepted, Refused, PriorAdmission, Sent, Failed]; old_only: []; cur_only: []; refused: []; });
project_type!(outputs; struct incumbent::VisibleQueueDelivery => current::VisibleQueueDelivery { native_session_id, harness_kind, visible_queue_evidence, visible_queue_delivery_standing });
project_type!(outputs; struct incumbent::VisibleQueueDeliveryResolution => current::VisibleQueueDeliveryResolution { queue_resolution_outcome, queue_resolution_reason });
project_type!(outputs; enum incumbent::VisibleQueueDeliveryStanding => current::VisibleQueueDeliveryStanding { unit: [Prepared, ReceiptRecorded]; tuple: [Uncertain, Absent, Resolved, Abandoned]; old_only: []; cur_only: []; refused: []; });
project_type!(outputs; enum incumbent::VisibleQueueEvidence => current::VisibleQueueEvidence { unit: []; tuple: [Logical, Legacy]; old_only: []; cur_only: []; refused: []; });
project_type!(outputs; struct incumbent::VisibleQueueEvidence_Legacy_Data => current::VisibleQueueEvidence_Legacy_Data { visible_sender, visible_request });
project_type!(outputs; struct incumbent::VisibleQueueResolutionRecord => current::VisibleQueueResolutionRecord { queue_resolution_outcome, process_identity, queue_resolution_reason, unix_seconds });
project_type!(outputs; struct incumbent::VisibleSendOutcomeRecord => current::VisibleSendOutcomeRecord { process_option, sent_by, address_option, request_digest, visible_ordinary_send_outcome });
project_type!(both; struct incumbent::WarningBoundary => current::WarningBoundary { warning_stage, remaining_percent, warning_priority, warning_text });
project_type!(both; enum incumbent::WarningPriority => current::WarningPriority { unit: [HardAbrupt, MiddleAbrupt, Soft]; tuple: []; old_only: []; cur_only: []; refused: []; });
project_type!(both; newtype incumbent::WarningShareLeft => current::WarningShareLeft);
project_type!(both; enum incumbent::WarningStage => current::WarningStage { unit: [Emergency, Middle, Early]; tuple: []; old_only: []; cur_only: []; refused: []; });
project_type!(both; newtype incumbent::WarningText => current::WarningText);
project_type!(both; newtype incumbent::WarningTokens => current::WarningTokens);
project_type!(inputs; newtype incumbent::WorkingDirectory => current::WorkingDirectory);

#[cfg(test)]
mod tests {
    use super::*;
    use retained_flow_ethos as frozen;

    fn old_address(topic: &str) -> frozen::Address {
        frozen::Address {
            aspect: frozen::Aspect::Psyche,
            topic: frozen::Topic(topic.into()),
            model: frozen::Model::Opus,
        }
    }

    fn current_address(topic: &str) -> flow_ethos::Address {
        flow_ethos::Address {
            aspect: flow_ethos::Aspect::Psyche,
            topic: flow_ethos::Topic(topic.into()),
            model: flow_ethos::Model::Opus,
        }
    }

    fn read(input: &incumbent::Input) -> Result<current::Input, String> {
        rkyv::to_bytes::<Error>(input)
            .unwrap()
            .as_slice()
            .read_incumbent_request()
    }

    fn written(output: &current::Output) -> Result<incumbent::Output, String> {
        output
            .incumbent_reply()
            .map(|bytes| rkyv::from_bytes::<incumbent::Output, Error>(&bytes).unwrap())
    }

    /// A payload arm: the whole tree is declared identically at both pins
    /// and holds no flow-ethos type, so the bytes of the one payload are the
    /// other's. AbandonQueueDelivery_Data (QueueAttemptId, QueueResolutionReason:
    /// strings) is `meta-signal-flow` e7ab5a55 and 0.118 ethos/signal.ethos,
    /// textually equal.
    #[test]
    fn incumbent_input_is_validated_and_its_payload_preserved() {
        let old = incumbent::Input::AbandonQueueDelivery(incumbent::AbandonQueueDelivery_Data {
            queue_attempt_id: incumbent::QueueAttemptId("attempt".into()),
            queue_resolution_reason: incumbent::QueueResolutionReason("reason".into()),
        });
        assert_eq!(
            read(&old).unwrap(),
            current::Input::AbandonQueueDelivery(current::AbandonQueueDelivery_Data {
                queue_attempt_id: current::QueueAttemptId("attempt".into()),
                queue_resolution_reason: current::QueueResolutionReason("reason".into()),
            })
        );
        assert!([].read_incumbent_request().is_err());
    }

    #[test]
    fn incumbent_reads_its_shifted_refusal_with_its_own_discriminant_and_reason() {
        let current = current::Output::Refused(current::Refused_Data::StoreRefused(
            current::StoreFailure("unavailable".into()),
        ));
        let expected = incumbent::Output::Refused(incumbent::Refused_Data::StoreRefused(
            incumbent::StoreFailure("unavailable".into()),
        ));
        let reply = current.incumbent_reply().unwrap();
        assert_eq!(
            reply,
            rkyv::to_bytes::<Error>(&expected).unwrap().as_slice()
        );
        assert_eq!(written(&current).unwrap(), expected);
    }

    /// The address-, flow-id- and state-carrying requests, each projected
    /// field by field.
    #[test]
    fn incumbent_requests_project_their_flow_ethos_types_field_by_field() {
        assert_eq!(
            read(&incumbent::Input::Inspect(old_address("core"))).unwrap(),
            current::Input::Inspect(current_address("core"))
        );
        assert_eq!(
            read(&incumbent::Input::HoldPermaflow(old_address("core"))).unwrap(),
            current::Input::HoldPermaflow(current_address("core"))
        );
        assert_eq!(
            read(&incumbent::Input::Restart(signal_flow_076::FlowId(
                "f1".into()
            )))
            .unwrap(),
            current::Input::Restart(signal_flow::FlowId("f1".into()))
        );
        assert_eq!(
            read(&incumbent::Input::SetState(incumbent::SetState_Data {
                flow_id: signal_flow_076::FlowId("f2".into()),
                state: incumbent::State::Asleep,
            }))
            .unwrap(),
            current::Input::SetState(current::SetState_Data {
                flow_id: signal_flow::FlowId("f2".into()),
                state: current::State::Asleep,
            })
        );
        assert_eq!(
            read(&incumbent::Input::Configure(
                incumbent::ConfigurationChange::DefaultMinutes(frozen::Minutes(45))
            ))
            .unwrap(),
            current::Input::Configure(current::ConfigurationChange::DefaultMinutes(
                flow_ethos::Minutes(45)
            ))
        );
    }

    /// The replies the incumbent shares by name are written by their own
    /// projection to the incumbent's declaration, address by address.
    #[test]
    fn incumbent_replies_project_their_flow_ethos_types_field_by_field() {
        assert_eq!(
            written(&current::Output::PermaflowHeld(current_address("core"))).unwrap(),
            incumbent::Output::PermaflowHeld(old_address("core"))
        );
        assert_eq!(
            written(&current::Output::Unlocked(current_address("core"))).unwrap(),
            incumbent::Output::Unlocked(old_address("core"))
        );
        assert_eq!(
            written(&current::Output::StateSet(current::StateSet_Data {
                flow_id: signal_flow::FlowId("f2".into()),
                state: current::State::Down,
            }))
            .unwrap(),
            incumbent::Output::StateSet(incumbent::StateSet_Data {
                flow_id: signal_flow_076::FlowId("f2".into()),
                state: incumbent::State::Down,
            })
        );
    }

    /// The payloads Meta 0.118 appended variants to, ConfigurationChange
    /// and ConfigureRefusal, cross the faculty additions in both directions,
    /// each variant named.
    #[test]
    fn incumbent_configure_and_its_refusal_cross_the_faculty_additions() {
        let old = incumbent::Input::Configure(incumbent::ConfigurationChange::Amend(
            incumbent::Amend_Data {
                address: old_address("atomicTrial"),
                change: incumbent::Change::Purpose(incumbent::Purpose("after".into())),
            },
        ));
        assert_eq!(
            read(&old).unwrap(),
            current::Input::Configure(current::ConfigurationChange::AmendAtAddress(
                current::AmendAtAddress_Data {
                    address: current_address("atomicTrial"),
                    change: current::Change::Purpose(current::Purpose("after".into())),
                }
            ))
        );
        let refused = current::Output::ConfigureRefused(
            current::ConfigureRefusal::UnknownPermaflowAtAddress(current_address("atomicTrial")),
        );
        assert_eq!(
            written(&refused).unwrap(),
            incumbent::Output::ConfigureRefused(incumbent::ConfigureRefusal::UnknownPermaflow(
                old_address("atomicTrial")
            ))
        );
        // A refusal the incumbent has no word for is not written.
        let named = current::Output::ConfigureRefused(current::ConfigureRefusal::NameTaken(
            flow_ethos::Faculty {
                role: flow_ethos::Role::Design,
                domain: flow_ethos::Domain::System,
            },
        ));
        assert!(written(&named).is_err());
    }

    /// The incumbent declares no faculty name, so its permaflow declarations
    /// are refused before any effect.
    #[test]
    fn incumbent_permaflow_declarations_are_refused_before_effect() {
        let old = incumbent::Input::Configure(incumbent::ConfigurationChange::Metaflows(vec![]));
        assert!(read(&old).is_err());
    }

    /// Withdraw names the old delivery id: refused, with no conversion of
    /// the id.
    #[test]
    fn an_incumbent_withdraw_carrying_the_old_delivery_id_is_refused() {
        let old = incumbent::Input::Withdraw(incumbent::Withdraw_Data {
            address: old_address("core"),
            logical_delivery_id: frozen::LogicalDeliveryId("old-id".into()),
        });
        assert_eq!(
            read(&old),
            Err("incumbent meta contract's Withdraw has no current counterpart".to_owned())
        );
    }

    /// Configuration and ObserveConfiguration can be answered by nothing
    /// the incumbent reads: refused when the request is read, before any
    /// dispatch or watcher.
    #[test]
    fn incumbent_configuration_reads_are_refused_before_dispatch() {
        assert!(read(&incumbent::Input::Configuration).is_err());
        assert!(read(&incumbent::Input::ObserveConfiguration).is_err());
    }

    /// Current outputs the incumbent has no spelling for, or that carry the
    /// current delivery id toward the old wire, are not written.
    #[test]
    fn current_only_outputs_have_no_incumbent_encoding() {
        let rejected =
            current::Output::ForceAssignRejected(current::ForceAssignRejected_Data::PaneAbsent);
        let assigned = current::Output::ForceAssigned(current::ForceAssigned_Data {
            flow_id: signal_flow::FlowId("abcdef".into()),
            displaced: current::Displaced(None),
            vacated: current::Vacated(vec![]),
        });
        let directory = current::Output::FacultyDirectory(current::FacultyDirectory {
            directory: current::Directory(vec![]),
            added_roles: current::AddedRoles(vec![]),
            added_domains: current::AddedDomains(vec![]),
            default_server: current::DefaultServer(None),
        });
        for output in [rejected, assigned, directory] {
            assert!(output.incumbent_reply().is_err());
        }
    }
}
