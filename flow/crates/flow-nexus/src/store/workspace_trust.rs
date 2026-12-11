//! The workspace trust declarations, one per harness kind: the file a
//! harness keeps its trusted workspaces in, the key one workspace's trust
//! stands under, the value it holds there and how the workspace a launch
//! runs in is named in the key (crate::workspace_trust writes it before every
//! start). Each is set whole by Configure.WorkspaceTrust and taken away by
//! Remove.WorkspaceTrust, and the configuration snapshot shows them all.
//!
//! One family of its own, added in 0.98.0 and re-keying nothing. A fresh
//! store holds no declaration, and a store an earlier Flow wrote is opened
//! with the family empty: nothing is written at a launch until a harness is
//! declared.

use super::harness_features::NamesHarness;
use super::{
    ConfigurationCommit, EngineRecord, FamilyName, FlowStore, MemoryDefinition, MemoryVersion,
    MetaConfigurationTables, QueryPlan, ReadsFlowMemory, RecordKey, SchemaHash, StoreError,
    TableDescriptor, TableName, WritingEngine,
};
use crate::workspace_trust::ChecksWorkspaceTrust;
use meta_signal_flow::{ConfigureRefusal, WorkspaceTrust};
use signal_flow::HarnessKind;

pub(super) const TABLE: &str = "flow_nexus_meta_workspace_trust_configuration";
pub(super) const FAMILY: &str = "flow-nexus-meta-workspace-trust-configuration";
pub(super) const SCHEMA: &str = "flow-nexus-meta-workspace-trust-configuration-v1";

/// One harness's workspace trust declaration, under its harness's name.
#[derive(Clone, Debug, PartialEq, rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
pub(crate) struct StoredWorkspaceTrust {
    pub(crate) workspace_trust: WorkspaceTrust,
}

impl EngineRecord for StoredWorkspaceTrust {
    fn record_key(&self) -> RecordKey {
        RecordKey::new(self.workspace_trust.harness_kind.harness_name().0)
    }
}

impl MemoryDefinition for StoredWorkspaceTrust {
    fn memory_version() -> MemoryVersion {
        MemoryVersion::new(1)
    }

    fn schema_hash() -> SchemaHash {
        SchemaHash::for_label(SCHEMA)
    }
}

pub(crate) trait DescribesWorkspaceTrustTable: Sized {
    fn descriptor() -> TableDescriptor<Self>;
}

impl DescribesWorkspaceTrustTable for StoredWorkspaceTrust {
    fn descriptor() -> TableDescriptor<Self> {
        TableDescriptor::new(
            TableName::new(TABLE),
            FamilyName::new(FAMILY),
            Self::schema_hash(),
        )
    }
}

/// What a launch and the configuration snapshot read of the declarations.
pub(crate) trait ReadsWorkspaceTrust {
    /// The declaration of one harness kind; none while it is not declared.
    fn workspace_trust(
        &self,
        harness_kind: &HarnessKind,
    ) -> Result<Option<WorkspaceTrust>, StoreError>;
}

impl ReadsWorkspaceTrust for FlowStore {
    fn workspace_trust(
        &self,
        harness_kind: &HarnessKind,
    ) -> Result<Option<WorkspaceTrust>, StoreError> {
        match self
            .engine
            .match_records(QueryPlan::key(
                self.meta_configuration_tables.workspace_trusts,
                RecordKey::new(harness_kind.harness_name().0),
            ))?
            .records()
        {
            [] => Ok(None),
            [stored] if &stored.workspace_trust.harness_kind == harness_kind => {
                Ok(Some(stored.workspace_trust.clone()))
            }
            _ => Err(StoreError::StateInvariant),
        }
    }
}

/// Every declaration, in the order of its harness's name, as the
/// configuration snapshot shows them.
pub(super) trait OrdersWorkspaceTrusts {
    fn ordered_workspace_trusts(stored: &[StoredWorkspaceTrust]) -> Vec<WorkspaceTrust>;
}

impl OrdersWorkspaceTrusts for FlowStore {
    fn ordered_workspace_trusts(stored: &[StoredWorkspaceTrust]) -> Vec<WorkspaceTrust> {
        let mut declarations = stored
            .iter()
            .map(|row| row.workspace_trust.clone())
            .collect::<Vec<_>>();
        declarations.sort_by_key(|declaration| declaration.harness_kind.harness_name().0);
        declarations
    }
}

/// The Configure and the Remove of a declaration, each one atomic commit.
pub(super) trait ConfiguresWorkspaceTrust {
    /// One harness's declaration, whole, added or replaced; one that could
    /// not be written as it stands is refused WorkspaceTrustRefused.
    fn configure_workspace_trust(
        engine: &WritingEngine,
        tables: &MetaConfigurationTables,
        declared: WorkspaceTrust,
    ) -> Result<ConfigurationCommit, StoreError>;
    /// One harness's declaration taken away, by its kind.
    fn remove_workspace_trust(
        engine: &WritingEngine,
        tables: &MetaConfigurationTables,
        harness_kind: HarnessKind,
    ) -> Result<ConfigurationCommit, StoreError>;
}

impl ConfiguresWorkspaceTrust for FlowStore {
    fn configure_workspace_trust(
        engine: &WritingEngine,
        tables: &MetaConfigurationTables,
        declared: WorkspaceTrust,
    ) -> Result<ConfigurationCommit, StoreError> {
        if let Some(fault) = declared.declaration_fault() {
            return Err(StoreError::ConfigureRefused(
                ConfigureRefusal::WorkspaceTrustRefused(fault),
            ));
        }
        Self::declare_configuration_entry(
            engine,
            tables.workspace_trusts,
            StoredWorkspaceTrust {
                workspace_trust: declared,
            },
        )
    }

    fn remove_workspace_trust(
        engine: &WritingEngine,
        tables: &MetaConfigurationTables,
        harness_kind: HarnessKind,
    ) -> Result<ConfigurationCommit, StoreError> {
        Self::remove_configuration_entry(
            engine,
            tables.workspace_trusts,
            RecordKey::new(harness_kind.harness_name().0),
        )
    }
}
