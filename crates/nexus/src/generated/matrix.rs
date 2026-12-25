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
pub struct Row(pub signal_flow::Permaflow);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Due {
    pub request_id: signal_flow::RequestId,
    pub address: signal_flow::Address,
    pub moment: Moment,
    pub string: alloc::string::String,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Kept(pub meta_signal_flow::Settings);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct OldRow(pub OldPermaflow);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct OldKept(pub OldSettings);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Moment(pub i64);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct OldHandover(pub alloc::string::String);
#[cfg(feature = "datom")]
#[rustfmt::skip]
impl datom_codec::Keying for OldHandover {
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
pub struct OldFlows(pub alloc::vec::Vec<signal_flow::FlowId>);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct OldCurrent {
    pub flow_id: signal_flow::FlowId,
    pub session_id: signal_flow::SessionId,
    pub pane_id: signal_flow::PaneId,
    pub handover_state: signal_flow::HandoverState,
    pub activity: signal_flow::Activity,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct OldPermaflow {
    pub permaflow_id: signal_flow::PermaflowId,
    pub address_option: core::option::Option<signal_flow::Address>,
    pub configuration: signal_flow::Configuration,
    pub old_handover_option: core::option::Option<OldHandover>,
    pub old_current_option: core::option::Option<OldCurrent>,
    pub old_flows: OldFlows,
    pub pending: signal_flow::Pending,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct OldSettings {
    pub herdr: meta_signal_flow::Herdr,
    pub curriculum: meta_signal_flow::Curriculum,
    pub directory: meta_signal_flow::Directory,
    pub root: signal_flow::Root,
    pub outsider: meta_signal_flow::Outsider,
    pub system_kinds: meta_signal_flow::SystemKinds,
    pub handover_request: meta_signal_flow::HandoverRequest,
    pub go_on: meta_signal_flow::GoOn,
    pub previous_flows_kept: meta_signal_flow::PreviousFlowsKept,
    pub hook_program: meta_signal_flow::HookProgram,
    pub tool: meta_signal_flow::Tool,
    pub harness_vector: alloc::vec::Vec<meta_signal_flow::Harness>,
    pub model_record_vector: alloc::vec::Vec<meta_signal_flow::ModelRecord>,
}
