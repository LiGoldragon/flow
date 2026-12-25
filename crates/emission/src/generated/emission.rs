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
pub struct SessionId(pub alloc::string::String);
#[cfg(feature = "datom")]
#[rustfmt::skip]
impl datom_codec::Keying for SessionId {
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
pub struct Open {
    pub herdr: meta_signal_flow::Herdr,
    pub root: meta_signal_flow::Root,
    pub directory: meta_signal_flow::Directory,
    pub socket_path: meta_signal_flow::SocketPath,
    pub address: signal_flow::Address,
    pub effect_vector: alloc::vec::Vec<meta_signal_flow::Effect>,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Opened {
    pub flow_id: signal_flow::FlowId,
    pub session_id: SessionId,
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
pub struct Identity {
    pub address: signal_flow::Address,
    pub permaflow_id: signal_flow::PermaflowId,
    pub flow_id: signal_flow::FlowId,
    pub model_id: meta_signal_flow::ModelId,
    pub effort: signal_flow::Effort,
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
    pub identity: Identity,
    pub session_id: SessionId,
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
pub enum Launching {
    Launched,
    Refused(alloc::string::String),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum Part {
    UserText(signal_curriculum_nexus::UserText),
    Identity(Identity),
    Purpose(signal_flow::Purpose),
    Handover(signal_flow::Handover),
    HandoverRequest(meta_signal_flow::HandoverRequest),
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
    pub part_vector: alloc::vec::Vec<Part>,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum Prompting {
    Prompted,
    Gone,
    Refused(alloc::string::String),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Interrupt {
    pub herdr: meta_signal_flow::Herdr,
    pub pane_id: signal_flow::PaneId,
    pub keys: meta_signal_flow::Keys,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum Interrupting {
    Interrupted,
    Gone,
    Refused(alloc::string::String),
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
pub enum Closing {
    Closed,
    Gone,
    Refused(alloc::string::String),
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
    Prompt(Prompt),
    Interrupt(Interrupt),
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
    Launching(Launching),
    Prompting(Prompting),
    Interrupting(Interrupting),
    Closing(Closing),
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
    type Outcome = Launching;
}
#[rustfmt::skip]
impl Emitted for Prompt {
    type Outcome = Prompting;
}
#[rustfmt::skip]
impl Emitted for Interrupt {
    type Outcome = Interrupting;
}
#[rustfmt::skip]
impl Emitted for Close {
    type Outcome = Closing;
}
