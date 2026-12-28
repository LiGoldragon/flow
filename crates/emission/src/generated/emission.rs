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
pub enum Ending {
    Made,
    Gone,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum Presence {
    Ready,
    Busy,
    Blocked,
    Unknown,
    Absent,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Listen(pub signal_flow::PaneId);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Open {
    pub address: signal_flow::Address,
    pub root_option: core::option::Option<signal_flow::Root>,
    pub target: signal_curriculum_nexus::Target,
    pub model_id: meta_signal_flow::ModelId,
    pub effort: signal_flow::Effort,
    pub features: signal_flow::Features,
    pub current_option: core::option::Option<signal_flow::Current>,
    pub system_text: signal_curriculum_nexus::SystemText,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Opened {
    pub flow_id: signal_flow::FlowId,
    pub session_id: signal_flow::SessionId,
    pub pane_id: signal_flow::PaneId,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum Part {
    UserText(signal_curriculum_nexus::UserText),
    Address(signal_flow::Address),
    PermaflowId(signal_flow::PermaflowId),
    FlowId(signal_flow::FlowId),
    ModelId(meta_signal_flow::ModelId),
    Effort(signal_flow::Effort),
    Purpose(signal_flow::Purpose),
    Handover(signal_flow::Handover),
    HandoverRequest,
    RefreshFailed(RefreshFailed),
    Delivered(signal_flow::Delivered),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct RefreshFailed {
    pub address: signal_flow::Address,
    pub refusal: signal_flow::Refusal,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum Reaching {
    Sending,
    Interrupting,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Prompt {
    pub pane_id: signal_flow::PaneId,
    pub target: signal_curriculum_nexus::Target,
    pub reaching: Reaching,
    pub part_vector: alloc::vec::Vec<Part>,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Close {
    pub pane_id: signal_flow::PaneId,
    pub flow_id: signal_flow::FlowId,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum Undone {
    Closing(signal_flow::PaneId),
    Reminding(signal_flow::RequestId),
    Reporting(signal_flow::FlowId),
    Delivering(signal_flow::RequestId),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Note {
    pub address: signal_flow::Address,
    pub undone: Undone,
    pub refusal: signal_flow::Refusal,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum Emission {
    Open(Open),
    Prompt(Prompt),
    Close(Close),
    Note(Note),
    Listen(Listen),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum Outcome {
    Opening(core::result::Result<Opened, signal_flow::Refusal>),
    Prompting(core::result::Result<Ending, signal_flow::Refusal>),
    Closing(core::result::Result<Ending, signal_flow::Refusal>),
    Noted,
    Listening(core::result::Result<Presence, signal_flow::Refusal>),
}
#[rustfmt::skip]
pub trait Emitted {
    type Outcome;
}
#[rustfmt::skip]
impl Emitted for Open {
    type Outcome = core::result::Result<Opened, signal_flow::Refusal>;
}
#[rustfmt::skip]
impl Emitted for Prompt {
    type Outcome = core::result::Result<Ending, signal_flow::Refusal>;
}
#[rustfmt::skip]
impl Emitted for Close {
    type Outcome = core::result::Result<Ending, signal_flow::Refusal>;
}
#[rustfmt::skip]
impl Emitted for Note {
    type Outcome = ();
}
#[rustfmt::skip]
impl Emitted for Listen {
    type Outcome = core::result::Result<Presence, signal_flow::Refusal>;
}
