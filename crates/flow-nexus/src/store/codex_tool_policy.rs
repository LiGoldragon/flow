//! Only the positive connector policy needs a row. The older permaflow schema
//! and every other configuration family keep their existing record shape.
use super::down::RecordsDown;
use super::metaflow::ReadsSuccession;
use super::metaflow_declaration::ReadsMetaflowDeclarations;
use super::opened_thread::RecordsOpenedThreads;
use super::{
    ConfigurationCommit, FlowStore, ManagesMetaflowState, MetaConfigurationTables, ReadsFlowMemory,
    ReadsFlowRoles, ReadsFlowStore, ReadsLaunchAttempt, StoreError,
};
use crate::codex_tool_policy::{ChecksConnectorId, ConnectorGrant};
use crate::generated::memory::StoredCodexToolPolicy;
use meta_signal_flow::{CodexToolPolicy, CodexToolPolicyRefusal, CodexToolPolicySetting};
use sema_engine::{
    Engine, EngineRecord, FamilyName, MemoryDefinition, MemoryVersion, QueryPlan, RecordKey,
    SchemaHash, TableDescriptor, TableName, TableReference,
};
use signal_flow::{Address, EndpointSelection, HarnessKind};
use std::collections::BTreeSet;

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

pub(super) trait PreservesCodexGrant {
    fn require_no_grant(
        engine: &Engine,
        tables: &MetaConfigurationTables,
        address: &Address,
    ) -> Result<(), StoreError>;
}

impl PreservesCodexGrant for FlowStore {
    fn require_no_grant(
        engine: &Engine,
        tables: &MetaConfigurationTables,
        address: &Address,
    ) -> Result<(), StoreError> {
        if engine
            .match_records(QueryPlan::key(
                tables.codex_tools,
                StoredCodexToolPolicy::key(address),
            ))?
            .records()
            .is_empty()
        {
            Ok(())
        } else {
            Err(StoreError::CodexToolPolicyRefused(
                CodexToolPolicyRefusal::GrantMustBeRevoked(address.clone()),
            ))
        }
    }
}

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct PriorCodexThread {
    pub(crate) uuid: String,
    pub(crate) model: String,
    pub(crate) recorded_socket: Option<String>,
}

trait FindsPriorCodexThreads {
    fn prior_codex_threads(&self, address: &Address) -> Result<BTreeSet<PriorCodexThread>, StoreError>;
}

impl FindsPriorCodexThreads for FlowStore {
    fn prior_codex_threads(&self, address: &Address) -> Result<BTreeSet<PriorCodexThread>, StoreError> {
        let unverified = || StoreError::CodexToolPolicyRefused(
            CodexToolPolicyRefusal::NativeThreadUnverified(address.clone()),
        );
        let mut ids = BTreeSet::new();
        if let Some(row) = self.stored_metaflow(address)? {
            let metaflow = row.metaflow;
            ids.extend(metaflow.past.0.into_iter().map(|id| id.0));
            if let flow_ethos::State::Awake(id) = metaflow.state {
                ids.insert(id.0);
            }
        }
        if let Some(id) = self.down(address)?.and_then(|down| down.flow_id) {
            ids.insert(id.0);
        }
        // Forget may remove the Flow row and past entry but cannot make a
        // previously bound UUID verifiably cold. The transition still names
        // that address; missing provenance is a refusal, not an empty set.
        ids.extend(
            self.engine
                .match_records(QueryPlan::all(self.flow_transitions))?
                .records()
                .iter()
                .filter(|row| &row.address == address)
                .map(|row| row.flow_id.0.clone()),
        );

        let mut threads = BTreeSet::new();
        for id in ids {
            let row = self.flow(&id)?.ok_or_else(&unverified)?;
            if row.harness_kind != HarnessKind::Codex {
                continue;
            }
            let uuid = row.session_id_option.ok_or_else(&unverified)?.0;
            let role = self.role(&id)?.ok_or_else(&unverified)?;
            let recorded_socket = match row.endpoint_selection {
                EndpointSelection::Available(endpoint) => Some(endpoint.endpoint_path.0),
                EndpointSelection::Unavailable => None,
            };
            threads.insert(PriorCodexThread { uuid, model: role.model_name.0, recorded_socket });
        }
        // Native creation precedes Flow registration. Cleanup or a lost
        // binding must not erase the UUID of an opened but unregistered seat.
        for opened in self.opened_threads()? {
            let attempt = self.launch_attempt(&opened.launch_request_id.0)?;
            if let Some(attempt) = attempt
                && &attempt.launch_profile.address == address
            {
                let uuid = opened.native_session_id.0;
                let model = attempt.launch_profile.model_name.0;
                if !threads.iter().any(|known| known.uuid == uuid && known.model == model) {
                    threads.insert(PriorCodexThread { uuid, model, recorded_socket: None });
                }
            }
        }
        Ok(threads)
    }
}

pub(crate) trait HoldsCodexToolPolicy {
    fn codex_tool_policy(&self, address: &Address) -> Result<CodexToolPolicy, StoreError>;
    fn set_codex_tool_policy(
        &self,
        setting: CodexToolPolicySetting,
        check_cold: impl FnMut(&PriorCodexThread) -> Result<(), CodexToolPolicyRefusal>,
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
        mut check_cold: impl FnMut(&PriorCodexThread) -> Result<(), CodexToolPolicyRefusal>,
    ) -> Result<ConfigurationCommit, StoreError> {
        let address = &setting.address;
        let refused = StoreError::CodexToolPolicyRefused;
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
        for prior in self.prior_codex_threads(address)? {
            check_cold(&prior).map_err(refused)?;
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
