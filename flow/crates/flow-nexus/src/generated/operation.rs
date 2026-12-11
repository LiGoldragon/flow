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
pub struct Record_Data_Settled_Data {
    pub launch_request_id: signal_flow::LaunchRequestId,
    pub launch_outcome: crate::LaunchOutcome,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Record_Data_Harness_Data {
    pub flow_id: signal_flow::FlowId,
    pub event: signal_flow::Event,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Tokens(pub i64);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Record_Data_Context_Data {
    pub flow_id: signal_flow::FlowId,
    pub tokens: Tokens,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Record_Data_Asleep_Data {
    pub faculty: signal_flow::Faculty,
    pub flow_id: signal_flow::FlowId,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct DeliveredCount(pub i64);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Record_Data_Awoken_Data {
    pub faculty: signal_flow::Faculty,
    pub flow_id: signal_flow::FlowId,
    pub delivered_count: DeliveredCount,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Record_Data_ReapOwed_Data {
    pub pending_reap: crate::PendingReap,
    pub replaced_record: crate::ReplacedRecord,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Record_Data_ReapRefused_Data {
    pub flow_id: signal_flow::FlowId,
    pub reap_standing: signal_flow::ReapStanding,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Record_Data_HandoverOwed_Data {
    pub pending_handover: crate::PendingHandover,
    pub launched_record: crate::LaunchedRecord,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Record_Data_HandoverRefused_Data {
    pub faculty: signal_flow::Faculty,
    pub handover_close_refusal: signal_flow::HandoverCloseRefusal,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum Record_Data {
    Intent(signal_flow::NativeLaunchIntent),
    Binding(signal_flow::NativeLaunchBinding),
    Acknowledgement(signal_flow::RegistrationAcknowledgement),
    Delivery(signal_flow::PromptDeliveryIntent),
    Delivered(signal_flow::PromptDeliveryResult),
    Active(signal_flow::FlowId),
    Stopped(signal_flow::FlowId),
    Retired(signal_flow::FlowId),
    Exited(signal_flow::FlowId),
    Replacing(crate::Replacement),
    Withdrawn(signal_flow::LaunchRequestId),
    Settled(Record_Data_Settled_Data),
    Harness(Record_Data_Harness_Data),
    Context(Record_Data_Context_Data),
    Asleep(Record_Data_Asleep_Data),
    Awoken(Record_Data_Awoken_Data),
    Restart(meta_signal_flow::RestartRecord),
    Rebound(crate::SeatBirth),
    ReapOwed(Record_Data_ReapOwed_Data),
    ReapRefused(Record_Data_ReapRefused_Data),
    Reaped(signal_flow::FlowId),
    HandoverOwed(Record_Data_HandoverOwed_Data),
    HandoverRefused(Record_Data_HandoverRefused_Data),
    HandedOver(signal_flow::Faculty),
    StartedHandedOver(crate::LaunchedRecord),
    Transitioned(crate::Transitioned),
    Switched(crate::Holding),
    PermaflowHeld(signal_flow::Faculty),
    PermaflowReleased(signal_flow::Faculty),
    Forgotten(crate::Transitioned),
    Caused(crate::Caused),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct ContextWarning_Data {
    pub flow_id: signal_flow::FlowId,
    pub tokens: Tokens,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Register_Data {
    pub flow_node: signal_flow::FlowNode,
    pub caller_identity: signal_flow::CallerIdentity,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Open_Data {
    pub composed_launch: signal_flow::ComposedLaunch,
    pub root: meta_signal_flow::Root,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Title_Data {
    pub composed_launch: signal_flow::ComposedLaunch,
    pub native_launch_binding: signal_flow::NativeLaunchBinding,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Submit_Data {
    pub composed_launch: signal_flow::ComposedLaunch,
    pub prompt_delivery_intent: signal_flow::PromptDeliveryIntent,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum Operation {
    Compose(signal_flow::LaunchProfile),
    Reserve(LaunchReservation),
    ParkLaunch(LaunchReservation),
    Record(Record_Data),
    ContextWarning(ContextWarning_Data),
    Register(Register_Data),
    Confirm(signal_flow::FlowId),
    Open(Open_Data),
    Spawn(PaneLaunch),
    Resume(PaneLaunch),
    Bind(PaneLaunch),
    Title(Title_Data),
    Submit(Submit_Data),
    Close(signal_flow::FlowNode),
    Discard(signal_flow::HerdrPaneBinding),
    Release(signal_flow::FlowId),
    Wake(signal_flow::Faculty),
    Drain(signal_flow::Faculty),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Reserved_Data {
    pub launch_attempt_reservation: signal_flow::LaunchAttemptReservation,
    pub flow_id_option: core::option::Option<signal_flow::FlowId>,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum Failed_Data {
    CompositionRefused(signal_flow::CompositionRefusal),
    StoreRefused,
    ConflictingBinding,
    Unstarted,
    HerdrRefused,
    CodexRefused,
    UnknownFlow,
    ClaimRefused,
    NotAsleep,
    NotAwake,
    NothingQueued,
    FacultyAwake,
    ContextRefused(signal_flow::ContextRefusal),
    LeaveOutRefused(signal_flow::LeaveOutRefusal),
    SpawnRefused(signal_flow::HarnessSpawnRefusal),
    LaunchRefused(signal_flow::NativeLaunchRefusal),
    Restarting,
    NoRecord,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum Outcome {
    Composed(signal_flow::ComposedLaunch),
    Reserved(Reserved_Data),
    Recorded,
    ContextWarningAdmitted(signal_flow::DeliveryId),
    ContextWarningUnchanged,
    Registered(signal_flow::FlowNode),
    Started(signal_flow::Launched),
    Opened(signal_flow::HerdrPaneBinding),
    Spawned(core::option::Option<signal_flow::NativeSessionId>),
    Bound(signal_flow::NativeLaunchBinding),
    Titled,
    Submitted(signal_flow::PromptDeliveryResult),
    Closed,
    Released,
    Woken(signal_flow::FlowId),
    Drained(alloc::vec::Vec<signal_flow::QueueEntry>),
    AwaitingReceipt(signal_flow::DeliveryId),
    WaitingForTurn(signal_flow::DeliveryId),
    Failed(Failed_Data),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct LaunchReservation {
    pub composed_launch: signal_flow::ComposedLaunch,
    pub origin: signal_flow::Origin,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct HarnessArguments(pub alloc::vec::Vec<alloc::string::String>);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct PaneLaunch {
    pub composed_launch: signal_flow::ComposedLaunch,
    pub root: meta_signal_flow::Root,
    pub herdr_pane_binding: signal_flow::HerdrPaneBinding,
    pub flow_id_option: core::option::Option<signal_flow::FlowId>,
    pub native_session_id_option: core::option::Option<signal_flow::NativeSessionId>,
    pub harness_arguments: HarnessArguments,
}
#[rustfmt::skip]
pub const DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
    ::signal::ContractDigest(-4978509439226194612i64),
    &[
        ::signal_flow::DIGEST,
        ::meta_signal_flow::DIGEST,
        crate::generated::starter::DIGEST,
        ::meta_signal_flow::generated::signal::DIGEST,
        crate::generated::turn_ledger::DIGEST,
    ],
);
