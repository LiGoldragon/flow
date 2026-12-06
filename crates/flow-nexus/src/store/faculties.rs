//! The faculty directory: one additive Memory family of faculties, keyed by
//! their FacultyId, and one row of the names added while the Nexus runs and
//! the default Codex server. An earlier store has neither; its open seeds a
//! faculty for every Address it holds, so every present Address has one id
//! from its first open on.
//!
//! The Address a faculty was stored under stays its storage key: every
//! other family keeps reading and writing it as before. A Target, a name or
//! that Address, is resolved to it before anything else is done.

use super::{
    ConfigurationCommit, EngineRecord, FamilyName, FlowStore, MemoryDefinition, MemoryVersion,
    MetaConfigurationTables, QueryPlan, ReadsFlowMemory, RecordKey, SchemaHash, StoreError,
    TableDescriptor, TableName, WritingEngine,
};
use flow_ethos::{
    Address, CodexServer, Faculty, FacultyId, Former, Model, Registry, Role, Target,
    VariantName,
};
use meta_signal_flow::{ConfigurationChange, ConfigureRefusal};

pub(super) const TABLE: &str = "flow_nexus_meta_faculties";
pub(super) const FAMILY: &str = "flow-nexus-meta-faculties";
pub(super) const SCHEMA: &str = "flow-nexus-meta-faculties-v1";
pub(super) const SETTINGS_TABLE: &str = "flow_nexus_meta_faculty_settings";
pub(super) const SETTINGS_FAMILY: &str = "flow-nexus-meta-faculty-settings";
pub(super) const SETTINGS_SCHEMA: &str = "flow-nexus-meta-faculty-settings-v1";

/// One faculty, under its id.
#[derive(Clone, Debug, PartialEq, rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
pub(crate) struct StoredFaculty {
    pub(crate) faculty: Faculty,
}

impl EngineRecord for StoredFaculty {
    fn record_key(&self) -> RecordKey {
        RecordKey::new(self.faculty.faculty_id.0.as_str())
    }
}

impl MemoryDefinition for StoredFaculty {
    fn memory_version() -> MemoryVersion {
        MemoryVersion::new(1)
    }

    fn schema_hash() -> SchemaHash {
        SchemaHash::for_label(SCHEMA)
    }
}

/// The roles and domains added while the Nexus runs, and the Codex server
/// of a faculty that names none: one row.
#[derive(Clone, Debug, Default, PartialEq, rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
pub(crate) struct StoredFacultySettings {
    registry: Registry,
    default_codex_server: Option<CodexServer>,
}

impl EngineRecord for StoredFacultySettings {
    fn record_key(&self) -> RecordKey {
        RecordKey::new(SETTINGS_FAMILY)
    }
}

impl MemoryDefinition for StoredFacultySettings {
    fn memory_version() -> MemoryVersion {
        MemoryVersion::new(1)
    }

    fn schema_hash() -> SchemaHash {
        SchemaHash::for_label(SETTINGS_SCHEMA)
    }
}

pub(super) trait DescribesFacultyTables: Sized {
    fn descriptor() -> TableDescriptor<Self>;
}

impl DescribesFacultyTables for StoredFaculty {
    fn descriptor() -> TableDescriptor<Self> {
        TableDescriptor::new(
            TableName::new(TABLE),
            FamilyName::new(FAMILY),
            Self::schema_hash(),
        )
    }
}

impl DescribesFacultyTables for StoredFacultySettings {
    fn descriptor() -> TableDescriptor<Self> {
        TableDescriptor::new(
            TableName::new(SETTINGS_TABLE),
            FamilyName::new(SETTINGS_FAMILY),
            Self::schema_hash(),
        )
    }
}

/// Every faculty, read at once: the directory a Target is resolved in.
pub(crate) struct FacultyDirectory(Vec<Faculty>);

pub(crate) trait ResolvesInDirectory {
    /// The faculty a Target names: by its Address, its name, or a name it
    /// has had.
    fn resolve(&self, target: &Target) -> Option<&Faculty>;
    /// The faculty that holds `role`, as its name or a former one.
    fn holder_of(&self, role: &Role) -> Option<&Faculty>;
    fn stored_under(&self, address: &Address) -> Option<&Faculty>;
    /// The Address of every faculty, in the directory's order.
    fn addresses(&self) -> Vec<Address>;
}

impl ResolvesInDirectory for FacultyDirectory {
    fn resolve(&self, target: &Target) -> Option<&Faculty> {
        match target {
            Target::Addressed(address) => self.stored_under(address),
            Target::Named(role) => self.holder_of(role),
        }
    }

    fn holder_of(&self, role: &Role) -> Option<&Faculty> {
        self.0.iter().find(|faculty| {
            faculty.role_option.as_ref() == Some(role) || faculty.former.0.contains(role)
        })
    }

    fn stored_under(&self, address: &Address) -> Option<&Faculty> {
        self.0.iter().find(|faculty| &faculty.address == address)
    }

    fn addresses(&self) -> Vec<Address> {
        self.0.iter().map(|faculty| faculty.address.clone()).collect()
    }
}

/// What the rest of the Nexus asks of the directory.
pub(crate) trait ReadsFaculties {
    fn faculty_directory(&self) -> Result<FacultyDirectory, StoreError>;
    /// The Address a Target names, the faculty's storage key; None when no
    /// faculty answers to it.
    fn resolve_target(&self, target: &Target) -> Result<Option<Address>, StoreError>;
    /// The current name of the faculty stored under `address`, if it has one.
    fn faculty_name(&self, address: &Address) -> Result<Option<Role>, StoreError>;
    /// The model the faculty's next fresh thread runs: its own, or, for an
    /// Address with no faculty yet, the Address's.
    fn next_model(&self, address: &Address) -> Result<Model, StoreError>;
    /// The Codex server the faculty's next fresh thread runs on: its own,
    /// else the default, else none named.
    fn next_codex_server(&self, address: &Address) -> Result<Option<CodexServer>, StoreError>;
    /// The meta answer to Faculties.
    fn faculties_answer(&self) -> Result<meta_signal_flow::FacultyDirectory, StoreError>;
}

trait ReadsFacultyRows {
    fn faculty_rows(
        engine: &WritingEngine,
        tables: &MetaConfigurationTables,
    ) -> Result<Vec<Faculty>, StoreError>;
    fn faculty_settings(
        engine: &WritingEngine,
        tables: &MetaConfigurationTables,
    ) -> Result<StoredFacultySettings, StoreError>;
}

impl ReadsFacultyRows for FlowStore {
    fn faculty_rows(
        engine: &WritingEngine,
        tables: &MetaConfigurationTables,
    ) -> Result<Vec<Faculty>, StoreError> {
        Ok(engine
            .match_records(QueryPlan::all(tables.faculties))?
            .records()
            .iter()
            .map(|stored| stored.faculty.clone())
            .collect())
    }

    fn faculty_settings(
        engine: &WritingEngine,
        tables: &MetaConfigurationTables,
    ) -> Result<StoredFacultySettings, StoreError> {
        let rows = engine.match_records(QueryPlan::all(tables.faculty_settings))?;
        match rows.records() {
            [] => Ok(StoredFacultySettings::default()),
            [settings] => Ok(settings.clone()),
            _ => Err(StoreError::StateInvariant),
        }
    }
}

impl ReadsFaculties for FlowStore {
    fn faculty_directory(&self) -> Result<FacultyDirectory, StoreError> {
        Ok(FacultyDirectory(Self::faculty_rows(
            &self.engine,
            &self.meta_configuration_tables,
        )?))
    }

    fn resolve_target(&self, target: &Target) -> Result<Option<Address>, StoreError> {
        let directory = self.faculty_directory()?;
        Ok(match (directory.resolve(target), target) {
            (Some(faculty), _) => Some(faculty.address.clone()),
            // An Address no faculty holds yet is read as itself, as before.
            (None, Target::Addressed(address)) => Some(address.clone()),
            (None, Target::Named(_)) => None,
        })
    }

    fn faculty_name(&self, address: &Address) -> Result<Option<Role>, StoreError> {
        Ok(self
            .faculty_directory()?
            .stored_under(address)
            .and_then(|faculty| faculty.role_option.clone()))
    }

    fn next_model(&self, address: &Address) -> Result<Model, StoreError> {
        Ok(self
            .faculty_directory()?
            .stored_under(address)
            .map(|faculty| faculty.model.clone())
            .unwrap_or_else(|| address.model.clone()))
    }

    fn next_codex_server(&self, address: &Address) -> Result<Option<CodexServer>, StoreError> {
        let own = self
            .faculty_directory()?
            .stored_under(address)
            .and_then(|faculty| faculty.codex_server_option.clone());
        Ok(match own {
            Some(server) => Some(server),
            None => {
                Self::faculty_settings(&self.engine, &self.meta_configuration_tables)?
                    .default_codex_server
            }
        })
    }

    fn faculties_answer(&self) -> Result<meta_signal_flow::FacultyDirectory, StoreError> {
        let settings = Self::faculty_settings(&self.engine, &self.meta_configuration_tables)?;
        Ok(meta_signal_flow::FacultyDirectory {
            directory: meta_signal_flow::Directory(self.faculty_directory()?.0),
            added_roles: meta_signal_flow::AddedRoles(settings.registry.roles.added().to_vec()),
            added_domains: meta_signal_flow::AddedDomains(
                settings.registry.domains.added().to_vec(),
            ),
            default_server: meta_signal_flow::DefaultServer(settings.default_codex_server),
        })
    }
}

/// Every Address the store holds, declared or running, gets a faculty: a
/// fresh id, no name, the Address's own model and no server of its own. One
/// atomic commit; an Address that has one is left as it is.
pub(crate) trait SeedsFaculties {
    fn seed_faculties(&self) -> Result<ConfigurationCommit, StoreError>;
}

impl SeedsFaculties for FlowStore {
    fn seed_faculties(&self) -> Result<ConfigurationCommit, StoreError> {
        let tables = &self.meta_configuration_tables;
        let mut held = Self::faculty_rows(&self.engine, tables)?;
        let mut addresses: Vec<Address> = self
            .engine
            .match_records(QueryPlan::all(tables.metaflows))?
            .records()
            .iter()
            .map(|stored| stored.configure_metaflow.address.clone())
            .collect();
        addresses.extend(
            self.engine
                .match_records(QueryPlan::all(self.metaflows))?
                .records()
                .iter()
                .map(|stored| stored.metaflow.address.clone()),
        );
        let mut commit = self.engine.begin_atomic_commit();
        let mut seeded = false;
        for address in addresses {
            if held.iter().any(|faculty| faculty.address == address) {
                continue;
            }
            let faculty_id = loop {
                let drawn = FacultyId(self.request_id_drawer.draw_request_id()?.0);
                if !held.iter().any(|faculty| faculty.faculty_id == drawn) {
                    break drawn;
                }
            };
            let faculty = Faculty {
                faculty_id,
                model: address.model.clone(),
                address,
                role_option: None,
                former: Former(Vec::new()),
                codex_server_option: None,
            };
            commit = commit.assert(
                tables.faculties,
                StoredFaculty {
                    faculty: faculty.clone(),
                },
            );
            held.push(faculty);
            seeded = true;
        }
        if !seeded {
            return Ok(ConfigurationCommit::Unchanged);
        }
        self.engine.commit_atomic(commit)?;
        Ok(ConfigurationCommit::Written)
    }
}

/// Whether a Configure declares permaflows, after which new Addresses are
/// seeded.
pub(crate) trait NamesFacultyChange {
    fn declares_permaflows(&self) -> bool;
}

impl NamesFacultyChange for ConfigurationChange {
    fn declares_permaflows(&self) -> bool {
        matches!(
            self,
            ConfigurationChange::Permaflow(_) | ConfigurationChange::Metaflows(_)
        )
    }
}

/// One Configure of the directory, in one atomic commit. Configures are
/// taken one at a time, so the directory read here is the one written over.
pub(super) trait ConfiguresFaculties {
    fn configure_faculty(
        engine: &WritingEngine,
        tables: &MetaConfigurationTables,
        change: ConfigurationChange,
    ) -> Result<ConfigurationCommit, StoreError>;
}

trait WritesFacultyRow {
    fn write_faculty(
        engine: &WritingEngine,
        tables: &MetaConfigurationTables,
        before: &Faculty,
        after: Faculty,
    ) -> Result<ConfigurationCommit, StoreError>;
    fn write_settings(
        engine: &WritingEngine,
        tables: &MetaConfigurationTables,
        settings: StoredFacultySettings,
    ) -> Result<ConfigurationCommit, StoreError>;
}

impl WritesFacultyRow for FlowStore {
    fn write_faculty(
        engine: &WritingEngine,
        tables: &MetaConfigurationTables,
        before: &Faculty,
        after: Faculty,
    ) -> Result<ConfigurationCommit, StoreError> {
        if before == &after {
            return Ok(ConfigurationCommit::Unchanged);
        }
        let commit = engine
            .begin_atomic_commit()
            .mutate(tables.faculties, StoredFaculty { faculty: after });
        engine.commit_atomic(commit)?;
        Ok(ConfigurationCommit::Written)
    }

    fn write_settings(
        engine: &WritingEngine,
        tables: &MetaConfigurationTables,
        settings: StoredFacultySettings,
    ) -> Result<ConfigurationCommit, StoreError> {
        Self::replace_configuration_family(engine, tables.faculty_settings, vec![settings])
    }
}

trait RefusesFaculty {
    fn refused(self) -> StoreError;
}

impl RefusesFaculty for ConfigureRefusal {
    fn refused(self) -> StoreError {
        StoreError::ConfigureRefused(self)
    }
}

impl ConfiguresFaculties for FlowStore {
    fn configure_faculty(
        engine: &WritingEngine,
        tables: &MetaConfigurationTables,
        change: ConfigurationChange,
    ) -> Result<ConfigurationCommit, StoreError> {
        let directory = FacultyDirectory(Self::faculty_rows(engine, tables)?);
        let mut settings = Self::faculty_settings(engine, tables)?;
        let found = |target: &Target| {
            directory
                .resolve(target)
                .cloned()
                .ok_or_else(|| ConfigureRefusal::UnknownFaculty(target.clone()).refused())
        };
        match change {
            ConfigurationChange::Rename(rename) => {
                let faculty = found(&rename.target)?;
                let name = rename.role;
                if let Err(never) = settings.registry.admits(&name) {
                    return Err(ConfigureRefusal::NameUnregistered(never.0).refused());
                }
                if faculty.role_option.as_ref() == Some(&name) {
                    return Ok(ConfigurationCommit::Unchanged);
                }
                if let Some(holder) = directory.holder_of(&name) {
                    if holder.faculty_id != faculty.faculty_id {
                        return Err(ConfigureRefusal::NameTaken(name).refused());
                    }
                }
                let mut renamed = faculty.clone();
                renamed.former.0.retain(|former| former != &name);
                if let Some(current) = renamed.role_option.replace(name) {
                    renamed.former.0.push(current);
                }
                Self::write_faculty(engine, tables, &faculty, renamed)
            }
            ConfigurationChange::NextModel(next) => {
                let faculty = found(&next.target)?;
                let mut changed = faculty.clone();
                changed.model = next.model;
                Self::write_faculty(engine, tables, &faculty, changed)
            }
            ConfigurationChange::NextCodexServer(next) => {
                let faculty = found(&next.target)?;
                let mut changed = faculty.clone();
                changed.codex_server_option = next.codex_server_option;
                Self::write_faculty(engine, tables, &faculty, changed)
            }
            ConfigurationChange::DefaultCodexServer(server) => {
                settings.default_codex_server = server;
                Self::write_settings(engine, tables, settings)
            }
            ConfigurationChange::Roles(words) => {
                Self::add_words(engine, tables, settings, words, Registers::Roles)
            }
            ConfigurationChange::Domains(words) => {
                Self::add_words(engine, tables, settings, words, Registers::Domains)
            }
            _ => Err(StoreError::StateInvariant),
        }
    }
}

/// Which of the two extensible enums a Configure adds to.
enum Registers {
    Roles,
    Domains,
}

trait AddsWords {
    fn add_words(
        engine: &WritingEngine,
        tables: &MetaConfigurationTables,
        settings: StoredFacultySettings,
        words: Vec<VariantName>,
        registers: Registers,
    ) -> Result<ConfigurationCommit, StoreError>;
}

impl AddsWords for FlowStore {
    /// Each word is added once; one already added is kept, and a fixed
    /// word is refused before anything is written.
    fn add_words(
        engine: &WritingEngine,
        tables: &MetaConfigurationTables,
        mut settings: StoredFacultySettings,
        words: Vec<VariantName>,
        registers: Registers,
    ) -> Result<ConfigurationCommit, StoreError> {
        use flow_ethos::AdditionRefusal;
        for word in words {
            let added = match registers {
                Registers::Roles => settings.registry.roles.add(word),
                Registers::Domains => settings.registry.domains.add(word),
            };
            match added {
                Ok(()) | Err(AdditionRefusal::AlreadyAdded(_)) => {}
                Err(AdditionRefusal::Fixed(word)) => {
                    return Err(ConfigureRefusal::VariantFixed(word).refused());
                }
            }
        }
        Self::write_settings(engine, tables, settings)
    }
}

/// What a thread already running keeps: the model it was launched with. A
/// NextModel changes the next fresh thread alone, so a running thread is
/// still admitted at its Address on the model it runs.
pub(crate) trait AdmitsIncarnationModel {
    /// Whether the thread `flow_id`, running `native`, belongs at
    /// `address`. A thread Flow launched is admitted on the model its launch
    /// recorded, whatever the faculty's next model is now. A thread with no
    /// recorded launch, one adopted, is admitted on the native model of the
    /// Model it is stored under, never on the faculty's next model.
    fn admits_native_model(
        &self,
        address: &Address,
        flow_id: &str,
        native: &str,
    ) -> Result<bool, StoreError>;
    /// The effort a thread at `address` resumed on `native` keeps.
    fn incarnation_effort(&self, address: &Address, native: &str) -> Result<String, StoreError>;
}

trait ReadsNativeModels {
    fn native_of(&self, model: &Model) -> Result<Option<String>, StoreError>;
    fn model_running(&self, native: &str) -> Result<Option<Model>, StoreError>;
}

impl ReadsNativeModels for FlowStore {
    fn native_of(&self, model: &Model) -> Result<Option<String>, StoreError> {
        Ok(self
            .engine
            .match_records(QueryPlan::key(
                self.meta_configuration_tables.models,
                RecordKey::new(FlowStore::model_record_key(model)),
            ))?
            .records()
            .first()
            .map(|stored| stored.configure_model.native.0.clone()))
    }

    fn model_running(&self, native: &str) -> Result<Option<Model>, StoreError> {
        Ok(self
            .engine
            .match_records(QueryPlan::all(self.meta_configuration_tables.models))?
            .records()
            .iter()
            .find(|stored| stored.configure_model.native.0 == native)
            .map(|stored| stored.configure_model.model.clone()))
    }
}

impl AdmitsIncarnationModel for FlowStore {
    fn admits_native_model(
        &self,
        address: &Address,
        flow_id: &str,
        native: &str,
    ) -> Result<bool, StoreError> {
        use super::ReadsLaunchAttempt;
        let launched = match self.launch_requests_bound_to(flow_id)?.pop() {
            Some(launch_request_id) => self
                .composable_launch_profile(&launch_request_id)?
                .map(|profile| profile.model_name.0),
            None => None,
        };
        Ok(match launched {
            Some(launched) => launched == native,
            // A next model is no right to bind: an adopted thread is
            // admitted on the Model it is stored under alone.
            None => self.native_of(&address.model)?.as_deref() == Some(native),
        })
    }

    fn incarnation_effort(&self, address: &Address, native: &str) -> Result<String, StoreError> {
        use super::effort_configuration::ReadsEffort;
        match self.model_running(native)? {
            Some(model) => self.effort_of_model(address, &model),
            None => self.configured_effort(address),
        }
    }
}
