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
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct RememberedFlows(pub alloc::vec::Vec<signal_flow::FlowId>);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct ContextRequest {
    pub faculty: signal_flow::Faculty,
    pub harness_kind: signal_flow::HarnessKind,
    pub system_modules: signal_flow::SystemModules,
    pub prompt_modules: signal_flow::PromptModules,
    pub remembered_flows: RememberedFlows,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct HarnessedProfile {
    pub launch_profile: signal_flow::LaunchProfile,
    pub harness_kind: signal_flow::HarnessKind,
    pub remembered_flows: RememberedFlows,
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
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct FreshContext {
    pub herdr_session_name: signal_flow::HerdrSessionName,
    pub system_modules: signal_flow::SystemModules,
    pub prompt_modules: signal_flow::PromptModules,
    pub leave_outs_option: core::option::Option<signal_flow::LeaveOuts>,
    pub flow_kind: signal_flow::FlowKind,
    pub tool_set: signal_flow::ToolSet,
    pub purpose: Purpose,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct LaunchedRecord {
    pub flow_id: signal_flow::FlowId,
    pub session_id: signal_flow::SessionId,
    pub origin: signal_flow::Origin,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct ReplacedRecord {
    pub flow_id: signal_flow::FlowId,
    pub launched_record: LaunchedRecord,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum StartupProgress {
    Received(signal_flow::NativeTargetReceipt),
    Waiting(signal_flow::PromptDeliveryIntent),
    PartAnswered(signal_flow::PromptDeliveryIntent),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct SeenParts(pub i64);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct LastPartAnswered(pub bool);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct NativeTurn(pub alloc::string::String);
#[cfg(feature = "datom")]
#[rustfmt::skip]
impl datom_codec::Keying for NativeTurn {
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
pub struct PartTurn(pub alloc::string::String);
#[cfg(feature = "datom")]
#[rustfmt::skip]
impl datom_codec::Keying for PartTurn {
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
pub struct ComposedEffects(pub alloc::vec::Vec<flow_ethos::Effect>);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct StartupReading {
    pub seen_parts: SeenParts,
    pub last_part_answered: LastPartAnswered,
    pub native_turn_option: core::option::Option<NativeTurn>,
    pub part_turn_option: core::option::Option<PartTurn>,
    pub composed_effects: ComposedEffects,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct LeanStart {
    pub harness_kind: signal_flow::HarnessKind,
    pub leave_outs: signal_flow::LeaveOuts,
    pub tool_set: signal_flow::ToolSet,
    pub composed_effects: ComposedEffects,
}
#[rustfmt::skip]
pub trait Textual {
    fn text(&self) -> alloc::string::String;
}
#[rustfmt::skip]
pub trait Profiled {
    fn profile(&self) -> signal_flow::LaunchProfile;
    fn harness_kind(&self) -> signal_flow::HarnessKind;
    fn remembered_flows(&self) -> RememberedFlows;
}
#[rustfmt::skip]
pub trait LeaveOutListing {
    fn leave_outs(&self) -> signal_flow::LeaveOuts;
}
#[rustfmt::skip]
pub trait ContextRequesting {
    fn context_request(&self) -> ContextRequest;
}
#[rustfmt::skip]
pub trait StartupComposing {
    fn composition(&self) -> crate::StartupComposition;
}
#[rustfmt::skip]
pub trait ProvenanceListing {
    fn provenance(&self) -> alloc::vec::Vec<crate::ContextProvenance>;
}
#[rustfmt::skip]
pub trait SegmentListing {
    fn segments(&self) -> alloc::vec::Vec<alloc::string::String>;
}
#[rustfmt::skip]
pub trait PartNumbering {
    fn part_number(&self) -> i64;
    fn part_count(&self) -> i64;
}
#[rustfmt::skip]
pub trait SystemPrompted {
    fn system_prompt(&self) -> signal_flow::SystemPrompt;
}
#[rustfmt::skip]
pub trait JsonRow {
    fn row(&self) -> crate::foreign::Value;
}
#[rustfmt::skip]
pub trait DeliveryIntended {
    fn intent(&self) -> signal_flow::PromptDeliveryIntent;
}
#[rustfmt::skip]
pub trait Progressing {
    fn progress(&self) -> StartupProgress;
}
#[rustfmt::skip]
pub trait OutcomeCarrying {
    fn outcome(&self) -> crate::OperationOutcome;
}
#[rustfmt::skip]
pub trait LaunchedRecording {
    fn launched_record(&self) -> LaunchedRecord;
}
#[rustfmt::skip]
pub trait CallerProcessing {
    fn caller_process(&self) -> core::option::Option<crate::CallerProcess>;
}
#[rustfmt::skip]
pub trait ComposesFlowContext {
    fn compose_flow_context<N: ContextRequesting>(
        &self,
        input: N,
    ) -> core::result::Result<crate::StartupComposition, signal_flow::ContextRefusal>;
}
#[rustfmt::skip]
pub trait OpensCurriculumComposer {
    fn at<N: Textual>(input: N) -> Self
    where
        Self: Sized;
}
#[rustfmt::skip]
pub trait ParsesCurriculumIdentity {
    fn curriculum_identity(
        &self,
    ) -> core::option::Option<crate::foreign::ModuleIdentity>;
}
#[rustfmt::skip]
pub trait RendersCurriculumIdentity {
    fn identity_text(&self) -> alloc::string::String;
    fn matches_binding<N: Textual>(&self, input: N) -> bool;
}
#[rustfmt::skip]
pub trait SelectsStartup {
    fn startup_selection(
        &self,
    ) -> core::result::Result<crate::StartupSelection, signal_flow::ContextRefusal>;
}
#[rustfmt::skip]
pub trait VerifiesContext {
    fn verified<N: ContextRequesting, O: StartupComposing>(
        input_0: N,
        input_1: O,
    ) -> core::result::Result<Self, signal_flow::ContextRefusal>
    where
        Self: Sized;
}
#[rustfmt::skip]
pub trait ReadsVerifiedContext {
    fn faculty(&self) -> signal_flow::Faculty;
    fn system_text(&self) -> alloc::string::String;
    fn user_segments(&self) -> alloc::vec::Vec<alloc::string::String>;
    fn records_text(&self) -> alloc::string::String;
}
#[rustfmt::skip]
pub trait CutsRenderedText {
    fn rendered_segments<N: ProvenanceListing>(
        &self,
        input: N,
    ) -> core::option::Option<alloc::vec::Vec<alloc::string::String>>;
}
#[rustfmt::skip]
pub trait FitsOneMessage {
    fn fits_one_message<N: Textual>(&self, input: N) -> bool;
}
#[rustfmt::skip]
pub trait SplitsStartupMessage {
    fn part_header<N: PartNumbering>(input: N) -> alloc::string::String;
    fn startup_parts<N: SegmentListing, O: Textual>(
        &self,
        input_0: N,
        input_1: O,
    ) -> core::result::Result<
        alloc::vec::Vec<alloc::string::String>,
        signal_flow::ContextRefusal,
    >;
}
#[rustfmt::skip]
pub trait JoinsContextAndBrief {
    fn joined_with<N: Textual>(
        &self,
        input: N,
    ) -> alloc::vec::Vec<alloc::string::String>;
}
#[rustfmt::skip]
pub trait RendersBrief {
    fn brief(&self) -> alloc::string::String;
}
#[rustfmt::skip]
pub trait ResolvesLeaveOuts {
    fn effective_leave_outs<N: LeaveOutListing>(
        &self,
        input: N,
    ) -> core::result::Result<signal_flow::LeaveOuts, crate::CompositionError>;
}
#[rustfmt::skip]
pub trait ComposesVerifiedContext {
    fn verified_context<N: Profiled>(
        &self,
        input: N,
    ) -> core::result::Result<crate::VerifiedContext, crate::CompositionError>;
    fn launch_system_prompt<N: Profiled, O: ReadsVerifiedContext, P: SegmentListing>(
        &self,
        input_0: N,
        input_1: O,
        input_2: P,
    ) -> core::result::Result<signal_flow::SystemPrompt, crate::CompositionError>;
}
#[rustfmt::skip]
pub trait AssemblesComposedLaunch {
    fn assembled<
        N: Profiled,
        O: SystemPrompted,
        P: Textual,
        Q: SegmentListing,
        R: LeaveOutListing,
    >(
        input_0: N,
        input_1: O,
        input_2: P,
        input_3: Q,
        input_4: R,
    ) -> signal_flow::ComposedLaunch;
}
#[rustfmt::skip]
pub trait ComposesLaunch {
    fn compose<N: Profiled, O: LeaveOutListing>(
        &self,
        input_0: N,
        input_1: O,
    ) -> core::result::Result<signal_flow::ComposedLaunch, crate::CompositionError>;
}
#[rustfmt::skip]
pub trait CarriesFlowId {
    fn carrying_flow_id<N: Textual>(&self, input: N) -> signal_flow::ComposedLaunch;
}
#[rustfmt::skip]
pub trait ProfilesFreshSeat {
    fn fresh_profile(&self) -> signal_flow::LaunchProfile;
}
#[rustfmt::skip]
pub trait PromptsThroughHerdrSocket {
    fn herdr_session_socket<N: Textual>(
        &self,
        input: N,
    ) -> core::result::Result<alloc::string::String, alloc::string::String>;
}
#[rustfmt::skip]
pub trait ReadsStartupRecord {
    fn read_record<N: JsonRow, O: DeliveryIntended>(
        &mut self,
        input_0: N,
        input_1: O,
    ) -> core::result::Result<
        core::option::Option<alloc::string::String>,
        signal_flow::NativeLaunchFailure,
    >;
    fn read_part<N: Textual, O: DeliveryIntended>(
        &mut self,
        input_0: N,
        input_1: O,
    ) -> core::result::Result<i64, signal_flow::NativeLaunchFailure>;
}
#[rustfmt::skip]
pub trait ReadsTypedUserText {
    fn claude_typed_text(&self) -> core::option::Option<alloc::string::String>;
}
#[rustfmt::skip]
pub trait RendersLeanStart {
    fn arguments(&self) -> alloc::vec::Vec<alloc::string::String>;
    fn environment(&self) -> alloc::vec::Vec<alloc::string::String>;
}
#[rustfmt::skip]
pub trait SettlesStartupProgress {
    fn settle_progress<N: Profiled, O: DeliveryIntended, P: Progressing>(
        &self,
        input_0: N,
        input_1: O,
        input_2: P,
    ) -> signal_flow::Output;
    fn advance_startup<N: Profiled, O: DeliveryIntended>(
        &self,
        input_0: N,
        input_1: O,
    ) -> signal_flow::Output;
    fn stops_reported<N: Textual>(&self, input: N) -> i64;
    fn composition_refused<N: OutcomeCarrying>(input: N) -> signal_flow::Output;
}
#[rustfmt::skip]
pub trait NamesLaunchedRoute {
    fn launched<N: LaunchedRecording>(&self, input: N) -> signal_flow::Launched;
}
#[rustfmt::skip]
pub trait DerivesOrigin {
    fn origin_of<N: CallerProcessing>(&self, input: N) -> signal_flow::Origin;
}
#[rustfmt::skip]
pub trait DerivesHarness {
    fn harness_for<N: Textual>(&self, input: N) -> signal_flow::HarnessKind;
    fn launches_exactly<N: Textual>(&self, input: N) -> bool;
}
#[rustfmt::skip]
pub const DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
    ::signal::ContractDigest(-5967560108812967756i64),
    &[::signal_flow::DIGEST, ::flow_ethos::DIGEST],
);
