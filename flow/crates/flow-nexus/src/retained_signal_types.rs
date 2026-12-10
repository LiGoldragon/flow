//! The typed projections of the types the retained ordinary contracts
//! declare. Ordinary 0.79 holds the types the invocation names;
//! each module invokes these once, with its own retained crate's name, so the
//! types of each retained crate are projected by their own impls. A type that
//! holds a flow-ethos type is projected field by field through the flow-ethos
//! projections of `retained_ordinary`; no type here is archived as another's
//! bytes. The old delivery id and the types that hold it have no entry.
//!
//! Which direction a type is projected in follows from the arms that carry
//! it: `inputs` for what an old peer sends, `outputs` for what the Nexus
//! answers it, `both` where both carry it.

/// A leave-out as the old wire writes it, a closed enum, and as the current
/// contract does, a feature name. The old variant's own name is the feature
/// name, except that the six Codex features the old wire spells with the
/// prefix `Codex` are the declared names without it. A current name no old
/// variant is written for has no old counterpart.
macro_rules! project_leave_out {
    ($old:ident; [$($variant:ident),* $(,)?]) => {
        impl $crate::retained_ordinary::ProjectsToCurrent for $old::LeaveOut {
            type Current = current::LeaveOut;
            fn to_current(
                &self,
            ) -> Result<current::LeaveOut, $crate::retained_ordinary::ProjectionFailure> {
                let written = format!("{self:?}");
                let name = written
                    .strip_prefix($crate::retained_signal_types::OLD_CODEX_FEATURE_PREFIX)
                    .unwrap_or(&written);
                Ok(current::LeaveOut(flow_ethos::FeatureName(name.to_owned())))
            }
        }
        impl $crate::retained_ordinary::ProjectsToOld<$old::LeaveOut> for current::LeaveOut {
            fn to_old(
                &self,
            ) -> Result<$old::LeaveOut, $crate::retained_ordinary::ProjectionFailure> {
                let name = self.0.0.as_str();
                let prefixed = format!("{}{name}", $crate::retained_signal_types::OLD_CODEX_FEATURE_PREFIX);
                $(
                    if stringify!($variant) == name {
                        return Ok($old::LeaveOut::$variant);
                    }
                )*
                $(
                    if stringify!($variant) == prefixed {
                        return Ok($old::LeaveOut::$variant);
                    }
                )*
                Err($crate::retained_ordinary::ProjectionFailure::NoOldReply(
                    "LeaveOut.UndeclaredInOldWire",
                ))
            }
        }
    };
}
pub(crate) use project_leave_out;

/// A feature name that stands where the old wire names a leave-out.
macro_rules! project_feature_name {
    ($old:ident) => {
        impl $crate::retained_ordinary::ProjectsToOld<$old::LeaveOut> for flow_ethos::FeatureName {
            fn to_old(
                &self,
            ) -> Result<$old::LeaveOut, $crate::retained_ordinary::ProjectionFailure> {
                $crate::retained_ordinary::ProjectsToOld::to_old(&current::LeaveOut(self.clone()))
            }
        }
    };
}
pub(crate) use project_feature_name;

/// The refusal of a leave-out the harness does not declare is the old wire's
/// refusal of a leave-out of the other harness.
macro_rules! project_leave_out_refusal {
    ($old:ident) => {
        impl $crate::retained_ordinary::ProjectsToOld<$old::LeaveOutRefusal>
            for current::LeaveOutRefusal
        {
            fn to_old(
                &self,
            ) -> Result<$old::LeaveOutRefusal, $crate::retained_ordinary::ProjectionFailure> {
                Ok($old::LeaveOutRefusal::NotForHarness(
                    $crate::retained_ordinary::ProjectsToOld::to_old(&self.0)?,
                ))
            }
        }
    };
}
pub(crate) use project_leave_out_refusal;

/// The prefix the old wire's six Codex leave-outs are spelled with.
pub(crate) const OLD_CODEX_FEATURE_PREFIX: &str = "Codex";

/// The types the retained ordinary contracts carry in common, by the name of
/// the retained crate they are invoked with.
macro_rules! project_ordinary_types {
    ($old:ident) => {
        $crate::retained_ordinary::project_type!(outputs; newtype $old::ActualBytes => current::ActualBytes);
        $crate::retained_ordinary::project_type!(inputs; struct $old::Adopt_Data => current::Adopt_Data { address, seat_pane, native_session_id });
        $crate::retained_ordinary::project_type!(outputs; struct $old::AgentObservation => current::AgentObservation { flow_id, agent_state });
        $crate::retained_ordinary::project_type!(outputs; enum $old::AgentState => current::AgentState { unit: [Idle, Working, Blocked, Done, Unknown, Gone]; tuple: []; old_only: []; cur_only: []; refused: []; });
        $crate::retained_ordinary::project_type!(outputs; struct $old::ArchiveCommitted => current::ArchiveCommitted { handover_generation_key, handover_archive_identity });
        $crate::retained_ordinary::project_type!(outputs; newtype $old::ArchiveDocumentPath => current::ArchiveDocumentPath);
        $crate::retained_ordinary::project_type!(outputs; struct $old::Available_Data => current::Available_Data { endpoint_path, route_readiness });
        $crate::retained_ordinary::project_type!(inputs; struct $old::BackgroundTask => current::BackgroundTask { background_task_id, background_task_kind, background_task_status, description });
        $crate::retained_ordinary::project_type!(inputs; newtype $old::BackgroundTaskId => current::BackgroundTaskId);
        $crate::retained_ordinary::project_type!(inputs; enum $old::BackgroundTaskKind => current::BackgroundTaskKind { unit: [Shell, Subagent, Monitor, Workflow, Teammate, CloudSession, McpTask]; tuple: [Other]; old_only: []; cur_only: []; refused: []; });
        $crate::retained_ordinary::project_type!(inputs; newtype $old::BackgroundTaskStatus => current::BackgroundTaskStatus);
        $crate::retained_ordinary::project_type!(inputs; newtype $old::BackgroundWork => current::BackgroundWork);
        $crate::retained_ordinary::project_type!(inputs; struct $old::BindSeat_Data => current::BindSeat_Data { address, seat_pane });
        $crate::retained_ordinary::project_type!(inputs; struct $old::Bind_Data => current::Bind_Data { address, process });
        $crate::retained_ordinary::project_type!(outputs; enum $old::BindingRefusal => current::BindingRefusal { unit: [PaneMismatch, TerminalMismatch, HarnessMismatch, NotReady, ReservedIdentityMismatch, ClaimUnavailable, ObservationRefused, TransportRefused, Unclassified]; tuple: []; old_only: []; cur_only: []; refused: []; });
        $crate::retained_ordinary::project_type!(inputs; newtype $old::Body => current::Body);
        $crate::retained_ordinary::project_type!(outputs; struct $old::CallerIdentity => current::CallerIdentity { flow_id, aspect, model_name });
        $crate::retained_ordinary::project_type!(outputs; struct $old::CallerNotCurrent_Data => current::CallerNotCurrent_Data { flow_id, flow_id_option });
        $crate::retained_ordinary::project_type!(outputs; enum $old::CallerResolutionRejection => current::CallerResolutionRejection { unit: [CallerUnknown]; tuple: [CallerMismatch]; old_only: []; cur_only: []; refused: []; });
        $crate::retained_ordinary::project_type!(outputs; enum $old::CompositionRefusal => current::CompositionRefusal { unit: [InvalidLaunchRequestId, InvalidModelName, InvalidEffort, InvalidToolSet, InvalidHerdrSessionName, InvalidSystemModules, InvalidPromptModules, InvalidRemembering, InexactModel, Unconfigured, PresentationUnavailable, Unrecorded]; tuple: [HandoverUnreadable, RecoveryUnavailable, RecoveryPredecessorMismatch]; old_only: []; cur_only: []; refused: []; });
        $crate::retained_ordinary::project_type!(outputs; enum $old::ContextRefusal => current::ContextRefusal { unit: [ComposerUnavailable, MetaflowMismatch, PayloadMismatch, RecordMissing, SystemTooLarge, ModuleTooLarge]; tuple: [ComposerRejected, ModuleMissing]; old_only: []; cur_only: []; refused: []; });
        $crate::retained_ordinary::project_type!(inputs; newtype $old::Counter => current::Counter);
        $crate::retained_ordinary::project_type!(outputs; enum $old::Current_Data => current::Current_Data { unit: [Asleep, Unknown, Down]; tuple: [Awake]; old_only: []; cur_only: []; refused: []; });
        $crate::retained_ordinary::project_type!(outputs; newtype $old::DeclaredTools => current::DeclaredTools);
        $crate::retained_ordinary::project_type!(inputs; struct $old::DeliverKey => current::DeliverKey { namespace, counter });
        $crate::retained_ordinary::project_type!(inputs; struct $old::Deliver_Data => current::Deliver_Data { lock, deliver_key, sendable_message });
        $crate::retained_ordinary::project_type!(outputs; enum $old::DeliveredMessage => current::DeliveredMessage { unit: []; tuple: [HardAbrupt, MiddleAbrupt, Soft]; old_only: []; cur_only: []; refused: []; });
        $crate::retained_ordinary::project_type!(outputs; enum $old::DeliveredRequest => current::DeliveredRequest { unit: []; tuple: [Order, Question, Living, Result, Notice, Task, Done, Reminder, PriorResult, PriorDone]; old_only: []; cur_only: []; refused: []; });
        $crate::retained_ordinary::project_type!(outputs; struct $old::DeliveredRequest_Done_Data => current::DeliveredRequest_Done_Data { request_id, string });
        $crate::retained_ordinary::project_type!(outputs; struct $old::DeliveredRequest_Living_Data => current::DeliveredRequest_Living_Data { request_id, context, verbatim });
        $crate::retained_ordinary::project_type!(outputs; struct $old::DeliveredRequest_Reminder_Data => current::DeliveredRequest_Reminder_Data { request_id, string });
        $crate::retained_ordinary::project_type!(outputs; struct $old::DeliveredRequest_Result_Data => current::DeliveredRequest_Result_Data { request_id, string });
        $crate::retained_ordinary::project_type!(both; newtype $old::DeliveryCursor => current::DeliveryCursor);
        $crate::retained_ordinary::project_type!(inputs; newtype $old::Description => current::Description);
        $crate::retained_ordinary::project_type!(inputs; struct $old::Drop_Data => current::Drop_Data { address, title });
        $crate::retained_ordinary::project_type!(outputs; struct $old::Dropped_Data => current::Dropped_Data { address, title, touch });
        $crate::retained_ordinary::project_type!(both; newtype $old::Effort => current::Effort);
        $crate::retained_ordinary::project_type!(outputs; newtype $old::EndpointPath => current::EndpointPath);
        $crate::retained_ordinary::project_type!(outputs; enum $old::EndpointSelection => current::EndpointSelection { unit: [Unavailable]; tuple: [Available]; old_only: []; cur_only: []; refused: []; });
        $crate::retained_ordinary::project_type!(inputs; enum $old::Event => current::Event { unit: []; tuple: [Started, ToolUsed, Stopped, PromptSubmitted, Ended, Cleared]; old_only: []; cur_only: []; refused: []; });
        $crate::retained_ordinary::project_type!(outputs; enum $old::FirstTurn => current::FirstTurn { unit: [Answered, InProgress, Unanswered, Unread]; tuple: []; old_only: []; cur_only: []; refused: []; });
        $crate::retained_ordinary::project_type!(outputs; newtype $old::FixedTools => current::FixedTools);
        $crate::retained_ordinary::project_type!(both; enum $old::FlowKind => current::FlowKind { unit: [Regular, Simplified]; tuple: []; old_only: []; cur_only: []; refused: []; });
        $crate::retained_ordinary::project_type!(outputs; enum $old::FlowLifecycle => current::FlowLifecycle { unit: [Pending, Active, Stopped, Retired, Exited]; tuple: []; old_only: []; cur_only: []; refused: []; });
        $crate::retained_ordinary::project_type!(outputs; struct $old::FlowNode => current::FlowNode { flow_id, session_id, harness_kind, endpoint_selection, herdr_route_selection, origin, flow_lifecycle });
        $crate::retained_ordinary::project_type!(outputs; struct $old::FlowOrigin => current::FlowOrigin { flow_id, session_id });
        $crate::retained_ordinary::project_type!(outputs; newtype $old::GitBlob => current::GitBlob);
        $crate::retained_ordinary::project_type!(outputs; newtype $old::GitCommit => current::GitCommit);
        $crate::retained_ordinary::project_type!(outputs; struct $old::HandoverArchiveIdentity => current::HandoverArchiveIdentity { git_commit, archive_document_path, git_blob });
        $crate::retained_ordinary::project_type!(outputs; enum $old::HandoverCloseRefusal => current::HandoverCloseRefusal { unit: [PersistenceRefused]; tuple: [Owner]; old_only: []; cur_only: []; refused: []; });
        $crate::retained_ordinary::project_type!(outputs; enum $old::HandoverFault => current::HandoverFault { unit: [InvalidPredecessor, RootUnresolved, NotUtf8]; tuple: [Unreadable]; old_only: []; cur_only: []; refused: []; });
        $crate::retained_ordinary::project_type!(outputs; newtype $old::HandoverGeneration => current::HandoverGeneration);
        $crate::retained_ordinary::project_type!(outputs; struct $old::HandoverGenerationKey => current::HandoverGenerationKey { address, handover_generation, predecessor, successor });
        $crate::retained_ordinary::project_type!(outputs; newtype $old::HandoverOwner => current::HandoverOwner);
        $crate::retained_ordinary::project_type!(outputs; enum $old::HandoverOwnerRefusal => current::HandoverOwnerRefusal { unit: []; tuple: [Live, Missing, Unknown]; old_only: []; cur_only: []; refused: []; });
        $crate::retained_ordinary::project_type!(outputs; struct $old::HandoverPending => current::HandoverPending { address, handover_owner, launched, handover_close_refusal });
        $crate::retained_ordinary::project_type!(outputs; struct $old::HandoverSuperseded => current::HandoverSuperseded { address, handover_owner, launched, successor });
        $crate::retained_ordinary::project_type!(outputs; struct $old::HandoverUnreadable_Data => current::HandoverUnreadable_Data { flow_id, handover_fault });
        $crate::retained_ordinary::project_type!(outputs; enum $old::HarnessFlagsRefusal => current::HarnessFlagsRefusal { unit: [UnclosedSingleQuote, UnclosedDoubleQuote, TrailingEscape]; tuple: []; old_only: []; cur_only: []; refused: []; });
        $crate::retained_ordinary::project_type!(outputs; struct $old::HarnessSpawnRefusal => current::HarnessSpawnRefusal { spawn_refusal_cause, opened_thread_option });
        $crate::retained_ordinary::project_type!(outputs; newtype $old::HerdrAgentName => current::HerdrAgentName);
        $crate::retained_ordinary::project_type!(outputs; newtype $old::HerdrErrorCode => current::HerdrErrorCode);
        $crate::retained_ordinary::project_type!(outputs; newtype $old::HerdrErrorMessage => current::HerdrErrorMessage);
        $crate::retained_ordinary::project_type!(outputs; struct $old::HerdrPaneBinding => current::HerdrPaneBinding { launch_request_id, herdr_session_name, herdr_agent_name, herdr_workspace_id, herdr_pane_id, herdr_terminal_id });
        $crate::retained_ordinary::project_type!(both; newtype $old::HerdrPaneId => current::HerdrPaneId);
        $crate::retained_ordinary::project_type!(outputs; struct $old::HerdrRefusal => current::HerdrRefusal { herdr_error_code_option, herdr_error_message });
        $crate::retained_ordinary::project_type!(outputs; struct $old::HerdrRoute => current::HerdrRoute { herdr_session_name, herdr_agent_name, herdr_pane_id, herdr_terminal_id });
        $crate::retained_ordinary::project_type!(outputs; enum $old::HerdrRouteSelection => current::HerdrRouteSelection { unit: [Unavailable]; tuple: [Available]; old_only: []; cur_only: []; refused: []; });
        $crate::retained_ordinary::project_type!(both; newtype $old::HerdrSessionName => current::HerdrSessionName);
        $crate::retained_ordinary::project_type!(outputs; newtype $old::HerdrTerminalId => current::HerdrTerminalId);
        $crate::retained_ordinary::project_type!(outputs; newtype $old::HerdrWorkspaceId => current::HerdrWorkspaceId);
        $crate::retained_ordinary::project_type!(inputs; struct $old::IdentifyThread_Data => current::IdentifyThread_Data { process, native_session_id });
        $crate::retained_ordinary::project_type!(both; newtype $old::InstructionPrompt => current::InstructionPrompt);
        $crate::retained_ordinary::project_type!(inputs; struct $old::Keep_Data => current::Keep_Data { address, section });
        $crate::retained_ordinary::project_type!(outputs; struct $old::Kept_Data => current::Kept_Data { address, title, touch });
        $crate::retained_ordinary::project_type!(outputs; struct $old::Known_Data => current::Known_Data { flow_id, tokens, timestamp });
        $crate::retained_ordinary::project_type!(inputs; newtype $old::LastAssistantMessageOption => current::LastAssistantMessageOption);
        $crate::retained_ordinary::project_type!(outputs; struct $old::LaunchAttempt => current::LaunchAttempt { launch_request_id, launch_profile, prompt_sha256, origin, launch_attempt_phase, native_launch_intent_option, native_launch_binding_option, registration_acknowledgement_option, prompt_delivery_intent_option, prompt_delivery_result_option });
        $crate::retained_ordinary::project_type!(outputs; enum $old::LaunchAttemptPhase => current::LaunchAttemptPhase { unit: [Reserved, NativeLaunchIntentRecorded, NativeBound, RegistrationAcknowledged, PromptIntentRecorded, PromptObserved, PromptAmbiguous]; tuple: []; old_only: []; cur_only: []; refused: []; });
        $crate::retained_ordinary::project_type!(outputs; struct $old::LaunchInspection => current::LaunchInspection { launch_attempt, launch_status_outcome_option, flow_node_option });
        $crate::retained_ordinary::project_type!(both; struct $old::LaunchProfile => current::LaunchProfile { launch_request_id, system_modules, prompt_modules, remembering, address, model_name, effort, flow_id_option, herdr_session_name, leave_outs_option, flow_kind, tool_set, instruction_prompt });
        $crate::retained_ordinary::project_type!(inputs; struct $old::LaunchRequest => current::LaunchRequest { address, remembering, instruction_prompt });
        $crate::retained_ordinary::project_type!(both; newtype $old::LaunchRequestId => current::LaunchRequestId);
        $crate::retained_ordinary::project_type!(outputs; enum $old::LaunchStatusOutcome => current::LaunchStatusOutcome { unit: []; tuple: [Started, Replaced, StartRejected, ReplaceRejected, ReapPending, HandoverPending, HandoverSuperseded]; old_only: []; cur_only: []; refused: []; });
        $crate::retained_ordinary::project_type!(outputs; struct $old::Launched => current::Launched { flow_id, session_id, herdr_route_selection, origin });
        $crate::retained_signal_types::project_leave_out!($old; [ClaudeAiConnectors, ConfiguredMcpServers, AgentTool, ExplorePlanAgents, FileTools, WorkflowTool, ScheduleWakeupTool, ReportFindingsTool, ListAgentsTool, CronTools, WebTools, DeferredTools, SkillTool, BundledSkills, ClaudeMd, GitInstructions, AttributionReminder, UserSettings, ToolSearch, BashTool, CodexSkillListing, CodexAgentsMd, CodexCollaborationMode, CodexEnvironmentContext, CodexPermissions, CodexDeveloperInstructions]);
        $crate::retained_signal_types::project_leave_out_refusal!($old);
        $crate::retained_signal_types::project_feature_name!($old);
        $crate::retained_ordinary::project_type!(both; newtype $old::LeaveOuts => current::LeaveOuts);
        $crate::retained_ordinary::project_type!(inputs; struct $old::Lock_Data => current::Lock_Data { first_address, second_address });
        $crate::retained_ordinary::project_type!(outputs; newtype $old::MaximumBytes => current::MaximumBytes);
        $crate::retained_ordinary::project_type!(outputs; enum $old::MinutesRefusal => current::MinutesRefusal { unit: [Zero, Negative, Unreachable]; tuple: []; old_only: []; cur_only: []; refused: []; });
        $crate::retained_ordinary::project_type!(outputs; enum $old::ModelRefusal => current::ModelRefusal { unit: [Unconfigured]; tuple: [Differs]; old_only: []; cur_only: []; refused: []; });
        $crate::retained_ordinary::project_type!(both; newtype $old::ModuleIdentity => current::ModuleIdentity);
        $crate::retained_ordinary::project_type!(inputs; newtype $old::Namespace => current::Namespace);
        $crate::retained_ordinary::project_type!(outputs; struct $old::NativeLaunchBinding => current::NativeLaunchBinding { launch_request_id, flow_id, native_session_id, harness_kind, herdr_pane_binding });
        $crate::retained_ordinary::project_type!(outputs; enum $old::NativeLaunchFailure => current::NativeLaunchFailure { unit: [PaneTargetMismatch, NativeSessionMissing, NativeIdentityConflict, FlowClaimUnavailable, HarnessMismatch, HerdrUnreadable, ForeignBinding, InvalidFlowId, NotReady, TranscriptUnreadable, TitleReadbackDiffers, CodexNamingRefused, PaneLabelRefused, AdapterRefused, BoundaryMismatch, ThreadNotNamed, PartDiffers, LeaveOutShown, ModelOrEffortDiffers, SessionUnrecorded, Unclassified, SendToolUnsupported, WorkspaceLabelRefused]; tuple: []; old_only: []; cur_only: []; refused: []; });
        $crate::retained_ordinary::project_type!(outputs; struct $old::NativeLaunchIntent => current::NativeLaunchIntent { launch_request_id, prompt_sha256, system_prompt_sha256, harness_kind, model_name, effort, prompt_sha256_vector });
        $crate::retained_ordinary::project_type!(outputs; struct $old::NativeLaunchRefusal => current::NativeLaunchRefusal { native_launch_stage, native_launch_failure });
        $crate::retained_ordinary::project_type!(outputs; enum $old::NativeLaunchStage => current::NativeLaunchStage { unit: [Open, CodexThread, Spawn, Bind, Naming, Receipt, Confirm, Unclassified]; tuple: []; old_only: []; cur_only: []; refused: []; });
        $crate::retained_ordinary::project_type!(inputs; struct $old::NativePrompt => current::NativePrompt { native_session_id_option, prompt_id_option, prompt_sha256 });
        $crate::retained_ordinary::project_type!(both; newtype $old::NativeSessionId => current::NativeSessionId);
        $crate::retained_ordinary::project_type!(inputs; struct $old::NativeStop => current::NativeStop { native_session_id_option, transcript_path_option, last_assistant_message_option, background_work });
        $crate::retained_ordinary::project_type!(outputs; struct $old::NativeTargetReceipt => current::NativeTargetReceipt { launch_request_id, prompt_sha256, flow_id, native_session_id, native_turn_id, receipt_sha256, model_name, effort, prompt_sha256_vector });
        $crate::retained_ordinary::project_type!(outputs; enum $old::NativeTargetRefusal => current::NativeTargetRefusal { unit: [HerdrUnreadable, PaneMismatch, NoNativeSession, IdentityInexact]; tuple: []; old_only: []; cur_only: []; refused: []; });
        $crate::retained_ordinary::project_type!(outputs; struct $old::NativeTranscriptAbsence => current::NativeTranscriptAbsence { native_session_id, harness_kind, transcript_root_device, transcript_root_inode });
        $crate::retained_ordinary::project_type!(outputs; enum $old::NativeTranscriptBoundary => current::NativeTranscriptBoundary { unit: []; tuple: [Existing, Absent]; old_only: []; cur_only: []; refused: []; });
        $crate::retained_ordinary::project_type!(outputs; struct $old::NativeTranscriptCursor => current::NativeTranscriptCursor { native_session_id, harness_kind, transcript_device, transcript_inode, transcript_byte_offset, transcript_prefix_sha256 });
        $crate::retained_ordinary::project_type!(outputs; newtype $old::NativeTurnId => current::NativeTurnId);
        $crate::retained_ordinary::project_type!(outputs; struct $old::Notice_Data => current::DeliveredRequest_Notice_Data { request_id, string });
        $crate::retained_ordinary::project_type!(inputs; struct $old::ObserveSender_Data => current::ObserveSender_Data { process, native_session_id_option, delivery_cursor_option });
        $crate::retained_ordinary::project_type!(outputs; newtype $old::ObservedAt => current::ObservedAt);
        $crate::retained_ordinary::project_type!(outputs; newtype $old::ObservedTools => current::ObservedTools);
        $crate::retained_ordinary::project_type!(outputs; struct $old::OpenedThread => current::OpenedThread { native_session_id, first_turn, thread_archive });
        $crate::retained_ordinary::project_type!(outputs; struct $old::Order_Data => current::DeliveredRequest_Order_Data { request_id, string });
        $crate::retained_ordinary::project_type!(outputs; enum $old::Origin => current::Origin { unit: [Unbound]; tuple: [Flow]; old_only: []; cur_only: []; refused: []; });
        $crate::retained_ordinary::project_type!(outputs; newtype $old::PaneLabel => current::PaneLabel);
        $crate::retained_ordinary::project_type!(outputs; newtype $old::PartsSubmitted => current::PartsSubmitted);
        $crate::retained_ordinary::project_type!(outputs; newtype $old::Predecessor => current::Predecessor);
        $crate::retained_ordinary::project_type!(inputs; enum $old::Priority => current::Priority { unit: [HardAbrupt, MiddleAbrupt, Soft]; tuple: []; old_only: []; cur_only: []; refused: []; });
        $crate::retained_ordinary::project_type!(outputs; struct $old::PromptDeliveryIntent => current::PromptDeliveryIntent { launch_request_id, prompt_sha256, flow_id, native_session_id, harness_kind, model_name, effort, prompt_sha256_vector, parts_submitted, stops_reported, leave_outs, herdr_pane_binding, native_transcript_boundary });
        $crate::retained_ordinary::project_type!(outputs; enum $old::PromptDeliveryResult => current::PromptDeliveryResult { unit: []; tuple: [Observed, Ambiguous]; old_only: []; cur_only: []; refused: []; });
        $crate::retained_ordinary::project_type!(inputs; newtype $old::PromptId => current::PromptId);
        $crate::retained_ordinary::project_type!(both; newtype $old::PromptModules => current::PromptModules);
        $crate::retained_ordinary::project_type!(both; newtype $old::PromptSha256 => current::PromptSha256);
        $crate::retained_ordinary::project_type!(inputs; struct $old::Push_Data => current::Push_Data { address, priority });
        $crate::retained_ordinary::project_type!(outputs; struct $old::Question_Data => current::DeliveredRequest_Question_Data { request_id, string });
        $crate::retained_ordinary::project_type!(outputs; struct $old::Queue => current::Queue { address, visible_native_input_vector });
        $crate::retained_ordinary::project_type!(outputs; struct $old::ReapPending => current::ReapPending { address, predecessor, launched, reap_standing });
        $crate::retained_ordinary::project_type!(outputs; enum $old::ReapStanding => current::ReapStanding { unit: [Owed, Unrecorded, PredecessorMissing, PredecessorUnknown, HerdrUnavailable, CloseRefused, SettleUnrecorded]; tuple: [HandoverRefused]; old_only: []; cur_only: []; refused: []; });
        $crate::retained_ordinary::project_type!(outputs; newtype $old::ReceiptSha256 => current::ReceiptSha256);
        $crate::retained_ordinary::project_type!(inputs; newtype $old::RecipientResolutionRequest => current::RecipientResolutionRequest);
        $crate::retained_ordinary::project_type!(outputs; struct $old::RecoveryPredecessorMismatch_Data => current::RecoveryPredecessorMismatch_Data { first_address, second_address, first_flow_id, second_flow_id, third_flow_id });
        $crate::retained_ordinary::project_type!(outputs; struct $old::RecoveryUnavailable_Data => current::RecoveryUnavailable_Data { address, flow_id, string });
        $crate::retained_ordinary::project_type!(outputs; struct $old::RefreshQueued => current::RefreshQueued { address, flow_id });
        $crate::retained_ordinary::project_type!(outputs; enum $old::RefreshRejection => current::RefreshRejection { unit: [NotAwake, Locked, CloseRefused, PersistenceRefused, HerdrUnavailable, Undeclared, SuccessorUnconfirmed]; tuple: [SuccessorRefused, CallerNotCurrent]; old_only: []; cur_only: []; refused: []; });
        $crate::retained_ordinary::project_type!(outputs; struct $old::Refreshed => current::Refreshed { address, flow_id });
        $crate::retained_ordinary::project_type!(outputs; enum $old::Refusal => current::Refusal { unit: [Locked, Asleep, Lapsed, NotConfigured, NotMessage, Unresolved, RequestIdSpaceFull, RequestIdDrawsCollided]; tuple: [Held, Awake, Unknown, Taken, Unidentified, Store, NotSendServer, Oversized, Direct, TopicRefused, MinutesRefused, PermaflowHeld]; old_only: []; cur_only: [HeldElsewhere, WrongAnswer]; refused: []; });
        $crate::retained_ordinary::project_type!(outputs; struct $old::RegistrationAcknowledgement => current::RegistrationAcknowledgement { launch_request_id, flow_id, native_session_id, herdr_pane_binding });
        $crate::retained_ordinary::project_type!(outputs; enum $old::RegistrationRefusal => current::RegistrationRefusal { unit: [RouteUnverified, RoleConflict, RoleUnrecorded, PaneBindingForeign, AcknowledgementMismatch, PromptNotCanonical, TranscriptBoundary, ThreadNotNamed, Unclassified]; tuple: [NativeTarget]; old_only: []; cur_only: []; refused: []; });
        $crate::retained_ordinary::project_type!(both; enum $old::Remembering => current::Remembering { unit: []; tuple: [Predecessors, Custom]; old_only: []; cur_only: []; refused: []; });
        $crate::retained_ordinary::project_type!(both; newtype $old::RememberingDepth => current::RememberingDepth);
        $crate::retained_ordinary::project_type!(inputs; struct $old::Remind_Data => current::Remind_Data { address, minutes, string });
        $crate::retained_ordinary::project_type!(outputs; enum $old::ReplaceRejection => current::ReplaceRejection { unit: [PredecessorAbsent, UnknownPredecessor, PredecessorStopped, Locked]; tuple: [LaunchRefused]; old_only: []; cur_only: []; refused: []; });
        $crate::retained_ordinary::project_type!(outputs; struct $old::Replaced => current::Replaced { flow_id, launched });
        $crate::retained_ordinary::project_type!(inputs; struct $old::Report_Data => current::Report_Data { flow_id, process_option, event });
        $crate::retained_ordinary::project_type!(outputs; enum $old::RestartRefusal => current::RestartRefusal { unit: []; tuple: [UnknownFlow, NoHeldSession, TranscriptAbsent, Busy, CloseRefused, ResumeRefused, Interrupted, Unsupported, Asleep, ToolCatalogRefused]; old_only: []; cur_only: []; refused: []; });
        $crate::retained_ordinary::project_type!(outputs; struct $old::ResumeRefused_Data => current::ResumeRefused_Data { flow_id, string });
        $crate::retained_ordinary::project_type!(outputs; enum $old::RetirementChange => current::RetirementChange { unit: []; tuple: [GenerationClosed, ArchiveCommitted, GenerationRemoved]; old_only: []; cur_only: []; refused: []; });
        $crate::retained_ordinary::project_type!(outputs; struct $old::RetirementSnapshot => current::RetirementSnapshot { address, handover_generation_key_vector });
        $crate::retained_ordinary::project_type!(outputs; enum $old::RetryCause => current::RetryCause { unit: [HistoryAbsent, HandOverRefused, OwnerResolvedAbsent]; tuple: [WakeRefused]; old_only: []; cur_only: []; refused: []; });
        $crate::retained_ordinary::project_type!(outputs; enum $old::RouteReadiness => current::RouteReadiness { unit: [Ready, Parked]; tuple: []; old_only: []; cur_only: []; refused: []; });
        $crate::retained_ordinary::project_type!(outputs; struct $old::SeatEvidence => current::SeatEvidence { seat_pane_option, pane_label_option, native_session_id_option, observed_at, process });
        $crate::retained_ordinary::project_type!(both; struct $old::SeatPane => current::SeatPane { herdr_session_name, herdr_pane_id });
        $crate::retained_ordinary::project_type!(inputs; struct $old::Section => current::Section { title, description, body });
        $crate::retained_ordinary::project_type!(outputs; struct $old::SendPayloadSize => current::SendPayloadSize { actual_bytes, maximum_bytes });
        $crate::retained_ordinary::project_type!(inputs; struct $old::SendRequest => current::SendRequest { address, sendable_message });
        $crate::retained_ordinary::project_type!(inputs; enum $old::SendableMessage => current::SendableMessage { unit: []; tuple: [HardAbrupt, MiddleAbrupt, Soft]; old_only: []; cur_only: []; refused: []; });
        $crate::retained_ordinary::project_type!(inputs; enum $old::SendableRequest => current::SendableRequest { unit: []; tuple: [Order, Question, Living, Result, Notice, Task, Done]; old_only: []; cur_only: []; refused: []; });
        $crate::retained_ordinary::project_type!(inputs; struct $old::SendableRequest_Done_Data => current::SendableRequest_Done_Data { request_id, string });
        $crate::retained_ordinary::project_type!(inputs; struct $old::SendableRequest_Living_Data => current::SendableRequest_Living_Data { context, verbatim });
        $crate::retained_ordinary::project_type!(inputs; struct $old::SendableRequest_Result_Data => current::SendableRequest_Result_Data { request_id, string });
        $crate::retained_ordinary::project_type!(outputs; newtype $old::SessionId => current::SessionId);
        $crate::retained_ordinary::project_type!(outputs; enum $old::SpawnRefusalCause => current::SpawnRefusalCause { unit: [ControlCharacter, CommandTooLong]; tuple: [Herdr]; old_only: []; cur_only: []; refused: []; });
        $crate::retained_ordinary::project_type!(outputs; enum $old::StartRejection => current::StartRejection { unit: [LaunchRequestConflict, LaunchPersistenceRefused, IntentPersistenceRefused, OriginUnavailable, AddressAwake, Undeclared, ParkedLaunchDropped, StartRequired]; tuple: [CompositionRefused, MalformedHarnessFlags, NativeLaunchRefused, BindingRefused, RegistrationRefused, ContextRefused, LeaveOutRefused, HarnessSpawnRefused, ModelRefused, TopicRefused, ToolCatalogRefused]; old_only: []; cur_only: []; refused: []; });
        $crate::retained_ordinary::project_type!(outputs; newtype $old::StopsReported => current::StopsReported);
        $crate::retained_ordinary::project_type!(outputs; newtype $old::StoreIdentity => current::StoreIdentity);
        $crate::retained_ordinary::project_type!(outputs; newtype $old::Successor => current::Successor);
        $crate::retained_ordinary::project_type!(both; newtype $old::SystemModules => current::SystemModules);
        $crate::retained_ordinary::project_type!(outputs; newtype $old::SystemPromptSha256 => current::SystemPromptSha256);
        $crate::retained_ordinary::project_type!(outputs; struct $old::Task_Data => current::DeliveredRequest_Task_Data { request_id, minutes, string });
        $crate::retained_ordinary::project_type!(outputs; enum $old::ThreadArchive => current::ThreadArchive { unit: [Archived, ArchiveRefused]; tuple: []; old_only: []; cur_only: []; refused: []; });
        $crate::retained_ordinary::project_type!(outputs; newtype $old::Timestamp => current::Timestamp);
        $crate::retained_ordinary::project_type!(both; newtype $old::Title => current::Title);
        $crate::retained_ordinary::project_type!(outputs; newtype $old::Tokens => current::Tokens);
        $crate::retained_ordinary::project_type!(outputs; struct $old::ToolCatalogObservation => current::ToolCatalogObservation { declared_tools, fixed_tools, observed_tools_option });
        // The old wire's refusal is one variant over its payload; the current
        // one is that payload as a struct.
        impl $crate::retained_ordinary::ProjectsToOld<$old::ToolCatalogRefusal>
            for current::ToolCatalogRefusal
        {
            fn to_old(
                &self,
            ) -> Result<$old::ToolCatalogRefusal, $crate::retained_ordinary::ProjectionFailure>
            {
                Ok($old::ToolCatalogRefusal::Unenforceable($old::Unenforceable_Data {
                    harness_kind: $crate::retained_ordinary::ProjectsToOld::to_old(
                        &self.harness_kind,
                    )?,
                    tool_catalog_observation: $crate::retained_ordinary::ProjectsToOld::to_old(
                        &self.tool_catalog_observation,
                    )?,
                }))
            }
        }
        $crate::retained_ordinary::project_type!(outputs; struct $old::ToolCatalogRefused_Data => current::ToolCatalogRefused_Data { flow_id, tool_catalog_refusal });
        $crate::retained_ordinary::project_type!(both; enum $old::ToolSet => current::ToolSet { unit: [Default]; tuple: [Explicit]; old_only: []; cur_only: []; refused: []; });
        $crate::retained_ordinary::project_type!(outputs; enum $old::Touch => current::Touch { unit: [Unknown]; tuple: [Known]; old_only: []; cur_only: []; refused: []; });
        $crate::retained_ordinary::project_type!(outputs; newtype $old::TranscriptByteOffset => current::TranscriptByteOffset);
        $crate::retained_ordinary::project_type!(outputs; newtype $old::TranscriptDevice => current::TranscriptDevice);
        $crate::retained_ordinary::project_type!(outputs; newtype $old::TranscriptInode => current::TranscriptInode);
        $crate::retained_ordinary::project_type!(inputs; newtype $old::TranscriptPath => current::TranscriptPath);
        $crate::retained_ordinary::project_type!(outputs; newtype $old::TranscriptPrefixSha256 => current::TranscriptPrefixSha256);
        $crate::retained_ordinary::project_type!(outputs; newtype $old::TranscriptRootDevice => current::TranscriptRootDevice);
        $crate::retained_ordinary::project_type!(outputs; newtype $old::TranscriptRootInode => current::TranscriptRootInode);
        $crate::retained_ordinary::project_type!(outputs; struct $old::TurnEnd => current::TurnEnd { address, harness_kind, flow_id, observed_at });
        $crate::retained_ordinary::project_type!(outputs; struct $old::UndecodableFrame => current::UndecodableFrame { flow_id_option, seat_evidence });
        $crate::retained_ordinary::project_type!(outputs; enum $old::Unknown_Data => current::Unknown_Data { unit: []; tuple: [Address, Lock, FlowId, Key]; old_only: []; cur_only: []; refused: []; });
        $crate::retained_ordinary::project_type!(outputs; struct $old::VisibleDeliverySnapshot => current::VisibleDeliverySnapshot { request_id, delivery_cursor, visible_sender, address, visible_delivery_state });
        $crate::retained_ordinary::project_type!(outputs; enum $old::VisibleDeliveryState => current::VisibleDeliveryState { unit: [Queued, Attempting, Uncertain, Delivered, Read, Withdrawn, Archived, Abandoned]; tuple: [Retryable, Failed]; old_only: []; cur_only: []; refused: []; });
        $crate::retained_ordinary::project_type!(outputs; struct $old::VisibleDrainOutcome => current::VisibleDrainOutcome { address, visible_drain_state });
        $crate::retained_ordinary::project_type!(outputs; enum $old::VisibleDrainState => current::VisibleDrainState { unit: [Delivered, Held]; tuple: []; old_only: []; cur_only: []; refused: []; });
        $crate::retained_ordinary::project_type!(outputs; struct $old::VisibleNativeInput => current::VisibleNativeInput { visible_sender, delivered_message });
        $crate::retained_ordinary::project_type!(outputs; enum $old::VisibleRefusal => current::VisibleRefusal { unit: [Locked, Awake, Asleep, Lapsed, NotConfigured, NotMessage, Unresolved, RequestIdSpaceFull, RequestIdDrawsCollided]; tuple: [Held, Unknown, Taken, Unidentified, Store, NotSendServer, Oversized, Direct, TopicRefused, MinutesRefused, PermaflowHeld]; old_only: []; cur_only: [HeldElsewhere, WrongAnswer]; refused: []; });
        // The old acceptance answered with the cursor of the delivery's
        // admission, and the delivery id is that cursor: the old wire's
        // cursor is the current delivery id, as it always was.
        impl $crate::retained_ordinary::ProjectsToOld<$old::VisibleSendAcceptance>
            for current::VisibleSendAcceptance
        {
            fn to_old(
                &self,
            ) -> Result<$old::VisibleSendAcceptance, $crate::retained_ordinary::ProjectionFailure>
            {
                Ok($old::VisibleSendAcceptance {
                    request_id: $crate::retained_ordinary::ProjectsToOld::to_old(&self.request_id)?,
                    delivery_cursor: $old::DeliveryCursor(self.delivery_id.0),
                    visible_delivery_state: $crate::retained_ordinary::ProjectsToOld::to_old(
                        &self.visible_delivery_state,
                    )?,
                })
            }
        }
        $crate::retained_ordinary::project_type!(outputs; enum $old::VisibleSendFailure => current::VisibleSendFailure { unit: []; tuple: [Unadmitted, Admitted]; old_only: []; cur_only: []; refused: []; });
        $crate::retained_ordinary::project_type!(outputs; enum $old::VisibleSendFailureReason => current::VisibleSendFailureReason { unit: [QueueNotPermitted, ReceiptUncertain]; tuple: [RecipientUnavailable, Refused, NotSent]; old_only: []; cur_only: []; refused: []; });
        $crate::retained_ordinary::project_type!(outputs; struct $old::VisibleSendFailure_Admitted_Data => current::VisibleSendFailure_Admitted_Data { request_id, visible_send_failure_reason });
        $crate::retained_ordinary::project_type!(outputs; struct $old::VisibleSendObservation => current::VisibleSendObservation { store_identity, delivery_cursor, visible_delivery_snapshot_vector });
        $crate::retained_ordinary::project_type!(outputs; newtype $old::VisibleSendReceipt => current::VisibleSendReceipt);
        $crate::retained_ordinary::project_type!(outputs; enum $old::VisibleSender => current::VisibleSender { unit: [Unknown, Notification, Unbound]; tuple: [Sender]; old_only: []; cur_only: []; refused: []; });
        $crate::retained_ordinary::project_type!(outputs; enum $old::VisibleUnknown => current::VisibleUnknown { unit: [Flow]; tuple: [Address, Lock, Key]; old_only: []; cur_only: []; refused: []; });
        $crate::retained_ordinary::project_type!(outputs; struct $old::Warmth => current::Warmth { address, minutes_option });
    };
}
pub(crate) use project_ordinary_types;

/// The types only ordinary 0.79 carries, for its ordered SendSeveral
/// outcomes.
macro_rules! project_ordinary_079_types {
    ($old:ident) => {
        $crate::retained_ordinary::project_type!(outputs; enum $old::Reached => current::Reached { unit: []; tuple: [Sent, Down, Refused]; old_only: []; cur_only: []; refused: []; });
    };
}
pub(crate) use project_ordinary_079_types;

/// The types ordinary 0.87 and ordinary 0.88 hold a faculty's name in, by the
/// name of the retained crate they are invoked with. Both are built on the
/// frozen flow-ethos whose Role carries its Domain, so a name in one of these
/// types is a different layout from the current Faculty and is projected by
/// its type, never by archive: each name-bearing member is `typed`, the rest
/// are `crossed`, declared identically at both pins. The requests a peer
/// writes are projected to the current type, the replies the Nexus answers
/// with to the old one.
macro_rules! project_ordinary_name_types {
    ($old:ident) => {
        $crate::retained_ordinary::project_crossing!(inputs; struct $old::TargetedRequest => current::TargetedRequest {
            typed: [target];
            crossed: [sendable_request];
        });
        $crate::retained_ordinary::project_crossing!(inputs; struct $old::ToSeveral_Data => current::ToSeveral_Data {
            typed: [target_vector];
            crossed: [sendable_request];
        });
        $crate::retained_ordinary::project_crossing!(inputs; enum $old::Sending => current::Sending {
            unit: [];
            typed: [ToOne, ToSeveral];
            crossed: [];
            old_only: [];
            cur_only: [];
        });
        $crate::retained_ordinary::project_crossing!(outputs; struct $old::Metaflow => current::Metaflow {
            typed: [faculty];
            crossed: [state];
        });
        $crate::retained_ordinary::project_crossing!(outputs; struct $old::FacultyQueue => current::FacultyQueue {
            typed: [target, reading_vector];
            crossed: [];
        });
        $crate::retained_ordinary::project_crossing!(outputs; struct $old::FacultyDeliverySnapshot => current::FacultyDeliverySnapshot {
            typed: [message_sender, target];
            crossed: [delivery_cursor, delivery_id, request_id, visible_delivery_state];
        });
        $crate::retained_ordinary::project_crossing!(outputs; struct $old::FacultySendObservation => current::FacultySendObservation {
            typed: [faculty_delivery_snapshot_vector];
            crossed: [store_identity, delivery_cursor];
        });
        $crate::retained_signal_types::project_reading_types!(outputs; $old);
    };
}
pub(crate) use project_ordinary_name_types;

/// A kept message, a Reading, as ordinary 0.87 and 0.88 declare it and
/// as the current ordinary contract does: every kind of it but a reminder
/// holds the MessageSender it is from, whose name has a different layout in
/// the frozen flow-ethos than in the current one. `inputs` where an old peer
/// writes it, `outputs` where the Nexus answers with it. The invoking module
/// names the current ordinary contract `current`.
macro_rules! project_reading_types {
    ($direction:ident; $old:ident) => {
        $crate::retained_ordinary::project_crossing!($direction; enum $old::Reading => current::Reading {
            unit: [];
            typed: [Order, Question, Living, Result, Notice, Task, Done, PriorResult, PriorDone];
            crossed: [Reminder];
            old_only: [];
            cur_only: [];
        });
        $crate::retained_ordinary::project_crossing!($direction; struct $old::Reading_Order_Data => current::Reading_Order_Data {
            typed: [message_sender];
            crossed: [request_id, string];
        });
        $crate::retained_ordinary::project_crossing!($direction; struct $old::Reading_Question_Data => current::Reading_Question_Data {
            typed: [message_sender];
            crossed: [request_id, string];
        });
        $crate::retained_ordinary::project_crossing!($direction; struct $old::Reading_Living_Data => current::Reading_Living_Data {
            typed: [message_sender];
            crossed: [request_id, context, verbatim];
        });
        $crate::retained_ordinary::project_crossing!($direction; struct $old::Reading_Result_Data => current::Reading_Result_Data {
            typed: [message_sender];
            crossed: [request_id, string];
        });
        $crate::retained_ordinary::project_crossing!($direction; struct $old::Reading_Notice_Data => current::Reading_Notice_Data {
            typed: [message_sender];
            crossed: [request_id, string];
        });
        $crate::retained_ordinary::project_crossing!($direction; struct $old::Reading_Task_Data => current::Reading_Task_Data {
            typed: [message_sender];
            crossed: [request_id, minutes, string];
        });
        $crate::retained_ordinary::project_crossing!($direction; struct $old::Reading_Done_Data => current::Reading_Done_Data {
            typed: [message_sender];
            crossed: [request_id, string];
        });
        $crate::retained_ordinary::project_crossing!($direction; struct $old::PriorResult_Data => current::PriorResult_Data {
            typed: [message_sender];
            crossed: [string];
        });
        $crate::retained_ordinary::project_crossing!($direction; struct $old::PriorDone_Data => current::PriorDone_Data {
            typed: [message_sender];
            crossed: [string];
        });
    };
}
pub(crate) use project_reading_types;

/// The types ordinary 0.89 and meta 0.139 hold a refusal in, by the name of
/// the retained crate they are invoked with: what the Nexus answers an old
/// peer with, projected to the old type. Ordinary 0.90 appended
/// `WrongAnswer.{ RequestId RequestKind }` to `Refusal` and `VisibleRefusal`;
/// a Flow 0.96 Nexus answered that wrong answer `Unresolved`, and so it does
/// here. A type that holds a refusal is `typed` in the types that hold it,
/// and every other member is `crossed`, declared identically at both pins.
/// The requests an old peer writes hold none of these types.
macro_rules! project_refusal_types {
    ($old:ident) => {
        $crate::retained_ordinary::project_crossing!(outputs; enum $old::Refusal => current::Refusal {
            unit: [
                Locked, Asleep, Lapsed, NotConfigured, NotMessage, Unresolved, RequestIdSpaceFull,
                RequestIdDrawsCollided
            ];
            typed: [];
            crossed: [
                Held, Awake, Unknown, Taken, Unidentified, Store, NotSendServer, Oversized, Direct,
                TopicRefused, MinutesRefused, PermaflowHeld, HeldElsewhere
            ];
            old_only: [];
            cur_only: [];
            becomes: [WrongAnswer => Unresolved];
        });
        $crate::retained_ordinary::project_crossing!(outputs; enum $old::VisibleRefusal => current::VisibleRefusal {
            unit: [
                Locked, Awake, Asleep, Lapsed, NotConfigured, NotMessage, Unresolved,
                RequestIdSpaceFull, RequestIdDrawsCollided
            ];
            typed: [];
            crossed: [
                Held, Unknown, Taken, Unidentified, Store, NotSendServer, Oversized, Direct,
                TopicRefused, MinutesRefused, PermaflowHeld, HeldElsewhere
            ];
            old_only: [];
            cur_only: [];
            becomes: [WrongAnswer => Unresolved];
        });
        $crate::retained_ordinary::project_crossing!(outputs; enum $old::VisibleDeliveryState => current::VisibleDeliveryState {
            unit: [Queued, Attempting, Uncertain, Delivered, Read, Withdrawn, Archived, Abandoned];
            typed: [Failed];
            crossed: [Retryable];
            old_only: [];
            cur_only: [];
        });
        $crate::retained_ordinary::project_crossing!(outputs; enum $old::DeliveryState => current::DeliveryState {
            unit: [Queued, Attempting, Uncertain, Read, Withdrawn, Archived, Abandoned];
            typed: [Failed];
            crossed: [Retryable, Delivered];
            old_only: [];
            cur_only: [];
        });
        $crate::retained_ordinary::project_crossing!(outputs; enum $old::VisibleSendFailureReason => current::VisibleSendFailureReason {
            unit: [QueueNotPermitted, ReceiptUncertain];
            typed: [Refused];
            crossed: [RecipientUnavailable, NotSent];
            old_only: [];
            cur_only: [];
        });
        $crate::retained_ordinary::project_crossing!(outputs; struct $old::VisibleSendFailure_Admitted_Data => current::VisibleSendFailure_Admitted_Data {
            typed: [visible_send_failure_reason];
            crossed: [request_id];
        });
        $crate::retained_ordinary::project_crossing!(outputs; enum $old::VisibleSendFailure => current::VisibleSendFailure {
            unit: [];
            typed: [Unadmitted, Admitted];
            crossed: [];
            old_only: [];
            cur_only: [];
        });
        $crate::retained_ordinary::project_crossing!(outputs; struct $old::VisibleSendAcceptance => current::VisibleSendAcceptance {
            typed: [visible_delivery_state];
            crossed: [request_id, delivery_id];
        });
        $crate::retained_ordinary::project_crossing!(outputs; struct $old::VisibleDeliverySnapshot => current::VisibleDeliverySnapshot {
            typed: [visible_delivery_state];
            crossed: [request_id, delivery_cursor, visible_sender, address, delivery_id];
        });
        $crate::retained_ordinary::project_crossing!(outputs; struct $old::VisibleSendObservation => current::VisibleSendObservation {
            typed: [visible_delivery_snapshot_vector];
            crossed: [store_identity, delivery_cursor];
        });
        $crate::retained_ordinary::project_crossing!(outputs; struct $old::DeliverySnapshot => current::DeliverySnapshot {
            typed: [delivery_state];
            crossed: [delivery_cursor, delivery_id, request_id, sent_by, address];
        });
        $crate::retained_ordinary::project_crossing!(outputs; enum $old::Reached => current::Reached {
            unit: [];
            typed: [Refused];
            crossed: [Sent, Down];
            old_only: [];
            cur_only: [];
        });
        $crate::retained_ordinary::project_crossing!(outputs; struct $old::FacultyDeliverySnapshot => current::FacultyDeliverySnapshot {
            typed: [visible_delivery_state];
            crossed: [delivery_cursor, delivery_id, request_id, message_sender, target];
        });
        $crate::retained_ordinary::project_crossing!(outputs; struct $old::FacultySendObservation => current::FacultySendObservation {
            typed: [faculty_delivery_snapshot_vector];
            crossed: [store_identity, delivery_cursor];
        });
    };
}
pub(crate) use project_refusal_types;

// Where the two generated crates each declare a payload, the conversion is of
// that named variant's payload alone, and a failure is worded in the retained
// contract's name. A typed arm projects its whole body by
// the trait method named after `via`; a payload arm is archived only where
// its whole type tree is declared identically at both pins and holds no
// flow-ethos type. A `projected` arm is a variant whose payload is a
// different type on the two sides, such as an Address that the current side
// reads as a Target: the method named after it makes the whole value of the
// other side from the payload. Never pass the bytes of an Input or Output
// through as another root enum, and keep no clone of one crate's type as the
// other's.
macro_rules! translate_variants {
    ($value:expr, $from:ident => $to:ident via $via:ident in $contract:literal;
        empty: [$($empty:ident),* $(,)?];
        typed: [$($typed:ident),* $(,)?];
        payload: [$($payload:ident),* $(,)?];
        absent: [$($absent:ident),* $(,)?];
        $(projected: [$($projected:ident . $projection:ident),* $(,)?];)?
        $(renamed: [$($new:ident => $old:ident),* $(,)?];)?
    ) => {
        match $value {
            $($($from::$projected(body) => body.$projection().map_err(|error| error.worded($contract))?,)*)?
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
