//! The permaflows declared in Flow's configuration: the meta Metaflows
//! family, one row per Address, each the whole definition of that Address:
//! its workspace, its leave-outs, the belief modules an ordinary Launch of
//! that Address composes into the system prompt and into the first user
//! message, its kind, tool set, continuity, purpose and records. v7 (0.55.0)
//! carries the leave-outs; v8 adds effort; v12 (0.96) names the faculty
//! by a Faculty of two fields, where v11 held a Role carrying its Domain.

use super::{FlowStore, ReadsFlowMemory, StoreError};
pub(crate) use crate::generated::memory::StoredMetaMetaflowConfiguration;
use meta_signal_flow::{ConfigureMetaflow, RefreshMode};
use sema_engine::{
    EngineRecord, FamilyName, MemoryDefinition, MemoryVersion, QueryPlan, RecordKey, SchemaHash,
    TableDescriptor, TableName,
};
use signal_flow::Address;

pub(super) const META_METAFLOW_CONFIGURATION_TABLE_NAME: TableName =
    TableName::new("flow_nexus_meta_metaflow_configuration");
pub(super) const META_METAFLOW_CONFIGURATION_FAMILY: &str =
    "flow-nexus-meta-metaflow-configuration";
pub(super) const META_METAFLOW_CONFIGURATION_SCHEMA: &str =
    "flow-nexus-meta-metaflow-configuration-v12";

impl EngineRecord for StoredMetaMetaflowConfiguration {
    fn record_key(&self) -> RecordKey {
        RecordKey::new(FlowStore::address_record_key(
            &self.configure_metaflow.address,
        ))
    }
}

impl MemoryDefinition for StoredMetaMetaflowConfiguration {
    fn memory_version() -> MemoryVersion {
        MemoryVersion::new(12)
    }

    fn schema_hash() -> SchemaHash {
        SchemaHash::for_label(META_METAFLOW_CONFIGURATION_SCHEMA)
    }
}

pub(crate) trait DescribesMetaflowDeclarationTable {
    fn descriptor() -> TableDescriptor<StoredMetaMetaflowConfiguration>;
}

impl DescribesMetaflowDeclarationTable for StoredMetaMetaflowConfiguration {
    fn descriptor() -> TableDescriptor<StoredMetaMetaflowConfiguration> {
        TableDescriptor::new(
            META_METAFLOW_CONFIGURATION_TABLE_NAME,
            FamilyName::new(META_METAFLOW_CONFIGURATION_FAMILY),
            SchemaHash::for_label(META_METAFLOW_CONFIGURATION_SCHEMA),
        )
        // Two predecessors: v10, which 0.78 and 0.79 wrote and the 0.80 step
        // converts straight to this record, and v11, which 0.80 to 0.95 wrote
        // and the 0.96 step converts. Each upgrade names the one it takes.
        .with_predecessor::<super::feature_name_upgrade::frozen::StoredMetaMetaflowConfigurationBefore>()
        .with_predecessor::<super::faculty_struct_upgrade::StoredMetaMetaflowConfigurationV11>()
    }
}

pub(crate) trait ReadsMetaflowDeclarations {
    /// The mode of this permaflow; undeclared seats keep Automatic behavior.
    fn refresh_mode(&self, address: &Address) -> Result<RefreshMode, StoreError> {
        Ok(self
            .metaflow_declaration(address)?
            .map(|declaration| declaration.refresh_mode)
            .unwrap_or(RefreshMode::Automatic))
    }
    /// The declaration of the metaflow at `address`, if Flow's configuration
    /// holds one.
    fn metaflow_declaration(
        &self,
        address: &Address,
    ) -> Result<Option<ConfigureMetaflow>, StoreError>;
}

impl ReadsMetaflowDeclarations for FlowStore {
    fn metaflow_declaration(
        &self,
        address: &Address,
    ) -> Result<Option<ConfigureMetaflow>, StoreError> {
        let records = self
            .engine
            .match_records(QueryPlan::key(
                self.meta_configuration_tables.metaflows,
                RecordKey::new(FlowStore::address_record_key(address)),
            ))?
            .records()
            .to_vec();
        match records.as_slice() {
            [] => Ok(None),
            [stored] => Ok(Some(stored.configure_metaflow.clone())),
            _ => Err(StoreError::StateInvariant),
        }
    }
}
