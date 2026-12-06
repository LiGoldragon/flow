//! The identities of the permaflow family as 0.54.7 declared it (v6) and of
//! the leave-out family 0.55.0 retired, which the recognition of a store
//! still names.

use super::metaflow_declaration::META_METAFLOW_CONFIGURATION_FAMILY;
use super::{FlowStore, ReadsFlowMemory};
use meta_signal_flow::{Continuity, Purpose, Records, Root};
use rkyv::{Archive, Deserialize as RkyvDeserialize, Serialize as RkyvSerialize};
use sema_engine::{EngineRecord, MemoryDefinition, MemoryVersion, RecordKey, SchemaHash};
use signal_flow::{
    Address, FlowKind, HarnessKind, LeaveOuts, PromptModules, SystemModules, ToolSet,
};

/// The permaflow family's schema label in 0.54.7.
pub(crate) const META_METAFLOW_CONFIGURATION_SCHEMA_V6: &str =
    "flow-nexus-meta-metaflow-configuration-v6";
/// The retired leave-out family's schema label, from 0.52.0 to 0.54.7.
pub(crate) const META_LEAVE_OUT_CONFIGURATION_SCHEMA_V3: &str =
    "flow-nexus-meta-leave-out-configuration-v3";
pub(crate) const META_LEAVE_OUT_CONFIGURATION_FAMILY: &str =
    "flow-nexus-meta-leave-out-configuration";

/// A permaflow declaration as 0.54.7 stored it: no leave-outs.
#[derive(Archive, RkyvSerialize, RkyvDeserialize, Debug, Clone, PartialEq, Eq)]
pub(crate) struct ConfigureMetaflowV6 {
    pub(crate) address: Address,
    pub(crate) root_option: Option<Root>,
    pub(crate) system_modules: SystemModules,
    pub(crate) prompt_modules: PromptModules,
    pub(crate) flow_kind: FlowKind,
    pub(crate) tool_set: ToolSet,
    pub(crate) continuity: Continuity,
    pub(crate) purpose: Purpose,
    pub(crate) records: Records,
}

/// One permaflow declaration row as 0.54.7 stored it.
#[derive(Archive, RkyvSerialize, RkyvDeserialize, Debug, Clone, PartialEq, Eq)]
pub(crate) struct StoredMetaMetaflowConfigurationV6 {
    pub(crate) metaflow: ConfigureMetaflowV6,
}

impl EngineRecord for StoredMetaMetaflowConfigurationV6 {
    fn record_key(&self) -> RecordKey {
        RecordKey::new(FlowStore::address_record_key(&self.metaflow.address))
    }
}

impl MemoryDefinition for StoredMetaMetaflowConfigurationV6 {
    fn memory_version() -> MemoryVersion {
        MemoryVersion::new(6)
    }

    fn schema_hash() -> SchemaHash {
        SchemaHash::for_label(META_METAFLOW_CONFIGURATION_SCHEMA_V6)
    }
}

/// One leave-out entry as the retired family stored it: the leave-outs of
/// one Address started on one harness.
#[derive(Archive, RkyvSerialize, RkyvDeserialize, Debug, Clone, PartialEq, Eq)]
pub(crate) struct ConfigureLeaveOutV3 {
    pub(crate) address: Address,
    pub(crate) harness_kind: HarnessKind,
    pub(crate) leave_outs: LeaveOuts,
}

/// One row of the retired leave-out family.
#[derive(Archive, RkyvSerialize, RkyvDeserialize, Debug, Clone, PartialEq, Eq)]
pub(crate) struct StoredMetaLeaveOutConfigurationV3 {
    pub(crate) leave_out: ConfigureLeaveOutV3,
}

impl EngineRecord for StoredMetaLeaveOutConfigurationV3 {
    fn record_key(&self) -> RecordKey {
        RecordKey::new(FlowStore::leave_out_record_key(
            &self.leave_out.address,
            &self.leave_out.harness_kind,
        ))
    }
}

impl MemoryDefinition for StoredMetaLeaveOutConfigurationV3 {
    fn memory_version() -> MemoryVersion {
        MemoryVersion::new(3)
    }

    fn schema_hash() -> SchemaHash {
        SchemaHash::for_label(META_LEAVE_OUT_CONFIGURATION_SCHEMA_V3)
    }
}

/// The retired family's identity, which a 0.55.0 store may still hold,
/// empty, after its upgrade.
pub(crate) trait NamesRetiredLeaveOutFamily {
    fn retired_leave_out_identity() -> (&'static str, SchemaHash);
}

impl NamesRetiredLeaveOutFamily for FlowStore {
    fn retired_leave_out_identity() -> (&'static str, SchemaHash) {
        (
            META_LEAVE_OUT_CONFIGURATION_FAMILY,
            StoredMetaLeaveOutConfigurationV3::schema_hash(),
        )
    }
}

/// The permaflow family's 0.54.7 identity, which a store not yet upgraded
/// holds.
pub(crate) trait NamesMetaflowDeclarationV6 {
    fn metaflow_declaration_v6_identity() -> (&'static str, SchemaHash);
}

impl NamesMetaflowDeclarationV6 for FlowStore {
    fn metaflow_declaration_v6_identity() -> (&'static str, SchemaHash) {
        (
            META_METAFLOW_CONFIGURATION_FAMILY,
            StoredMetaMetaflowConfigurationV6::schema_hash(),
        )
    }
}
