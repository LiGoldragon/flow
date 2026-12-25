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
    Refused(alloc::string::String),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Open {
    pub herdr: meta_signal_flow::Herdr,
    pub root: signal_flow::Root,
    pub directory: meta_signal_flow::Directory,
    pub socket_path: meta_signal_flow::SocketPath,
    pub address: signal_flow::Address,
    pub effect_vector: alloc::vec::Vec<meta_signal_flow::Effect>,
    pub current_option: core::option::Option<signal_flow::Current>,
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
pub enum Opening {
    Opened(Opened),
    Refused(alloc::string::String),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Launch {
    pub herdr: meta_signal_flow::Herdr,
    pub pane_id: signal_flow::PaneId,
    pub directory: meta_signal_flow::Directory,
    pub address: signal_flow::Address,
    pub flow_id: signal_flow::FlowId,
    pub model_id: meta_signal_flow::ModelId,
    pub effort: signal_flow::Effort,
    pub session_id: signal_flow::SessionId,
    pub system_text: signal_curriculum_nexus::SystemText,
    pub harness_name: meta_signal_flow::HarnessName,
    pub word_vector: alloc::vec::Vec<meta_signal_flow::Word>,
    pub effect_vector: alloc::vec::Vec<meta_signal_flow::Effect>,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Attend {
    pub herdr: meta_signal_flow::Herdr,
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
    HandoverRequest(meta_signal_flow::HandoverRequest),
    GoOn(meta_signal_flow::GoOn),
    Delivered(signal_flow::Delivered),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Prompt {
    pub herdr: meta_signal_flow::Herdr,
    pub pane_id: signal_flow::PaneId,
    pub before: meta_signal_flow::Before,
    pub part_vector: alloc::vec::Vec<Part>,
    pub after: meta_signal_flow::After,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Close {
    pub herdr: meta_signal_flow::Herdr,
    pub pane_id: signal_flow::PaneId,
    pub directory: meta_signal_flow::Directory,
    pub flow_id: signal_flow::FlowId,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum Emission {
    Open(Open),
    Launch(Launch),
    Attend(Attend),
    Prompt(Prompt),
    Close(Close),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum Outcome {
    Opening(Opening),
    Launching(Ending),
    Attending(Ending),
    Prompting(Ending),
    Closing(Ending),
}
#[rustfmt::skip]
pub trait Emitted {
    type Outcome;
}
#[rustfmt::skip]
impl Emitted for Open {
    type Outcome = Opening;
}
#[rustfmt::skip]
impl Emitted for Launch {
    type Outcome = Ending;
}
#[rustfmt::skip]
impl Emitted for Attend {
    type Outcome = Ending;
}
#[rustfmt::skip]
impl Emitted for Prompt {
    type Outcome = Ending;
}
#[rustfmt::skip]
impl Emitted for Close {
    type Outcome = Ending;
}
