//! Only the positive connector policy needs a row. The older permaflow schema
//! and every other configuration family keep their existing record shape.
use super::down::RecordsDown;
use super::metaflow::ReadsSuccession;
use super::metaflow_declaration::ReadsMetaflowDeclarations;
use super::{ConfigurationCommit, FlowStore, MetaConfigurationTables, ReadsFlowMemory, StoreError};
use crate::codex_tool_policy::ConnectorGrant;
use crate::generated::memory::StoredCodexToolPolicy;
use meta_signal_flow::{CodexToolPolicy, CodexToolPolicyRefusal, CodexToolPolicySetting};
use sema_engine::{
    Engine, EngineRecord, FamilyName, MemoryDefinition, MemoryVersion, QueryPlan, RecordKey,
    SchemaHash, TableDescriptor, TableName, TableReference,
};
use signal_flow::{Address, HarnessKind};

pub(super) const TABLE: &str = "flow_nexus_codex_tool_policy";
pub(super) const FAMILY: &str = "flow-nexus-codex-tool-policy";
pub(super) const SCHEMA: &str = "flow-nexus-codex-tool-policy-v1";

impl EngineRecord for StoredCodexToolPolicy {
    fn record_key(&self) -> RecordKey {
        Self::key(&self.codex_tool_policy_setting.address)
    }
}

impl MemoryDefinition for StoredCodexToolPolicy {
    fn memory_version() -> MemoryVersion {
        MemoryVersion::new(1)
    }

    fn schema_hash() -> SchemaHash {
        SchemaHash::for_label(SCHEMA)
    }
}

pub(super) trait DescribesCodexToolPolicy {
    fn descriptor() -> TableDescriptor<StoredCodexToolPolicy>;
    fn register(engine: &mut Engine) -> Result<TableReference<StoredCodexToolPolicy>, StoreError>;
    fn key(address: &Address) -> RecordKey;
}

impl DescribesCodexToolPolicy for StoredCodexToolPolicy {
    fn descriptor() -> TableDescriptor<Self> {
        TableDescriptor::new(TableName::new(TABLE), FamilyName::new(FAMILY), Self::schema_hash())
    }

    fn register(engine: &mut Engine) -> Result<TableReference<Self>, StoreError> {
        Ok(engine.register_table(Self::descriptor())?)
    }

    fn key(address: &Address) -> RecordKey {
        RecordKey::new(FlowStore::address_record_key(address))
    }
}

fn refused(reason: CodexToolPolicyRefusal) -> StoreError {
    StoreError::CodexToolPolicyRefused(reason)
}

pub(super) fn require_no_grant(
    engine: &Engine,
    tables: &MetaConfigurationTables,
    address: &Address,
) -> Result<(), StoreError> {
    if engine
        .match_records(QueryPlan::key(tables.codex_tools, StoredCodexToolPolicy::key(address)))?
        .records()
        .is_empty()
    {
        Ok(())
    } else {
        Err(refused(CodexToolPolicyRefusal::GrantMustBeRevoked(
            address.clone(),
        )))
    }
}

pub(crate) trait HoldsCodexToolPolicy {
    fn codex_tool_policy(&self, address: &Address) -> Result<CodexToolPolicy, StoreError>;
    fn set_codex_tool_policy(
        &self,
        setting: CodexToolPolicySetting,
    ) -> Result<ConfigurationCommit, StoreError>;
}

impl HoldsCodexToolPolicy for FlowStore {
    fn codex_tool_policy(&self, address: &Address) -> Result<CodexToolPolicy, StoreError> {
        let rows = self.engine.match_records(QueryPlan::key(
            self.meta_configuration_tables.codex_tools,
            StoredCodexToolPolicy::key(address),
        ))?;
        match rows.records() {
            [] => Ok(CodexToolPolicy::NoGrant),
            [row] if &row.codex_tool_policy_setting.address == address => {
                Ok(row.codex_tool_policy_setting.codex_tool_policy.clone())
            }
            _ => Err(StoreError::StateInvariant),
        }
    }

    fn set_codex_tool_policy(
        &self,
        setting: CodexToolPolicySetting,
    ) -> Result<ConfigurationCommit, StoreError> {
        let address = &setting.address;
        if self.metaflow_declaration(address)?.is_none() {
            return Err(StoreError::UnknownPermaflow(address.clone()));
        }
        let removing = match &setting.codex_tool_policy {
            CodexToolPolicy::NoGrant => true,
            CodexToolPolicy::Plugin(id) => {
                return Err(refused(CodexToolPolicyRefusal::PluginIsolationUnavailable(
                    id.clone(),
                )));
            }
            CodexToolPolicy::Connector(id) => {
                ConnectorGrant::from_connector(id)
                    .ok_or_else(|| refused(CodexToolPolicyRefusal::InvalidConnector(id.clone())))?;
                if Self::configured_harness(&self.engine, &self.meta_configuration_tables, address)?
                    != Some(HarnessKind::Codex)
                {
                    return Err(refused(CodexToolPolicyRefusal::NotCodex(address.clone())));
                }
                false
            }
        };
        if self.codex_tool_policy(address)? == setting.codex_tool_policy {
            return Ok(ConfigurationCommit::Unchanged);
        }
        // A resume acknowledgement without policy readback is not a hot
        // revocation. Never acknowledge a new declaration while a seat can
        // still use the old policy or a reserved launch can materialize it.
        if self.receiving_flow(address)?.is_some() || self.down_has_competing_launch(address)? {
            return Err(refused(CodexToolPolicyRefusal::NativeThreadActive(
                address.clone(),
            )));
        }
        let table = self.meta_configuration_tables.codex_tools;
        if removing {
            Self::remove_configuration_entry(&self.engine, table, StoredCodexToolPolicy::key(address))
        } else {
            Self::declare_configuration_entry(
                &self.engine,
                table,
                StoredCodexToolPolicy {
                    codex_tool_policy_setting: setting,
                },
            )
        }
    }
}
