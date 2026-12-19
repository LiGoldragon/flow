#![allow(
    dead_code,
    non_camel_case_types,
    non_snake_case,
    unused_extern_crates,
    clippy::type_complexity
)]
#[rustfmt::skip]
extern crate alloc;
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct Session(pub alloc::string::String);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct SocketPath(pub alloc::string::String);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct MatrixPath(pub alloc::string::String);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct MissingHandover {
    pub address: flow_ethos::Address,
    pub handover_generation: signal_flow::HandoverGeneration,
    pub handover_owner: signal_flow::HandoverOwner,
    pub successor: signal_flow::Successor,
    pub launch_request_id: signal_flow::LaunchRequestId,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub enum MissingHandoverRefusal {
    NotMissing,
    Stale,
    OwnerPresent,
    SuccessorChanged,
    OutcomeChanged,
    StoreRefused,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct RetiredClaudeStart {
    pub address: flow_ethos::Address,
    pub herdr_pane_binding: signal_flow::HerdrPaneBinding,
    pub flow_id: signal_flow::FlowId,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub enum RetiredClaudeStartRefusal {
    Stale,
    Busy,
    ReservationNotReturned,
    FenceNotReleased,
    StoreRefused,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct CallerOnlyIdentity {
    pub flow_id: signal_flow::FlowId,
    pub address: flow_ethos::Address,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub enum CallerOnlyRejection {
    Unknown(signal_flow::FlowId),
    LocallyOwned(signal_flow::FlowId),
    InvalidIdentity(CallerOnlyIdentity),
    AlreadyNamed(CallerOnlyIdentity),
    StoreRefused(StoreFailure),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct SocketLinkDirectory(pub alloc::string::String);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct OrdinaryMcpExecutable(pub alloc::string::String);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub enum SocketLinkChange {
    Directory(core::option::Option<SocketLinkDirectory>),
    OrdinaryMcp(core::option::Option<OrdinaryMcpExecutable>),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct SocketLinkSettings {
    pub socket_link_directory_option: core::option::Option<SocketLinkDirectory>,
    pub ordinary_mcp_executable_option: core::option::Option<OrdinaryMcpExecutable>,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub enum State {
    Acting,
    Resting,
    Crystallizing,
    Asleep,
    Down,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub enum ParkedLaunchDisposition {
    Start,
    Drop,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct ParkedLaunchRelease {
    pub address: flow_ethos::Address,
    pub parked_launch_disposition: ParkedLaunchDisposition,
    pub launch_request_id_vector: alloc::vec::Vec<signal_flow::LaunchRequestId>,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub enum PermaflowHold {
    Held,
    Released,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct StopMetadata {
    pub native_session_id_option: core::option::Option<signal_flow::NativeSessionId>,
    pub transcript_path_option: core::option::Option<signal_flow::TranscriptPath>,
    pub background_work: signal_flow::BackgroundWork,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub enum HarnessEventMetadata {
    Started(core::option::Option<signal_flow::NativeSessionId>),
    ToolUsed(alloc::string::String),
    Stopped(StopMetadata),
    PromptSubmitted(signal_flow::NativePrompt),
    Ended(core::option::Option<signal_flow::NativeSessionId>),
    Cleared(core::option::Option<signal_flow::NativeSessionId>),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct NexusRuntimeSettings {
    pub ordinary_socket_path: flow_ethos::OrdinarySocketPath,
    pub meta_socket_path: flow_ethos::MetaSocketPath,
    pub source_root: flow_ethos::SourceRoot,
    pub first_codex_endpoint: flow_ethos::CodexEndpoint,
    pub second_codex_endpoint: flow_ethos::CodexEndpoint,
    pub harness_profile_vector: alloc::vec::Vec<flow_ethos::HarnessProfile>,
    pub meta_aspects: flow_ethos::MetaAspects,
    pub message_nexus_path_option: core::option::Option<flow_ethos::MessageNexusPath>,
    pub message_nexus_binary_option: core::option::Option<
        flow_ethos::MessageNexusBinary,
    >,
    pub lease: flow_ethos::Lease,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct Native(pub alloc::string::String);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct ConfigureModel {
    pub model: flow_ethos::Model,
    pub native: Native,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct ModelEffortRange {
    pub model: flow_ethos::Model,
    pub native: Native,
    pub effort_vector: alloc::vec::Vec<Effort>,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct RefreshThreshold(pub i64);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct ConfigureThreshold {
    pub model_name: signal_flow::ModelName,
    pub refresh_threshold: RefreshThreshold,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct WarningShareLeft(pub i64);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct ReminderText(pub alloc::string::String);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct EveryMinutes(pub i64);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct HandoverPolicy {
    pub model_name: signal_flow::ModelName,
    pub warning_share_left: WarningShareLeft,
    pub reminder_text: ReminderText,
    pub every_minutes: EveryMinutes,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct SuccessorRecoveryText(pub alloc::string::String);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct TaskReminderText(pub alloc::string::String);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub enum ReaddressRefusal {
    Unknown(flow_ethos::Target),
    NotHeld,
    NotAtRest,
    Taken(flow_ethos::Address),
    Down,
    Parked,
    Pending(ReaddressPending),
    StoreRefused(StoreFailure),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub enum ReaddressPending {
    Handover,
    SuccessorIntent,
    OrderedReplacement,
    FreshLaunch,
    UnbegunLaunch,
    HarnessReset,
    AddressHold,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct ContextWarningPolicy {
    pub model_name: signal_flow::ModelName,
    pub context_warning_limit: ContextWarningLimit,
    pub context_usage_projection: ContextUsageProjection,
    pub warning_boundary_vector: alloc::vec::Vec<WarningBoundary>,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct ContextWarningLimit {
    pub limit_basis: LimitBasis,
    pub warning_tokens: WarningTokens,
    pub context_boundary_evidence: ContextBoundaryEvidence,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub enum LimitBasis {
    NativeEffectiveLimit,
    ProvisionalPolicy,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct WarningTokens(pub i64);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub enum ContextUsageProjection {
    CodexLastTotal,
    ClaudeCompletedInputWithCache,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct HarnessVersion(pub alloc::string::String);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct BoundaryIdentity(pub alloc::string::String);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct CoverageGap(pub alloc::string::String);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct ContextBoundaryEvidence {
    pub harness_kind: signal_flow::HarnessKind,
    pub harness_version: HarnessVersion,
    pub transcript_path: signal_flow::TranscriptPath,
    pub boundary_identity: BoundaryIdentity,
    pub coverage_gap: CoverageGap,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub enum WarningStage {
    Emergency,
    Middle,
    Early,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct RemainingPercent(pub i64);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct WarningText(pub alloc::string::String);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct WarningBoundary {
    pub warning_stage: WarningStage,
    pub remaining_percent: RemainingPercent,
    pub warning_priority: WarningPriority,
    pub warning_text: WarningText,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub enum WarningPriority {
    HardAbrupt,
    MiddleAbrupt,
    Soft,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub enum HarnessHookEvent {
    SessionStart,
    PostToolUse,
    UserPromptSubmit,
    Stop,
    SessionEnd,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub enum ContextWarningConfigurationRefusal {
    InvalidWarningTokens,
    InvalidRemainingPercent,
    DuplicateStage,
    MissingStage,
    InvalidStageOrder,
    WarningTextRefused,
    DuplicateHookEvent,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct Repository(pub alloc::string::String);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct Path(pub alloc::string::String);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct Destination(pub Path);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct Snapshot(pub i64);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub enum HandoverPoliciesConfiguration {
    Configured(alloc::vec::Vec<HandoverPolicy>),
    Unconfigured,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub enum HandoverArchiveConfiguration {
    Configured(Path),
    Unconfigured,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub enum HandoverCountConfiguration {
    Configured(i64),
    Unconfigured,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub enum HarnessHookConfiguration {
    Configured(Path),
    Unconfigured,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct Duration(pub i64);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct CurriculumNexusPath(pub alloc::string::String);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct PresentationPrompt(pub alloc::string::String);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct HerdrConfigRoot(pub alloc::string::String);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct ConfigureNexus {
    pub source_root: flow_ethos::SourceRoot,
    pub first_codex_endpoint: flow_ethos::CodexEndpoint,
    pub second_codex_endpoint: flow_ethos::CodexEndpoint,
    pub harness_profiles: flow_ethos::HarnessProfiles,
    pub meta_aspects: flow_ethos::MetaAspects,
    pub message_nexus_path_option: core::option::Option<flow_ethos::MessageNexusPath>,
    pub message_nexus_binary_option: core::option::Option<
        flow_ethos::MessageNexusBinary,
    >,
    pub curriculum_nexus_path: CurriculumNexusPath,
    pub lease: flow_ethos::Lease,
    pub presentation_prompt_option: core::option::Option<PresentationPrompt>,
    pub herdr_session_name: signal_flow::HerdrSessionName,
    pub herdr_config_root: HerdrConfigRoot,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct CodexEndpointName(pub alloc::string::String);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub enum CodexEndpointKey {
    Legacy(flow_ethos::CodexServer),
    Named(CodexEndpointName),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct CodexEndpointRecord {
    pub codex_endpoint_key: CodexEndpointKey,
    pub codex_endpoint: flow_ethos::CodexEndpoint,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct CodexEndpointSelection {
    pub faculty: flow_ethos::Faculty,
    pub codex_endpoint_key_option: core::option::Option<CodexEndpointKey>,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct ResetEndpointOverride(pub core::option::Option<CodexEndpointKey>);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct SelectedResetEndpoint(pub core::option::Option<CodexEndpointKey>);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct ConsumeResetEndpointSelection {
    pub reset_endpoint_override: ResetEndpointOverride,
    pub selected_reset_endpoint: SelectedResetEndpoint,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct CodexAppServerBinary(pub alloc::string::String);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct McpSendServerBinary(pub alloc::string::String);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct ConfigureSendServer {
    pub codex_app_server_binary: CodexAppServerBinary,
    pub mcp_send_server_binary: McpSendServerBinary,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub enum Continuity {
    OneShot,
    Maintained,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct Purpose(pub alloc::string::String);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct Root(pub alloc::string::String);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct RecordPath(pub alloc::string::String);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct Records(pub alloc::vec::Vec<RecordPath>);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub enum FableEffort {
    Low,
    Medium,
    High,
    ExtraHigh,
    Max,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub enum OpusEffort {
    Low,
    Medium,
    High,
    ExtraHigh,
    Max,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub enum SonnetEffort {
    Low,
    Medium,
    High,
    ExtraHigh,
    Max,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub enum HaikuEffort {
    Low,
    Medium,
    High,
    ExtraHigh,
    Max,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub enum AstraEffort {
    Low,
    Medium,
    High,
    ExtraHigh,
    Max,
    Ultra,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub enum SolEffort {
    Low,
    Medium,
    High,
    ExtraHigh,
    Max,
    Ultra,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub enum LunaEffort {
    Low,
    Medium,
    High,
    ExtraHigh,
    Max,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub enum TerraEffort {
    Low,
    Medium,
    High,
    ExtraHigh,
    Max,
    Ultra,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub enum Effort {
    Default,
    Fable(FableEffort),
    Opus(OpusEffort),
    Sonnet(SonnetEffort),
    Haiku(HaikuEffort),
    Astra(AstraEffort),
    Sol(SolEffort),
    Luna(LunaEffort),
    Terra(TerraEffort),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct ModelEffort {
    pub model: flow_ethos::Model,
    pub effort: Effort,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub enum RefreshMode {
    Automatic,
    Manual,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct ConfigureMetaflow {
    pub address: flow_ethos::Address,
    pub faculty: flow_ethos::Faculty,
    pub root_option: core::option::Option<Root>,
    pub leave_outs: signal_flow::LeaveOuts,
    pub system_modules: signal_flow::SystemModules,
    pub prompt_modules: signal_flow::PromptModules,
    pub flow_kind: signal_flow::FlowKind,
    pub tool_set: signal_flow::ToolSet,
    pub continuity: Continuity,
    pub refresh_mode: RefreshMode,
    pub purpose: Purpose,
    pub records: Records,
    pub effort: Effort,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct Permaflow {
    pub faculty: flow_ethos::Faculty,
    pub model: flow_ethos::Model,
    pub root_option: core::option::Option<Root>,
    pub leave_outs: signal_flow::LeaveOuts,
    pub system_modules: signal_flow::SystemModules,
    pub prompt_modules: signal_flow::PromptModules,
    pub flow_kind: signal_flow::FlowKind,
    pub tool_set: signal_flow::ToolSet,
    pub continuity: Continuity,
    pub refresh_mode: RefreshMode,
    pub purpose: Purpose,
    pub records: Records,
    pub effort: Effort,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub enum Change {
    Workspace(core::option::Option<Root>),
    Purpose(Purpose),
    Kind(signal_flow::FlowKind),
    Continuity(Continuity),
    Effort(Effort),
    Add(Element),
    Remove(Element),
    RefreshMode(RefreshMode),
    Name(flow_ethos::Faculty),
    Model(flow_ethos::Model),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub enum Element {
    SystemModule(signal_flow::ModuleIdentity),
    PromptModule(signal_flow::ModuleIdentity),
    LeaveOut(signal_flow::LeaveOut),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct HarnessFlagText(pub alloc::string::String);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct ConfigureHarnessFlags {
    pub address: flow_ethos::Address,
    pub harness_flag_text: HarnessFlagText,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct LogicalDelivery(pub i64);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct QueueAttempt(pub i64);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct SendOutcome(pub i64);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct ConfigureCounters {
    pub logical_delivery: LogicalDelivery,
    pub queue_attempt: QueueAttempt,
    pub send_outcome: SendOutcome,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct DrawBound(pub i64);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct TryBound(pub i64);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct TurnRetentionBound(pub i64);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct AncestorBound(pub i64);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub enum WaitName {
    AgentStart,
    PaneReady,
    HerdrReply,
    CurriculumExchange,
    PaneTitle,
    AgentRest,
    PromptSubmission,
    PaneRender,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct StepWait {
    pub wait_name: WaitName,
    pub duration: Duration,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct LineBound(pub i64);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct HeartbeatPeriodSeconds(pub i64);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct HeartbeatRecipients(pub alloc::vec::Vec<flow_ethos::Address>);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct HeartbeatConfig {
    pub heartbeat_period_seconds: HeartbeatPeriodSeconds,
    pub heartbeat_recipients: HeartbeatRecipients,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub enum CountersRefusal {
    NotEmpty,
    Lowered(ConfigureCounters),
    NotRunning,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct AmendAtAddress_Data {
    pub address: flow_ethos::Address,
    pub change: Change,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct Rename_Data {
    pub target: flow_ethos::Target,
    pub faculty: flow_ethos::Faculty,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct NextModel_Data {
    pub target: flow_ethos::Target,
    pub model: flow_ethos::Model,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct NextCodexServer_Data {
    pub target: flow_ethos::Target,
    pub codex_server_option: core::option::Option<flow_ethos::CodexServer>,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct Amend_Data {
    pub faculty: flow_ethos::Faculty,
    pub change: Change,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub enum ConfigurationChange {
    ModelEffort(ModelEffort),
    Models(alloc::vec::Vec<ConfigureModel>),
    Thresholds(alloc::vec::Vec<ConfigureThreshold>),
    HandoverPolicies(alloc::vec::Vec<HandoverPolicy>),
    HandoverArchive(Path),
    HandoverCount(i64),
    PublicationDeadline(Duration),
    Nexus(ConfigureNexus),
    SendServers(alloc::vec::Vec<ConfigureSendServer>),
    Metaflows(alloc::vec::Vec<ConfigureMetaflow>),
    HarnessFlags(alloc::vec::Vec<ConfigureHarnessFlags>),
    Investigation(flow_ethos::Address),
    DefaultMinutes(flow_ethos::Minutes),
    Heartbeat(core::option::Option<HeartbeatConfig>),
    ProtectedAddresses(alloc::vec::Vec<flow_ethos::Address>),
    Counters(ConfigureCounters),
    RequestIdDraws(DrawBound),
    AnnouncementTries(TryBound),
    HarnessHook(Path),
    ContextWarningPolicy(ContextWarningPolicy),
    HarnessHookEvents(alloc::vec::Vec<HarnessHookEvent>),
    PermaflowAtAddress(ConfigureMetaflow),
    HarnessProfile(flow_ethos::HarnessProfile),
    Refresh(ConfigureThreshold),
    AmendAtAddress(AmendAtAddress_Data),
    SuccessorRecoveryText(SuccessorRecoveryText),
    EndedTurnRetention(TurnRetentionBound),
    Wait(StepWait),
    AncestryLimit(AncestorBound),
    Rename(Rename_Data),
    NextModel(NextModel_Data),
    NextCodexServer(NextCodexServer_Data),
    DefaultCodexServer(core::option::Option<flow_ethos::CodexServer>),
    ConsumeResetEndpoint(core::option::Option<CodexEndpointKey>),
    Roles(alloc::vec::Vec<flow_ethos::VariantName>),
    Domains(alloc::vec::Vec<flow_ethos::VariantName>),
    Harness(flow_ethos::HarnessFeatures),
    PlainSendPriority(PlainPriority),
    Permaflow(Permaflow),
    Amend(Amend_Data),
    ReadinessLines(LineBound),
    TaskReminderText(TaskReminderText),
    CodexEndpoint(CodexEndpointRecord),
    NextCodexEndpoint(CodexEndpointSelection),
    DefaultCodexEndpoint(core::option::Option<CodexEndpointKey>),
    ModelWithEfforts(ModelEffortRange),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub enum Removal {
    PermaflowAtAddress(flow_ethos::Address),
    HarnessProfile(signal_flow::HarnessKind),
    Refresh(signal_flow::ModelName),
    ContextWarning(signal_flow::ModelName),
    Harness(flow_ethos::HarnessName),
    Permaflow(flow_ethos::Faculty),
    CodexEndpoint(CodexEndpointKey),
    Domain(flow_ethos::VariantName),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct Directory(pub alloc::vec::Vec<flow_ethos::FacultyDirectoryEntry>);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct AddedRoles(pub alloc::vec::Vec<flow_ethos::VariantName>);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct AddedDomains(pub alloc::vec::Vec<flow_ethos::VariantName>);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct DefaultServer(pub core::option::Option<flow_ethos::CodexServer>);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct FacultyDirectory {
    pub directory: Directory,
    pub added_roles: AddedRoles,
    pub added_domains: AddedDomains,
    pub default_server: DefaultServer,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct HarnessDeclarations(pub alloc::vec::Vec<flow_ethos::HarnessFeatures>);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct DeclaredName(pub flow_ethos::Faculty);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct HeldName(pub flow_ethos::Faculty);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct DeclaredNameDiffers {
    pub address: flow_ethos::Address,
    pub declared_name: DeclaredName,
    pub held_name: HeldName,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub enum PlainPriority {
    MiddleAbrupt,
    Soft,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct ConfiguredNexus(pub ConfigureNexus);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct ConfiguredModels(pub alloc::vec::Vec<ConfigureModel>);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct ConfiguredThresholds(pub alloc::vec::Vec<ConfigureThreshold>);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct ConfiguredHandoverPolicies(pub HandoverPoliciesConfiguration);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct ConfiguredHandoverArchive(pub HandoverArchiveConfiguration);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct ConfiguredHandoverCount(pub HandoverCountConfiguration);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct ConfiguredPublicationDeadline(pub Duration);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct ConfiguredSendServers(pub alloc::vec::Vec<ConfigureSendServer>);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct ConfiguredMetaflows(pub alloc::vec::Vec<ConfigureMetaflow>);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct ConfiguredHarnessFlags(pub alloc::vec::Vec<ConfigureHarnessFlags>);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct ConfiguredInvestigation(pub core::option::Option<flow_ethos::Address>);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct ConfiguredDefaultMinutes(pub flow_ethos::Minutes);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct ConfiguredHeartbeat(pub core::option::Option<HeartbeatConfig>);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct ConfiguredProtectedAddresses(pub alloc::vec::Vec<flow_ethos::Address>);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct ConfiguredCounters(pub ConfigureCounters);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct ConfiguredRequestIdDraws(pub DrawBound);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct ConfiguredAnnouncementTries(pub TryBound);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct ConfiguredHarnessHook(pub HarnessHookConfiguration);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct ConfiguredContextWarningPolicies(pub alloc::vec::Vec<ContextWarningPolicy>);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct ConfiguredHarnessHookEvents(pub alloc::vec::Vec<HarnessHookEvent>);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct ConfiguredEndedTurnRetention(pub TurnRetentionBound);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct ConfiguredModelEfforts(pub alloc::vec::Vec<ModelEffort>);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct ConfiguredWaits(pub alloc::vec::Vec<StepWait>);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct ConfiguredAncestryLimit(pub AncestorBound);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct ConfiguredReadinessLines(pub LineBound);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct ConfiguredCodexEndpoints(pub alloc::vec::Vec<CodexEndpointRecord>);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct ConfiguredCodexEndpointSelections(
    pub alloc::vec::Vec<CodexEndpointSelection>,
);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct ConfiguredDefaultCodexEndpoint(pub core::option::Option<CodexEndpointKey>);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct ConfigurationSnapshot {
    pub configured_nexus: ConfiguredNexus,
    pub configured_models: ConfiguredModels,
    pub configured_thresholds: ConfiguredThresholds,
    pub configured_handover_policies: ConfiguredHandoverPolicies,
    pub configured_handover_archive: ConfiguredHandoverArchive,
    pub configured_handover_count: ConfiguredHandoverCount,
    pub configured_publication_deadline: ConfiguredPublicationDeadline,
    pub configured_send_servers: ConfiguredSendServers,
    pub configured_metaflows: ConfiguredMetaflows,
    pub configured_harness_flags: ConfiguredHarnessFlags,
    pub configured_investigation: ConfiguredInvestigation,
    pub configured_default_minutes: ConfiguredDefaultMinutes,
    pub configured_heartbeat: ConfiguredHeartbeat,
    pub configured_protected_addresses: ConfiguredProtectedAddresses,
    pub configured_counters: ConfiguredCounters,
    pub configured_request_id_draws: ConfiguredRequestIdDraws,
    pub configured_announcement_tries: ConfiguredAnnouncementTries,
    pub configured_harness_hook: ConfiguredHarnessHook,
    pub configured_context_warning_policies: ConfiguredContextWarningPolicies,
    pub configured_harness_hook_events: ConfiguredHarnessHookEvents,
    pub successor_recovery_text: SuccessorRecoveryText,
    pub configured_ended_turn_retention: ConfiguredEndedTurnRetention,
    pub configured_model_efforts: ConfiguredModelEfforts,
    pub configured_waits: ConfiguredWaits,
    pub configured_ancestry_limit: ConfiguredAncestryLimit,
    pub configured_readiness_lines: ConfiguredReadinessLines,
    pub task_reminder_text: TaskReminderText,
    pub configured_codex_endpoints: ConfiguredCodexEndpoints,
    pub configured_codex_endpoint_selections: ConfiguredCodexEndpointSelections,
    pub configured_default_codex_endpoint: ConfiguredDefaultCodexEndpoint,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct IdempotencyKey(pub alloc::string::String);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct CreditId(pub alloc::string::String);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub enum CreditSelection {
    Next,
    Specific(CreditId),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct ResetRequest {
    pub idempotency_key: IdempotencyKey,
    pub credit_selection: CreditSelection,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub enum ResetOutcome {
    Reset,
    NothingToReset,
    NoCredit,
    AlreadyRedeemed,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub enum HandoverConfigurationRefusal {
    InvalidWarningShareLeft,
    InvalidEveryMinutes,
    InvalidHandoverCount,
    NegativeHandoverCount,
    InvalidPublicationDeadline,
    DuplicatePolicy,
    DuplicateArchive,
    StoreRefused,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub enum ConfigureRefusal {
    ContextWarningConfigurationRefused(ContextWarningConfigurationRefusal),
    HandoverConfigurationRefused(HandoverConfigurationRefusal),
    StoreRefused,
    DuplicateEntry,
    CodexModelsOverlap,
    TopicRefused(flow_ethos::Topic),
    MinutesRefused(signal_flow::MinutesRefusal),
    CountersRefused(CountersRefusal),
    RequestIdDrawsRefused,
    AnnouncementTriesRefused,
    UnknownPermaflowAtAddress(flow_ethos::Address),
    UnknownFeature(flow_ethos::FeatureName),
    UnknownModule(signal_flow::ModuleIdentity),
    CurriculumUnavailable,
    EndedTurnRetentionRefused,
    WaitRefused(WaitName),
    AncestryLimitRefused,
    EffortModelMismatch(flow_ethos::Model),
    UndeclaredModelRange(ConfigureModel),
    UnknownFaculty(flow_ethos::Target),
    NameTaken(flow_ethos::Faculty),
    NameUnregistered(flow_ethos::VariantName),
    NameDiffers(DeclaredNameDiffers),
    VariantFixed(flow_ethos::VariantName),
    UnknownPermaflow(flow_ethos::Faculty),
    ReadinessLinesRefused,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub enum ResetRejection {
    AdapterUnavailable,
    ProtocolRefused,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub enum FlowRegistrationRejection {
    StoreRefused,
    UnknownOrUnclaimedIdentity,
    ConflictingBinding,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct ProcessId(pub i64);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct ProcessUserId(pub i64);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct ProcessStartToken(pub alloc::string::String);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct ProcessIdentity {
    pub process_id: ProcessId,
    pub process_user_id: ProcessUserId,
    pub process_start_token: ProcessStartToken,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct HerdrServerSocketPath(pub alloc::string::String);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct MetaFlowOwnerId(pub signal_flow::FlowId);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct HerdrTabId(pub alloc::string::String);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct WorkingDirectory(pub alloc::string::String);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub enum FlowLifecycle {
    RegisteredUnconfirmed,
    AdoptedActive,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct FlowContainer {
    pub herdr_session_name: signal_flow::HerdrSessionName,
    pub herdr_server_socket_path: HerdrServerSocketPath,
    pub process_identity: ProcessIdentity,
    pub meta_flow_owner_id: MetaFlowOwnerId,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct FlowBinding {
    pub flow_id: signal_flow::FlowId,
    pub aspect: signal_flow::Aspect,
    pub model_name: signal_flow::ModelName,
    pub harness_kind: signal_flow::HarnessKind,
    pub native_session_id: signal_flow::NativeSessionId,
    pub herdr_workspace_id: signal_flow::HerdrWorkspaceId,
    pub herdr_pane_id: signal_flow::HerdrPaneId,
    pub herdr_tab_id: HerdrTabId,
    pub herdr_terminal_id: signal_flow::HerdrTerminalId,
    pub herdr_agent_name: signal_flow::HerdrAgentName,
    pub process_identity: ProcessIdentity,
    pub working_directory: WorkingDirectory,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct MetaBindExisting {
    pub flow_container: FlowContainer,
    pub address: flow_ethos::Address,
    pub flow_binding: FlowBinding,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct BoundFlowBinding {
    pub flow_id: signal_flow::FlowId,
    pub flow_lifecycle: FlowLifecycle,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub enum FlowBindingRefusalReason {
    AmbiguousPane,
    DeadProcess,
    DuplicateFlowId,
    AnatomyMismatch,
    PaneAbsent,
    ProcessMismatch,
    SessionMismatch,
    SessionUnreported,
    SessionUnproven,
    HerdrUnreadable,
    RoleMismatch,
    AddressOwnerLive,
    AddressOwnerUnknown,
    NativeIdentityMismatch,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct RefusedFlowBinding {
    pub flow_id: signal_flow::FlowId,
    pub flow_binding_refusal_reason: FlowBindingRefusalReason,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub enum FlowBindingResult {
    Bound(BoundFlowBinding),
    Refused(RefusedFlowBinding),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct BoundExisting {
    pub flow_container: FlowContainer,
    pub flow_binding_result: FlowBindingResult,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub enum BindExistingRejection {
    ContainerUnavailable,
    ContainerIdentityMismatch,
    StoreRefused,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct OldSeat {
    pub herdr_route: signal_flow::HerdrRoute,
    pub process_option: core::option::Option<signal_flow::Process>,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub enum HarnessResetFailure {
    CloseRefused,
    CloseUnproven,
    ResumeRefused(alloc::string::String),
    BindMismatch,
    Stopped,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub enum HarnessResetPhase {
    Closing,
    Closed,
    Opening,
    Spawning(signal_flow::HerdrPaneBinding),
    Failed(HarnessResetFailure),
    Interrupted(core::option::Option<signal_flow::HerdrPaneBinding>),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct Attempts(pub i64);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct HarnessResetRecord {
    pub flow_id: signal_flow::FlowId,
    pub native_session_id: signal_flow::NativeSessionId,
    pub address: flow_ethos::Address,
    pub old_seat: OldSeat,
    pub harness_reset_phase: HarnessResetPhase,
    pub attempts: Attempts,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct TypingIdempotencyKey(pub alloc::string::String);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct CommandLine(pub alloc::string::String);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct ByteOffset(pub i64);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct Living_Data {
    pub context: flow_ethos::Context,
    pub verbatim: flow_ethos::Verbatim,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub enum Content {
    Waking(alloc::vec::Vec<signal_flow::Reading>),
    Text(alloc::string::String),
    Living(Living_Data),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct Letter {
    pub visible_sender: signal_flow::VisibleSender,
    pub content: Content,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub enum Message {
    HardAbrupt(Letter),
    MiddleAbrupt(Letter),
    Soft(Letter),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct DeliveryRequest {
    pub typing_idempotency_key: TypingIdempotencyKey,
    pub flow_id: signal_flow::FlowId,
    pub message: Message,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub enum InterruptWitness {
    NotRequested,
    Observed,
    Unobserved,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub enum DeliveryGrade {
    Transported,
    Presented,
    Uncertain,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct Delivery {
    pub typing_idempotency_key: TypingIdempotencyKey,
    pub flow_id: signal_flow::FlowId,
    pub interrupt_witness: InterruptWitness,
    pub delivery_grade: DeliveryGrade,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub enum BodyRefusal {
    EmptyBody,
    HarnessCommand(CommandLine),
    ControlCharacter(ByteOffset),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub enum DeliveryRejection {
    UnknownFlow,
    FlowStopped,
    RouteUnavailable,
    RecipientWorking,
    RecipientBlocked,
    ComposerOccupied,
    BodyRefused(BodyRefusal),
    NotDelivered,
    PersistenceRefused,
    FlowRetired,
    FlowExited,
    PastThreshold,
    Superseded(signal_flow::FlowId),
    Unconfirmed,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub enum HarnessCommandKind {
    Compact,
    Interrupt,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct CommandRequest {
    pub flow_id: signal_flow::FlowId,
    pub harness_command_kind: HarnessCommandKind,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub enum CommandGrade {
    Transported,
    Observed,
    Uncertain,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct CommandOutcome {
    pub flow_id: signal_flow::FlowId,
    pub harness_command_kind: HarnessCommandKind,
    pub command_grade: CommandGrade,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct ContextTokens(pub i64);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct RefreshTokens(pub i64);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct ContextBelowThreshold {
    pub context_tokens: ContextTokens,
    pub refresh_tokens: RefreshTokens,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub enum CompactionRefusal {
    BelowThreshold(ContextBelowThreshold),
    Unmeasured,
    NoThreshold,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub enum CommandRejection {
    UnknownFlow,
    FlowStopped,
    RouteUnavailable,
    RecipientBlocked,
    UnsupportedForHarness,
    NotDelivered,
    FlowRetired,
    FlowExited,
    CompactionRefused(CompactionRefusal),
    Superseded(signal_flow::FlowId),
    Unconfirmed,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct StoreFailure(pub alloc::string::String);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct QueueAttemptId(pub alloc::string::String);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub enum Undecided {
    HistoryUnreadable,
    HistoryReplaced,
    PendingInHarness,
    Ambiguous,
    SeatNotResting,
    AbsenceUnprovable,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub enum AbsenceProof {
    HandOverRefused,
    HistoryAbsent,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub enum QueueDeliveryStanding {
    Prepared,
    Uncertain(core::option::Option<Undecided>),
    ReceiptRecorded,
    Absent(AbsenceProof),
    Resolved(QueueResolutionRecord),
    Abandoned(AbandonmentRecord),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct QueueResolutionReason(pub alloc::string::String);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct UnixSeconds(pub i64);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub enum QueueResolutionOutcome {
    Delivered,
    Absent,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct QueueDeliveryResolution {
    pub queue_attempt_id: QueueAttemptId,
    pub queue_resolution_outcome: QueueResolutionOutcome,
    pub queue_resolution_reason: QueueResolutionReason,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct ResolverIdentity {
    pub process_identity: ProcessIdentity,
    pub flow_id_option: core::option::Option<signal_flow::FlowId>,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct QueueResolutionRecord {
    pub queue_resolution_outcome: QueueResolutionOutcome,
    pub resolver_identity: ResolverIdentity,
    pub queue_resolution_reason: QueueResolutionReason,
    pub unix_seconds: UnixSeconds,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub enum ResolveQueueDeliveryRejection {
    UnknownAttempt,
    NotUncertain,
    NotOldest,
    EmptyReason,
    StoreRefused,
    NativeReceiptRequired,
    LegacyUncorrelated,
    AlreadyResolved(QueueResolutionRecord),
    AlreadyDelivered,
    AlreadyRead,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub enum AbandonmentCause {
    Owner(ResolverIdentity),
    FlowRetired(signal_flow::FlowId),
    RequestEnded(flow_ethos::RequestId),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct AbandonmentRecord {
    pub abandonment_cause: AbandonmentCause,
    pub queue_resolution_reason: QueueResolutionReason,
    pub unix_seconds: UnixSeconds,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct QueueDelivery {
    pub queue_attempt_id: QueueAttemptId,
    pub flow_id: signal_flow::FlowId,
    pub native_session_id: signal_flow::NativeSessionId,
    pub harness_kind: signal_flow::HarnessKind,
    pub queue_evidence: QueueEvidence,
    pub queue_delivery_standing: QueueDeliveryStanding,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct QueueRequestId(pub alloc::string::String);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct LegacyArchiveEntry {
    pub queue_request_id: QueueRequestId,
    pub address: flow_ethos::Address,
    pub queue_evidence: QueueEvidence,
    pub queue_attempt_id_vector: alloc::vec::Vec<QueueAttemptId>,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct SendOutcomeId(pub alloc::string::String);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct RequestDigest(pub alloc::string::String);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct QueueEvidence_Legacy_Data {
    pub sent_by: signal_flow::SentBy,
    pub request: signal_flow::Request,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub enum QueueEvidence {
    Logical(flow_ethos::QueueEntry),
    Legacy(QueueEvidence_Legacy_Data),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub enum PriorSendOutcome {
    Queued,
    Delivered,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub enum OrdinarySendOutcome {
    Accepted(signal_flow::SendAcceptance),
    Refused(signal_flow::Refusal),
    PriorAdmission(PriorSendOutcome),
    Sent(signal_flow::SendReceipt),
    Failed(signal_flow::SendFailure),
    Kept(flow_ethos::RequestId),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct SendOutcomeRecord {
    pub send_outcome_id: SendOutcomeId,
    pub process_option: core::option::Option<signal_flow::Process>,
    pub sent_by: signal_flow::SentBy,
    pub address_option: core::option::Option<flow_ethos::Address>,
    pub request_digest: RequestDigest,
    pub ordinary_send_outcome: OrdinarySendOutcome,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct Binding {
    pub flow_node_option: core::option::Option<signal_flow::FlowNode>,
    pub process_option: core::option::Option<signal_flow::Process>,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub enum Attempt {
    Queued(QueueDelivery),
    Launch(signal_flow::LaunchAttempt),
    Reap(signal_flow::ReapPending),
    Handover(signal_flow::HandoverPending),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub enum VisibleAttempt {
    Queued(VisibleQueueDelivery),
    Launch(signal_flow::LaunchAttempt),
    Reap(signal_flow::ReapPending),
    Handover(signal_flow::HandoverPending),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct VisibleMetaflow {
    pub address: flow_ethos::Address,
    pub metaflow_state: flow_ethos::State,
    pub flow_id_vector: alloc::vec::Vec<signal_flow::FlowId>,
    pub visible_native_input_vector: alloc::vec::Vec<signal_flow::VisibleNativeInput>,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct VisibleDelivery {
    pub interrupt_witness: InterruptWitness,
    pub delivery_grade: DeliveryGrade,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct VisibleQueueResolutionRecord {
    pub queue_resolution_outcome: QueueResolutionOutcome,
    pub process_identity: ProcessIdentity,
    pub queue_resolution_reason: QueueResolutionReason,
    pub unix_seconds: UnixSeconds,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub enum VisibleAbandonmentCause {
    Owner(ProcessIdentity),
    FlowRetired,
    RequestEnded(flow_ethos::RequestId),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct VisibleAbandonmentRecord {
    pub visible_abandonment_cause: VisibleAbandonmentCause,
    pub queue_resolution_reason: QueueResolutionReason,
    pub unix_seconds: UnixSeconds,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub enum VisibleQueueDeliveryStanding {
    Prepared,
    Uncertain(core::option::Option<Undecided>),
    ReceiptRecorded,
    Absent(AbsenceProof),
    Resolved(VisibleQueueResolutionRecord),
    Abandoned(VisibleAbandonmentRecord),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct VisibleQueueEvidence_Legacy_Data {
    pub visible_sender: signal_flow::VisibleSender,
    pub visible_request: signal_flow::VisibleRequest,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub enum VisibleQueueEvidence {
    Logical(signal_flow::VisibleNativeInput),
    Legacy(VisibleQueueEvidence_Legacy_Data),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct VisibleQueueDelivery {
    pub native_session_id: signal_flow::NativeSessionId,
    pub harness_kind: signal_flow::HarnessKind,
    pub visible_queue_evidence: VisibleQueueEvidence,
    pub visible_queue_delivery_standing: VisibleQueueDeliveryStanding,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct VisibleQueueDeliveryResolution {
    pub queue_resolution_outcome: QueueResolutionOutcome,
    pub queue_resolution_reason: QueueResolutionReason,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub enum VisibleResolveQueueDeliveryRejected {
    UnknownAttempt,
    NotUncertain,
    NotOldest,
    EmptyReason,
    StoreRefused,
    NativeReceiptRequired,
    LegacyUncorrelated,
    AlreadyResolved(VisibleQueueResolutionRecord),
    AlreadyDelivered,
    AlreadyRead,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub enum VisibleOrdinarySendOutcome {
    Accepted(signal_flow::VisibleSendAcceptance),
    Refused(signal_flow::VisibleRefusal),
    PriorAdmission(PriorSendOutcome),
    Sent(signal_flow::VisibleSendReceipt),
    Failed(signal_flow::VisibleSendFailure),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct VisibleSendOutcomeRecord {
    pub process_option: core::option::Option<signal_flow::Process>,
    pub sent_by: signal_flow::SentBy,
    pub address_option: core::option::Option<flow_ethos::Address>,
    pub request_digest: RequestDigest,
    pub visible_ordinary_send_outcome: VisibleOrdinarySendOutcome,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct VisibleLegacyArchiveEntry {
    pub address: flow_ethos::Address,
    pub visible_queue_evidence: VisibleQueueEvidence,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct DebugSnapshot {
    pub address: flow_ethos::Address,
    pub flow_id_vector: alloc::vec::Vec<signal_flow::FlowId>,
    pub delivery_id_vector: alloc::vec::Vec<flow_ethos::DeliveryId>,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub enum Rebinding {
    Pane(signal_flow::HerdrPaneId),
    Flow(signal_flow::FlowId),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct Rebind_Data {
    pub address: flow_ethos::Address,
    pub rebinding: Rebinding,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct Withdraw_Data {
    pub address: flow_ethos::Address,
    pub delivery_id: flow_ethos::DeliveryId,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct SetState_Data {
    pub flow_id: signal_flow::FlowId,
    pub state: State,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct AbandonQueueDelivery_Data {
    pub queue_attempt_id: QueueAttemptId,
    pub queue_resolution_reason: QueueResolutionReason,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct ForceAssign_Data {
    pub address: flow_ethos::Address,
    pub seat_pane: signal_flow::SeatPane,
    pub native_session_id: signal_flow::NativeSessionId,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct Register_Data {
    pub address: flow_ethos::Address,
    pub session: Session,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct RegisterVisitor_Data {
    pub address: flow_ethos::Address,
    pub session: Session,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct Readdress_Data {
    pub target: flow_ethos::Target,
    pub address: flow_ethos::Address,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub enum Input {
    Configuration,
    InspectModelEffort(flow_ethos::Model),
    Configure(ConfigurationChange),
    ConsumeReset(ResetRequest),
    InspectConsumeResetEndpoint,
    RegisterFlow(signal_flow::FlowNode),
    MetaBindExisting(MetaBindExisting),
    HarnessReset(flow_ethos::Faculty),
    TypeMessage(DeliveryRequest),
    Vet(DeliveryRequest),
    Command(CommandRequest),
    ResolvePeer(ProcessIdentity),
    ReadEvents(signal_flow::FlowId),
    ReadQueueDeliveries(flow_ethos::Address),
    ReadSendOutcomes,
    ObserveLegacyArchive,
    Debug(flow_ethos::Address),
    ResolveQueueDelivery(QueueDeliveryResolution),
    Inspect(flow_ethos::Address),
    DebugDelivery(flow_ethos::RequestId),
    Rebind(Rebind_Data),
    Withdraw(Withdraw_Data),
    ObserveConfiguration,
    Remove(Removal),
    SetState(SetState_Data),
    CrystallizeNow(signal_flow::FlowId),
    Renew(flow_ethos::Address),
    Close(signal_flow::FlowId),
    DeliverAtAddress(flow_ethos::Address),
    Unlock(flow_ethos::Address),
    Forget(signal_flow::FlowId),
    Hold,
    Resume,
    HoldPermaflow(flow_ethos::Address),
    ReleasePermaflow(flow_ethos::Address),
    AbandonQueueDelivery(AbandonQueueDelivery_Data),
    ReleaseParkedLaunches(ParkedLaunchRelease),
    ForceAssign(ForceAssign_Data),
    ConfigureSocketLink(SocketLinkChange),
    SocketLinkConfiguration,
    Register(Register_Data),
    ExportDatabase(Path),
    Faculties,
    Harnesses,
    PermaflowDefinitions,
    Deliver(flow_ethos::Faculty),
    AdmitCallerOnly(CallerOnlyIdentity),
    RemoveCallerOnly(signal_flow::FlowId),
    RegisterVisitor(RegisterVisitor_Data),
    Readdress(Readdress_Data),
    InspectMissingHandover(flow_ethos::Address),
    SettleMissingHandover(MissingHandover),
    SettleRetiredClaudeStart(RetiredClaudeStart),
    Seal(SocketPath),
    Unseal,
    Take(MatrixPath),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct EventsRead_Data {
    pub flow_id: signal_flow::FlowId,
    pub harness_event_metadata_vector: alloc::vec::Vec<HarnessEventMetadata>,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct QueueDeliveriesRead_Data {
    pub address: flow_ethos::Address,
    pub visible_queue_delivery_vector: alloc::vec::Vec<VisibleQueueDelivery>,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct QueueDeliveryResolved_Data {
    pub address: flow_ethos::Address,
    pub visible_queue_delivery_resolution: VisibleQueueDeliveryResolution,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct Inspected_Data {
    pub visible_metaflow: VisibleMetaflow,
    pub binding: Binding,
    pub lock_vector: alloc::vec::Vec<flow_ethos::Lock>,
    pub visible_attempt_vector: alloc::vec::Vec<VisibleAttempt>,
    pub harness_reset_record_option: core::option::Option<HarnessResetRecord>,
    pub permaflow_hold: PermaflowHold,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct Receipt(pub core::option::Option<signal_flow::NativeReceipt>);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct ReadBy(pub core::option::Option<flow_ethos::DeliveryId>);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct DeliveryDebugged_Data {
    pub delivery_snapshot: signal_flow::DeliverySnapshot,
    pub receipt: Receipt,
    pub read_by: ReadBy,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct StateSet_Data {
    pub flow_id: signal_flow::FlowId,
    pub state: State,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct QueueDeliveryAbandoned_Data {
    pub address: flow_ethos::Address,
    pub abandonment_record: AbandonmentRecord,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct Displaced(pub core::option::Option<signal_flow::FlowId>);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct Vacated(pub alloc::vec::Vec<flow_ethos::Address>);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct ForceAssigned_Data {
    pub flow_id: signal_flow::FlowId,
    pub displaced: Displaced,
    pub vacated: Vacated,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct DatabaseExported_Data {
    pub destination: Destination,
    pub snapshot: Snapshot,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub enum Refused_Data {
    UnknownFlow(signal_flow::FlowId),
    UnknownAddress(flow_ethos::Address),
    Harnessed(signal_flow::FlowId),
    Unharnessed(signal_flow::FlowId),
    HarnessResetting(signal_flow::FlowId),
    CapsuleRefused(signal_flow::FlowId),
    Unrenewed(signal_flow::RefreshRejection),
    StoreRefused(StoreFailure),
    PermaflowHeld(flow_ethos::Address),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub enum ReadEventsRejected_Data {
    UnknownFlow,
    StoreRefused,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub enum ReadQueueDeliveriesRejected_Data {
    UnknownAddress,
    StoreRefused,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub enum RebindRejected_Data {
    UnknownAddress,
    PaneAbsent,
    FlowUnknown,
    NotAwake,
    HerdrUnavailable,
    FlowTaken(flow_ethos::Address),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub enum DebugDeliveryRejected_Data {
    UnknownRequest,
    StoreRefused,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub enum WithdrawRejected_Data {
    UnknownAddress,
    NotQueued,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub enum AbandonQueueDeliveryRejected_Data {
    UnknownAttempt,
    AlreadyFinished,
    EmptyReason,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct ParkedLaunchReleaseRejected_Data {
    pub address: flow_ethos::Address,
    pub launch_request_id_vector: alloc::vec::Vec<signal_flow::LaunchRequestId>,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub enum ForceAssignRejected_Data {
    UnknownAddress,
    PaneAbsent,
    HerdrUnavailable,
    ModelUnconfigured,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub enum SocketLinkRefused_Data {
    NotAbsolute(Path),
    MissingDirectory,
    StoreRefused(StoreFailure),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct Readdressed_Data {
    pub faculty: flow_ethos::Faculty,
    pub first_address: flow_ethos::Address,
    pub second_address: flow_ethos::Address,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub enum SwitchRefused_Data {
    NotSealed,
    TakenAlready,
    TakeUncertain,
    LinksUnmoved,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub enum Output {
    Configuration(ConfigurationSnapshot),
    ModelEffortInspected(ModelEffortRange),
    Configured(ConfigurationChange),
    ResetConsumed(ResetOutcome),
    ConsumeResetEndpointInspected(ConsumeResetEndpointSelection),
    FlowRegistered(signal_flow::FlowNode),
    BoundExisting(BoundExisting),
    HarnessResetCompleted(signal_flow::FlowId),
    MessageTyped(VisibleDelivery),
    Vetted,
    Commanded(CommandOutcome),
    PeerResolved(signal_flow::CallerIdentity),
    EventsRead(EventsRead_Data),
    QueueDeliveriesRead(QueueDeliveriesRead_Data),
    SendOutcomesRead(alloc::vec::Vec<VisibleSendOutcomeRecord>),
    LegacyArchiveObserved(alloc::vec::Vec<VisibleLegacyArchiveEntry>),
    Debugged(DebugSnapshot),
    QueueDeliveryResolved(QueueDeliveryResolved_Data),
    Inspected(Inspected_Data),
    DeliveryDebugged(DeliveryDebugged_Data),
    Rebound(flow_ethos::Address),
    Withdrawn,
    Unconfigured,
    Removed(Removal),
    StateSet(StateSet_Data),
    Asked(signal_flow::FlowId),
    Renewed(signal_flow::FlowId),
    Closed(signal_flow::FlowId),
    DeliveredAtAddress(flow_ethos::Address),
    Unlocked(flow_ethos::Address),
    Forgotten(signal_flow::FlowId),
    Held,
    Resumed,
    PermaflowHeld(flow_ethos::Address),
    PermaflowReleased(flow_ethos::Address),
    QueueDeliveryAbandoned(QueueDeliveryAbandoned_Data),
    ParkedLaunchesReleased(ParkedLaunchRelease),
    ForceAssigned(ForceAssigned_Data),
    SocketLinkConfigured(SocketLinkChange),
    SocketLinkConfiguration(SocketLinkSettings),
    Registered(signal_flow::FlowId),
    DatabaseExported(DatabaseExported_Data),
    ConfigureRefused(ConfigureRefusal),
    ResetRejected(ResetRejection),
    FlowRegistrationRejected(FlowRegistrationRejection),
    BindExistingRejected(BindExistingRejection),
    HarnessResetRefused(signal_flow::HarnessResetRefusal),
    OrdinaryRefused(signal_flow::Refusal),
    DeliveryRejected(DeliveryRejection),
    CommandRejected(CommandRejection),
    PeerResolutionRejected(signal_flow::CallerResolutionRejection),
    Refused(Refused_Data),
    ReadEventsRejected(ReadEventsRejected_Data),
    ReadQueueDeliveriesRejected(ReadQueueDeliveriesRejected_Data),
    ReadSendOutcomesRejected,
    ObserveLegacyArchiveRejected(StoreFailure),
    ResolveQueueDeliveryRejected(VisibleResolveQueueDeliveryRejected),
    InspectRejected,
    RebindRejected(RebindRejected_Data),
    DebugDeliveryRejected(DebugDeliveryRejected_Data),
    WithdrawRejected(WithdrawRejected_Data),
    HarnessResetQueued(signal_flow::FlowId),
    AbandonQueueDeliveryRejected(AbandonQueueDeliveryRejected_Data),
    ParkedLaunchReleaseRejected(ParkedLaunchReleaseRejected_Data),
    ForceAssignRejected(ForceAssignRejected_Data),
    SocketLinkRefused(SocketLinkRefused_Data),
    FacultyDirectory(FacultyDirectory),
    HarnessDeclarations(HarnessDeclarations),
    PermaflowDefinitions(alloc::vec::Vec<Permaflow>),
    Delivered(flow_ethos::Faculty),
    DeliveryFacultyUnknown(flow_ethos::Faculty),
    CallerOnlyAdmitted(CallerOnlyIdentity),
    CallerOnlyRemoved(signal_flow::FlowId),
    CallerOnlyRejected(CallerOnlyRejection),
    DatabaseExportRefused(StoreFailure),
    VisitorRegistered(signal_flow::FlowId),
    Readdressed(Readdressed_Data),
    ReaddressRefused(ReaddressRefusal),
    MissingHandoverInspected(MissingHandover),
    MissingHandoverSettled(MissingHandover),
    MissingHandoverRefused(MissingHandoverRefusal),
    ForgetHandoverOwner(signal_flow::FlowId),
    RetiredClaudeStartSettled(RetiredClaudeStart),
    RetiredClaudeStartRefused(RetiredClaudeStartRefusal),
    Sealed(MatrixPath),
    Unsealed,
    Taken,
    Moved(SocketPath),
    SwitchRefused(SwitchRefused_Data),
}
#[rustfmt::skip]
#[allow(clippy::result_large_err, clippy::ptr_arg, clippy::borrowed_box)]
pub trait Answering {
    fn configuration(&self) -> core::result::Result<ConfigurationSnapshot, Output>;
    fn inspect_model_effort(
        &self,
        model: &flow_ethos::Model,
    ) -> core::result::Result<ModelEffortRange, Output>;
    fn configure(
        &self,
        configuration_change: &ConfigurationChange,
    ) -> core::result::Result<ConfigurationChange, Output>;
    fn consume_reset(
        &self,
        reset_request: &ResetRequest,
    ) -> core::result::Result<ResetOutcome, Output>;
    fn inspect_consume_reset_endpoint(
        &self,
    ) -> core::result::Result<ConsumeResetEndpointSelection, Output>;
    fn register_flow(
        &self,
        flow_node: &signal_flow::FlowNode,
    ) -> core::result::Result<signal_flow::FlowNode, Output>;
    fn meta_bind_existing(
        &self,
        meta_bind_existing: &MetaBindExisting,
    ) -> core::result::Result<BoundExisting, Output>;
    fn harness_reset(
        &self,
        faculty: &flow_ethos::Faculty,
    ) -> core::result::Result<signal_flow::FlowId, Output>;
    fn type_message(
        &self,
        delivery_request: &DeliveryRequest,
    ) -> core::result::Result<VisibleDelivery, Output>;
    fn vet(
        &self,
        delivery_request: &DeliveryRequest,
    ) -> core::result::Result<(), Output>;
    fn command(
        &self,
        command_request: &CommandRequest,
    ) -> core::result::Result<CommandOutcome, Output>;
    fn resolve_peer(
        &self,
        process_identity: &ProcessIdentity,
    ) -> core::result::Result<signal_flow::CallerIdentity, Output>;
    fn read_events(
        &self,
        flow_id: &signal_flow::FlowId,
    ) -> core::result::Result<EventsRead_Data, Output>;
    fn read_queue_deliveries(
        &self,
        address: &flow_ethos::Address,
    ) -> core::result::Result<QueueDeliveriesRead_Data, Output>;
    fn read_send_outcomes(
        &self,
    ) -> core::result::Result<alloc::vec::Vec<VisibleSendOutcomeRecord>, Output>;
    fn observe_legacy_archive(
        &self,
    ) -> core::result::Result<alloc::vec::Vec<VisibleLegacyArchiveEntry>, Output>;
    fn debug(
        &self,
        address: &flow_ethos::Address,
    ) -> core::result::Result<DebugSnapshot, Output>;
    fn resolve_queue_delivery(
        &self,
        queue_delivery_resolution: &QueueDeliveryResolution,
    ) -> core::result::Result<QueueDeliveryResolved_Data, Output>;
    fn inspect(
        &self,
        address: &flow_ethos::Address,
    ) -> core::result::Result<Inspected_Data, Output>;
    fn debug_delivery(
        &self,
        request_id: &flow_ethos::RequestId,
    ) -> core::result::Result<DeliveryDebugged_Data, Output>;
    fn rebind(
        &self,
        rebind: &Rebind_Data,
    ) -> core::result::Result<flow_ethos::Address, Output>;
    fn withdraw(&self, withdraw: &Withdraw_Data) -> core::result::Result<(), Output>;
    fn observe_configuration(&self) -> core::result::Result<(), Output>;
    fn remove(&self, removal: &Removal) -> core::result::Result<Removal, Output>;
    fn set_state(
        &self,
        set_state: &SetState_Data,
    ) -> core::result::Result<StateSet_Data, Output>;
    fn crystallize_now(
        &self,
        flow_id: &signal_flow::FlowId,
    ) -> core::result::Result<signal_flow::FlowId, Output>;
    fn renew(
        &self,
        address: &flow_ethos::Address,
    ) -> core::result::Result<signal_flow::FlowId, Output>;
    fn close(
        &self,
        flow_id: &signal_flow::FlowId,
    ) -> core::result::Result<signal_flow::FlowId, Output>;
    fn deliver_at_address(
        &self,
        address: &flow_ethos::Address,
    ) -> core::result::Result<flow_ethos::Address, Output>;
    fn unlock(
        &self,
        address: &flow_ethos::Address,
    ) -> core::result::Result<flow_ethos::Address, Output>;
    fn forget(
        &self,
        flow_id: &signal_flow::FlowId,
    ) -> core::result::Result<signal_flow::FlowId, Output>;
    fn hold(&self) -> core::result::Result<(), Output>;
    fn resume(&self) -> core::result::Result<(), Output>;
    fn hold_permaflow(
        &self,
        address: &flow_ethos::Address,
    ) -> core::result::Result<flow_ethos::Address, Output>;
    fn release_permaflow(
        &self,
        address: &flow_ethos::Address,
    ) -> core::result::Result<flow_ethos::Address, Output>;
    fn abandon_queue_delivery(
        &self,
        abandon_queue_delivery: &AbandonQueueDelivery_Data,
    ) -> core::result::Result<QueueDeliveryAbandoned_Data, Output>;
    fn release_parked_launches(
        &self,
        parked_launch_release: &ParkedLaunchRelease,
    ) -> core::result::Result<ParkedLaunchRelease, Output>;
    fn force_assign(
        &self,
        force_assign: &ForceAssign_Data,
    ) -> core::result::Result<ForceAssigned_Data, Output>;
    fn configure_socket_link(
        &self,
        socket_link_change: &SocketLinkChange,
    ) -> core::result::Result<SocketLinkChange, Output>;
    fn socket_link_configuration(
        &self,
    ) -> core::result::Result<SocketLinkSettings, Output>;
    fn register(
        &self,
        register: &Register_Data,
    ) -> core::result::Result<signal_flow::FlowId, Output>;
    fn export_database(
        &self,
        path: &Path,
    ) -> core::result::Result<DatabaseExported_Data, Output>;
    fn faculties(&self) -> core::result::Result<ConfigureRefusal, Output>;
    fn harnesses(&self) -> core::result::Result<ResetRejection, Output>;
    fn permaflow_definitions(
        &self,
    ) -> core::result::Result<FlowRegistrationRejection, Output>;
    fn deliver(
        &self,
        faculty: &flow_ethos::Faculty,
    ) -> core::result::Result<BindExistingRejection, Output>;
    fn admit_caller_only(
        &self,
        caller_only_identity: &CallerOnlyIdentity,
    ) -> core::result::Result<signal_flow::HarnessResetRefusal, Output>;
    fn remove_caller_only(
        &self,
        flow_id: &signal_flow::FlowId,
    ) -> core::result::Result<signal_flow::Refusal, Output>;
    fn register_visitor(
        &self,
        register_visitor: &RegisterVisitor_Data,
    ) -> core::result::Result<DeliveryRejection, Output>;
    fn readdress(
        &self,
        readdress: &Readdress_Data,
    ) -> core::result::Result<CommandRejection, Output>;
    fn inspect_missing_handover(
        &self,
        address: &flow_ethos::Address,
    ) -> core::result::Result<signal_flow::CallerResolutionRejection, Output>;
    fn settle_missing_handover(
        &self,
        missing_handover: &MissingHandover,
    ) -> core::result::Result<Refused_Data, Output>;
    fn settle_retired_claude_start(
        &self,
        retired_claude_start: &RetiredClaudeStart,
    ) -> core::result::Result<ReadEventsRejected_Data, Output>;
    fn seal(
        &self,
        socket_path: &SocketPath,
    ) -> core::result::Result<ReadQueueDeliveriesRejected_Data, Output>;
    fn unseal(&self) -> core::result::Result<(), Output>;
    fn take(
        &self,
        matrix_path: &MatrixPath,
    ) -> core::result::Result<StoreFailure, Output>;
}
#[rustfmt::skip]
pub trait Answerable {
    type Answer;
    fn answer<Nexus: Answering>(&self, nexus: &Nexus) -> Self::Answer;
}
#[rustfmt::skip]
impl Answerable for Input {
    type Answer = Output;
    fn answer<Nexus: Answering>(&self, nexus: &Nexus) -> Output {
        match self {
            Input::Configuration => {
                nexus
                    .configuration()
                    .map_or_else(|refusal| refusal, Output::Configuration)
            }
            Input::InspectModelEffort(carried) => {
                nexus
                    .inspect_model_effort(carried)
                    .map_or_else(|refusal| refusal, Output::ModelEffortInspected)
            }
            Input::Configure(carried) => {
                nexus
                    .configure(carried)
                    .map_or_else(|refusal| refusal, Output::Configured)
            }
            Input::ConsumeReset(carried) => {
                nexus
                    .consume_reset(carried)
                    .map_or_else(|refusal| refusal, Output::ResetConsumed)
            }
            Input::InspectConsumeResetEndpoint => {
                nexus
                    .inspect_consume_reset_endpoint()
                    .map_or_else(
                        |refusal| refusal,
                        Output::ConsumeResetEndpointInspected,
                    )
            }
            Input::RegisterFlow(carried) => {
                nexus
                    .register_flow(carried)
                    .map_or_else(|refusal| refusal, Output::FlowRegistered)
            }
            Input::MetaBindExisting(carried) => {
                nexus
                    .meta_bind_existing(carried)
                    .map_or_else(|refusal| refusal, Output::BoundExisting)
            }
            Input::HarnessReset(carried) => {
                nexus
                    .harness_reset(carried)
                    .map_or_else(|refusal| refusal, Output::HarnessResetCompleted)
            }
            Input::TypeMessage(carried) => {
                nexus
                    .type_message(carried)
                    .map_or_else(|refusal| refusal, Output::MessageTyped)
            }
            Input::Vet(carried) => {
                nexus.vet(carried).map_or_else(|refusal| refusal, |()| Output::Vetted)
            }
            Input::Command(carried) => {
                nexus.command(carried).map_or_else(|refusal| refusal, Output::Commanded)
            }
            Input::ResolvePeer(carried) => {
                nexus
                    .resolve_peer(carried)
                    .map_or_else(|refusal| refusal, Output::PeerResolved)
            }
            Input::ReadEvents(carried) => {
                nexus
                    .read_events(carried)
                    .map_or_else(|refusal| refusal, Output::EventsRead)
            }
            Input::ReadQueueDeliveries(carried) => {
                nexus
                    .read_queue_deliveries(carried)
                    .map_or_else(|refusal| refusal, Output::QueueDeliveriesRead)
            }
            Input::ReadSendOutcomes => {
                nexus
                    .read_send_outcomes()
                    .map_or_else(|refusal| refusal, Output::SendOutcomesRead)
            }
            Input::ObserveLegacyArchive => {
                nexus
                    .observe_legacy_archive()
                    .map_or_else(|refusal| refusal, Output::LegacyArchiveObserved)
            }
            Input::Debug(carried) => {
                nexus.debug(carried).map_or_else(|refusal| refusal, Output::Debugged)
            }
            Input::ResolveQueueDelivery(carried) => {
                nexus
                    .resolve_queue_delivery(carried)
                    .map_or_else(|refusal| refusal, Output::QueueDeliveryResolved)
            }
            Input::Inspect(carried) => {
                nexus.inspect(carried).map_or_else(|refusal| refusal, Output::Inspected)
            }
            Input::DebugDelivery(carried) => {
                nexus
                    .debug_delivery(carried)
                    .map_or_else(|refusal| refusal, Output::DeliveryDebugged)
            }
            Input::Rebind(carried) => {
                nexus.rebind(carried).map_or_else(|refusal| refusal, Output::Rebound)
            }
            Input::Withdraw(carried) => {
                nexus
                    .withdraw(carried)
                    .map_or_else(|refusal| refusal, |()| Output::Withdrawn)
            }
            Input::ObserveConfiguration => {
                nexus
                    .observe_configuration()
                    .map_or_else(|refusal| refusal, |()| Output::Unconfigured)
            }
            Input::Remove(carried) => {
                nexus.remove(carried).map_or_else(|refusal| refusal, Output::Removed)
            }
            Input::SetState(carried) => {
                nexus.set_state(carried).map_or_else(|refusal| refusal, Output::StateSet)
            }
            Input::CrystallizeNow(carried) => {
                nexus
                    .crystallize_now(carried)
                    .map_or_else(|refusal| refusal, Output::Asked)
            }
            Input::Renew(carried) => {
                nexus.renew(carried).map_or_else(|refusal| refusal, Output::Renewed)
            }
            Input::Close(carried) => {
                nexus.close(carried).map_or_else(|refusal| refusal, Output::Closed)
            }
            Input::DeliverAtAddress(carried) => {
                nexus
                    .deliver_at_address(carried)
                    .map_or_else(|refusal| refusal, Output::DeliveredAtAddress)
            }
            Input::Unlock(carried) => {
                nexus.unlock(carried).map_or_else(|refusal| refusal, Output::Unlocked)
            }
            Input::Forget(carried) => {
                nexus.forget(carried).map_or_else(|refusal| refusal, Output::Forgotten)
            }
            Input::Hold => nexus.hold().map_or_else(|refusal| refusal, |()| Output::Held),
            Input::Resume => {
                nexus.resume().map_or_else(|refusal| refusal, |()| Output::Resumed)
            }
            Input::HoldPermaflow(carried) => {
                nexus
                    .hold_permaflow(carried)
                    .map_or_else(|refusal| refusal, Output::PermaflowHeld)
            }
            Input::ReleasePermaflow(carried) => {
                nexus
                    .release_permaflow(carried)
                    .map_or_else(|refusal| refusal, Output::PermaflowReleased)
            }
            Input::AbandonQueueDelivery(carried) => {
                nexus
                    .abandon_queue_delivery(carried)
                    .map_or_else(|refusal| refusal, Output::QueueDeliveryAbandoned)
            }
            Input::ReleaseParkedLaunches(carried) => {
                nexus
                    .release_parked_launches(carried)
                    .map_or_else(|refusal| refusal, Output::ParkedLaunchesReleased)
            }
            Input::ForceAssign(carried) => {
                nexus
                    .force_assign(carried)
                    .map_or_else(|refusal| refusal, Output::ForceAssigned)
            }
            Input::ConfigureSocketLink(carried) => {
                nexus
                    .configure_socket_link(carried)
                    .map_or_else(|refusal| refusal, Output::SocketLinkConfigured)
            }
            Input::SocketLinkConfiguration => {
                nexus
                    .socket_link_configuration()
                    .map_or_else(|refusal| refusal, Output::SocketLinkConfiguration)
            }
            Input::Register(carried) => {
                nexus
                    .register(carried)
                    .map_or_else(|refusal| refusal, Output::Registered)
            }
            Input::ExportDatabase(carried) => {
                nexus
                    .export_database(carried)
                    .map_or_else(|refusal| refusal, Output::DatabaseExported)
            }
            Input::Faculties => {
                nexus
                    .faculties()
                    .map_or_else(|refusal| refusal, Output::ConfigureRefused)
            }
            Input::Harnesses => {
                nexus.harnesses().map_or_else(|refusal| refusal, Output::ResetRejected)
            }
            Input::PermaflowDefinitions => {
                nexus
                    .permaflow_definitions()
                    .map_or_else(|refusal| refusal, Output::FlowRegistrationRejected)
            }
            Input::Deliver(carried) => {
                nexus
                    .deliver(carried)
                    .map_or_else(|refusal| refusal, Output::BindExistingRejected)
            }
            Input::AdmitCallerOnly(carried) => {
                nexus
                    .admit_caller_only(carried)
                    .map_or_else(|refusal| refusal, Output::HarnessResetRefused)
            }
            Input::RemoveCallerOnly(carried) => {
                nexus
                    .remove_caller_only(carried)
                    .map_or_else(|refusal| refusal, Output::OrdinaryRefused)
            }
            Input::RegisterVisitor(carried) => {
                nexus
                    .register_visitor(carried)
                    .map_or_else(|refusal| refusal, Output::DeliveryRejected)
            }
            Input::Readdress(carried) => {
                nexus
                    .readdress(carried)
                    .map_or_else(|refusal| refusal, Output::CommandRejected)
            }
            Input::InspectMissingHandover(carried) => {
                nexus
                    .inspect_missing_handover(carried)
                    .map_or_else(|refusal| refusal, Output::PeerResolutionRejected)
            }
            Input::SettleMissingHandover(carried) => {
                nexus
                    .settle_missing_handover(carried)
                    .map_or_else(|refusal| refusal, Output::Refused)
            }
            Input::SettleRetiredClaudeStart(carried) => {
                nexus
                    .settle_retired_claude_start(carried)
                    .map_or_else(|refusal| refusal, Output::ReadEventsRejected)
            }
            Input::Seal(carried) => {
                nexus
                    .seal(carried)
                    .map_or_else(|refusal| refusal, Output::ReadQueueDeliveriesRejected)
            }
            Input::Unseal => {
                nexus
                    .unseal()
                    .map_or_else(
                        |refusal| refusal,
                        |()| Output::ReadSendOutcomesRejected,
                    )
            }
            Input::Take(carried) => {
                nexus
                    .take(carried)
                    .map_or_else(|refusal| refusal, Output::ObserveLegacyArchiveRejected)
            }
        }
    }
}
