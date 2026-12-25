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
pub struct Compose {
    pub curriculum: meta_signal_flow::Curriculum,
    pub address: signal_flow::Address,
    pub target: signal_curriculum_nexus::Target,
    pub system_kinds: meta_signal_flow::SystemKinds,
    pub modules: signal_flow::Modules,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Composed {
    pub system_text: signal_curriculum_nexus::SystemText,
    pub user_text_option: core::option::Option<signal_curriculum_nexus::UserText>,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Open {
    pub herdr: meta_signal_flow::Herdr,
    pub directory: meta_signal_flow::Directory,
    pub root: signal_flow::Root,
    pub address: signal_flow::Address,
    pub current_option: core::option::Option<signal_flow::Current>,
    pub model_id: meta_signal_flow::ModelId,
    pub effort: signal_flow::Effort,
    pub harness: meta_signal_flow::Harness,
    pub features: signal_flow::Features,
    pub hook_program: meta_signal_flow::HookProgram,
    pub tool: meta_signal_flow::Tool,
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
    Handover(signal_flow::Text),
    HandoverRequest(meta_signal_flow::HandoverRequest),
    GoOn(meta_signal_flow::GoOn),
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
pub struct ReadHandover {
    pub path: signal_flow::Path,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum Emission {
    Compose(Compose),
    Open(Open),
    Attend(Attend),
    Prompt(Prompt),
    Close(Close),
    Note(signal_flow::Refusal),
    ReadHandover(ReadHandover),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum Outcome {
    Composing(core::result::Result<Composed, signal_flow::Refusal>),
    Opening(core::result::Result<Opened, signal_flow::Refusal>),
    Attending(core::result::Result<Ending, signal_flow::Refusal>),
    Prompting(core::result::Result<Ending, signal_flow::Refusal>),
    Closing(core::result::Result<Ending, signal_flow::Refusal>),
    Noted,
    Read(core::result::Result<signal_flow::Text, signal_flow::Refusal>),
}
#[rustfmt::skip]
pub trait Emitted {
    type Outcome;
}
#[rustfmt::skip]
impl Emitted for Compose {
    type Outcome = core::result::Result<Composed, signal_flow::Refusal>;
}
#[rustfmt::skip]
impl Emitted for Open {
    type Outcome = core::result::Result<Opened, signal_flow::Refusal>;
}
#[rustfmt::skip]
impl Emitted for Attend {
    type Outcome = core::result::Result<Ending, signal_flow::Refusal>;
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
impl Emitted for signal_flow::Refusal {
    type Outcome = ();
}
#[rustfmt::skip]
impl Emitted for ReadHandover {
    type Outcome = core::result::Result<signal_flow::Text, signal_flow::Refusal>;
}
