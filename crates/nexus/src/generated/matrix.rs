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
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum OldModuleKind {
    Spirit,
    Intent,
    Vision,
    Knowledge,
    Inquiry,
    Compensation,
    Role,
    Raw,
    Notion,
    State,
    Rationale,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct OldModuleReference {
    pub old_module_kind: OldModuleKind,
    pub module_subject: signal_curriculum_nexus::ModuleSubject,
    pub reference_version: signal_curriculum_nexus::ReferenceVersion,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct OldModules(pub alloc::vec::Vec<OldModuleReference>);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct OldConfiguration {
    pub model_option: core::option::Option<signal_flow::Model>,
    pub effort: signal_flow::Effort,
    pub purpose_option: core::option::Option<signal_flow::Purpose>,
    pub old_modules: OldModules,
    pub features: signal_flow::Features,
    pub root_option: core::option::Option<signal_flow::Root>,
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
    pub old_configuration: OldConfiguration,
    pub handover_option: core::option::Option<signal_flow::Handover>,
    pub current_option: core::option::Option<signal_flow::Current>,
    pub previous_flows: signal_flow::PreviousFlows,
    pub draining: signal_flow::Draining,
    pub pending: signal_flow::Pending,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct OldSystemKinds(pub alloc::vec::Vec<OldModuleKind>);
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
    pub old_system_kinds: OldSystemKinds,
    pub handover_request: meta_signal_flow::HandoverRequest,
    pub go_on: meta_signal_flow::GoOn,
    pub previous_flows_kept: meta_signal_flow::PreviousFlowsKept,
    pub hook_program: meta_signal_flow::HookProgram,
    pub tool: meta_signal_flow::Tool,
    pub harness_vector: alloc::vec::Vec<meta_signal_flow::Harness>,
    pub model_record_vector: alloc::vec::Vec<meta_signal_flow::ModelRecord>,
    pub investigator_option: core::option::Option<meta_signal_flow::Investigator>,
}
