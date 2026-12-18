//! Codex endpoint edits layered over the authored legacy pair. The empty
//! family is the old configuration; neither its records nor its pins change.
use super::*;
use crate::codex::{BuildsCodexEndpoints, CodexEndpoints};
use flow_ethos::FacultyId;
use meta_signal_flow::{CodexEndpointKey, CodexEndpointRecord, CodexEndpointSelection};
use std::collections::BTreeMap;

pub(super) const TABLE: &str = "flow_nexus_meta_codex_endpoint_settings";
pub(super) const FAMILY: &str = "flow-nexus-meta-codex-endpoint-settings";
pub(super) const SCHEMA: &str = "flow-nexus-meta-codex-endpoint-settings-v1";

#[derive(Clone, Debug, PartialEq, rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
pub(super) enum StoredCodexEndpointSetting {
    // Absence of a row inherits the legacy slot; a row without its endpoint
    // hides the slot even if Configure.Nexus is declared again.
    Endpoint(CodexEndpointKey, Option<flow_ethos::CodexEndpoint>),
    // A row with None clears the preference at this level; absence of the
    // row lets the corresponding legacy preference stand.
    Faculty(FacultyId, Option<CodexEndpointKey>),
    Default(Option<CodexEndpointKey>),
}

pub(super) trait DescribesCodexEndpointSettings {
    fn descriptor() -> TableDescriptor<StoredCodexEndpointSetting>;
    fn faculty_key(faculty_id: &FacultyId) -> RecordKey;
    fn default_key() -> RecordKey;
    fn check_endpoint_key(key: &CodexEndpointKey) -> Result<(), StoreError>;
}

impl DescribesCodexEndpointSettings for StoredCodexEndpointSetting {
    fn descriptor() -> TableDescriptor<Self> {
        TableDescriptor::new(
            TableName::new(TABLE),
            FamilyName::new(FAMILY),
            SchemaHash::for_label(SCHEMA),
        )
    }

    fn faculty_key(faculty_id: &FacultyId) -> RecordKey {
        RecordKey::new(format!("faculty:{}", faculty_id.0))
    }

    fn default_key() -> RecordKey {
        RecordKey::new("default")
    }

    fn check_endpoint_key(key: &CodexEndpointKey) -> Result<(), StoreError> {
        if matches!(key, CodexEndpointKey::Named(name) if name.0.is_empty()) {
            return Err(StoreError::ConfigureRefused(
                meta_signal_flow::ConfigureRefusal::StoreRefused,
            ));
        }
        Ok(())
    }
}

trait KeysEndpoint {
    fn settings_key(&self) -> String;
}

impl KeysEndpoint for CodexEndpointKey {
    fn settings_key(&self) -> String {
        match self {
            Self::Legacy(flow_ethos::CodexServer::First) => "endpoint:legacy:First".into(),
            Self::Legacy(flow_ethos::CodexServer::Second) => "endpoint:legacy:Second".into(),
            Self::Named(name) => format!("endpoint:named:{}", name.0),
        }
    }
}

impl EngineRecord for StoredCodexEndpointSetting {
    fn record_key(&self) -> RecordKey {
        match self {
            Self::Endpoint(key, _) => RecordKey::new(key.settings_key()),
            Self::Faculty(id, _) => Self::faculty_key(id),
            Self::Default(_) => Self::default_key(),
        }
    }
}

pub(super) trait ProjectsCodexEndpointSettings {
    fn endpoint_records(&self, runtime: &RuntimeConfiguration) -> Vec<CodexEndpointRecord>;

    fn faculty_preference(
        &self,
        entry: &flow_ethos::FacultyDirectoryEntry,
    ) -> Option<CodexEndpointSelection>;

    fn default_preference(
        &self,
        legacy: Option<flow_ethos::CodexServer>,
    ) -> Option<CodexEndpointKey>;
}

impl ProjectsCodexEndpointSettings for [StoredCodexEndpointSetting] {
    fn endpoint_records(&self, runtime: &RuntimeConfiguration) -> Vec<CodexEndpointRecord> {
        let mut records: BTreeMap<_, _> = CodexEndpoints::legacy_records(runtime)
            .into_iter()
            .map(|record| (record.codex_endpoint_key.settings_key(), record))
            .collect();
        for row in self {
            match row {
                StoredCodexEndpointSetting::Endpoint(key, Some(endpoint)) => {
                    records.insert(
                        key.settings_key(),
                        CodexEndpointRecord {
                            codex_endpoint_key: key.clone(),
                            codex_endpoint: endpoint.clone(),
                        },
                    );
                }
                StoredCodexEndpointSetting::Endpoint(key, None) => {
                    records.remove(&key.settings_key());
                }
                _ => {}
            }
        }
        records.into_values().collect()
    }

    fn faculty_preference(
        &self,
        entry: &flow_ethos::FacultyDirectoryEntry,
    ) -> Option<CodexEndpointSelection> {
        let preference = self
            .iter()
            .find_map(|row| match row {
                StoredCodexEndpointSetting::Faculty(id, key) if id == &entry.faculty_id => {
                    Some(key.clone())
                }
                _ => None,
            })
            .or_else(|| {
                entry
                    .codex_server_option
                    .clone()
                    .map(CodexEndpointKey::Legacy)
                    .map(Some)
            });
        preference.map(|codex_endpoint_key_option| CodexEndpointSelection {
            faculty: entry.faculty.clone(),
            codex_endpoint_key_option,
        })
    }

    fn default_preference(
        &self,
        legacy: Option<flow_ethos::CodexServer>,
    ) -> Option<CodexEndpointKey> {
        self.iter()
            .find_map(|row| match row {
                StoredCodexEndpointSetting::Default(key) => Some(key.clone()),
                _ => None,
            })
            .unwrap_or_else(|| legacy.map(CodexEndpointKey::Legacy))
    }
}

pub(crate) trait ReadsCodexEndpointSettings {
    fn codex_endpoint_records(&self) -> Result<Vec<CodexEndpointRecord>, StoreError>;
    fn selected_codex_endpoint(
        &self,
        address: &Address,
    ) -> Result<Option<CodexEndpointKey>, StoreError>;
}

impl ReadsCodexEndpointSettings for FlowStore {
    fn codex_endpoint_records(&self) -> Result<Vec<CodexEndpointRecord>, StoreError> {
        let tables = &self.meta_configuration_tables;
        loop {
            let nexus = self.engine.match_records(QueryPlan::all(tables.nexus))?;
            let settings = self
                .engine
                .match_records(QueryPlan::all(tables.codex_endpoint_settings))?;
            let runtime = self.engine.match_records(QueryPlan::key(
                self.runtime_configuration,
                RecordKey::new(RUNTIME_CONFIGURATION_KEY),
            ))?;
            let marker = nexus.database_marker();
            if settings.database_marker() != marker || runtime.database_marker() != marker {
                continue;
            }
            let runtime = match (nexus.records(), runtime.records()) {
                ([stored], _) => RuntimeConfiguration::from(&stored.configure_nexus),
                ([], [runtime]) => runtime.clone(),
                _ => return Err(StoreError::StateInvariant),
            };
            return Ok(settings.records().endpoint_records(&runtime));
        }
    }

    fn selected_codex_endpoint(
        &self,
        address: &Address,
    ) -> Result<Option<CodexEndpointKey>, StoreError> {
        let tables = &self.meta_configuration_tables;
        loop {
            let faculties = self
                .engine
                .match_records(QueryPlan::all(tables.faculties))?;
            let legacy = self
                .engine
                .match_records(QueryPlan::all(tables.faculty_settings))?;
            let settings = self
                .engine
                .match_records(QueryPlan::all(tables.codex_endpoint_settings))?;
            let marker = settings.database_marker();
            if faculties.database_marker() != marker || legacy.database_marker() != marker {
                continue;
            }
            let legacy_default = match legacy.records() {
                [] => None,
                [row] => row.default_codex_server.clone(),
                _ => return Err(StoreError::StateInvariant),
            };
            let own = faculties
                .records()
                .iter()
                .find(|stored| &stored.entry.address == address)
                .and_then(|stored| settings.records().faculty_preference(&stored.entry))
                .and_then(|selection| selection.codex_endpoint_key_option);
            return Ok(own.or_else(|| settings.records().default_preference(legacy_default)));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use flow_ethos::{CodexServer, Faculty, Target};
    use meta_signal_flow::{CodexEndpointName, NextCodexServer_Data};

    #[test]
    fn legacy_selector_edits_replace_overrides_even_when_the_legacy_value_is_unchanged() {
        let scratch = tempfile::tempdir().unwrap();
        let defaults = DefaultConfiguration {
            home: scratch.path().join("home"),
            runtime_directory: scratch.path().join("run"),
        };
        let path = scratch.path().join("flow.sema");
        let store = FlowStore::open_seeded(&path, &defaults).unwrap();
        let faculty = Faculty {
            role: flow_ethos::Role::Code,
            domain: flow_ethos::Domain::System,
        };
        let address = Address {
            aspect: flow_ethos::Aspect::Mind,
            topic: flow_ethos::Topic("selectorTest".into()),
            model: flow_ethos::Model::Sol,
        };
        let legacy = CodexEndpointKey::Legacy(CodexServer::First);
        let named = CodexEndpointKey::Named(CodexEndpointName("additional".into()));
        store
            .engine
            .assert(Assertion::new(
                store.meta_configuration_tables.faculties,
                faculties::StoredFaculty {
                    entry: flow_ethos::FacultyDirectoryEntry {
                        faculty_id: FacultyId("selector-test".into()),
                        faculty: faculty.clone(),
                        address: address.clone(),
                        former: flow_ethos::Former(Vec::new()),
                        model: flow_ethos::Model::Sol,
                        codex_server_option: Some(CodexServer::First),
                    },
                },
            ))
            .unwrap();

        let selection = |key| {
            ConfigurationChange::NextCodexEndpoint(CodexEndpointSelection {
                faculty: faculty.clone(),
                codex_endpoint_key_option: key,
            })
        };
        let legacy_next = || {
            ConfigurationChange::NextCodexServer(NextCodexServer_Data {
                target: Target::Named(faculty.clone()),
                codex_server_option: Some(CodexServer::First),
            })
        };
        let legacy_default = || ConfigurationChange::DefaultCodexServer(Some(CodexServer::Second));
        store.configure_change(legacy_default()).unwrap();
        store
            .configure_change(selection(Some(named.clone())))
            .unwrap();
        assert_eq!(
            store.selected_codex_endpoint(&address).unwrap(),
            Some(named.clone())
        );
        assert!(matches!(
            store.configure_change(legacy_next()).unwrap(),
            ConfigurationCommit::Written
        ));
        assert_eq!(
            store.selected_codex_endpoint(&address).unwrap(),
            Some(legacy)
        );
        store.configure_change(selection(None)).unwrap();
        store
            .configure_change(ConfigurationChange::DefaultCodexEndpoint(Some(
                named.clone(),
            )))
            .unwrap();
        assert_eq!(
            store.selected_codex_endpoint(&address).unwrap(),
            Some(named)
        );
        assert!(matches!(
            store.configure_change(legacy_default()).unwrap(),
            ConfigurationCommit::Written
        ));
        drop(store);
        let reopened = FlowStore::open_seeded(&path, &defaults).unwrap();
        assert_eq!(
            reopened.selected_codex_endpoint(&address).unwrap(),
            Some(CodexEndpointKey::Legacy(CodexServer::Second))
        );
    }
}
