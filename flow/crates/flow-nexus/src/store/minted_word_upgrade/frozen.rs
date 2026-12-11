//! The faculty-bearing rows and nested fields of 0.98.4 (fe676712).
//! Field order and discriminants are the old compiled schema. Types without
//! a changed descendant keep their existing declaration; only the historical
//! word reader normalizes an added name. No text codec is used here.
#![allow(non_snake_case, non_camel_case_types)]

pub(super) mod ethos_library {
    #[derive(Clone, rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
    pub(in super::super) struct FacultyDirectoryEntry {
        pub(super) faculty_id: ::flow_ethos::FacultyId,
        pub(super) faculty: ::predecessor_flow_ethos::Faculty,
        pub(super) former: super::ethos_library::Former,
        pub(super) model: ::flow_ethos::Model,
        pub(super) codex_server_option: Option<::flow_ethos::CodexServer>,
    }
    #[derive(Clone, rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
    pub(in super::super) struct Former(Vec<::predecessor_flow_ethos::Faculty>);
    #[derive(Clone, rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
    pub(in super::super) struct Lock {
        pub(super) first_faculty: ::predecessor_flow_ethos::Faculty,
        pub(super) second_faculty: ::predecessor_flow_ethos::Faculty,
        pub(super) until: ::flow_ethos::Until,
    }
    #[derive(Clone, rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
    pub(in super::super) struct MetaFaculties(Vec<::predecessor_flow_ethos::Faculty>);
    #[derive(Clone, rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
    pub(in super::super) struct Metaflow {
        pub(super) faculty: ::predecessor_flow_ethos::Faculty,
        pub(super) state: ::flow_ethos::State,
        pub(super) past: ::flow_ethos::Past,
        pub(super) queue: super::ethos_library::Queue,
    }
    #[derive(Clone, rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
    pub(in super::super) struct Queue(Vec<super::ethos_library::QueueEntry>);
    #[derive(Clone, rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
    pub(in super::super) struct QueueEntry {
        pub(super) delivery_id: ::flow_ethos::DeliveryId,
        pub(super) request_id: ::flow_ethos::RequestId,
        pub(super) sent_by: super::ethos_library::SentBy,
        pub(super) delivery: ::flow_ethos::Delivery,
        pub(super) message: ::flow_ethos::Message,
    }
    #[derive(Clone, rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
    pub(in super::super) enum SentBy {
        Sender(::predecessor_flow_ethos::Faculty),
        Unknown,
        Flow,
        Unbound,
    }
}

pub(super) mod operation_memory {
    #[derive(Clone, rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
    pub(in super::super) enum AttemptMembership {
        ByLogicalDelivery(crate::generated::memory::ByLogicalDelivery_Data),
        ByFaculty(super::operation_memory::FacultyAttempt),
        Unsettled(super::operation_memory::FacultyAttempt),
        Unfinished(super::operation_memory::FacultyAttempt),
    }
    #[derive(Clone, rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
    pub(in super::super) struct CallerOnlyRegistration {
        pub(super) flow_id: ::flow_ethos::FlowId,
        pub(super) faculty: ::predecessor_flow_ethos::Faculty,
        pub(super) caller_only_standing: crate::generated::memory::CallerOnlyStanding,
    }
    #[derive(Clone, rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
    pub(in super::super) struct Compaction {
        pub(super) flow_id: ::flow_ethos::FlowId,
        pub(super) boundary: crate::generated::memory::Boundary,
        pub(super) faculty_option: Option<::predecessor_flow_ethos::Faculty>,
        pub(super) investigation: crate::generated::memory::Investigation,
    }
    #[derive(Clone, rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
    pub(in super::super) struct CurrentLogicalDelivery {
        pub(super) delivery_snapshot: super::ordinary::DeliverySnapshot,
        pub(super) archived_cursor: crate::generated::memory::ArchivedCursor,
        pub(super) delivery_admission: crate::generated::memory::DeliveryAdmission,
    }
    #[derive(Clone, rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
    pub(in super::super) struct DeliverCall {
        pub(super) deliver_key: ::signal_flow::DeliverKey,
        pub(super) sender: super::operation_memory::Sender,
        pub(super) request_digest: ::meta_signal_flow::RequestDigest,
        pub(super) send_acceptance: super::ordinary::SendAcceptance,
    }
    #[derive(Clone, rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
    pub(in super::super) struct DeliveryConfiguration {
        pub(super) harness_profile_vector: Vec<::flow_ethos::HarnessProfile>,
        pub(super) meta_faculties: super::ethos_library::MetaFaculties,
        pub(super) message_nexus_path_option: Option<::flow_ethos::MessageNexusPath>,
    }
    #[derive(Clone, rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
    pub(in super::super) struct FacultyAttempt {
        pub(super) faculty: ::predecessor_flow_ethos::Faculty,
        pub(super) queue_attempt_id: ::meta_signal_flow::QueueAttemptId,
    }
    #[derive(Clone, rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
    pub(in super::super) struct FacultyHold {
        pub(super) flow_id: ::flow_ethos::FlowId,
        pub(super) faculty: ::predecessor_flow_ethos::Faculty,
        pub(super) metaflow_option: Option<super::ethos_library::Metaflow>,
    }
    #[derive(Clone, rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
    pub(in super::super) struct Flow {
        pub(super) flow_id: ::flow_ethos::FlowId,
        pub(super) faculty: ::predecessor_flow_ethos::Faculty,
        pub(super) transition_vector: Vec<crate::generated::memory::Transition>,
    }
    #[derive(Clone, rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
    pub(in super::super) struct FreshLaunchCohort {
        pub(super) faculty: ::predecessor_flow_ethos::Faculty,
        pub(super) launch_request_id: ::signal_flow::LaunchRequestId,
        pub(super) delivery_id_vector: Vec<::flow_ethos::DeliveryId>,
    }
    #[derive(Clone, rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
    pub(in super::super) struct HandoverMemory {
        pub(super) faculty: ::predecessor_flow_ethos::Faculty,
        pub(super) section_vector: Vec<::signal_flow::Section>,
        pub(super) touch_option: Option<::signal_flow::Touch>,
        pub(super) handover_generation: ::signal_flow::HandoverGeneration,
        pub(super) flow_id_option: Option<::flow_ethos::FlowId>,
        pub(super) closed_handover_vector: Vec<crate::generated::memory::ClosedHandover>,
    }
    #[derive(Clone, rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
    pub(in super::super) struct HandoverReminder {
        pub(super) faculty: ::predecessor_flow_ethos::Faculty,
        pub(super) handover_generation: ::signal_flow::HandoverGeneration,
        pub(super) model_name: ::flow_ethos::ModelName,
        pub(super) opened_at: crate::generated::memory::OpenedAt,
        pub(super) next_due: crate::generated::memory::NextDue,
        pub(super) sent: crate::generated::memory::Sent,
        pub(super) every_minutes: ::meta_signal_flow::EveryMinutes,
        pub(super) reminder_text: ::meta_signal_flow::ReminderText,
    }
    #[derive(Clone, rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
    pub(in super::super) enum LaunchOutcome {
        Started(crate::generated::starter::LaunchedRecord),
        Replaced(crate::generated::starter::ReplacedRecord),
        StartRejected(super::ordinary::StartRejection),
        ReplaceRejected(super::ordinary::ReplaceRejection),
        ReapPending(crate::generated::starter::ReplacedRecord),
        HandoverPending(crate::generated::starter::LaunchedRecord),
        HandoverSuperseded(super::operation_memory::SupersededHandover),
    }
    #[derive(Clone, rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
    pub(in super::super) struct LogicalDeliveryEvent {
        pub(super) delivery_snapshot: super::ordinary::DeliverySnapshot,
    }
    #[derive(Clone, rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
    pub(in super::super) struct LogicalDeliveryPurpose {
        pub(super) delivery_id: ::flow_ethos::DeliveryId,
        pub(super) faculty: ::predecessor_flow_ethos::Faculty,
        pub(super) delivery_purpose: crate::generated::memory::DeliveryPurpose,
    }
    #[derive(Clone, rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
    pub(in super::super) struct OrderedLaunch {
        pub(super) launch_profile: super::ordinary::LaunchProfile,
        pub(super) origin: ::signal_flow::Origin,
        pub(super) prompt_sha256: crate::generated::memory::PromptSha256,
    }
    #[derive(Clone, rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
    pub(in super::super) struct OrderedReplacement {
        pub(super) faculty: ::predecessor_flow_ethos::Faculty,
        pub(super) predecessor: crate::generated::memory::Predecessor,
        pub(super) replacement_order: super::operation_memory::ReplacementOrder,
    }
    #[derive(Clone, rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
    pub(in super::super) struct PendingHandover {
        pub(super) faculty: ::predecessor_flow_ethos::Faculty,
        pub(super) handover_owner: ::signal_flow::HandoverOwner,
        pub(super) successor: ::signal_flow::Successor,
        pub(super) launch_request_id: ::signal_flow::LaunchRequestId,
        pub(super) handover_close_refusal: ::signal_flow::HandoverCloseRefusal,
    }
    #[derive(Clone, rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
    pub(in super::super) struct PendingReap {
        pub(super) predecessor: crate::generated::memory::Predecessor,
        pub(super) launch_request_id: ::signal_flow::LaunchRequestId,
        pub(super) faculty: ::predecessor_flow_ethos::Faculty,
        pub(super) reap_standing: ::signal_flow::ReapStanding,
        pub(super) reap_responsibility: crate::generated::memory::ReapResponsibility,
    }
    #[derive(Clone, rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
    pub(in super::super) struct PullOnlyReturn {
        pub(super) request_id: ::flow_ethos::RequestId,
        pub(super) flow_id: ::flow_ethos::FlowId,
        pub(super) faculty: ::predecessor_flow_ethos::Faculty,
    }
    #[derive(Clone, rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
    pub(in super::super) struct QueueDeliveryAttempt {
        pub(super) queue_request_id: ::meta_signal_flow::QueueRequestId,
        pub(super) queue_attempt_id: ::meta_signal_flow::QueueAttemptId,
        pub(super) native_request_id: crate::generated::memory::NativeRequestId,
        pub(super) flow_id: ::flow_ethos::FlowId,
        pub(super) thread_id: crate::generated::memory::ThreadId,
        pub(super) harness_kind: ::flow_ethos::HarnessKind,
        pub(super) native_history_anchor: crate::generated::memory::NativeHistoryAnchor,
        pub(super) faculty: ::predecessor_flow_ethos::Faculty,
        pub(super) queue_evidence: super::meta::QueueEvidence,
        pub(super) queue_delivery_phase: crate::generated::memory::QueueDeliveryPhase,
    }
    #[derive(Clone, rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
    pub(in super::super) struct Recipient(::predecessor_flow_ethos::Faculty);
    #[derive(Clone, rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
    pub(in super::super) enum ReplacementOrder {
        Refresh(crate::generated::memory::RefreshCaller),
        Launch(Box<super::operation_memory::OrderedLaunch>),
        Restart,
    }
    #[derive(Clone, rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
    pub(in super::super) struct ScheduledReminder {
        pub(super) request_id: ::flow_ethos::RequestId,
        pub(super) faculty: ::predecessor_flow_ethos::Faculty,
        pub(super) sent_by: super::ethos_library::SentBy,
        pub(super) due: crate::generated::memory::Due,
        pub(super) text: crate::generated::memory::Text,
    }
    #[derive(Clone, rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
    pub(in super::super) struct Sender(::predecessor_flow_ethos::Faculty);
    #[derive(Clone, rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
    pub(in super::super) struct SimplifiedReplyBinding {
        pub(super) flow_id: ::flow_ethos::FlowId,
        pub(super) input_delivery_id: crate::generated::memory::InputDeliveryId,
        pub(super) source: super::operation_memory::Source,
        pub(super) recipient: super::operation_memory::Recipient,
        pub(super) completed: crate::generated::memory::Completed,
    }
    #[derive(Clone, rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
    pub(in super::super) struct Source(::predecessor_flow_ethos::Faculty);
    #[derive(Clone, rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
    pub(in super::super) struct StoredDeliveryRequest {
        pub(super) queue_request_id: ::meta_signal_flow::QueueRequestId,
        pub(super) faculty: ::predecessor_flow_ethos::Faculty,
        pub(super) queue_evidence: super::meta::QueueEvidence,
        pub(super) request_state: crate::generated::memory::RequestState,
    }
    #[derive(Clone, rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
    pub(in super::super) struct StoredHeartbeatStanding {
        pub(super) faculty: ::predecessor_flow_ethos::Faculty,
        pub(super) baseline_awake: crate::generated::memory::BaselineAwake,
        pub(super) baseline_working: crate::generated::memory::BaselineWorking,
        pub(super) baseline_working_complete: crate::generated::memory::BaselineWorkingComplete,
        pub(super) baseline_sent: crate::generated::memory::BaselineSent,
        pub(super) baseline_queue: crate::generated::memory::BaselineQueue,
        pub(super) latest_awake: crate::generated::memory::LatestAwake,
        pub(super) latest_working: crate::generated::memory::LatestWorking,
        pub(super) latest_working_complete: crate::generated::memory::LatestWorkingComplete,
        pub(super) latest_sent: crate::generated::memory::LatestSent,
        pub(super) latest_queue: crate::generated::memory::LatestQueue,
        pub(super) delivery_id_option: Option<::flow_ethos::DeliveryId>,
    }
    #[derive(Clone, rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
    pub(in super::super) struct StoredLaunchAttempt {
        pub(super) launch_attempt: super::ordinary::LaunchAttempt,
    }
    #[derive(Clone, rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
    pub(in super::super) struct StoredLaunchOutcome {
        pub(super) launch_request_id: ::signal_flow::LaunchRequestId,
        pub(super) launch_outcome: super::operation_memory::LaunchOutcome,
    }
    #[derive(Clone, rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
    pub(in super::super) struct StoredMetaHarnessFlagsConfiguration {
        pub(super) configure_harness_flags: super::meta::ConfigureHarnessFlags,
    }
    #[derive(Clone, rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
    pub(in super::super) struct StoredMetaHeartbeatConfiguration {
        pub(super) heartbeat_config: super::meta::HeartbeatConfig,
    }
    #[derive(Clone, rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
    pub(in super::super) struct StoredMetaInvestigationConfiguration {
        pub(super) faculty: ::predecessor_flow_ethos::Faculty,
    }
    #[derive(Clone, rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
    pub(in super::super) struct StoredMetaMetaflowConfiguration {
        pub(in super::super) configure_metaflow: super::meta::ConfigureMetaflow,
    }
    /// One model's typed effort, as 0.97 and 0.98.4 both held it.
    #[derive(Clone, rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
    pub(in super::super) struct StoredModelEffort {
        pub(in super::super) model_effort: ::predecessor_meta_signal_flow::ModelEffort,
    }
    #[derive(Clone, rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
    pub(in super::super) struct StoredMetaNexusConfiguration {
        pub(super) configure_nexus: super::meta::ConfigureNexus,
    }
    #[derive(Clone, rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
    pub(in super::super) struct StoredMetaPresentationFacultyConfiguration {
        pub(super) faculty: ::predecessor_flow_ethos::Faculty,
    }
    #[derive(Clone, rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
    pub(in super::super) struct StoredMetaProtectedFacultyConfiguration {
        pub(super) faculty: ::predecessor_flow_ethos::Faculty,
    }
    #[derive(Clone, rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
    pub(in super::super) struct StoredMetaflow {
        pub(super) metaflow: super::ethos_library::Metaflow,
    }
    #[derive(Clone, rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
    pub(in super::super) struct StoredMetaflowLock {
        pub(super) lock: super::ethos_library::Lock,
    }
    #[derive(Clone, rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
    pub(in super::super) struct StoredMetaflowProcess {
        pub(super) process: ::flow_ethos::Process,
        pub(super) faculty: ::predecessor_flow_ethos::Faculty,
    }
    #[derive(Clone, rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
    pub(in super::super) struct StoredPermaflowHold {
        pub(super) faculty: ::predecessor_flow_ethos::Faculty,
    }
    #[derive(Clone, rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
    pub(in super::super) struct StoredRestart {
        pub(super) restart_record: super::meta::RestartRecord,
    }
    #[derive(Clone, rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
    pub(in super::super) struct StoredRole {
        pub(super) caller_identity: super::ordinary::CallerIdentity,
        pub(super) visitor_registration_option:
            Option<crate::generated::memory::VisitorRegistration>,
    }
    #[derive(Clone, rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
    pub(in super::super) struct StoredSendOutcome {
        pub(super) send_outcome_record: super::meta::SendOutcomeRecord,
    }
    #[derive(Clone, rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
    pub(in super::super) struct SuccessorIntent {
        pub(super) faculty: ::predecessor_flow_ethos::Faculty,
        pub(super) predecessor: crate::generated::memory::Predecessor,
        pub(super) succession_cause: crate::generated::memory::SuccessionCause,
        pub(super) launch_request_id: ::signal_flow::LaunchRequestId,
    }
    #[derive(Clone, rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
    pub(in super::super) struct SupersededHandover {
        pub(super) faculty: ::predecessor_flow_ethos::Faculty,
        pub(super) handover_owner: ::signal_flow::HandoverOwner,
        pub(super) launched_record: crate::generated::starter::LaunchedRecord,
        pub(super) successor: ::signal_flow::Successor,
    }
    #[derive(Clone, rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
    pub(in super::super) struct TurnEndRecord {
        pub(super) turn_end_key: crate::generated::memory::TurnEndKey,
        pub(super) turn_end: super::ordinary::TurnEnd,
    }
}

pub(super) mod operation_send_tool {
    #[derive(Clone, rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
    pub(in super::super) struct Accepted_Data {
        pub(super) sent_by: super::ethos_library::SentBy,
        pub(super) faculty: ::predecessor_flow_ethos::Faculty,
        pub(super) send_acceptance: super::ordinary::SendAcceptance,
    }
    #[derive(Clone, rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
    pub(in super::super) struct Archived_Data {
        pub(super) sent_by: super::ethos_library::SentBy,
        pub(super) faculty: ::predecessor_flow_ethos::Faculty,
    }
    #[derive(Clone, rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
    pub(in super::super) struct Kept_Data {
        pub(super) sent_by: super::ethos_library::SentBy,
        pub(super) request_id: ::flow_ethos::RequestId,
    }
    #[derive(Clone, rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
    pub(in super::super) struct LegacyUnknown_Data {
        pub(super) sent_by: super::ethos_library::SentBy,
        pub(super) faculty: ::predecessor_flow_ethos::Faculty,
    }
    #[derive(Clone, rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
    pub(in super::super) struct SendCall {
        pub(super) tool_call_key: crate::generated::send_tool::ToolCallKey,
        pub(super) content_sha256: crate::generated::send_tool::ContentSha256,
        pub(super) send_outcome: super::operation_send_tool::SendOutcome,
    }
    #[derive(Clone, rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
    pub(in super::super) enum SendOutcome {
        Accepted(super::operation_send_tool::Accepted_Data),
        LegacyUnknown(super::operation_send_tool::LegacyUnknown_Data),
        Archived(super::operation_send_tool::Archived_Data),
        Refused(super::operation_send_tool::SendRefusal),
        Kept(super::operation_send_tool::Kept_Data),
        Down(::predecessor_flow_ethos::Faculty),
    }
    #[derive(Clone, rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
    pub(in super::super) enum SendRefusal {
        UnknownTool,
        Malformed,
        ThreadUnowned,
        FlowEnded,
        NotAwake,
        KeyReused,
        UnknownRecipient(::predecessor_flow_ethos::Faculty),
        Held,
        Oversized(::signal_flow::SendPayloadSize),
        Store,
        Unresolved,
        RequestIdSpaceFull,
        RequestIdDrawsCollided,
    }
}

pub(super) mod store_down {
    #[derive(Clone, rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
    pub(in super::super) struct DownRecord {
        pub(super) faculty: ::predecessor_flow_ethos::Faculty,
        pub(super) flow_id: Option<::flow_ethos::FlowId>,
        pub(super) process: Option<::flow_ethos::Process>,
        pub(super) phase: crate::store::down::DownPhase,
        pub(super) crystals: String,
    }
    #[derive(Clone, rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
    pub(in super::super) struct ImplicitDownStart {
        pub(super) faculty: ::predecessor_flow_ethos::Faculty,
        pub(super) request: ::signal_flow::LaunchRequestId,
    }
}

pub(super) mod store_faculties {
    #[derive(Clone, rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
    pub(in super::super) struct StoredFaculty {
        pub(super) entry: super::ethos_library::FacultyDirectoryEntry,
    }
    #[derive(Clone, rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
    pub(in super::super) struct StoredFacultySettings {
        pub(super) registry: ::predecessor_flow_ethos::Registry,
        pub(super) default_codex_server: Option<::flow_ethos::CodexServer>,
    }
}

pub(super) mod store_force_assign {
    #[derive(Clone, rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
    pub(in super::super) struct AssignmentAudit {
        pub(super) faculty: ::predecessor_flow_ethos::Faculty,
        pub(super) route: ::signal_flow::HerdrRoute,
        pub(super) transition_index: u64,
        pub(super) caller: ::meta_signal_flow::ResolverIdentity,
    }
    #[derive(Clone, rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
    pub(in super::super) struct ForcedSeat {
        pub(super) flow_id: ::flow_ethos::FlowId,
        pub(super) assignments: Vec<super::store_force_assign::AssignmentAudit>,
    }
}

pub(super) mod store_launch_no_pane {
    #[derive(Clone, rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
    pub(in super::super) struct LaunchNoPaneRecord {
        pub(super) request: ::signal_flow::LaunchRequestId,
        pub(super) evidence: crate::herdr::launch::NoPaneEvidence,
        pub(super) intent: ::signal_flow::NativeLaunchIntent,
        pub(super) replacement: Option<crate::generated::memory::Replacement>,
        pub(super) rejection: super::ordinary::StartRejection,
    }
}

pub(super) mod store_launch_reservation_owner {
    #[derive(Clone, rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
    pub(in super::super) struct LaunchClaimAttempt {
        pub(super) request: ::signal_flow::LaunchRequestId,
        pub(super) native_session_id: ::signal_flow::NativeSessionId,
        pub(super) flows_root: String,
        pub(super) phase: crate::store::launch_reservation_owner::ClaimAttemptPhase,
        pub(super) refusal: Option<super::ordinary::StartRejection>,
    }
}

pub(super) mod store_native_absence {
    #[derive(Clone, rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
    pub(in super::super) struct NativeAbsenceRecord {
        pub(super) request: ::signal_flow::LaunchRequestId,
        pub(super) proof: crate::store::native_absence::NativeAbsence,
        pub(super) intent: ::signal_flow::NativeLaunchIntent,
        pub(super) pane: ::signal_flow::HerdrPaneBinding,
        pub(super) pane_done: bool,
        pub(super) rejection: super::ordinary::StartRejection,
    }
}

pub(super) mod store_responder_authority {
    #[derive(Clone, rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
    pub(in super::super) struct ResponderAuthority {
        pub(super) flow_id: ::flow_ethos::FlowId,
        pub(super) faculty: ::predecessor_flow_ethos::Faculty,
        pub(super) generation: crate::generated::memory::Generation,
        pub(super) role: super::ordinary::CallerIdentity,
        pub(super) route: ::signal_flow::HerdrRoute,
        pub(super) process: crate::generated::memory::NativeOwnerProof,
        pub(super) endpoint: ::signal_flow::EndpointPath,
    }
}

pub(super) mod store_unbegun_launch {
    #[derive(Clone, rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
    pub(in super::super) struct UnbegunLaunch {
        pub(super) profile: super::ordinary::LaunchProfile,
        pub(super) origin: ::signal_flow::Origin,
        pub(super) source: crate::store::unbegun_launch::UnbegunOrigin,
    }
}

pub(super) mod store_unregistration {
    #[derive(Clone, rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
    pub(in super::super) struct UnregisteredSeat {
        pub(super) faculty: ::predecessor_flow_ethos::Faculty,
        pub(super) flow_id: ::flow_ethos::FlowId,
        pub(super) session: ::signal_flow::NativeSessionId,
        pub(super) generation: crate::generated::memory::Generation,
        pub(super) route: Option<::signal_flow::HerdrRoute>,
    }
}

pub(super) mod meta {
    #[derive(Clone, rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
    pub(in super::super) struct ConfigureHarnessFlags {
        pub(super) faculty: ::predecessor_flow_ethos::Faculty,
        pub(super) harness_flag_text: ::meta_signal_flow::HarnessFlagText,
    }
    /// Its effort is the typed one of 0.98.4, which the predecessor contract
    /// declares with the same layout.
    #[derive(Clone, rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
    pub(in super::super) struct ConfigureMetaflow {
        pub(in super::super) faculty: ::predecessor_flow_ethos::Faculty,
        pub(in super::super) model: ::flow_ethos::Model,
        pub(in super::super) root_option: Option<::meta_signal_flow::Root>,
        pub(in super::super) leave_outs: ::signal_flow::LeaveOuts,
        pub(in super::super) system_modules: ::signal_flow::SystemModules,
        pub(in super::super) prompt_modules: ::signal_flow::PromptModules,
        pub(in super::super) flow_kind: ::signal_flow::FlowKind,
        pub(in super::super) tool_set: ::signal_flow::ToolSet,
        pub(in super::super) continuity: ::meta_signal_flow::Continuity,
        pub(in super::super) refresh_mode: ::meta_signal_flow::RefreshMode,
        pub(in super::super) purpose: ::meta_signal_flow::Purpose,
        pub(in super::super) records: ::meta_signal_flow::Records,
        pub(in super::super) effort: ::predecessor_meta_signal_flow::Effort,
    }
    #[derive(Clone, rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
    pub(in super::super) struct ConfigureNexus {
        pub(super) source_root: ::flow_ethos::SourceRoot,
        pub(super) first_codex_endpoint: ::flow_ethos::CodexEndpoint,
        pub(super) second_codex_endpoint: ::flow_ethos::CodexEndpoint,
        pub(super) harness_profiles: ::flow_ethos::HarnessProfiles,
        pub(super) meta_faculties: super::ethos_library::MetaFaculties,
        pub(super) message_nexus_path_option: Option<::flow_ethos::MessageNexusPath>,
        pub(super) message_nexus_binary_option: Option<::flow_ethos::MessageNexusBinary>,
        pub(super) curriculum_nexus_path: ::meta_signal_flow::CurriculumNexusPath,
        pub(super) lease: ::flow_ethos::Lease,
        pub(super) presentation_prompt_option: Option<::meta_signal_flow::PresentationPrompt>,
        pub(super) herdr_session_name: ::signal_flow::HerdrSessionName,
        pub(super) herdr_config_root: ::meta_signal_flow::HerdrConfigRoot,
    }
    #[derive(Clone, rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
    pub(in super::super) struct HeartbeatConfig {
        pub(super) heartbeat_period_seconds: ::meta_signal_flow::HeartbeatPeriodSeconds,
        pub(super) heartbeat_recipients: super::meta::HeartbeatRecipients,
    }
    #[derive(Clone, rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
    pub(in super::super) struct HeartbeatRecipients(Vec<::predecessor_flow_ethos::Faculty>);
    #[derive(Clone, rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
    pub(in super::super) enum OrdinarySendOutcome {
        Accepted(super::ordinary::SendAcceptance),
        Refused(super::ordinary::Refusal),
        PriorAdmission(::meta_signal_flow::PriorSendOutcome),
        Sent(::signal_flow::SendReceipt),
        Failed(super::ordinary::SendFailure),
        Kept(::flow_ethos::RequestId),
    }
    #[derive(Clone, rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
    pub(in super::super) enum QueueEvidence {
        Logical(super::ethos_library::QueueEntry),
        Legacy(super::meta::QueueEvidence_Legacy_Data),
    }
    #[derive(Clone, rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
    pub(in super::super) struct QueueEvidence_Legacy_Data {
        pub(super) sent_by: super::ethos_library::SentBy,
        pub(super) request: ::flow_ethos::Request,
    }
    #[derive(Clone, rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
    pub(in super::super) struct RestartRecord {
        pub(super) flow_id: ::flow_ethos::FlowId,
        pub(super) native_session_id: ::signal_flow::NativeSessionId,
        pub(super) faculty: ::predecessor_flow_ethos::Faculty,
        pub(super) old_seat: ::meta_signal_flow::OldSeat,
        pub(super) restart_phase: ::meta_signal_flow::RestartPhase,
        pub(super) attempts: ::meta_signal_flow::Attempts,
    }
    #[derive(Clone, rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
    pub(in super::super) struct SendOutcomeRecord {
        pub(super) send_outcome_id: ::meta_signal_flow::SendOutcomeId,
        pub(super) process_option: Option<::flow_ethos::Process>,
        pub(super) sent_by: super::ethos_library::SentBy,
        pub(super) faculty_option: Option<::predecessor_flow_ethos::Faculty>,
        pub(super) request_digest: ::meta_signal_flow::RequestDigest,
        pub(super) ordinary_send_outcome: super::meta::OrdinarySendOutcome,
    }
}

pub(super) mod ordinary {
    #[derive(Clone, rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
    pub(in super::super) struct CallerIdentity {
        pub(super) flow_id: ::flow_ethos::FlowId,
        pub(super) faculty: ::predecessor_flow_ethos::Faculty,
        pub(super) model_name: ::flow_ethos::ModelName,
    }
    #[derive(Clone, rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
    pub(in super::super) enum CompositionRefusal {
        InvalidLaunchRequestId,
        InvalidModelName,
        InvalidEffort,
        InvalidToolSet,
        InvalidHerdrSessionName,
        InvalidSystemModules,
        InvalidPromptModules,
        InvalidRemembering,
        InexactModel,
        Unconfigured,
        PresentationUnavailable,
        Unrecorded,
        HandoverUnreadable(::signal_flow::HandoverUnreadable_Data),
        RecoveryUnavailable(super::ordinary::RecoveryUnavailable_Data),
        RecoveryPredecessorMismatch(super::ordinary::RecoveryPredecessorMismatch_Data),
    }
    #[derive(Clone, rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
    pub(in super::super) struct DeliverySnapshot {
        pub(super) delivery_cursor: ::signal_flow::DeliveryCursor,
        pub(super) delivery_id: ::flow_ethos::DeliveryId,
        pub(super) request_id: ::flow_ethos::RequestId,
        pub(super) sent_by: super::ethos_library::SentBy,
        pub(super) faculty: ::predecessor_flow_ethos::Faculty,
        pub(super) delivery_state: super::ordinary::DeliveryState,
    }
    #[derive(Clone, rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
    pub(in super::super) enum DeliveryState {
        Queued,
        Attempting,
        Retryable(super::ordinary::RetryCause),
        Uncertain,
        Delivered(::signal_flow::NativeReceipt),
        Read,
        Failed(super::ordinary::Refusal),
        Withdrawn,
        Archived,
        Abandoned,
    }
    #[derive(Clone, rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
    pub(in super::super) struct LaunchAttempt {
        pub(super) launch_request_id: ::signal_flow::LaunchRequestId,
        pub(super) launch_profile: super::ordinary::LaunchProfile,
        pub(super) prompt_sha256: ::signal_flow::PromptSha256,
        pub(super) origin: ::signal_flow::Origin,
        pub(super) launch_attempt_phase: ::signal_flow::LaunchAttemptPhase,
        pub(super) native_launch_intent_option: Option<::signal_flow::NativeLaunchIntent>,
        pub(super) native_launch_binding_option: Option<::signal_flow::NativeLaunchBinding>,
        pub(super) registration_acknowledgement_option:
            Option<::signal_flow::RegistrationAcknowledgement>,
        pub(super) prompt_delivery_intent_option: Option<::signal_flow::PromptDeliveryIntent>,
        pub(super) prompt_delivery_result_option: Option<::signal_flow::PromptDeliveryResult>,
    }
    #[derive(Clone, rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
    pub(in super::super) struct LaunchProfile {
        pub(super) launch_request_id: ::signal_flow::LaunchRequestId,
        pub(super) system_modules: ::signal_flow::SystemModules,
        pub(super) prompt_modules: ::signal_flow::PromptModules,
        pub(super) remembering: ::signal_flow::Remembering,
        pub(super) faculty: ::predecessor_flow_ethos::Faculty,
        pub(super) model_name: ::flow_ethos::ModelName,
        pub(super) effort: ::signal_flow::Effort,
        pub(super) flow_id_option: Option<::flow_ethos::FlowId>,
        pub(super) herdr_session_name: ::signal_flow::HerdrSessionName,
        pub(super) leave_outs_option: Option<::signal_flow::LeaveOuts>,
        pub(super) flow_kind: ::signal_flow::FlowKind,
        pub(super) tool_set: ::signal_flow::ToolSet,
        pub(super) instruction_prompt: ::signal_flow::InstructionPrompt,
    }
    #[derive(Clone, rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
    pub(in super::super) struct RecoveryPredecessorMismatch_Data {
        pub(super) first_faculty: ::predecessor_flow_ethos::Faculty,
        pub(super) second_faculty: ::predecessor_flow_ethos::Faculty,
        pub(super) first_flow_id: ::flow_ethos::FlowId,
        pub(super) second_flow_id: ::flow_ethos::FlowId,
        pub(super) third_flow_id: ::flow_ethos::FlowId,
    }
    #[derive(Clone, rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
    pub(in super::super) struct RecoveryUnavailable_Data {
        pub(super) faculty: ::predecessor_flow_ethos::Faculty,
        pub(super) flow_id: ::flow_ethos::FlowId,
        pub(super) string: String,
    }
    #[derive(Clone, rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
    pub(in super::super) enum Refusal {
        Locked,
        Held(super::ethos_library::Lock),
        Awake(::flow_ethos::FlowId),
        Asleep,
        Lapsed,
        Unknown(super::ordinary::Unknown_Data),
        NotConfigured,
        NotMessage,
        Taken(::predecessor_flow_ethos::Faculty),
        Unidentified(::signal_flow::SeatEvidence),
        Store(String),
        NotSendServer(::flow_ethos::Process),
        Oversized(::signal_flow::SendPayloadSize),
        Direct(String),
        Unresolved,
        RequestIdSpaceFull,
        RequestIdDrawsCollided,
        MinutesRefused(::signal_flow::MinutesRefusal),
        PermaflowHeld(::predecessor_flow_ethos::Faculty),
        HeldElsewhere(::predecessor_flow_ethos::Faculty),
    }
    #[derive(Clone, rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
    pub(in super::super) enum ReplaceRejection {
        PredecessorAbsent,
        UnknownPredecessor,
        PredecessorStopped,
        LaunchRefused(super::ordinary::StartRejection),
        Locked,
    }
    #[derive(Clone, rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
    pub(in super::super) enum RetryCause {
        HistoryAbsent,
        HandOverRefused,
        OwnerResolvedAbsent,
        WakeRefused(super::ordinary::StartRejection),
    }
    #[derive(Clone, rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
    pub(in super::super) struct SendAcceptance {
        pub(super) delivery_id: ::flow_ethos::DeliveryId,
        pub(super) request_id: ::flow_ethos::RequestId,
        pub(super) delivery_state: super::ordinary::DeliveryState,
    }
    #[derive(Clone, rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
    pub(in super::super) enum SendFailure {
        Unadmitted(super::ordinary::SendFailureReason),
        Admitted(super::ordinary::SendFailure_Admitted_Data),
    }
    #[derive(Clone, rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
    pub(in super::super) enum SendFailureReason {
        RecipientUnavailable(::predecessor_flow_ethos::Faculty),
        QueueNotPermitted,
        Refused(super::ordinary::Refusal),
        ReceiptUncertain,
        NotSent(String),
    }
    #[derive(Clone, rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
    pub(in super::super) struct SendFailure_Admitted_Data {
        pub(super) delivery_id: ::flow_ethos::DeliveryId,
        pub(super) request_id: ::flow_ethos::RequestId,
        pub(super) send_failure_reason: super::ordinary::SendFailureReason,
    }
    #[derive(Clone, rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
    pub(in super::super) enum StartRejection {
        CompositionRefused(super::ordinary::CompositionRefusal),
        MalformedHarnessFlags(::signal_flow::HarnessFlagsRefusal),
        LaunchRequestConflict,
        LaunchPersistenceRefused,
        NativeLaunchRefused(::signal_flow::NativeLaunchRefusal),
        BindingRefused(::signal_flow::BindingRefusal),
        RegistrationRefused(::signal_flow::RegistrationRefusal),
        IntentPersistenceRefused,
        OriginUnavailable,
        FacultyAwake,
        ContextRefused(::signal_flow::ContextRefusal),
        LeaveOutRefused(::signal_flow::LeaveOutRefusal),
        HarnessSpawnRefused(::signal_flow::HarnessSpawnRefusal),
        ModelRefused(::signal_flow::ModelRefusal),
        Undeclared,
        ToolCatalogRefused(::signal_flow::ToolCatalogRefusal),
        ParkedLaunchDropped,
        StartRequired,
    }
    #[derive(Clone, rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
    pub(in super::super) struct TurnEnd {
        pub(super) faculty: ::predecessor_flow_ethos::Faculty,
        pub(super) harness_kind: ::flow_ethos::HarnessKind,
        pub(super) flow_id: ::flow_ethos::FlowId,
        pub(super) observed_at: ::signal_flow::ObservedAt,
    }
    #[derive(Clone, rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
    pub(in super::super) enum Unknown_Data {
        Faculty(::predecessor_flow_ethos::Faculty),
        Lock(super::ethos_library::Lock),
        FlowId(::flow_ethos::FlowId),
        Key(::flow_ethos::Key),
    }
}
