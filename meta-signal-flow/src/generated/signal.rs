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
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct Session(pub alloc::string::String);
#[cfg(feature = "datom")]
#[rustfmt::skip]
impl datom_codec::Keying for Session {
    fn as_word(&self) -> &str {
        datom_codec::Keying::as_word(&self.0)
    }
    fn from_word(word: &str) -> Self {
        Self(datom_codec::Keying::from_word(word))
    }
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct CallerOnlyIdentity {
    pub flow_id: signal_flow::FlowId,
    pub faculty: flow_ethos::Faculty,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum CallerOnlyRejection {
    Unknown(signal_flow::FlowId),
    LocallyOwned(signal_flow::FlowId),
    InvalidIdentity(CallerOnlyIdentity),
    AlreadyNamed(CallerOnlyIdentity),
    StoreRefused(StoreFailure),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct SocketLinkDirectory(pub alloc::string::String);
#[cfg(feature = "datom")]
#[rustfmt::skip]
impl datom_codec::Keying for SocketLinkDirectory {
    fn as_word(&self) -> &str {
        datom_codec::Keying::as_word(&self.0)
    }
    fn from_word(word: &str) -> Self {
        Self(datom_codec::Keying::from_word(word))
    }
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct OrdinaryMcpExecutable(pub alloc::string::String);
#[cfg(feature = "datom")]
#[rustfmt::skip]
impl datom_codec::Keying for OrdinaryMcpExecutable {
    fn as_word(&self) -> &str {
        datom_codec::Keying::as_word(&self.0)
    }
    fn from_word(word: &str) -> Self {
        Self(datom_codec::Keying::from_word(word))
    }
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum SocketLinkChange {
    Directory(core::option::Option<SocketLinkDirectory>),
    OrdinaryMcp(core::option::Option<OrdinaryMcpExecutable>),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct SocketLinkSettings {
    pub socket_link_directory_option: core::option::Option<SocketLinkDirectory>,
    pub ordinary_mcp_executable_option: core::option::Option<OrdinaryMcpExecutable>,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum State {
    Acting,
    Resting,
    Crystallizing,
    Asleep,
    Down,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum ParkedLaunchDisposition {
    Start,
    Drop,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct ParkedLaunchRelease {
    pub faculty: flow_ethos::Faculty,
    pub parked_launch_disposition: ParkedLaunchDisposition,
    pub launch_request_id_vector: alloc::vec::Vec<signal_flow::LaunchRequestId>,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum PermaflowHold {
    Held,
    Released,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct StopMetadata {
    pub native_session_id_option: core::option::Option<signal_flow::NativeSessionId>,
    pub transcript_path_option: core::option::Option<signal_flow::TranscriptPath>,
    pub background_work: signal_flow::BackgroundWork,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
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
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct NexusRuntimeSettings {
    pub ordinary_socket_path: flow_ethos::OrdinarySocketPath,
    pub meta_socket_path: flow_ethos::MetaSocketPath,
    pub source_root: flow_ethos::SourceRoot,
    pub first_codex_endpoint: flow_ethos::CodexEndpoint,
    pub second_codex_endpoint: flow_ethos::CodexEndpoint,
    pub harness_profile_vector: alloc::vec::Vec<flow_ethos::HarnessProfile>,
    pub meta_faculties: flow_ethos::MetaFaculties,
    pub message_nexus_path_option: core::option::Option<flow_ethos::MessageNexusPath>,
    pub message_nexus_binary_option: core::option::Option<
        flow_ethos::MessageNexusBinary,
    >,
    pub lease: flow_ethos::Lease,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct Native(pub alloc::string::String);
#[cfg(feature = "datom")]
#[rustfmt::skip]
impl datom_codec::Keying for Native {
    fn as_word(&self) -> &str {
        datom_codec::Keying::as_word(&self.0)
    }
    fn from_word(word: &str) -> Self {
        Self(datom_codec::Keying::from_word(word))
    }
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct ConfigureModel {
    pub model: flow_ethos::Model,
    pub native: Native,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct RefreshThreshold(pub i64);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct ConfigureThreshold {
    pub model_name: signal_flow::ModelName,
    pub refresh_threshold: RefreshThreshold,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct WarningShareLeft(pub i64);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct ReminderText(pub alloc::string::String);
#[cfg(feature = "datom")]
#[rustfmt::skip]
impl datom_codec::Keying for ReminderText {
    fn as_word(&self) -> &str {
        datom_codec::Keying::as_word(&self.0)
    }
    fn from_word(word: &str) -> Self {
        Self(datom_codec::Keying::from_word(word))
    }
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct EveryMinutes(pub i64);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct HandoverPolicy {
    pub model_name: signal_flow::ModelName,
    pub warning_share_left: WarningShareLeft,
    pub reminder_text: ReminderText,
    pub every_minutes: EveryMinutes,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct SuccessorRecoveryText(pub alloc::string::String);
#[cfg(feature = "datom")]
#[rustfmt::skip]
impl datom_codec::Keying for SuccessorRecoveryText {
    fn as_word(&self) -> &str {
        datom_codec::Keying::as_word(&self.0)
    }
    fn from_word(word: &str) -> Self {
        Self(datom_codec::Keying::from_word(word))
    }
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct ContextWarningPolicy {
    pub model_name: signal_flow::ModelName,
    pub context_warning_limit: ContextWarningLimit,
    pub context_usage_projection: ContextUsageProjection,
    pub warning_boundary_vector: alloc::vec::Vec<WarningBoundary>,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct ContextWarningLimit {
    pub limit_basis: LimitBasis,
    pub warning_tokens: WarningTokens,
    pub context_boundary_evidence: ContextBoundaryEvidence,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum LimitBasis {
    NativeEffectiveLimit,
    ProvisionalPolicy,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct WarningTokens(pub i64);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum ContextUsageProjection {
    CodexLastTotal,
    ClaudeCompletedInputWithCache,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct HarnessVersion(pub alloc::string::String);
#[cfg(feature = "datom")]
#[rustfmt::skip]
impl datom_codec::Keying for HarnessVersion {
    fn as_word(&self) -> &str {
        datom_codec::Keying::as_word(&self.0)
    }
    fn from_word(word: &str) -> Self {
        Self(datom_codec::Keying::from_word(word))
    }
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct BoundaryIdentity(pub alloc::string::String);
#[cfg(feature = "datom")]
#[rustfmt::skip]
impl datom_codec::Keying for BoundaryIdentity {
    fn as_word(&self) -> &str {
        datom_codec::Keying::as_word(&self.0)
    }
    fn from_word(word: &str) -> Self {
        Self(datom_codec::Keying::from_word(word))
    }
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct CoverageGap(pub alloc::string::String);
#[cfg(feature = "datom")]
#[rustfmt::skip]
impl datom_codec::Keying for CoverageGap {
    fn as_word(&self) -> &str {
        datom_codec::Keying::as_word(&self.0)
    }
    fn from_word(word: &str) -> Self {
        Self(datom_codec::Keying::from_word(word))
    }
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct ContextBoundaryEvidence {
    pub harness_kind: signal_flow::HarnessKind,
    pub harness_version: HarnessVersion,
    pub transcript_path: signal_flow::TranscriptPath,
    pub boundary_identity: BoundaryIdentity,
    pub coverage_gap: CoverageGap,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum WarningStage {
    Emergency,
    Middle,
    Early,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct RemainingPercent(pub i64);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct WarningText(pub alloc::string::String);
#[cfg(feature = "datom")]
#[rustfmt::skip]
impl datom_codec::Keying for WarningText {
    fn as_word(&self) -> &str {
        datom_codec::Keying::as_word(&self.0)
    }
    fn from_word(word: &str) -> Self {
        Self(datom_codec::Keying::from_word(word))
    }
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct WarningBoundary {
    pub warning_stage: WarningStage,
    pub remaining_percent: RemainingPercent,
    pub warning_priority: WarningPriority,
    pub warning_text: WarningText,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum WarningPriority {
    HardAbrupt,
    MiddleAbrupt,
    Soft,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum HarnessHookEvent {
    SessionStart,
    PostToolUse,
    UserPromptSubmit,
    Stop,
    SessionEnd,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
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
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct Repository(pub alloc::string::String);
#[cfg(feature = "datom")]
#[rustfmt::skip]
impl datom_codec::Keying for Repository {
    fn as_word(&self) -> &str {
        datom_codec::Keying::as_word(&self.0)
    }
    fn from_word(word: &str) -> Self {
        Self(datom_codec::Keying::from_word(word))
    }
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct Path(pub alloc::string::String);
#[cfg(feature = "datom")]
#[rustfmt::skip]
impl datom_codec::Keying for Path {
    fn as_word(&self) -> &str {
        datom_codec::Keying::as_word(&self.0)
    }
    fn from_word(word: &str) -> Self {
        Self(datom_codec::Keying::from_word(word))
    }
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct Destination(pub Path);
#[cfg(feature = "datom")]
#[rustfmt::skip]
impl datom_codec::Keying for Destination {
    fn as_word(&self) -> &str {
        datom_codec::Keying::as_word(&self.0)
    }
    fn from_word(word: &str) -> Self {
        Self(datom_codec::Keying::from_word(word))
    }
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Snapshot(pub i64);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum HandoverPoliciesConfiguration {
    Configured(alloc::vec::Vec<HandoverPolicy>),
    Unconfigured,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum HandoverArchiveConfiguration {
    Configured(Path),
    Unconfigured,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum HandoverCountConfiguration {
    Configured(i64),
    Unconfigured,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum HarnessHookConfiguration {
    Configured(Path),
    Unconfigured,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Duration(pub i64);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct CurriculumNexusPath(pub alloc::string::String);
#[cfg(feature = "datom")]
#[rustfmt::skip]
impl datom_codec::Keying for CurriculumNexusPath {
    fn as_word(&self) -> &str {
        datom_codec::Keying::as_word(&self.0)
    }
    fn from_word(word: &str) -> Self {
        Self(datom_codec::Keying::from_word(word))
    }
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct PresentationPrompt(pub alloc::string::String);
#[cfg(feature = "datom")]
#[rustfmt::skip]
impl datom_codec::Keying for PresentationPrompt {
    fn as_word(&self) -> &str {
        datom_codec::Keying::as_word(&self.0)
    }
    fn from_word(word: &str) -> Self {
        Self(datom_codec::Keying::from_word(word))
    }
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct HerdrConfigRoot(pub alloc::string::String);
#[cfg(feature = "datom")]
#[rustfmt::skip]
impl datom_codec::Keying for HerdrConfigRoot {
    fn as_word(&self) -> &str {
        datom_codec::Keying::as_word(&self.0)
    }
    fn from_word(word: &str) -> Self {
        Self(datom_codec::Keying::from_word(word))
    }
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct ConfigureNexus {
    pub source_root: flow_ethos::SourceRoot,
    pub first_codex_endpoint: flow_ethos::CodexEndpoint,
    pub second_codex_endpoint: flow_ethos::CodexEndpoint,
    pub harness_profiles: flow_ethos::HarnessProfiles,
    pub meta_faculties: flow_ethos::MetaFaculties,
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
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct CodexAppServerBinary(pub alloc::string::String);
#[cfg(feature = "datom")]
#[rustfmt::skip]
impl datom_codec::Keying for CodexAppServerBinary {
    fn as_word(&self) -> &str {
        datom_codec::Keying::as_word(&self.0)
    }
    fn from_word(word: &str) -> Self {
        Self(datom_codec::Keying::from_word(word))
    }
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct McpSendServerBinary(pub alloc::string::String);
#[cfg(feature = "datom")]
#[rustfmt::skip]
impl datom_codec::Keying for McpSendServerBinary {
    fn as_word(&self) -> &str {
        datom_codec::Keying::as_word(&self.0)
    }
    fn from_word(word: &str) -> Self {
        Self(datom_codec::Keying::from_word(word))
    }
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct ConfigureSendServer {
    pub codex_app_server_binary: CodexAppServerBinary,
    pub mcp_send_server_binary: McpSendServerBinary,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum Continuity {
    OneShot,
    Maintained,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct Purpose(pub alloc::string::String);
#[cfg(feature = "datom")]
#[rustfmt::skip]
impl datom_codec::Keying for Purpose {
    fn as_word(&self) -> &str {
        datom_codec::Keying::as_word(&self.0)
    }
    fn from_word(word: &str) -> Self {
        Self(datom_codec::Keying::from_word(word))
    }
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct Root(pub alloc::string::String);
#[cfg(feature = "datom")]
#[rustfmt::skip]
impl datom_codec::Keying for Root {
    fn as_word(&self) -> &str {
        datom_codec::Keying::as_word(&self.0)
    }
    fn from_word(word: &str) -> Self {
        Self(datom_codec::Keying::from_word(word))
    }
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct RecordPath(pub alloc::string::String);
#[cfg(feature = "datom")]
#[rustfmt::skip]
impl datom_codec::Keying for RecordPath {
    fn as_word(&self) -> &str {
        datom_codec::Keying::as_word(&self.0)
    }
    fn from_word(word: &str) -> Self {
        Self(datom_codec::Keying::from_word(word))
    }
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Records(pub alloc::vec::Vec<RecordPath>);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum Effort {
    Default,
    Native(alloc::string::String),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct ModelEffort {
    pub model: flow_ethos::Model,
    pub effort: Effort,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum RefreshMode {
    Automatic,
    Manual,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct ConfigureMetaflow {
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
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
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
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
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
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum Element {
    SystemModule(signal_flow::ModuleIdentity),
    PromptModule(signal_flow::ModuleIdentity),
    LeaveOut(signal_flow::LeaveOut),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct HarnessFlagText(pub alloc::string::String);
#[cfg(feature = "datom")]
#[rustfmt::skip]
impl datom_codec::Keying for HarnessFlagText {
    fn as_word(&self) -> &str {
        datom_codec::Keying::as_word(&self.0)
    }
    fn from_word(word: &str) -> Self {
        Self(datom_codec::Keying::from_word(word))
    }
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct ConfigureHarnessFlags {
    pub faculty: flow_ethos::Faculty,
    pub harness_flag_text: HarnessFlagText,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct LogicalDelivery(pub i64);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct QueueAttempt(pub i64);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct SendOutcome(pub i64);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct ConfigureCounters {
    pub logical_delivery: LogicalDelivery,
    pub queue_attempt: QueueAttempt,
    pub send_outcome: SendOutcome,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct DrawBound(pub i64);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct TryBound(pub i64);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct TurnRetentionBound(pub i64);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct AncestorBound(pub i64);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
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
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct StepWait {
    pub wait_name: WaitName,
    pub duration: Duration,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct LineBound(pub i64);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct ResumeBound(pub i64);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct ByteBound(pub i64);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum TrustFileLocation {
    Absolute(Path),
    UnderHome(Path),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum TrustKeySegment {
    Key(alloc::string::String),
    TrustRoot,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct TrustKey(pub alloc::vec::Vec<TrustKeySegment>);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct TrustValue(pub alloc::string::String);
#[cfg(feature = "datom")]
#[rustfmt::skip]
impl datom_codec::Keying for TrustValue {
    fn as_word(&self) -> &str {
        datom_codec::Keying::as_word(&self.0)
    }
    fn from_word(word: &str) -> Self {
        Self(datom_codec::Keying::from_word(word))
    }
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum TrustRootRule {
    LaunchDirectory,
    RepositoryMainCheckout,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct WorkspaceTrust {
    pub harness_kind: signal_flow::HarnessKind,
    pub trust_file_location: TrustFileLocation,
    pub trust_key: TrustKey,
    pub trust_value: TrustValue,
    pub trust_root_rule: TrustRootRule,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum WorkspaceTrustDeclarationFault {
    FileNotPlaced,
    TrustRootNotOnce,
    ValueNotJson,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct McpServerName(pub alloc::string::String);
#[cfg(feature = "datom")]
#[rustfmt::skip]
impl datom_codec::Keying for McpServerName {
    fn as_word(&self) -> &str {
        datom_codec::Keying::as_word(&self.0)
    }
    fn from_word(word: &str) -> Self {
        Self(datom_codec::Keying::from_word(word))
    }
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct McpServerCommand(pub alloc::string::String);
#[cfg(feature = "datom")]
#[rustfmt::skip]
impl datom_codec::Keying for McpServerCommand {
    fn as_word(&self) -> &str {
        datom_codec::Keying::as_word(&self.0)
    }
    fn from_word(word: &str) -> Self {
        Self(datom_codec::Keying::from_word(word))
    }
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct McpServerArguments(pub alloc::vec::Vec<alloc::string::String>);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct McpServerEnvironment(pub alloc::vec::Vec<alloc::string::String>);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct McpServer {
    pub mcp_server_name: McpServerName,
    pub mcp_server_command: McpServerCommand,
    pub mcp_server_arguments: McpServerArguments,
    pub mcp_server_environment: McpServerEnvironment,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum McpServerFault {
    CommandNotAbsolute,
    NameIsFlows,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum FlowMcpServerNameFault {
    Empty,
    HeldByFurtherServer,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct HeartbeatPeriodSeconds(pub i64);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct HeartbeatRecipients(pub alloc::vec::Vec<flow_ethos::Faculty>);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct HeartbeatConfig {
    pub heartbeat_period_seconds: HeartbeatPeriodSeconds,
    pub heartbeat_recipients: HeartbeatRecipients,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum CountersRefusal {
    NotEmpty,
    Lowered(ConfigureCounters),
    NotRunning,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Rename_Data {
    pub first_faculty: flow_ethos::Faculty,
    pub second_faculty: flow_ethos::Faculty,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct NextModel_Data {
    pub faculty: flow_ethos::Faculty,
    pub model: flow_ethos::Model,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct NextCodexServer_Data {
    pub faculty: flow_ethos::Faculty,
    pub codex_server_option: core::option::Option<flow_ethos::CodexServer>,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Amend_Data {
    pub faculty: flow_ethos::Faculty,
    pub change: Change,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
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
    Investigation(flow_ethos::Faculty),
    Heartbeat(core::option::Option<HeartbeatConfig>),
    ProtectedFaculties(alloc::vec::Vec<flow_ethos::Faculty>),
    PresentationFaculties(alloc::vec::Vec<flow_ethos::Faculty>),
    Counters(ConfigureCounters),
    RequestIdDraws(DrawBound),
    AnnouncementTries(TryBound),
    HarnessHook(Path),
    ContextWarningPolicy(ContextWarningPolicy),
    HarnessHookEvents(alloc::vec::Vec<HarnessHookEvent>),
    HarnessProfile(flow_ethos::HarnessProfile),
    Refresh(ConfigureThreshold),
    SuccessorRecoveryText(SuccessorRecoveryText),
    EndedTurnRetention(TurnRetentionBound),
    Wait(StepWait),
    AncestryLimit(AncestorBound),
    Rename(Rename_Data),
    NextModel(NextModel_Data),
    NextCodexServer(NextCodexServer_Data),
    DefaultCodexServer(core::option::Option<flow_ethos::CodexServer>),
    Roles(alloc::vec::Vec<flow_ethos::CamelId>),
    Domains(alloc::vec::Vec<flow_ethos::CamelId>),
    Harness(flow_ethos::HarnessFeatures),
    PlainSendPriority(PlainPriority),
    Permaflow(Permaflow),
    Amend(Amend_Data),
    ReadinessLines(LineBound),
    WorkspaceTrust(WorkspaceTrust),
    McpServer(McpServer),
    CodexColdResumes(ResumeBound),
    CodexChildPoll(Duration),
    CodexAppServerTimeout(Duration),
    CurriculumAnswerLimit(ByteBound),
    FlowMcpServerName(McpServerName),
    RememberingDepth(signal_flow::RememberingDepth),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum Removal {
    HarnessProfile(signal_flow::HarnessKind),
    Refresh(signal_flow::ModelName),
    ContextWarning(signal_flow::ModelName),
    Harness(flow_ethos::HarnessName),
    Permaflow(flow_ethos::Faculty),
    WorkspaceTrust(signal_flow::HarnessKind),
    McpServer(McpServerName),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Directory(pub alloc::vec::Vec<flow_ethos::FacultyDirectoryEntry>);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct AddedRoles(pub alloc::vec::Vec<flow_ethos::CamelId>);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct AddedDomains(pub alloc::vec::Vec<flow_ethos::CamelId>);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct DefaultServer(pub core::option::Option<flow_ethos::CodexServer>);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct FacultyDirectory {
    pub directory: Directory,
    pub added_roles: AddedRoles,
    pub added_domains: AddedDomains,
    pub default_server: DefaultServer,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct HarnessDeclarations(pub alloc::vec::Vec<flow_ethos::HarnessFeatures>);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct DeclaredName(pub flow_ethos::Faculty);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct HeldName(pub flow_ethos::Faculty);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct DeclaredNameDiffers {
    pub declared_name: DeclaredName,
    pub held_name: HeldName,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum PlainPriority {
    MiddleAbrupt,
    Soft,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct ConfiguredNexus(pub ConfigureNexus);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct ConfiguredModels(pub alloc::vec::Vec<ConfigureModel>);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct ConfiguredThresholds(pub alloc::vec::Vec<ConfigureThreshold>);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct ConfiguredHandoverPolicies(pub HandoverPoliciesConfiguration);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct ConfiguredHandoverArchive(pub HandoverArchiveConfiguration);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct ConfiguredHandoverCount(pub HandoverCountConfiguration);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct ConfiguredPublicationDeadline(pub Duration);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct ConfiguredSendServers(pub alloc::vec::Vec<ConfigureSendServer>);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct ConfiguredMetaflows(pub alloc::vec::Vec<ConfigureMetaflow>);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct ConfiguredHarnessFlags(pub alloc::vec::Vec<ConfigureHarnessFlags>);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct ConfiguredInvestigation(pub core::option::Option<flow_ethos::Faculty>);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct ConfiguredHeartbeat(pub core::option::Option<HeartbeatConfig>);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct ConfiguredProtectedFaculties(pub alloc::vec::Vec<flow_ethos::Faculty>);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct ConfiguredPresentationFaculties(pub alloc::vec::Vec<flow_ethos::Faculty>);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct ConfiguredCounters(pub ConfigureCounters);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct ConfiguredRequestIdDraws(pub DrawBound);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct ConfiguredAnnouncementTries(pub TryBound);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct ConfiguredHarnessHook(pub HarnessHookConfiguration);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct ConfiguredContextWarningPolicies(pub alloc::vec::Vec<ContextWarningPolicy>);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct ConfiguredHarnessHookEvents(pub alloc::vec::Vec<HarnessHookEvent>);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct ConfiguredEndedTurnRetention(pub TurnRetentionBound);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct ConfiguredModelEfforts(pub alloc::vec::Vec<ModelEffort>);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct ConfiguredWaits(pub alloc::vec::Vec<StepWait>);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct ConfiguredAncestryLimit(pub AncestorBound);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct ConfiguredReadinessLines(pub LineBound);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct ConfiguredWorkspaceTrusts(pub alloc::vec::Vec<WorkspaceTrust>);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct ConfiguredMcpServers(pub alloc::vec::Vec<McpServer>);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct ConfiguredCodexColdResumes(pub ResumeBound);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct ConfiguredCodexChildPoll(pub Duration);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct ConfiguredCodexAppServerTimeout(pub Duration);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct ConfiguredCurriculumAnswerLimit(pub ByteBound);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct ConfiguredFlowMcpServerName(pub McpServerName);
#[cfg(feature = "datom")]
#[rustfmt::skip]
impl datom_codec::Keying for ConfiguredFlowMcpServerName {
    fn as_word(&self) -> &str {
        datom_codec::Keying::as_word(&self.0)
    }
    fn from_word(word: &str) -> Self {
        Self(datom_codec::Keying::from_word(word))
    }
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct ConfiguredRememberingDepth(pub signal_flow::RememberingDepth);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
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
    pub configured_heartbeat: ConfiguredHeartbeat,
    pub configured_protected_faculties: ConfiguredProtectedFaculties,
    pub configured_presentation_faculties: ConfiguredPresentationFaculties,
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
    pub configured_workspace_trusts: ConfiguredWorkspaceTrusts,
    pub configured_mcp_servers: ConfiguredMcpServers,
    pub configured_codex_cold_resumes: ConfiguredCodexColdResumes,
    pub configured_codex_child_poll: ConfiguredCodexChildPoll,
    pub configured_codex_app_server_timeout: ConfiguredCodexAppServerTimeout,
    pub configured_curriculum_answer_limit: ConfiguredCurriculumAnswerLimit,
    pub configured_flow_mcp_server_name: ConfiguredFlowMcpServerName,
    pub configured_remembering_depth: ConfiguredRememberingDepth,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct IdempotencyKey(pub alloc::string::String);
#[cfg(feature = "datom")]
#[rustfmt::skip]
impl datom_codec::Keying for IdempotencyKey {
    fn as_word(&self) -> &str {
        datom_codec::Keying::as_word(&self.0)
    }
    fn from_word(word: &str) -> Self {
        Self(datom_codec::Keying::from_word(word))
    }
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct CreditId(pub alloc::string::String);
#[cfg(feature = "datom")]
#[rustfmt::skip]
impl datom_codec::Keying for CreditId {
    fn as_word(&self) -> &str {
        datom_codec::Keying::as_word(&self.0)
    }
    fn from_word(word: &str) -> Self {
        Self(datom_codec::Keying::from_word(word))
    }
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum CreditSelection {
    Next,
    Specific(CreditId),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct ResetRequest {
    pub idempotency_key: IdempotencyKey,
    pub credit_selection: CreditSelection,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum ResetOutcome {
    Reset,
    NothingToReset,
    NoCredit,
    AlreadyRedeemed,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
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
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum ConfigureRefusal {
    ContextWarningConfigurationRefused(ContextWarningConfigurationRefusal),
    HandoverConfigurationRefused(HandoverConfigurationRefusal),
    StoreRefused,
    DuplicateEntry,
    CodexModelsOverlap,
    CountersRefused(CountersRefusal),
    RequestIdDrawsRefused,
    AnnouncementTriesRefused,
    UnknownFeature(flow_ethos::FeatureName),
    UnknownModule(signal_flow::ModuleIdentity),
    CurriculumUnavailable,
    EndedTurnRetentionRefused,
    WaitRefused(WaitName),
    AncestryLimitRefused,
    UnknownFaculty(flow_ethos::Faculty),
    NameTaken(flow_ethos::Faculty),
    NameUnregistered(flow_ethos::CamelId),
    NameDiffers(DeclaredNameDiffers),
    UnknownPermaflow(flow_ethos::Faculty),
    ReadinessLinesRefused,
    FacultyActing(flow_ethos::Faculty),
    WorkspaceTrustRefused(WorkspaceTrustDeclarationFault),
    McpServerRefused(McpServerFault),
    CodexColdResumesRefused,
    CodexChildPollRefused,
    CodexAppServerTimeoutRefused,
    CurriculumAnswerLimitRefused,
    FlowMcpServerNameRefused(FlowMcpServerNameFault),
    RememberingDepthRefused,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum ResetRejection {
    AdapterUnavailable,
    ProtocolRefused,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum FlowRegistrationRejection {
    StoreRefused,
    UnknownOrUnclaimedIdentity,
    ConflictingBinding,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct ProcessId(pub i64);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct ProcessUserId(pub i64);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct ProcessStartToken(pub alloc::string::String);
#[cfg(feature = "datom")]
#[rustfmt::skip]
impl datom_codec::Keying for ProcessStartToken {
    fn as_word(&self) -> &str {
        datom_codec::Keying::as_word(&self.0)
    }
    fn from_word(word: &str) -> Self {
        Self(datom_codec::Keying::from_word(word))
    }
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct ProcessIdentity {
    pub process_id: ProcessId,
    pub process_user_id: ProcessUserId,
    pub process_start_token: ProcessStartToken,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct HerdrServerSocketPath(pub alloc::string::String);
#[cfg(feature = "datom")]
#[rustfmt::skip]
impl datom_codec::Keying for HerdrServerSocketPath {
    fn as_word(&self) -> &str {
        datom_codec::Keying::as_word(&self.0)
    }
    fn from_word(word: &str) -> Self {
        Self(datom_codec::Keying::from_word(word))
    }
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct MetaFlowOwnerId(pub signal_flow::FlowId);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct HerdrTabId(pub alloc::string::String);
#[cfg(feature = "datom")]
#[rustfmt::skip]
impl datom_codec::Keying for HerdrTabId {
    fn as_word(&self) -> &str {
        datom_codec::Keying::as_word(&self.0)
    }
    fn from_word(word: &str) -> Self {
        Self(datom_codec::Keying::from_word(word))
    }
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct WorkingDirectory(pub alloc::string::String);
#[cfg(feature = "datom")]
#[rustfmt::skip]
impl datom_codec::Keying for WorkingDirectory {
    fn as_word(&self) -> &str {
        datom_codec::Keying::as_word(&self.0)
    }
    fn from_word(word: &str) -> Self {
        Self(datom_codec::Keying::from_word(word))
    }
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum FlowLifecycle {
    RegisteredUnconfirmed,
    AdoptedActive,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct FlowContainer {
    pub herdr_session_name: signal_flow::HerdrSessionName,
    pub herdr_server_socket_path: HerdrServerSocketPath,
    pub process_identity: ProcessIdentity,
    pub meta_flow_owner_id: MetaFlowOwnerId,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct FlowBinding {
    pub flow_id: signal_flow::FlowId,
    pub faculty: flow_ethos::Faculty,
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
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct MetaBindExisting {
    pub flow_container: FlowContainer,
    pub faculty: flow_ethos::Faculty,
    pub flow_binding: FlowBinding,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct BoundFlowBinding {
    pub flow_id: signal_flow::FlowId,
    pub flow_lifecycle: FlowLifecycle,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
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
    FacultyOwnerLive,
    FacultyOwnerUnknown,
    NativeIdentityMismatch,
    UnknownFaculty(flow_ethos::Faculty),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct RefusedFlowBinding {
    pub flow_id: signal_flow::FlowId,
    pub flow_binding_refusal_reason: FlowBindingRefusalReason,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum FlowBindingResult {
    Bound(BoundFlowBinding),
    Refused(RefusedFlowBinding),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct BoundExisting {
    pub flow_container: FlowContainer,
    pub flow_binding_result: FlowBindingResult,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum BindExistingRejection {
    ContainerUnavailable,
    ContainerIdentityMismatch,
    StoreRefused,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct OldSeat {
    pub herdr_route: signal_flow::HerdrRoute,
    pub process_option: core::option::Option<signal_flow::Process>,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum RestartFailure {
    CloseRefused,
    CloseUnproven,
    ResumeRefused(alloc::string::String),
    BindMismatch,
    Stopped,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum RestartPhase {
    Closing,
    Closed,
    Opening,
    Spawning(signal_flow::HerdrPaneBinding),
    Failed(RestartFailure),
    Interrupted(core::option::Option<signal_flow::HerdrPaneBinding>),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Attempts(pub i64);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct RestartRecord {
    pub flow_id: signal_flow::FlowId,
    pub native_session_id: signal_flow::NativeSessionId,
    pub faculty: flow_ethos::Faculty,
    pub old_seat: OldSeat,
    pub restart_phase: RestartPhase,
    pub attempts: Attempts,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct TypingIdempotencyKey(pub alloc::string::String);
#[cfg(feature = "datom")]
#[rustfmt::skip]
impl datom_codec::Keying for TypingIdempotencyKey {
    fn as_word(&self) -> &str {
        datom_codec::Keying::as_word(&self.0)
    }
    fn from_word(word: &str) -> Self {
        Self(datom_codec::Keying::from_word(word))
    }
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct CommandLine(pub alloc::string::String);
#[cfg(feature = "datom")]
#[rustfmt::skip]
impl datom_codec::Keying for CommandLine {
    fn as_word(&self) -> &str {
        datom_codec::Keying::as_word(&self.0)
    }
    fn from_word(word: &str) -> Self {
        Self(datom_codec::Keying::from_word(word))
    }
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct ByteOffset(pub i64);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Living_Data {
    pub context: flow_ethos::Context,
    pub verbatim: flow_ethos::Verbatim,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum Content {
    Waking(alloc::vec::Vec<signal_flow::Reading>),
    Text(alloc::string::String),
    Living(Living_Data),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Letter {
    pub message_sender: flow_ethos::MessageSender,
    pub content: Content,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum Message {
    HardAbrupt(Letter),
    MiddleAbrupt(Letter),
    Soft(Letter),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct DeliveryRequest {
    pub typing_idempotency_key: TypingIdempotencyKey,
    pub flow_id: signal_flow::FlowId,
    pub message: Message,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum InterruptWitness {
    NotRequested,
    Observed,
    Unobserved,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum DeliveryGrade {
    Transported,
    Presented,
    Uncertain,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Delivery {
    pub typing_idempotency_key: TypingIdempotencyKey,
    pub flow_id: signal_flow::FlowId,
    pub interrupt_witness: InterruptWitness,
    pub delivery_grade: DeliveryGrade,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum BodyRefusal {
    EmptyBody,
    HarnessCommand(CommandLine),
    ControlCharacter(ByteOffset),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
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
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum HarnessCommandKind {
    Compact,
    Interrupt,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct CommandRequest {
    pub flow_id: signal_flow::FlowId,
    pub harness_command_kind: HarnessCommandKind,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum CommandGrade {
    Transported,
    Observed,
    Uncertain,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct CommandOutcome {
    pub flow_id: signal_flow::FlowId,
    pub harness_command_kind: HarnessCommandKind,
    pub command_grade: CommandGrade,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct ContextTokens(pub i64);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct RefreshTokens(pub i64);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct ContextBelowThreshold {
    pub context_tokens: ContextTokens,
    pub refresh_tokens: RefreshTokens,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum CompactionRefusal {
    BelowThreshold(ContextBelowThreshold),
    Unmeasured,
    NoThreshold,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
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
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct StoreFailure(pub alloc::string::String);
#[cfg(feature = "datom")]
#[rustfmt::skip]
impl datom_codec::Keying for StoreFailure {
    fn as_word(&self) -> &str {
        datom_codec::Keying::as_word(&self.0)
    }
    fn from_word(word: &str) -> Self {
        Self(datom_codec::Keying::from_word(word))
    }
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct QueueAttemptId(pub alloc::string::String);
#[cfg(feature = "datom")]
#[rustfmt::skip]
impl datom_codec::Keying for QueueAttemptId {
    fn as_word(&self) -> &str {
        datom_codec::Keying::as_word(&self.0)
    }
    fn from_word(word: &str) -> Self {
        Self(datom_codec::Keying::from_word(word))
    }
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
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
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum AbsenceProof {
    HandOverRefused,
    HistoryAbsent,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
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
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct QueueResolutionReason(pub alloc::string::String);
#[cfg(feature = "datom")]
#[rustfmt::skip]
impl datom_codec::Keying for QueueResolutionReason {
    fn as_word(&self) -> &str {
        datom_codec::Keying::as_word(&self.0)
    }
    fn from_word(word: &str) -> Self {
        Self(datom_codec::Keying::from_word(word))
    }
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct UnixSeconds(pub i64);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum QueueResolutionOutcome {
    Delivered,
    Absent,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct QueueDeliveryResolution {
    pub queue_attempt_id: QueueAttemptId,
    pub queue_resolution_outcome: QueueResolutionOutcome,
    pub queue_resolution_reason: QueueResolutionReason,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct ResolverIdentity {
    pub process_identity: ProcessIdentity,
    pub flow_id_option: core::option::Option<signal_flow::FlowId>,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct QueueResolutionRecord {
    pub queue_resolution_outcome: QueueResolutionOutcome,
    pub resolver_identity: ResolverIdentity,
    pub queue_resolution_reason: QueueResolutionReason,
    pub unix_seconds: UnixSeconds,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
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
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum AbandonmentCause {
    Owner(ResolverIdentity),
    FlowRetired(signal_flow::FlowId),
    RequestEnded(flow_ethos::RequestId),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct AbandonmentRecord {
    pub abandonment_cause: AbandonmentCause,
    pub queue_resolution_reason: QueueResolutionReason,
    pub unix_seconds: UnixSeconds,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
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
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct QueueRequestId(pub alloc::string::String);
#[cfg(feature = "datom")]
#[rustfmt::skip]
impl datom_codec::Keying for QueueRequestId {
    fn as_word(&self) -> &str {
        datom_codec::Keying::as_word(&self.0)
    }
    fn from_word(word: &str) -> Self {
        Self(datom_codec::Keying::from_word(word))
    }
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct LegacyArchiveEntry {
    pub queue_request_id: QueueRequestId,
    pub faculty: flow_ethos::Faculty,
    pub queue_evidence: QueueEvidence,
    pub queue_attempt_id_vector: alloc::vec::Vec<QueueAttemptId>,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct SendOutcomeId(pub alloc::string::String);
#[cfg(feature = "datom")]
#[rustfmt::skip]
impl datom_codec::Keying for SendOutcomeId {
    fn as_word(&self) -> &str {
        datom_codec::Keying::as_word(&self.0)
    }
    fn from_word(word: &str) -> Self {
        Self(datom_codec::Keying::from_word(word))
    }
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct RequestDigest(pub alloc::string::String);
#[cfg(feature = "datom")]
#[rustfmt::skip]
impl datom_codec::Keying for RequestDigest {
    fn as_word(&self) -> &str {
        datom_codec::Keying::as_word(&self.0)
    }
    fn from_word(word: &str) -> Self {
        Self(datom_codec::Keying::from_word(word))
    }
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct QueueEvidence_Legacy_Data {
    pub sent_by: signal_flow::SentBy,
    pub request: signal_flow::Request,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum QueueEvidence {
    Logical(flow_ethos::QueueEntry),
    Legacy(QueueEvidence_Legacy_Data),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum PriorSendOutcome {
    Queued,
    Delivered,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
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
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct SendOutcomeRecord {
    pub send_outcome_id: SendOutcomeId,
    pub process_option: core::option::Option<signal_flow::Process>,
    pub sent_by: signal_flow::SentBy,
    pub faculty_option: core::option::Option<flow_ethos::Faculty>,
    pub request_digest: RequestDigest,
    pub ordinary_send_outcome: OrdinarySendOutcome,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Binding {
    pub flow_node_option: core::option::Option<signal_flow::FlowNode>,
    pub process_option: core::option::Option<signal_flow::Process>,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum Attempt {
    Queued(QueueDelivery),
    Launch(signal_flow::LaunchAttempt),
    Reap(signal_flow::ReapPending),
    Handover(signal_flow::HandoverPending),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum VisibleAttempt {
    Queued(VisibleQueueDelivery),
    Launch(signal_flow::LaunchAttempt),
    Reap(signal_flow::ReapPending),
    Handover(signal_flow::HandoverPending),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct VisibleMetaflow {
    pub faculty: flow_ethos::Faculty,
    pub metaflow_state: flow_ethos::State,
    pub flow_id_vector: alloc::vec::Vec<signal_flow::FlowId>,
    pub visible_native_input_vector: alloc::vec::Vec<VisibleNativeInput>,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum VisibleNativeInput {
    HardAbrupt(signal_flow::Reading),
    MiddleAbrupt(signal_flow::Reading),
    Soft(signal_flow::Reading),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct VisibleDelivery {
    pub interrupt_witness: InterruptWitness,
    pub delivery_grade: DeliveryGrade,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct VisibleQueueResolutionRecord {
    pub queue_resolution_outcome: QueueResolutionOutcome,
    pub process_identity: ProcessIdentity,
    pub queue_resolution_reason: QueueResolutionReason,
    pub unix_seconds: UnixSeconds,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum VisibleAbandonmentCause {
    Owner(ProcessIdentity),
    FlowRetired,
    RequestEnded(flow_ethos::RequestId),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct VisibleAbandonmentRecord {
    pub visible_abandonment_cause: VisibleAbandonmentCause,
    pub queue_resolution_reason: QueueResolutionReason,
    pub unix_seconds: UnixSeconds,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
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
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct VisibleQueueEvidence_Legacy_Data {
    pub message_sender: flow_ethos::MessageSender,
    pub visible_request: signal_flow::VisibleRequest,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum VisibleQueueEvidence {
    Logical(VisibleNativeInput),
    Legacy(VisibleQueueEvidence_Legacy_Data),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct VisibleQueueDelivery {
    pub native_session_id: signal_flow::NativeSessionId,
    pub harness_kind: signal_flow::HarnessKind,
    pub visible_queue_evidence: VisibleQueueEvidence,
    pub visible_queue_delivery_standing: VisibleQueueDeliveryStanding,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct VisibleQueueDeliveryResolution {
    pub queue_resolution_outcome: QueueResolutionOutcome,
    pub queue_resolution_reason: QueueResolutionReason,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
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
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum VisibleOrdinarySendOutcome {
    Accepted(signal_flow::VisibleSendAcceptance),
    Refused(signal_flow::VisibleRefusal),
    PriorAdmission(PriorSendOutcome),
    Sent(signal_flow::VisibleSendReceipt),
    Failed(signal_flow::VisibleSendFailure),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct VisibleSendOutcomeRecord {
    pub process_option: core::option::Option<signal_flow::Process>,
    pub sent_by: signal_flow::SentBy,
    pub faculty_option: core::option::Option<flow_ethos::Faculty>,
    pub request_digest: RequestDigest,
    pub visible_ordinary_send_outcome: VisibleOrdinarySendOutcome,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct VisibleLegacyArchiveEntry {
    pub faculty: flow_ethos::Faculty,
    pub visible_queue_evidence: VisibleQueueEvidence,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct DebugSnapshot {
    pub faculty: flow_ethos::Faculty,
    pub flow_id_vector: alloc::vec::Vec<signal_flow::FlowId>,
    pub delivery_id_vector: alloc::vec::Vec<flow_ethos::DeliveryId>,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum Rebinding {
    Pane(signal_flow::HerdrPaneId),
    Flow(signal_flow::FlowId),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Rebind_Data {
    pub faculty: flow_ethos::Faculty,
    pub rebinding: Rebinding,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Withdraw_Data {
    pub faculty: flow_ethos::Faculty,
    pub delivery_id: flow_ethos::DeliveryId,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct SetState_Data {
    pub flow_id: signal_flow::FlowId,
    pub state: State,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct AbandonQueueDelivery_Data {
    pub queue_attempt_id: QueueAttemptId,
    pub queue_resolution_reason: QueueResolutionReason,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct ForceAssign_Data {
    pub faculty: flow_ethos::Faculty,
    pub seat_pane: signal_flow::SeatPane,
    pub native_session_id: signal_flow::NativeSessionId,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Register_Data {
    pub faculty: flow_ethos::Faculty,
    pub session: Session,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct RegisterVisitor_Data {
    pub faculty: flow_ethos::Faculty,
    pub session: Session,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum Input {
    Configuration,
    Configure(ConfigurationChange),
    ConsumeReset(ResetRequest),
    RegisterFlow(signal_flow::FlowNode),
    MetaBindExisting(MetaBindExisting),
    Restart(signal_flow::FlowId),
    TypeMessage(DeliveryRequest),
    Vet(DeliveryRequest),
    Command(CommandRequest),
    ResolvePeer(ProcessIdentity),
    ReadEvents(signal_flow::FlowId),
    ReadQueueDeliveries(flow_ethos::Faculty),
    ReadSendOutcomes,
    ObserveLegacyArchive,
    Debug(flow_ethos::Faculty),
    ResolveQueueDelivery(QueueDeliveryResolution),
    Inspect(flow_ethos::Faculty),
    DebugDelivery(flow_ethos::RequestId),
    Rebind(Rebind_Data),
    Withdraw(Withdraw_Data),
    ObserveConfiguration,
    Remove(Removal),
    SetState(SetState_Data),
    CrystallizeNow(signal_flow::FlowId),
    Renew(flow_ethos::Faculty),
    Close(signal_flow::FlowId),
    Unlock(flow_ethos::Faculty),
    Forget(signal_flow::FlowId),
    Hold,
    Resume,
    HoldPermaflow(flow_ethos::Faculty),
    ReleasePermaflow(flow_ethos::Faculty),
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
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct EventsRead_Data {
    pub flow_id: signal_flow::FlowId,
    pub harness_event_metadata_vector: alloc::vec::Vec<HarnessEventMetadata>,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct QueueDeliveriesRead_Data {
    pub faculty: flow_ethos::Faculty,
    pub visible_queue_delivery_vector: alloc::vec::Vec<VisibleQueueDelivery>,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct QueueDeliveryResolved_Data {
    pub faculty: flow_ethos::Faculty,
    pub visible_queue_delivery_resolution: VisibleQueueDeliveryResolution,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Inspected_Data {
    pub visible_metaflow: VisibleMetaflow,
    pub binding: Binding,
    pub lock_vector: alloc::vec::Vec<flow_ethos::Lock>,
    pub visible_attempt_vector: alloc::vec::Vec<VisibleAttempt>,
    pub restart_record_option: core::option::Option<RestartRecord>,
    pub permaflow_hold: PermaflowHold,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Receipt(pub core::option::Option<signal_flow::NativeReceipt>);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct ReadBy(pub core::option::Option<flow_ethos::DeliveryId>);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct DeliveryDebugged_Data {
    pub delivery_snapshot: signal_flow::DeliverySnapshot,
    pub receipt: Receipt,
    pub read_by: ReadBy,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct StateSet_Data {
    pub flow_id: signal_flow::FlowId,
    pub state: State,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct QueueDeliveryAbandoned_Data {
    pub faculty: flow_ethos::Faculty,
    pub abandonment_record: AbandonmentRecord,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Displaced(pub core::option::Option<signal_flow::FlowId>);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Vacated(pub alloc::vec::Vec<flow_ethos::Faculty>);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct ForceAssigned_Data {
    pub flow_id: signal_flow::FlowId,
    pub displaced: Displaced,
    pub vacated: Vacated,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct DatabaseExported_Data {
    pub destination: Destination,
    pub snapshot: Snapshot,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum Refused_Data {
    UnknownFlow(signal_flow::FlowId),
    UnknownFaculty(flow_ethos::Faculty),
    Harnessed(signal_flow::FlowId),
    Unharnessed(signal_flow::FlowId),
    Restarting(signal_flow::FlowId),
    CapsuleRefused(signal_flow::FlowId),
    Unrenewed(signal_flow::RefreshRejection),
    StoreRefused(StoreFailure),
    PermaflowHeld(flow_ethos::Faculty),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum ReadEventsRejected_Data {
    UnknownFlow,
    StoreRefused,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum ReadQueueDeliveriesRejected_Data {
    UnknownFaculty,
    StoreRefused,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum RebindRejected_Data {
    UnknownFaculty,
    PaneAbsent,
    FlowUnknown,
    NotAwake,
    HerdrUnavailable,
    FlowTaken(flow_ethos::Faculty),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum DebugDeliveryRejected_Data {
    UnknownRequest,
    StoreRefused,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum WithdrawRejected_Data {
    UnknownFaculty,
    NotQueued,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum AbandonQueueDeliveryRejected_Data {
    UnknownAttempt,
    AlreadyFinished,
    EmptyReason,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct ParkedLaunchReleaseRejected_Data {
    pub faculty: flow_ethos::Faculty,
    pub launch_request_id_vector: alloc::vec::Vec<signal_flow::LaunchRequestId>,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum ForceAssignRejected_Data {
    UnknownFaculty,
    PaneAbsent,
    HerdrUnavailable,
    ModelUnconfigured,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum SocketLinkRefused_Data {
    NotAbsolute(Path),
    MissingDirectory,
    StoreRefused(StoreFailure),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum Output {
    Configuration(ConfigurationSnapshot),
    Configured(ConfigurationChange),
    ResetConsumed(ResetOutcome),
    FlowRegistered(signal_flow::FlowNode),
    BoundExisting(BoundExisting),
    Restarted(signal_flow::FlowId),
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
    Rebound(flow_ethos::Faculty),
    Withdrawn,
    Unconfigured,
    Removed(Removal),
    StateSet(StateSet_Data),
    Asked(signal_flow::FlowId),
    Renewed(signal_flow::FlowId),
    Closed(signal_flow::FlowId),
    Unlocked(flow_ethos::Faculty),
    Forgotten(signal_flow::FlowId),
    Held,
    Resumed,
    PermaflowHeld(flow_ethos::Faculty),
    PermaflowReleased(flow_ethos::Faculty),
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
    RestartRefused(signal_flow::RestartRefusal),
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
    RestartQueued(signal_flow::FlowId),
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
}
#[rustfmt::skip]
#[allow(clippy::result_large_err, clippy::ptr_arg, clippy::borrowed_box)]
pub trait Answering {
    fn configuration(&self) -> core::result::Result<ConfigurationSnapshot, Output>;
    fn configure(
        &self,
        configuration_change: &ConfigurationChange,
    ) -> core::result::Result<ConfigurationChange, Output>;
    fn consume_reset(
        &self,
        reset_request: &ResetRequest,
    ) -> core::result::Result<ResetOutcome, Output>;
    fn register_flow(
        &self,
        flow_node: &signal_flow::FlowNode,
    ) -> core::result::Result<signal_flow::FlowNode, Output>;
    fn meta_bind_existing(
        &self,
        meta_bind_existing: &MetaBindExisting,
    ) -> core::result::Result<BoundExisting, Output>;
    fn restart(
        &self,
        flow_id: &signal_flow::FlowId,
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
        faculty: &flow_ethos::Faculty,
    ) -> core::result::Result<QueueDeliveriesRead_Data, Output>;
    fn read_send_outcomes(
        &self,
    ) -> core::result::Result<alloc::vec::Vec<VisibleSendOutcomeRecord>, Output>;
    fn observe_legacy_archive(
        &self,
    ) -> core::result::Result<alloc::vec::Vec<VisibleLegacyArchiveEntry>, Output>;
    fn debug(
        &self,
        faculty: &flow_ethos::Faculty,
    ) -> core::result::Result<DebugSnapshot, Output>;
    fn resolve_queue_delivery(
        &self,
        queue_delivery_resolution: &QueueDeliveryResolution,
    ) -> core::result::Result<QueueDeliveryResolved_Data, Output>;
    fn inspect(
        &self,
        faculty: &flow_ethos::Faculty,
    ) -> core::result::Result<Inspected_Data, Output>;
    fn debug_delivery(
        &self,
        request_id: &flow_ethos::RequestId,
    ) -> core::result::Result<DeliveryDebugged_Data, Output>;
    fn rebind(
        &self,
        rebind: &Rebind_Data,
    ) -> core::result::Result<flow_ethos::Faculty, Output>;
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
        faculty: &flow_ethos::Faculty,
    ) -> core::result::Result<signal_flow::FlowId, Output>;
    fn close(
        &self,
        flow_id: &signal_flow::FlowId,
    ) -> core::result::Result<signal_flow::FlowId, Output>;
    fn unlock(
        &self,
        faculty: &flow_ethos::Faculty,
    ) -> core::result::Result<flow_ethos::Faculty, Output>;
    fn forget(
        &self,
        flow_id: &signal_flow::FlowId,
    ) -> core::result::Result<signal_flow::FlowId, Output>;
    fn hold(&self) -> core::result::Result<(), Output>;
    fn resume(&self) -> core::result::Result<(), Output>;
    fn hold_permaflow(
        &self,
        faculty: &flow_ethos::Faculty,
    ) -> core::result::Result<flow_ethos::Faculty, Output>;
    fn release_permaflow(
        &self,
        faculty: &flow_ethos::Faculty,
    ) -> core::result::Result<flow_ethos::Faculty, Output>;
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
    ) -> core::result::Result<signal_flow::RestartRefusal, Output>;
    fn remove_caller_only(
        &self,
        flow_id: &signal_flow::FlowId,
    ) -> core::result::Result<signal_flow::Refusal, Output>;
    fn register_visitor(
        &self,
        register_visitor: &RegisterVisitor_Data,
    ) -> core::result::Result<DeliveryRejection, Output>;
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
            Input::Restart(carried) => {
                nexus.restart(carried).map_or_else(|refusal| refusal, Output::Restarted)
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
                    .map_or_else(|refusal| refusal, Output::RestartRefused)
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
        }
    }
}
#[rustfmt::skip]
pub const DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
    ::signal::ContractDigest(-7276130183652394231i64),
    &[::signal_flow::DIGEST, ::flow_ethos::DIGEST],
);
#[rustfmt::skip]
impl ::signal::Contracted for Input {
    const CONTRACT_DIGEST: ::signal::ContractDigest = DIGEST;
}
