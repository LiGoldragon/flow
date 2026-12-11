//! The record types of a Matrix Flow 0.97 wrote, as they were at 1818c397,
//! frozen: the flow-nexus-local rows the 0.98 upgrade reads, over the frozen
//! flow-ethos, signal-flow and meta-signal-flow of that commit. Nothing is
//! changed from the generated source and the hand-written rows but the
//! paths: no datom codec is derived, and the crates the generated source
//! names are the predecessor crates.

#![allow(
    dead_code,
    non_camel_case_types,
    non_snake_case,
    clippy::type_complexity
)]

use ::predecessor_flow_ethos as flow_ethos;
use ::predecessor_meta_signal_flow as meta_signal_flow;
use ::predecessor_signal_flow as signal_flow;

extern crate alloc;

/// The path `flow_nexus::LaunchedRecord` the generated rows name.
mod flow_nexus {
    pub(super) use super::{LaunchedRecord, ReplacedRecord};
}

#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
pub struct LaunchedRecord {
    pub flow_id: signal_flow::FlowId,
    pub session_id: signal_flow::SessionId,
    pub origin: signal_flow::Origin,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
pub struct ReplacedRecord {
    pub flow_id: signal_flow::FlowId,
    pub launched_record: LaunchedRecord,
}

// ---- generated/memory.rs ----
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
pub struct StoredModelEffort {
    pub model_effort: meta_signal_flow::ModelEffort,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
pub enum LaunchOutcome {
    Started(flow_nexus::LaunchedRecord),
    Replaced(flow_nexus::ReplacedRecord),
    StartRejected(signal_flow::StartRejection),
    ReplaceRejected(signal_flow::ReplaceRejection),
    ReapPending(flow_nexus::ReplacedRecord),
    HandoverPending(flow_nexus::LaunchedRecord),
    HandoverSuperseded(SupersededHandover),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
pub struct SupersededHandover {
    pub address: signal_flow::Address,
    pub handover_owner: signal_flow::HandoverOwner,
    pub launched_record: flow_nexus::LaunchedRecord,
    pub successor: signal_flow::Successor,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Predecessor(pub alloc::string::String);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
pub struct Replacement {
    pub launch_request_id: signal_flow::LaunchRequestId,
    pub predecessor: Predecessor,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
pub struct PendingReap {
    pub predecessor: Predecessor,
    pub launch_request_id: signal_flow::LaunchRequestId,
    pub address: signal_flow::Address,
    pub reap_standing: signal_flow::ReapStanding,
    pub reap_responsibility: ReapResponsibility,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
pub enum ReapResponsibility {
    LaunchSuccessor,
    TakenOver(Responsible),
    AddressHeld,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
pub struct Responsible(pub signal_flow::FlowId);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
pub struct PendingHandover {
    pub address: signal_flow::Address,
    pub handover_owner: signal_flow::HandoverOwner,
    pub successor: signal_flow::Successor,
    pub launch_request_id: signal_flow::LaunchRequestId,
    pub handover_close_refusal: signal_flow::HandoverCloseRefusal,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
pub struct SeatBirth {
    pub flow_id: signal_flow::FlowId,
    pub herdr_route: signal_flow::HerdrRoute,
    pub process: signal_flow::Process,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
pub struct RecordedStop {
    pub native_session_id_option: core::option::Option<signal_flow::NativeSessionId>,
    pub transcript_path_option: core::option::Option<signal_flow::TranscriptPath>,
    pub background_work: signal_flow::BackgroundWork,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
pub enum RecordedHarnessEvent {
    Started(core::option::Option<signal_flow::NativeSessionId>),
    ToolUsed(alloc::string::String),
    Stopped(RecordedStop),
    PromptSubmitted(signal_flow::NativePrompt),
    Ended(core::option::Option<signal_flow::NativeSessionId>),
    Cleared(core::option::Option<signal_flow::NativeSessionId>),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
pub struct FlowEvents {
    pub flow_id: signal_flow::FlowId,
    pub recorded_harness_event_vector: alloc::vec::Vec<RecordedHarnessEvent>,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
pub struct StoredMetaNexusConfiguration {
    pub configure_nexus: meta_signal_flow::ConfigureNexus,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
pub struct StoredMetaModelConfiguration {
    pub configure_model: meta_signal_flow::ConfigureModel,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
pub struct StoredMetaThresholdConfiguration {
    pub configure_threshold: meta_signal_flow::ConfigureThreshold,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
pub struct StoredContextWarningPolicy {
    pub model_name: signal_flow::ModelName,
    pub context_warning_limit: meta_signal_flow::ContextWarningLimit,
    pub context_usage_projection: meta_signal_flow::ContextUsageProjection,
    pub warning_boundary_vector: alloc::vec::Vec<meta_signal_flow::WarningBoundary>,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
pub struct StoredHarnessHookEvents(
    pub alloc::vec::Vec<meta_signal_flow::HarnessHookEvent>,
);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
pub struct ContextWarningProgress {
    pub flow_id: signal_flow::FlowId,
    pub warning_stage_progress_vector: alloc::vec::Vec<WarningStageProgress>,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
pub struct WarningStageProgress {
    pub warning_stage: meta_signal_flow::WarningStage,
    pub warning_stage_state: WarningStageState,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
pub enum WarningStageState {
    Unreached,
    Passed,
    Admitted(signal_flow::DeliveryId),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
pub struct StoredMetaSendServerConfiguration {
    pub configure_send_server: meta_signal_flow::ConfigureSendServer,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
pub struct StoredMetaMetaflowConfiguration {
    pub configure_metaflow: meta_signal_flow::ConfigureMetaflow,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
pub struct StoredMetaInvestigationConfiguration {
    pub address: signal_flow::Address,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
pub struct StoredMetaDefaultMinutesConfiguration {
    pub minutes: flow_ethos::Minutes,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
pub struct StoredMetaRequestPolicyConfiguration {
    pub draw_bound: meta_signal_flow::DrawBound,
    pub try_bound: meta_signal_flow::TryBound,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
pub struct StoredMetaHarnessFlagsConfiguration {
    pub configure_harness_flags: meta_signal_flow::ConfigureHarnessFlags,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
pub struct StoredMetaHeartbeatConfiguration {
    pub heartbeat_config: meta_signal_flow::HeartbeatConfig,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
pub struct StoredMetaHarnessHookConfiguration {
    pub path: meta_signal_flow::generated::signal::Path,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
pub struct StoredMetaTurnRetentionConfiguration {
    pub turn_retention_bound: meta_signal_flow::TurnRetentionBound,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
pub struct StoredMetaWaitConfiguration {
    pub step_wait: meta_signal_flow::StepWait,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
pub struct StoredMetaAncestryConfiguration {
    pub ancestor_bound: meta_signal_flow::AncestorBound,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
pub struct StoredMetaReadinessConfiguration {
    pub line_bound: meta_signal_flow::LineBound,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
pub struct StoredMetaTaskReminderConfiguration {
    pub task_reminder_text: meta_signal_flow::TaskReminderText,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
pub struct StoredMetaProtectedAddressConfiguration {
    pub address: signal_flow::Address,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
pub struct StoredHandoverConfiguration {
    pub handover_policies_configuration: meta_signal_flow::HandoverPoliciesConfiguration,
    pub handover_archive_configuration: meta_signal_flow::HandoverArchiveConfiguration,
    pub handover_count_configuration: meta_signal_flow::HandoverCountConfiguration,
    pub duration: meta_signal_flow::Duration,
    pub successor_recovery_text: meta_signal_flow::SuccessorRecoveryText,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
pub struct StoredMetaflow {
    pub metaflow: flow_ethos::Metaflow,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
pub struct StoredMetaflowLock {
    pub lock: signal_flow::Lock,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
pub struct StoredRole {
    pub caller_identity: signal_flow::CallerIdentity,
    pub visitor_registration_option: core::option::Option<VisitorRegistration>,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct VisitorLinkTarget(pub alloc::string::String);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct VisitorLinkDevice(pub i64);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct VisitorLinkInode(pub i64);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
pub struct VisitorRegistration {
    pub visitor_link_target: VisitorLinkTarget,
    pub visitor_link_device: VisitorLinkDevice,
    pub visitor_link_inode: VisitorLinkInode,
    pub native_owner_proof: NativeOwnerProof,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
pub struct StoredLaunchAttempt {
    pub launch_attempt: signal_flow::LaunchAttempt,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
pub struct StoredRestart {
    pub restart_record: meta_signal_flow::RestartRecord,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
pub struct StoredSendOutcome {
    pub send_outcome_record: meta_signal_flow::SendOutcomeRecord,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
pub struct StoredDelivery {
    pub delivery: meta_signal_flow::Delivery,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
pub struct StoredStoreIdentity {
    pub store_identity: signal_flow::StoreIdentity,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
pub struct FlowStoreConfiguration {
    pub ordinary_socket_path: signal_flow::OrdinarySocketPath,
    pub meta_socket_path: signal_flow::MetaSocketPath,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct NextFlowNumber(pub i64);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
pub struct FlowStoreStateV2 {
    pub next_flow_number: NextFlowNumber,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Major(pub i64);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Subversion(pub i64);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Revision(pub i64);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
pub struct NexusVersion {
    pub major: Major,
    pub subversion: Subversion,
    pub revision: Revision,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
pub struct FlowStoreState {
    pub next_flow_number: NextFlowNumber,
    pub nexus_version: NexusVersion,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Generation(pub i64);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
pub struct FlowRecord {
    pub flow_id: signal_flow::FlowId,
    pub flow_type: signal_flow::FlowType,
    pub origin: signal_flow::Origin,
    pub session_id_option: core::option::Option<signal_flow::SessionId>,
    pub harness_kind: signal_flow::HarnessKind,
    pub endpoint_selection: signal_flow::EndpointSelection,
    pub flow_lifecycle: signal_flow::FlowLifecycle,
    pub generation: Generation,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct HostId(pub alloc::string::String);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct BootId(pub alloc::string::String);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
pub struct NativeOwnerProof {
    pub process_id: meta_signal_flow::ProcessId,
    pub process_user_id: meta_signal_flow::ProcessUserId,
    pub process_start_token: meta_signal_flow::ProcessStartToken,
    pub host_id: HostId,
    pub boot_id: BootId,
    pub harness_kind: signal_flow::HarnessKind,
    pub native_session_id: signal_flow::NativeSessionId,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
pub struct NativeOwnerProofRecord {
    pub flow_id: signal_flow::FlowId,
    pub native_owner_proof: NativeOwnerProof,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
pub struct StoredMetaflowProcess {
    pub process: signal_flow::Process,
    pub address: signal_flow::Address,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
pub struct FlowHerdrRouteRecord {
    pub flow_id: signal_flow::FlowId,
    pub herdr_route: signal_flow::HerdrRoute,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
pub struct StoredLaunchOutcome {
    pub launch_request_id: signal_flow::LaunchRequestId,
    pub launch_outcome: LaunchOutcome,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
pub struct StableCodex(pub flow_ethos::CodexEndpoint);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
pub struct NextCodex(pub flow_ethos::CodexEndpoint);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
pub struct RuntimeConfiguration {
    pub source_root: flow_ethos::SourceRoot,
    pub stable_codex: StableCodex,
    pub next_codex: NextCodex,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct BaselineAwake(pub i64);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
pub struct BaselineWorking(pub core::option::Option<i64>);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct BaselineWorkingComplete(pub bool);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct BaselineSent(pub i64);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct BaselineQueue(pub i64);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct LatestAwake(pub i64);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
pub struct LatestWorking(pub core::option::Option<i64>);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct LatestWorkingComplete(pub bool);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct LatestSent(pub i64);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct LatestQueue(pub i64);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
pub struct StoredHeartbeatStanding {
    pub address: signal_flow::Address,
    pub baseline_awake: BaselineAwake,
    pub baseline_working: BaselineWorking,
    pub baseline_working_complete: BaselineWorkingComplete,
    pub baseline_sent: BaselineSent,
    pub baseline_queue: BaselineQueue,
    pub latest_awake: LatestAwake,
    pub latest_working: LatestWorking,
    pub latest_working_complete: LatestWorkingComplete,
    pub latest_sent: LatestSent,
    pub latest_queue: LatestQueue,
    pub delivery_id_option: core::option::Option<signal_flow::DeliveryId>,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
pub enum DeliveryPurpose {
    Ordinary,
    Heartbeat,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
pub enum LeaseStep {
    Acquired,
    Interrupted,
    Placed,
    Submitted,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
pub struct PaneLease {
    pub typing_idempotency_key: meta_signal_flow::TypingIdempotencyKey,
    pub flow_id: signal_flow::FlowId,
    pub herdr_pane_id: signal_flow::HerdrPaneId,
    pub lease_step: LeaseStep,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
pub struct DeliveryConfiguration {
    pub harness_profile_vector: alloc::vec::Vec<meta_signal_flow::HarnessProfile>,
    pub meta_aspects: meta_signal_flow::MetaAspects,
    pub message_nexus_path_option: core::option::Option<
        meta_signal_flow::MessageNexusPath,
    >,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
pub struct Sender(pub signal_flow::Address);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
pub struct DeliverCall {
    pub deliver_key: signal_flow::DeliverKey,
    pub sender: Sender,
    pub request_digest: meta_signal_flow::RequestDigest,
    pub send_acceptance: signal_flow::SendAcceptance,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
pub struct LogicalDeliveryPurpose {
    pub delivery_id: signal_flow::DeliveryId,
    pub address: signal_flow::Address,
    pub delivery_purpose: DeliveryPurpose,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct NextCursor(pub i64);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
pub struct LogicalDeliveryCounter {
    pub next_cursor: NextCursor,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
pub enum DeliveryAdmission {
    Message,
    Ordinary,
    HistoricalUnknown,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
pub struct ArchivedCursor(pub core::option::Option<signal_flow::DeliveryCursor>);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
pub struct CurrentLogicalDelivery {
    pub delivery_snapshot: signal_flow::DeliverySnapshot,
    pub archived_cursor: ArchivedCursor,
    pub delivery_admission: DeliveryAdmission,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
pub struct LogicalDeliveryEvent {
    pub delivery_snapshot: signal_flow::DeliverySnapshot,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
pub struct InputDeliveryId(pub signal_flow::DeliveryId);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
pub struct Source(pub signal_flow::Address);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
pub struct Recipient(pub signal_flow::Address);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Completed(pub bool);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
pub struct SimplifiedReplyBinding {
    pub flow_id: signal_flow::FlowId,
    pub input_delivery_id: InputDeliveryId,
    pub source: Source,
    pub recipient: Recipient,
    pub completed: Completed,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
pub enum RequestClosure {
    Open,
    Answered(signal_flow::DeliveryId),
    Kept,
    Cancelled,
    Closed,
    Unsent,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
pub enum RequestBinding {
    Delivered(signal_flow::DeliveryId),
    Scheduled,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
pub struct RequestIdBinding {
    pub request_id: signal_flow::RequestId,
    pub request_binding: RequestBinding,
    pub request_closure: RequestClosure,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
pub struct CallerOnlyRegistration {
    pub flow_id: signal_flow::FlowId,
    pub address: signal_flow::Address,
    pub caller_only_standing: CallerOnlyStanding,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
pub enum CallerOnlyStanding {
    Admitted,
    Removed,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
pub struct PullOnlyReturn {
    pub request_id: signal_flow::RequestId,
    pub flow_id: signal_flow::FlowId,
    pub address: signal_flow::Address,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct NextRequest(pub i64);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct NextAttempt(pub i64);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
pub struct DeliveryCounter {
    pub next_request: NextRequest,
    pub next_attempt: NextAttempt,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
pub enum RequestState {
    Queued,
    Settled,
    Unsent,
    Parked,
    InFlight,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
pub struct StoredDeliveryRequest {
    pub queue_request_id: meta_signal_flow::QueueRequestId,
    pub address: signal_flow::Address,
    pub queue_evidence: meta_signal_flow::QueueEvidence,
    pub request_state: RequestState,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct NativeRequestId(pub i64);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ThreadId(pub alloc::string::String);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct TurnId(pub alloc::string::String);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct NativeReceiptText(pub alloc::string::String);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
pub struct NativeDeliveryReceipt {
    pub native_request_id: NativeRequestId,
    pub thread_id: ThreadId,
    pub turn_id: TurnId,
    pub native_receipt_text: NativeReceiptText,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Device(pub i64);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Inode(pub i64);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Offset(pub i64);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
pub struct NativeTranscriptCursor {
    pub device: Device,
    pub inode: Inode,
    pub offset: Offset,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
pub enum NativeHistoryAnchor {
    ClaudeTranscript(NativeTranscriptCursor),
    CodexTurns(core::option::Option<alloc::string::String>),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Observation(pub alloc::string::String);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
pub struct AbsenceRecord {
    pub absence_proof: meta_signal_flow::AbsenceProof,
    pub observation: Observation,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Answer(pub alloc::string::String);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
pub struct LateReceipt(pub core::option::Option<NativeDeliveryReceipt>);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
pub struct Read_Data {
    pub answer: Answer,
    pub late_receipt: LateReceipt,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
pub enum QueueDeliveryPhase {
    Prepared,
    Uncertain(core::option::Option<meta_signal_flow::Undecided>),
    ReceiptRecorded(NativeDeliveryReceipt),
    Settled(NativeDeliveryReceipt),
    Read(Read_Data),
    Absent(AbsenceRecord),
    Resolved(meta_signal_flow::QueueResolutionRecord),
    Abandoned(meta_signal_flow::AbandonmentRecord),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
pub struct QueueDeliveryAttempt {
    pub queue_request_id: meta_signal_flow::QueueRequestId,
    pub queue_attempt_id: meta_signal_flow::QueueAttemptId,
    pub native_request_id: NativeRequestId,
    pub flow_id: signal_flow::FlowId,
    pub thread_id: ThreadId,
    pub harness_kind: signal_flow::HarnessKind,
    pub native_history_anchor: NativeHistoryAnchor,
    pub address: signal_flow::Address,
    pub queue_evidence: meta_signal_flow::QueueEvidence,
    pub queue_delivery_phase: QueueDeliveryPhase,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
pub struct AddressAttempt {
    pub address: signal_flow::Address,
    pub queue_attempt_id: meta_signal_flow::QueueAttemptId,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
pub struct ByLogicalDelivery_Data {
    pub delivery_id: signal_flow::DeliveryId,
    pub queue_attempt_id: meta_signal_flow::QueueAttemptId,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
pub enum AttemptMembership {
    ByLogicalDelivery(ByLogicalDelivery_Data),
    ByAddress(AddressAttempt),
    Unsettled(AddressAttempt),
    Unfinished(AddressAttempt),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct IndexedAttempts(pub i64);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
pub struct AttemptMembershipBuilt {
    pub indexed_attempts: IndexedAttempts,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct NextId(pub i64);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
pub struct SendOutcomeCounter {
    pub next_id: NextId,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
pub struct KeptAnswer {
    pub request_id: signal_flow::RequestId,
    pub visible_native_input: signal_flow::VisibleNativeInput,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Due(pub i64);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Text(pub alloc::string::String);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
pub struct ScheduledReminder {
    pub request_id: signal_flow::RequestId,
    pub address: signal_flow::Address,
    pub sent_by: signal_flow::SentBy,
    pub due: Due,
    pub text: Text,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
pub enum Investigation {
    Started(alloc::string::String),
    Queued,
    NotConfigured,
    Refused(alloc::string::String),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Boundary(pub alloc::string::String);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
pub struct Compaction {
    pub flow_id: signal_flow::FlowId,
    pub boundary: Boundary,
    pub address_option: core::option::Option<signal_flow::Address>,
    pub investigation: Investigation,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
pub struct FlowContextSize {
    pub flow_id: signal_flow::FlowId,
    pub tokens: signal_flow::Tokens,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct HarnessStartRequested(pub bool);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Orphaned(pub bool);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
pub struct StoredLaunchPane {
    pub herdr_pane_binding: signal_flow::HerdrPaneBinding,
    pub harness_start_requested: HarnessStartRequested,
    pub orphaned: Orphaned,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
pub struct HandoverMemory {
    pub address: signal_flow::Address,
    pub section_vector: alloc::vec::Vec<signal_flow::Section>,
    pub touch_option: core::option::Option<signal_flow::Touch>,
    pub handover_generation: signal_flow::HandoverGeneration,
    pub flow_id_option: core::option::Option<signal_flow::FlowId>,
    pub closed_handover_vector: alloc::vec::Vec<ClosedHandover>,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
pub struct ClosedHandover {
    pub handover_generation: signal_flow::HandoverGeneration,
    pub predecessor: Predecessor,
    pub successor: signal_flow::Successor,
    pub section_vector: alloc::vec::Vec<signal_flow::Section>,
    pub touch_option: core::option::Option<signal_flow::Touch>,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct OpenedAt(pub i64);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct NextDue(pub i64);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Sent(pub i64);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
pub struct HandoverReminder {
    pub address: signal_flow::Address,
    pub handover_generation: signal_flow::HandoverGeneration,
    pub model_name: signal_flow::ModelName,
    pub opened_at: OpenedAt,
    pub next_due: NextDue,
    pub sent: Sent,
    pub every_minutes: meta_signal_flow::EveryMinutes,
    pub reminder_text: meta_signal_flow::ReminderText,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
pub enum CleanupStep {
    Pending,
    Done,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
pub struct ThreadStep(pub CleanupStep);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
pub struct PaneStep(pub CleanupStep);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
pub struct LaunchCleanup {
    pub launch_request_id: signal_flow::LaunchRequestId,
    pub native_session_id: signal_flow::NativeSessionId,
    pub thread_step: ThreadStep,
    pub pane_step: PaneStep,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
pub struct OpenedLaunchThread {
    pub launch_request_id: signal_flow::LaunchRequestId,
    pub native_session_id: signal_flow::NativeSessionId,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PromptSha256(pub alloc::string::String);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
pub struct OrderedLaunch {
    pub launch_profile: signal_flow::LaunchProfile,
    pub origin: signal_flow::Origin,
    pub prompt_sha256: PromptSha256,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
pub enum RefreshCaller {
    AddressFlow(signal_flow::FlowId),
    Elsewhere(signal_flow::Origin),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
pub enum ReplacementOrder {
    Refresh(RefreshCaller),
    Launch(std::boxed::Box<OrderedLaunch>),
    Restart,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
pub struct OrderedReplacement {
    pub address: signal_flow::Address,
    pub predecessor: Predecessor,
    pub replacement_order: ReplacementOrder,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
pub struct Reminder {
    pub delivery_id: signal_flow::DeliveryId,
    pub address: signal_flow::Address,
    pub recipient: Recipient,
    pub minutes: flow_ethos::Minutes,
    pub due_option: core::option::Option<Due>,
    pub sent: Sent,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
pub struct EmergencyRefreshWithoutHandover_Data {
    pub flow_id: signal_flow::FlowId,
    pub transcript_path_option: core::option::Option<signal_flow::TranscriptPath>,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
pub enum SuccessionCause {
    Refresh,
    Exit,
    Ordered(RefreshCaller),
    Replace,
    EmergencyRefreshWithoutHandover(EmergencyRefreshWithoutHandover_Data),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
pub struct SuccessorIntent {
    pub address: signal_flow::Address,
    pub predecessor: Predecessor,
    pub succession_cause: SuccessionCause,
    pub launch_request_id: signal_flow::LaunchRequestId,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct TurnEndKey(pub alloc::string::String);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
pub struct TurnEndRecord {
    pub turn_end_key: TurnEndKey,
    pub turn_end: signal_flow::TurnEnd,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct UndecodableKey(pub alloc::string::String);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
pub struct UndecodableRecord {
    pub undecodable_key: UndecodableKey,
    pub undecodable_frame: signal_flow::UndecodableFrame,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
pub struct AddressHold {
    pub flow_id: signal_flow::FlowId,
    pub address: signal_flow::Address,
    pub metaflow_option: core::option::Option<flow_ethos::Metaflow>,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Moment(pub i64);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct NextAct(pub alloc::string::String);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
pub enum Onward {
    Continuing(NextAct),
    Resting,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
pub enum Event {
    Started,
    Working(signal_flow::Tokens),
    Idle(signal_flow::Tokens),
    Compacting,
    Ended,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
pub enum Cause {
    Reported(Event),
    CoolingDue,
    Arrived(signal_flow::RequestId),
    Crystallized(Onward),
    Overridden,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
pub enum SeatActivity {
    Working,
    Resting,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
pub enum SeatStanding {
    Alive(SeatActivity),
    Ended,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct StateRevision(pub i64);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
pub struct CurrentSeat {
    pub flow_id: signal_flow::FlowId,
    pub seat_standing_option: core::option::Option<SeatStanding>,
    pub state_revision: StateRevision,
    pub background_work: signal_flow::BackgroundWork,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
pub struct FreshLaunchCohort {
    pub address: signal_flow::Address,
    pub launch_request_id: signal_flow::LaunchRequestId,
    pub delivery_id_vector: alloc::vec::Vec<signal_flow::DeliveryId>,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
pub struct Transition {
    pub state: meta_signal_flow::generated::signal::State,
    pub cause: Cause,
    pub moment: Moment,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
pub struct Flow {
    pub flow_id: signal_flow::FlowId,
    pub address: signal_flow::Address,
    pub transition_vector: alloc::vec::Vec<Transition>,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
pub struct StoredHold {
    pub moment: Moment,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
pub struct StoredPermaflowHold {
    pub address: signal_flow::Address,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct HeldLaunchPosition(pub i64);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
pub struct StoredHeldLaunch {
    pub launch_request_id: signal_flow::LaunchRequestId,
    pub held_launch_position: HeldLaunchPosition,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
pub struct StoredLaunchStartPermit {
    pub launch_request_id: signal_flow::LaunchRequestId,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
pub struct Closer(pub core::option::Option<signal_flow::Process>);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
pub struct ClosedRequest {
    pub request_binding: RequestBinding,
    pub request_id: signal_flow::RequestId,
    pub closer: Closer,
}

// ---- generated/send_tool.rs ----
/// The send tool's records, a module of their own: two names, ThreadId and
/// TurnId, are declared by it and by the memory records alike.
pub mod send_tool {
    extern crate alloc;

    use super::signal_flow;

    #[rustfmt::skip]
    #[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
    pub enum SendKind {
        Order,
        Question,
        Result(signal_flow::RequestId),
        Notice,
    }
    #[rustfmt::skip]
    #[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
    pub struct Target(pub signal_flow::Address);
    #[rustfmt::skip]
    #[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
    pub struct Body(pub alloc::string::String);
    #[rustfmt::skip]
    #[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
    pub enum SendWay {
        Send,
        Interrupt,
    }
    #[rustfmt::skip]
    #[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
    pub struct SendArguments {
        pub target: Target,
        pub send_way: SendWay,
        pub send_kind: SendKind,
        pub body: Body,
    }
    #[rustfmt::skip]
    #[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
    pub struct ThreadId(pub alloc::string::String);
    #[rustfmt::skip]
    #[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
    pub struct TurnId(pub alloc::string::String);
    #[rustfmt::skip]
    #[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
    pub struct CallId(pub alloc::string::String);
    #[rustfmt::skip]
    #[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
    pub struct ToolName(pub alloc::string::String);
    #[rustfmt::skip]
    #[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
    pub struct ToolCallKey {
        pub thread_id: ThreadId,
        pub turn_id: TurnId,
        pub call_id: CallId,
    }
    #[rustfmt::skip]
    #[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
    pub struct Arguments(pub alloc::string::String);
    #[rustfmt::skip]
    #[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
    pub struct ToolCall {
        pub tool_call_key: ToolCallKey,
        pub tool_name: ToolName,
        pub arguments: Arguments,
    }
    #[rustfmt::skip]
    #[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
    pub struct ContentSha256(pub alloc::string::String);
    #[rustfmt::skip]
    #[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
    pub struct WrongAnswer_Data {
        pub request_id: signal_flow::RequestId,
        pub request_kind: signal_flow::RequestKind,
    }
    #[rustfmt::skip]
    #[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
    pub enum SendRefusal {
        UnknownTool,
        Malformed,
        ThreadUnowned,
        FlowEnded,
        NotAwake,
        KeyReused,
        UnknownRecipient(Target),
        Held,
        Oversized(signal_flow::SendPayloadSize),
        Store,
        TopicRefused(signal_flow::Topic),
        Unresolved,
        RequestIdSpaceFull,
        RequestIdDrawsCollided,
        WrongAnswer(WrongAnswer_Data),
    }
    #[rustfmt::skip]
    #[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
    pub struct Accepted_Data {
        pub sent_by: signal_flow::SentBy,
        pub target: Target,
        pub send_acceptance: signal_flow::SendAcceptance,
    }
    #[rustfmt::skip]
    #[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
    pub struct LegacyUnknown_Data {
        pub sent_by: signal_flow::SentBy,
        pub target: Target,
    }
    #[rustfmt::skip]
    #[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
    pub struct Archived_Data {
        pub sent_by: signal_flow::SentBy,
        pub target: Target,
    }
    #[rustfmt::skip]
    #[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
    pub struct Kept_Data {
        pub sent_by: signal_flow::SentBy,
        pub request_id: signal_flow::RequestId,
    }
    #[rustfmt::skip]
    #[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
    pub enum SendOutcome {
        Accepted(Accepted_Data),
        LegacyUnknown(LegacyUnknown_Data),
        Archived(Archived_Data),
        Refused(SendRefusal),
        Kept(Kept_Data),
        Down(Target),
    }
    #[rustfmt::skip]
    #[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
    pub struct SendInvocationId(pub alloc::string::String);
    #[rustfmt::skip]
    #[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
    pub struct SendInvocation {
        pub send_invocation_id: SendInvocationId,
        pub tool_call_key: ToolCallKey,
        pub tool_name: ToolName,
        pub content_sha256: ContentSha256,
        pub send_outcome: SendOutcome,
    }
    #[rustfmt::skip]
    #[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
    pub struct SendCall {
        pub tool_call_key: ToolCallKey,
        pub content_sha256: ContentSha256,
        pub send_outcome: SendOutcome,
    }
}

// ---- the rows the store modules declare by hand ----

use ::predecessor_signal_flow::{
    Address, FlowId, HerdrPaneBinding, HerdrRoute, LaunchProfile, LaunchRequestId,
    NativeLaunchIntent, NativeSessionId, Process, StartRejection,
};

/// store/faculties.rs
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq)]
pub struct StoredFaculty {
    pub entry: flow_ethos::FacultyDirectoryEntry,
}

/// store/down.rs
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq)]
pub enum DownPhase {
    TakingDown,
    Down,
    Starting(LaunchRequestId),
}

/// store/down.rs
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct DownRecord {
    pub address: Address,
    pub flow_id: Option<FlowId>,
    pub process: Option<Process>,
    pub phase: DownPhase,
    pub crystals: String,
}

/// store/down.rs
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct ImplicitDownStart {
    pub address: Address,
    pub request: LaunchRequestId,
}

/// store/unregistration.rs
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Debug, Clone, PartialEq, Eq)]
pub struct UnregisteredSeat {
    pub address: Address,
    pub flow_id: FlowId,
    pub session: NativeSessionId,
    pub generation: Generation,
    pub route: Option<HerdrRoute>,
}

/// store/responder_authority.rs
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct ResponderAuthority {
    pub flow_id: FlowId,
    pub address: Address,
    pub generation: Generation,
    pub role: ::predecessor_signal_flow::CallerIdentity,
    pub route: HerdrRoute,
    pub process: NativeOwnerProof,
    pub endpoint: ::predecessor_signal_flow::EndpointPath,
}

/// store/force_assign.rs
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone)]
pub struct ForcedSeat {
    pub flow_id: FlowId,
    pub assignments: Vec<AssignmentAudit>,
}

/// store/force_assign.rs
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone)]
pub struct AssignmentAudit {
    pub address: Address,
    pub route: HerdrRoute,
    pub transition_index: u64,
    pub caller: ::predecessor_meta_signal_flow::ResolverIdentity,
}

/// store/launch_reservation_owner.rs
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq)]
pub enum ClaimAttemptPhase {
    Begun,
    Held(FlowId),
    Returning(FlowId),
    Returned(FlowId),
    NotClaimed,
}

/// store/launch_reservation_owner.rs
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct LaunchClaimAttempt {
    pub request: LaunchRequestId,
    pub native_session_id: NativeSessionId,
    pub flows_root: String,
    pub phase: ClaimAttemptPhase,
    pub refusal: Option<StartRejection>,
}

/// herdr/launch.rs
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq)]
pub enum NoPaneEvidence {
    InvalidRoot,
    RootNotUtf8,
    WorkspaceProcessUnstarted,
    AssignedElsewhere,
}

/// store/launch_no_pane.rs
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct LaunchNoPaneRecord {
    pub request: LaunchRequestId,
    pub evidence: NoPaneEvidence,
    pub intent: NativeLaunchIntent,
    pub replacement: Option<Replacement>,
    pub rejection: StartRejection,
}

/// store/native_absence.rs
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq)]
pub enum NativeAbsence {
    ClaudeShellNotSubmitted,
    CodexThreadNotOpened,
}

/// store/native_absence.rs
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct NativeAbsenceRecord {
    pub request: LaunchRequestId,
    pub proof: NativeAbsence,
    pub intent: NativeLaunchIntent,
    pub pane: HerdrPaneBinding,
    pub pane_done: bool,
    pub rejection: StartRejection,
}

/// store/unbegun_launch.rs
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq)]
pub enum UnbegunOrigin {
    Held,
    Ordered,
}

/// store/unbegun_launch.rs
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct UnbegunLaunch {
    pub profile: LaunchProfile,
    pub origin: ::predecessor_signal_flow::Origin,
    pub source: UnbegunOrigin,
}
