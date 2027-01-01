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
pub struct Open {
    pub address: signal_flow::Address,
    pub root_option: core::option::Option<signal_flow::Root>,
    pub target: signal_curriculum_nexus::Target,
    pub model_id: meta_signal_flow::ModelId,
    pub effort: signal_flow::Effort,
    pub features: signal_flow::Features,
    pub session_id: signal_flow::SessionId,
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
pub struct Seat {
    pub target: signal_curriculum_nexus::Target,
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
pub struct AfterHandover(pub alloc::vec::Vec<signal_flow::Delivered>);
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
    AfterHandover(AfterHandover),
    Delivered(signal_flow::Delivered),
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
    pub seat: Seat,
    pub reaching: Reaching,
    pub part_vector: alloc::vec::Vec<Part>,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum Put {
    Submitted,
    Received,
    Blocked,
    Gone,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Rest(pub Seat);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Untaken {
    pub delivered_vector: alloc::vec::Vec<signal_flow::Delivered>,
    pub refusal: signal_flow::Refusal,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Sized_Data {
    pub tokens: signal_flow::Tokens,
    pub untaken_vector: alloc::vec::Vec<Untaken>,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum Still {
    Resting,
    Sized(Sized_Data),
    Gone,
    Cut,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum Ending {
    Over,
    Held,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Close {
    pub seat: Seat,
    pub ending: Ending,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Find(pub alloc::vec::Vec<Seat>);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Title {
    pub seat: Seat,
    pub address: signal_flow::Address,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum Undone {
    Closing(signal_flow::PaneId),
    Delivering(signal_flow::FlowId),
    Refreshing(signal_flow::FlowId),
    Watching(signal_flow::FlowId),
    Titling(signal_flow::FlowId),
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
    Rest(Rest),
    Close(Close),
    Find(Find),
    Title(Title),
    Note(Note),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum Outcome {
    Opening(core::result::Result<Opened, signal_flow::Refusal>),
    Prompting(core::result::Result<Put, signal_flow::Refusal>),
    Resting(core::result::Result<Still, signal_flow::Refusal>),
    Closing(core::result::Result<signal_flow::FlowId, signal_flow::Refusal>),
    Finding(core::result::Result<alloc::vec::Vec<Seat>, signal_flow::Refusal>),
    Titling(core::result::Result<Put, signal_flow::Refusal>),
    Noted,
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
    type Outcome = core::result::Result<Put, signal_flow::Refusal>;
}
#[rustfmt::skip]
impl Emitted for Rest {
    type Outcome = core::result::Result<Still, signal_flow::Refusal>;
}
#[rustfmt::skip]
impl Emitted for Close {
    type Outcome = core::result::Result<signal_flow::FlowId, signal_flow::Refusal>;
}
#[rustfmt::skip]
impl Emitted for Find {
    type Outcome = core::result::Result<alloc::vec::Vec<Seat>, signal_flow::Refusal>;
}
#[rustfmt::skip]
impl Emitted for Title {
    type Outcome = core::result::Result<Put, signal_flow::Refusal>;
}
#[rustfmt::skip]
impl Emitted for Note {
    type Outcome = ();
}
