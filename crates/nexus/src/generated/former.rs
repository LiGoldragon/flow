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
pub struct Row {
    pub permaflow_id: signal_flow::PermaflowId,
    pub address_option: core::option::Option<signal_flow::Address>,
    pub configuration: signal_flow::Configuration,
    pub current_option: core::option::Option<Current>,
    pub previous_flows: PreviousFlows,
    pub pending: signal_flow::Pending,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Kept {
    pub herdr: meta_signal_flow::Herdr,
    pub curriculum: meta_signal_flow::Curriculum,
    pub directory: meta_signal_flow::Directory,
    pub root: signal_flow::Root,
    pub outsider: meta_signal_flow::Outsider,
    pub system_kinds: meta_signal_flow::SystemKinds,
    pub handover_request: meta_signal_flow::HandoverRequest,
    pub previous_flows_kept: meta_signal_flow::PreviousFlowsKept,
    pub harness_vector: alloc::vec::Vec<Harness>,
    pub model_record_vector: alloc::vec::Vec<meta_signal_flow::ModelRecord>,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Flow {
    pub flow_id: signal_flow::FlowId,
    pub handover_option: core::option::Option<signal_flow::Handover>,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Current {
    pub flow: Flow,
    pub pane_id: signal_flow::PaneId,
    pub handover_state: signal_flow::HandoverState,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct PreviousFlows(pub alloc::vec::Vec<Flow>);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Harness {
    pub harness_name: meta_signal_flow::HarnessName,
    pub target: signal_curriculum_nexus::Target,
    pub word_vector: alloc::vec::Vec<meta_signal_flow::Word>,
    pub effect_vector: alloc::vec::Vec<meta_signal_flow::Effect>,
    pub feature_vector: alloc::vec::Vec<meta_signal_flow::Feature>,
    pub keys: meta_signal_flow::Keys,
}
