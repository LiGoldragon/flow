//! Account reset routing is not a faculty launch preference.
use super::*;
use meta_signal_flow::{CodexEndpointKey, CodexEndpointRecord};

pub(super) const TABLE: &str = "flow_nexus_meta_codex_reset_endpoint";
pub(super) const FAMILY: &str = "flow-nexus-meta-codex-reset-endpoint";
pub(super) const SCHEMA: &str = "flow-nexus-meta-codex-reset-endpoint-v1";

#[derive(Clone, Debug, PartialEq, rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
pub(super) struct StoredCodexResetEndpoint {
    pub(super) key: Option<CodexEndpointKey>,
}

pub(super) trait DescribesCodexResetEndpoint {
    fn descriptor() -> TableDescriptor<StoredCodexResetEndpoint>;
}

impl DescribesCodexResetEndpoint for StoredCodexResetEndpoint {
    fn descriptor() -> TableDescriptor<Self> {
        TableDescriptor::new(
            TableName::new(TABLE),
            FamilyName::new(FAMILY),
            SchemaHash::for_label(SCHEMA),
        )
    }
}

impl EngineRecord for StoredCodexResetEndpoint {
    fn record_key(&self) -> RecordKey {
        RecordKey::new("consume-reset")
    }
}

pub(crate) struct CodexResetSelection {
    pub(crate) explicit: Option<CodexEndpointKey>,
    pub(crate) endpoint: Option<CodexEndpointRecord>,
}

pub(crate) trait SelectsCodexReset {
    /// Resolve the override or default and the endpoint declared there from
    /// one Matrix version. A missing endpoint never redirects to another.
    fn codex_reset_selection(&self) -> Result<CodexResetSelection, StoreError>;
}

impl SelectsCodexReset for FlowStore {
    fn codex_reset_selection(&self) -> Result<CodexResetSelection, StoreError> {
        let tables = &self.meta_configuration_tables;
        loop {
            let reset = self
                .engine
                .match_records(QueryPlan::all(tables.codex_reset_endpoint))?;
            let settings = self
                .engine
                .match_records(QueryPlan::all(tables.codex_endpoint_settings))?;
            let defaults = self
                .engine
                .match_records(QueryPlan::all(tables.faculty_settings))?;
            let nexus = self.engine.match_records(QueryPlan::all(tables.nexus))?;
            let runtime = self.engine.match_records(QueryPlan::key(
                self.runtime_configuration,
                RecordKey::new(RUNTIME_CONFIGURATION_KEY),
            ))?;
            let marker = reset.database_marker();
            if settings.database_marker() != marker
                || defaults.database_marker() != marker
                || nexus.database_marker() != marker
                || runtime.database_marker() != marker
            {
                continue;
            }
            let explicit = match reset.records() {
                [] => None,
                [row] => row.key.clone(),
                _ => return Err(StoreError::StateInvariant),
            };
            let legacy_default = match defaults.records() {
                [] => None,
                [row] => row.default_codex_server.clone(),
                _ => return Err(StoreError::StateInvariant),
            };
            let runtime = match (nexus.records(), runtime.records()) {
                ([stored], _) => RuntimeConfiguration::from(&stored.configure_nexus),
                ([], [runtime]) => runtime.clone(),
                _ => return Err(StoreError::StateInvariant),
            };
            let selected = explicit
                .clone()
                .or_else(|| settings.records().default_preference(legacy_default));
            let endpoint = selected.and_then(|key| {
                settings
                    .records()
                    .endpoint_records(&runtime)
                    .into_iter()
                    .find(|record| record.codex_endpoint_key == key)
            });
            return Ok(CodexResetSelection { explicit, endpoint });
        }
    }
}
