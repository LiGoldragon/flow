//! The faculty directory: one additive Memory family of faculties, keyed by
//! their FacultyId, and one row of the names added while the Nexus runs and
//! the default Codex server. Every faculty is named by its declaration: a
//! permaflow declared under a name no faculty holds becomes a faculty under
//! that name, and no faculty is made without one. The names a Configure
//! declares are checked whole before anything is written. Rename alone
//! changes a name, and it rekeys every row held under the old one.
//!
//! A faculty's name is the key every other family keeps it under. A name,
//! its current one or one it has had, is resolved to the faculty's current
//! name before anything else is done.

use super::codex_endpoint_settings::{DescribesCodexEndpointSettings, StoredCodexEndpointSetting};
use super::effort_configuration::NativeEffort;
use super::{
    ConfigurationCommit, EngineRecord, FamilyName, FlowStore, MemoryDefinition, MemoryVersion,
    MetaConfigurationTables, QueryPlan, ReadsFlowMemory, RecordKey, SchemaHash, StoreError,
    TableDescriptor, TableName, WritingEngine,
};
use flow_ethos::{
    CodexServer, Faculty, FacultyDirectoryEntry, FacultyId, Former, Model, NameOrdering,
    OpenEnumRegistering, Registry, State, VariantName,
};
use meta_signal_flow::{
    Change, ConfigurationChange, ConfigureMetaflow, ConfigureRefusal, Permaflow,
};

pub(super) const TABLE: &str = "flow_nexus_meta_faculties";
pub(super) const FAMILY: &str = "flow-nexus-meta-faculties";
pub(super) const SCHEMA: &str = "flow-nexus-meta-faculties-v3";
pub(super) const SETTINGS_TABLE: &str = "flow_nexus_meta_faculty_settings";
pub(super) const SETTINGS_FAMILY: &str = "flow-nexus-meta-faculty-settings";
pub(super) const SETTINGS_SCHEMA: &str = "flow-nexus-meta-faculty-settings-v1";

/// One faculty, under its id.
#[derive(Clone, Debug, PartialEq, rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
pub(crate) struct StoredFaculty {
    pub(crate) entry: FacultyDirectoryEntry,
}

impl EngineRecord for StoredFaculty {
    fn record_key(&self) -> RecordKey {
        RecordKey::new(self.entry.faculty_id.0.as_str())
    }
}

impl MemoryDefinition for StoredFaculty {
    fn memory_version() -> MemoryVersion {
        MemoryVersion::new(3)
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
    pub(super) default_codex_server: Option<CodexServer>,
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

/// Every faculty, read at once: the directory a name is resolved in.
pub(crate) struct FacultyDirectory(Vec<FacultyDirectoryEntry>);

pub(crate) trait ResolvesInDirectory {
    /// The faculty that holds `name`, as its current name or one it has had.
    fn resolve(&self, name: &Faculty) -> Option<&FacultyDirectoryEntry>;
    /// The faculty whose current name is `name`.
    fn named(&self, name: &Faculty) -> Option<&FacultyDirectoryEntry>;
}

impl ResolvesInDirectory for FacultyDirectory {
    fn resolve(&self, name: &Faculty) -> Option<&FacultyDirectoryEntry> {
        self.0
            .iter()
            .find(|entry| &entry.faculty == name || entry.former.0.contains(name))
    }

    fn named(&self, name: &Faculty) -> Option<&FacultyDirectoryEntry> {
        self.0.iter().find(|entry| &entry.faculty == name)
    }
}

/// A faculty given `name` by Rename: the name it leaves is kept in Former,
/// and a former name taken back leaves Former.
pub(super) trait TakesName {
    fn renamed(&self, name: Faculty) -> FacultyDirectoryEntry;
}

impl TakesName for FacultyDirectoryEntry {
    fn renamed(&self, name: Faculty) -> FacultyDirectoryEntry {
        let mut renamed = self.clone();
        if renamed.faculty != name {
            let left = std::mem::replace(&mut renamed.faculty, name);
            renamed.former.0.retain(|former| former != &renamed.faculty);
            renamed.former.0.push(left);
        }
        renamed
    }
}

pub(crate) trait ReadsFaculties {
    fn faculty_directory(&self) -> Result<FacultyDirectory, StoreError>;
    /// The current name of the faculty `name` names, its current name or
    /// one it has had; None when no faculty answers to it.
    fn resolve_faculty(&self, name: &Faculty) -> Result<Option<Faculty>, StoreError>;
    /// The model the faculty's next fresh thread runs: its directory
    /// entry's, which every faculty has; a faculty with no entry is refused
    /// as unknown.
    fn next_model(&self, faculty: &Faculty) -> Result<Model, StoreError>;
    /// Named definitions, from one view of the directory and its declarations.
    fn permaflow_definitions(&self) -> Result<Vec<Permaflow>, StoreError>;
    /// The meta answer to Faculties.
    fn faculties_answer(&self) -> Result<meta_signal_flow::FacultyDirectory, StoreError>;
}

trait ReadsFacultyRows {
    fn faculty_rows(
        engine: &WritingEngine,
        tables: &MetaConfigurationTables,
    ) -> Result<Vec<FacultyDirectoryEntry>, StoreError>;
    fn faculty_declarations(
        engine: &WritingEngine,
        tables: &MetaConfigurationTables,
    ) -> Result<Vec<ConfigureMetaflow>, StoreError>;
    fn faculty_settings(
        engine: &WritingEngine,
        tables: &MetaConfigurationTables,
    ) -> Result<StoredFacultySettings, StoreError>;
}

impl ReadsFacultyRows for FlowStore {
    fn faculty_rows(
        engine: &WritingEngine,
        tables: &MetaConfigurationTables,
    ) -> Result<Vec<FacultyDirectoryEntry>, StoreError> {
        Ok(engine
            .match_records(QueryPlan::all(tables.faculties))?
            .records()
            .iter()
            .map(|stored| stored.entry.clone())
            .collect())
    }

    fn faculty_declarations(
        engine: &WritingEngine,
        tables: &MetaConfigurationTables,
    ) -> Result<Vec<ConfigureMetaflow>, StoreError> {
        Ok(engine
            .match_records(QueryPlan::all(tables.metaflows))?
            .records()
            .iter()
            .map(|stored| stored.configure_metaflow.clone())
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

    fn resolve_faculty(&self, name: &Faculty) -> Result<Option<Faculty>, StoreError> {
        Ok(self
            .faculty_directory()?
            .resolve(name)
            .map(|entry| entry.faculty.clone()))
    }

    fn next_model(&self, faculty: &Faculty) -> Result<Model, StoreError> {
        self.faculty_directory()?
            .named(faculty)
            .map(|entry| entry.model.clone())
            .ok_or_else(|| StoreError::UnknownPermaflow(faculty.clone()))
    }

    fn permaflow_definitions(&self) -> Result<Vec<Permaflow>, StoreError> {
        let directory = self.faculty_directory()?;
        let mut definitions =
            Self::faculty_declarations(&self.engine, &self.meta_configuration_tables)?
                .into_iter()
                .filter_map(|declaration| {
                    let entry = directory.named(&declaration.faculty)?;
                    Some(declaration.named_definition(entry))
                })
                .collect::<Vec<_>>();
        definitions.sort_by_key(|definition| definition.faculty.listing_place());
        Ok(definitions)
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

/// The two listings of the ordinary socket, both read from the directory:
/// every faculty it holds, by its name, and each with the flow it is Awake
/// as, or Asleep when no flow of it runs. Both are in the names' order.
pub(crate) trait ListsFaculties {
    fn listed_faculties(&self) -> Result<Vec<Faculty>, StoreError>;
    fn listed_with_ids(&self) -> Result<Vec<signal_flow::Metaflow>, StoreError>;
}

impl ListsFaculties for FlowStore {
    fn listed_faculties(&self) -> Result<Vec<Faculty>, StoreError> {
        let mut names: Vec<Faculty> = self
            .faculty_directory()?
            .0
            .into_iter()
            .map(|entry| entry.faculty)
            .collect();
        names.sort_by_key(NameOrdering::listing_place);
        Ok(names)
    }

    fn listed_with_ids(&self) -> Result<Vec<signal_flow::Metaflow>, StoreError> {
        let running = self.engine.match_records(QueryPlan::all(self.metaflows))?;
        let marker = running.database_marker();
        let mut entries = self.faculty_directory()?.0;
        if self.engine.current_database_marker()? != marker {
            return Err(StoreError::MetaflowReadViewChanged);
        }
        entries.sort_by_key(|entry| entry.faculty.listing_place());
        Ok(entries
            .into_iter()
            .map(|entry| signal_flow::Metaflow {
                state: running
                    .records()
                    .iter()
                    .find(|stored| stored.metaflow.faculty == entry.faculty)
                    .map(|stored| stored.metaflow.state.clone())
                    .unwrap_or(State::Asleep),
                faculty: entry.faculty,
            })
            .collect())
    }
}

/// The directory follows the declarations. A permaflow declared under a
/// name no faculty holds becomes a faculty under that name: a fresh id, the
/// declaration's model and no server of its own. A declared faculty takes
/// the model its declaration gives. One atomic commit; nothing is written
/// when every declared faculty is held as declared.
pub(crate) trait SeedsFaculties {
    fn seed_faculties(&self) -> Result<ConfigurationCommit, StoreError>;
}

impl SeedsFaculties for FlowStore {
    fn seed_faculties(&self) -> Result<ConfigurationCommit, StoreError> {
        let tables = &self.meta_configuration_tables;
        let mut held = Self::faculty_rows(&self.engine, tables)?;
        let declarations = Self::faculty_declarations(&self.engine, tables)?;
        let mut commit = self.engine.begin_atomic_commit();
        let mut seeded = false;
        for declaration in declarations {
            if let Some(entry) = held
                .iter_mut()
                .find(|entry| entry.faculty == declaration.faculty)
            {
                if entry.model != declaration.model {
                    entry.model = declaration.model.clone();
                    commit = commit.mutate(
                        tables.faculties,
                        StoredFaculty {
                            entry: entry.clone(),
                        },
                    );
                    seeded = true;
                }
                continue;
            }
            let faculty_id = loop {
                let drawn = FacultyId(self.request_id_drawer.draw_request_id()?.0);
                if !held.iter().any(|entry| entry.faculty_id == drawn) {
                    break drawn;
                }
            };
            let entry = FacultyDirectoryEntry {
                faculty_id,
                faculty: declaration.faculty,
                former: Former(Vec::new()),
                model: declaration.model,
                codex_server_option: None,
            };
            commit = commit.assert(
                tables.faculties,
                StoredFaculty {
                    entry: entry.clone(),
                },
            );
            held.push(entry);
            seeded = true;
        }
        if !seeded {
            return Ok(ConfigurationCommit::Unchanged);
        }
        self.engine.commit_atomic(commit)?;
        Ok(ConfigurationCommit::Written)
    }
}

/// A single declaration keeps the others; a replacement supplies the whole
/// set. Neither can take a name already held in the directory by another
/// faculty.
pub(super) enum FacultyDeclarations<'a> {
    One(&'a Permaflow),
    All(&'a [ConfigureMetaflow]),
}

pub(super) trait NamesFacultyChange {
    fn declarations(&self) -> Option<FacultyDeclarations<'_>>;
}

impl NamesFacultyChange for ConfigurationChange {
    fn declarations(&self) -> Option<FacultyDeclarations<'_>> {
        match self {
            ConfigurationChange::Permaflow(declaration) => {
                Some(FacultyDeclarations::One(declaration))
            }
            ConfigurationChange::Metaflows(declarations) => {
                Some(FacultyDeclarations::All(declarations))
            }
            _ => None,
        }
    }
}

/// Whether the faculty `holder` (none while the name is a new faculty's)
/// may bear `name`: the registry holds its role and its domain, and no
/// other faculty holds it, as its name or a former one.
trait AdmitsName {
    fn admits_name(
        &self,
        registry: &Registry,
        name: &Faculty,
        holder: Option<&FacultyId>,
    ) -> Result<(), StoreError>;
}

impl AdmitsName for FacultyDirectory {
    fn admits_name(
        &self,
        registry: &Registry,
        name: &Faculty,
        holder: Option<&FacultyId>,
    ) -> Result<(), StoreError> {
        if let Err(never) = registry.admits(name) {
            return Err(ConfigureRefusal::NameUnregistered(never.0).refused());
        }
        match self.resolve(name) {
            Some(held) if Some(&held.faculty_id) != holder => {
                Err(ConfigureRefusal::NameTaken(name.clone()).refused())
            }
            _ => Ok(()),
        }
    }
}

/// The names a Configure declares, checked whole before anything is
/// written: each is admitted for the faculty that bears it, even before the
/// directory is seeded.
pub(super) trait ChecksDeclaredNames {
    fn check_declared_names(
        engine: &WritingEngine,
        tables: &MetaConfigurationTables,
        change: FacultyDeclarations<'_>,
    ) -> Result<(), StoreError>;
}

impl ChecksDeclaredNames for FlowStore {
    fn check_declared_names(
        engine: &WritingEngine,
        tables: &MetaConfigurationTables,
        change: FacultyDeclarations<'_>,
    ) -> Result<(), StoreError> {
        let directory = FacultyDirectory(Self::faculty_rows(engine, tables)?);
        let registry = Self::faculty_settings(engine, tables)?.registry;
        let declared = match change {
            FacultyDeclarations::One(declaration) => vec![&declaration.faculty],
            FacultyDeclarations::All(declarations) => declarations
                .iter()
                .map(|declaration| &declaration.faculty)
                .collect(),
        };
        for faculty in declared {
            let bearer = directory.named(faculty).map(|entry| &entry.faculty_id);
            directory.admits_name(&registry, faculty, bearer)?;
        }
        Ok(())
    }
}

/// What a Rename asks of the directory before it rekeys anything.
pub(super) trait ChecksRename {
    /// The entry of the faculty `name` names (its current name or one it
    /// has had), when it is to bear `to`: None when it bears it already.
    /// Refused when no faculty answers to `name`, when `to` is not admitted
    /// as a name, or when another faculty holds it.
    fn checked_rename(
        &self,
        name: &Faculty,
        to: &Faculty,
    ) -> Result<Option<FacultyDirectoryEntry>, StoreError>;
}

impl ChecksRename for FlowStore {
    fn checked_rename(
        &self,
        name: &Faculty,
        to: &Faculty,
    ) -> Result<Option<FacultyDirectoryEntry>, StoreError> {
        let directory = self.faculty_directory()?;
        let registry =
            Self::faculty_settings(&self.engine, &self.meta_configuration_tables)?.registry;
        let entry = directory
            .resolve(name)
            .cloned()
            .ok_or_else(|| ConfigureRefusal::UnknownFaculty(name.clone()).refused())?;
        directory.admits_name(&registry, to, Some(&entry.faculty_id))?;
        Ok((entry.faculty != *to).then_some(entry))
    }
}

/// One Configure of the directory, in one atomic commit. Configures are
/// taken one at a time, so the directory read here is the one written over.
/// Rename is not among them: it rekeys every family, and the store that
/// holds them all performs it.
pub(super) trait ConfiguresFaculties {
    fn configure_faculty(
        engine: &WritingEngine,
        tables: &MetaConfigurationTables,
        change: ConfigurationChange,
    ) -> Result<ConfigurationCommit, StoreError>;
}

trait WritesFacultyRow {
    /// A faculty's row rewritten, with its declaration's model when the
    /// model changed, so the declaration read back names the model it holds.
    fn write_faculty(
        engine: &WritingEngine,
        tables: &MetaConfigurationTables,
        before: &FacultyDirectoryEntry,
        after: FacultyDirectoryEntry,
        cleared_endpoint_preference: Option<RecordKey>,
    ) -> Result<ConfigurationCommit, StoreError>;
    fn write_settings(
        engine: &WritingEngine,
        tables: &MetaConfigurationTables,
        settings: StoredFacultySettings,
        cleared_endpoint_preference: Option<RecordKey>,
    ) -> Result<ConfigurationCommit, StoreError>;
}

impl WritesFacultyRow for FlowStore {
    fn write_faculty(
        engine: &WritingEngine,
        tables: &MetaConfigurationTables,
        before: &FacultyDirectoryEntry,
        after: FacultyDirectoryEntry,
        cleared_endpoint_preference: Option<RecordKey>,
    ) -> Result<ConfigurationCommit, StoreError> {
        let (mut commit, cleared) =
            Self::stage_endpoint_preference_clear(engine, tables, cleared_endpoint_preference)?;
        if before == &after && !cleared {
            return Ok(ConfigurationCommit::Unchanged);
        }
        if before.model != after.model {
            let declared = engine
                .match_records(QueryPlan::key(
                    tables.metaflows,
                    RecordKey::new(FlowStore::faculty_record_key(&after.faculty)),
                ))?
                .records()
                .to_vec();
            if let [stored] = declared.as_slice() {
                let mut declaration = stored.clone();
                declaration.configure_metaflow.model = after.model.clone();
                commit = commit.mutate(tables.metaflows, declaration);
            }
        }
        if before != &after {
            commit = commit.mutate(tables.faculties, StoredFaculty { entry: after });
        }
        engine.commit_atomic(commit)?;
        Ok(ConfigurationCommit::Written)
    }

    fn write_settings(
        engine: &WritingEngine,
        tables: &MetaConfigurationTables,
        settings: StoredFacultySettings,
        cleared_endpoint_preference: Option<RecordKey>,
    ) -> Result<ConfigurationCommit, StoreError> {
        if cleared_endpoint_preference.is_none() {
            return Self::replace_configuration_family(
                engine,
                tables.faculty_settings,
                vec![settings],
            );
        }
        let (mut commit, cleared) =
            Self::stage_endpoint_preference_clear(engine, tables, cleared_endpoint_preference)?;
        let legacy = engine.match_records(QueryPlan::all(tables.faculty_settings))?;
        commit = match legacy.records() {
            [] => commit.assert(tables.faculty_settings, settings),
            [before] if before == &settings && !cleared => {
                return Ok(ConfigurationCommit::Unchanged);
            }
            [before] if before == &settings => commit,
            [_] => commit.mutate(tables.faculty_settings, settings),
            _ => return Err(StoreError::StateInvariant),
        };
        engine.commit_atomic(commit)?;
        Ok(ConfigurationCommit::Written)
    }
}

/// An old selector command takes effect even when the old row already held
/// the same value: the edit retracts the same-level override in that commit.
trait ClearsEndpointPreference {
    fn stage_endpoint_preference_clear(
        engine: &WritingEngine,
        tables: &MetaConfigurationTables,
        key: Option<RecordKey>,
    ) -> Result<(sema_engine::AtomicCommit, bool), StoreError>;
}

impl ClearsEndpointPreference for FlowStore {
    fn stage_endpoint_preference_clear(
        engine: &WritingEngine,
        tables: &MetaConfigurationTables,
        key: Option<RecordKey>,
    ) -> Result<(sema_engine::AtomicCommit, bool), StoreError> {
        let commit = engine.begin_atomic_commit();
        let Some(key) = key else {
            return Ok((commit, false));
        };
        let table = tables.codex_endpoint_settings;
        let rows = engine.match_records(QueryPlan::key(table, key.clone()))?;
        match rows.records() {
            [] => Ok((commit, false)),
            [_] => Ok((commit.retract(table, key), true)),
            _ => Err(StoreError::StateInvariant),
        }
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
        // A faculty is reached by its name or a name it has had.
        let found = |name: &Faculty| {
            directory
                .resolve(name)
                .cloned()
                .ok_or_else(|| ConfigureRefusal::UnknownFaculty(name.clone()).refused())
        };
        match change {
            ConfigurationChange::NextModel(next) => {
                let faculty = found(&next.faculty)?;
                let mut changed = faculty.clone();
                changed.model = next.model;
                Self::write_faculty(engine, tables, &faculty, changed, None)
            }
            ConfigurationChange::NextCodexServer(next) => {
                let faculty = found(&next.faculty)?;
                let mut changed = faculty.clone();
                changed.codex_server_option = next.codex_server_option;
                let key = StoredCodexEndpointSetting::faculty_key(&faculty.faculty_id);
                Self::write_faculty(engine, tables, &faculty, changed, Some(key))
            }
            ConfigurationChange::DefaultCodexServer(server) => {
                settings.default_codex_server = server;
                Self::write_settings(
                    engine,
                    tables,
                    settings,
                    Some(StoredCodexEndpointSetting::default_key()),
                )
            }
            ConfigurationChange::NextCodexEndpoint(next) => {
                let faculty = found(&next.faculty)?;
                if let Some(key) = &next.codex_endpoint_key_option {
                    StoredCodexEndpointSetting::check_endpoint_key(key)?;
                }
                Self::declare_configuration_entry(
                    engine,
                    tables.codex_endpoint_settings,
                    StoredCodexEndpointSetting::Faculty(
                        faculty.faculty_id,
                        next.codex_endpoint_key_option,
                    ),
                )
            }
            ConfigurationChange::DefaultCodexEndpoint(key) => {
                if let Some(key) = &key {
                    StoredCodexEndpointSetting::check_endpoint_key(key)?;
                }
                Self::declare_configuration_entry(
                    engine,
                    tables.codex_endpoint_settings,
                    StoredCodexEndpointSetting::Default(key),
                )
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

/// Translate only at the configuration boundary. The directory entry holds
/// the faculty's name and its next model; the declaration holds the rest.
trait NamesDefinition {
    fn named_definition(self, faculty: &FacultyDirectoryEntry) -> Permaflow;
}

impl NamesDefinition for ConfigureMetaflow {
    fn named_definition(self, faculty: &FacultyDirectoryEntry) -> Permaflow {
        Permaflow {
            faculty: faculty.faculty.clone(),
            model: faculty.model.clone(),
            root_option: self.root_option,
            leave_outs: self.leave_outs,
            system_modules: self.system_modules,
            prompt_modules: self.prompt_modules,
            flow_kind: self.flow_kind,
            tool_set: self.tool_set,
            continuity: self.continuity,
            refresh_mode: self.refresh_mode,
            purpose: self.purpose,
            records: self.records,
            effort: self.effort,
        }
    }
}

/// A Permaflow is a declaration under the faculty's name as written: the
/// faculty is added to the directory when it is new, and its declaration and
/// model replaced when it is held.
pub(super) trait DeclaresPermaflow {
    fn declared(self) -> ConfigureMetaflow;
}

impl DeclaresPermaflow for Permaflow {
    fn declared(self) -> ConfigureMetaflow {
        ConfigureMetaflow {
            faculty: self.faculty,
            model: self.model,
            root_option: self.root_option,
            leave_outs: self.leave_outs,
            system_modules: self.system_modules,
            prompt_modules: self.prompt_modules,
            flow_kind: self.flow_kind,
            tool_set: self.tool_set,
            continuity: self.continuity,
            refresh_mode: self.refresh_mode,
            purpose: self.purpose,
            records: self.records,
            effort: self.effort,
        }
    }
}

pub(super) trait ConfiguresNamedPermaflows {
    /// One value of the permaflow `faculty` names, as written, changed
    /// alone. A Name change is a Rename, which the open store performs.
    fn amend_named_permaflow(
        engine: &WritingEngine,
        tables: &MetaConfigurationTables,
        faculty: Faculty,
        change: Change,
        modules: &dyn crate::context::ResolvesModule,
    ) -> Result<ConfigurationCommit, StoreError>;
    fn remove_named_permaflow(
        engine: &WritingEngine,
        tables: &MetaConfigurationTables,
        faculty: Faculty,
    ) -> Result<ConfigurationCommit, StoreError>;
}

trait LocatesNamedPermaflow {
    fn named_permaflow(
        engine: &WritingEngine,
        tables: &MetaConfigurationTables,
        faculty: &Faculty,
    ) -> Result<
        (
            FacultyDirectoryEntry,
            Option<super::metaflow_declaration::StoredMetaMetaflowConfiguration>,
        ),
        StoreError,
    >;
}

impl LocatesNamedPermaflow for FlowStore {
    fn named_permaflow(
        engine: &WritingEngine,
        tables: &MetaConfigurationTables,
        faculty: &Faculty,
    ) -> Result<
        (
            FacultyDirectoryEntry,
            Option<super::metaflow_declaration::StoredMetaMetaflowConfiguration>,
        ),
        StoreError,
    > {
        let directory = FacultyDirectory(Self::faculty_rows(engine, tables)?);
        let unknown = || ConfigureRefusal::UnknownPermaflow(faculty.clone()).refused();
        let entry = directory.named(faculty).ok_or_else(unknown)?;
        let declarations = engine.match_records(QueryPlan::key(
            tables.metaflows,
            RecordKey::new(Self::faculty_record_key(&entry.faculty)),
        ))?;
        let declaration = match declarations.records() {
            [] => None,
            [declaration] => Some(declaration.clone()),
            _ => return Err(StoreError::StateInvariant),
        };
        Ok((entry.clone(), declaration))
    }
}

impl ConfiguresNamedPermaflows for FlowStore {
    fn amend_named_permaflow(
        engine: &WritingEngine,
        tables: &MetaConfigurationTables,
        faculty: Faculty,
        change: Change,
        modules: &dyn crate::context::ResolvesModule,
    ) -> Result<ConfigurationCommit, StoreError> {
        let (entry, stored) = Self::named_permaflow(engine, tables, &faculty)?;
        let stored =
            stored.ok_or_else(|| ConfigureRefusal::UnknownPermaflow(faculty.clone()).refused())?;
        match change {
            // A name is changed by Rename, which rekeys every family.
            Change::Name(_) => Err(ConfigureRefusal::StoreRefused.refused()),
            Change::Model(model) => {
                let definition = stored.configure_metaflow;
                definition.effort.check_model(&model)?;
                Self::check_leave_outs(engine, tables, &model, &definition.leave_outs.0)?;
                let mut next = entry.clone();
                next.model = model;
                Self::write_faculty(engine, tables, &entry, next, None)
            }
            change => Self::amend_permaflow(
                engine,
                tables,
                entry.faculty.clone(),
                change,
                &entry.model,
                modules,
            ),
        }
    }

    fn remove_named_permaflow(
        engine: &WritingEngine,
        tables: &MetaConfigurationTables,
        faculty: Faculty,
    ) -> Result<ConfigurationCommit, StoreError> {
        let (entry, _) = Self::named_permaflow(engine, tables, &faculty)?;
        Self::remove_configuration_entry(
            engine,
            tables.metaflows,
            RecordKey::new(Self::faculty_record_key(&entry.faculty)),
        )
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
        use flow_ethos::OpenEnumRefusal;
        for word in words {
            let added = match registers {
                Registers::Roles => settings.registry.roles.add(word.as_ref()),
                Registers::Domains => settings.registry.domains.add(word.as_ref()),
            };
            match added {
                Ok(()) | Err(OpenEnumRefusal::AlreadyAdded(_)) => {}
                Err(OpenEnumRefusal::Fixed(_)) => {
                    return Err(ConfigureRefusal::VariantFixed(word).refused());
                }
                // A VariantName is well-formed, and adding refuses nothing
                // else of a well-formed word.
                Err(other) => unreachable!("a well-formed word was refused as {other}"),
            }
        }
        Self::write_settings(engine, tables, settings, None)
    }
}

/// What a thread already running keeps: the model it was launched with. A
/// NextModel changes the next fresh thread alone, so a running thread is
/// still admitted for its faculty on the model it runs.
pub(crate) trait AdmitsIncarnationModel {
    /// Whether the thread `flow_id`, running `native`, belongs to
    /// `faculty`. A thread Flow launched is admitted on the model its launch
    /// recorded, whatever the faculty's next model is now. A thread with no
    /// recorded launch, one adopted, is admitted on the native model of the
    /// faculty's directory entry; a faculty the directory does not hold has
    /// no model, and admits no such thread.
    fn admits_native_model(
        &self,
        faculty: &Faculty,
        flow_id: &str,
        native: &str,
    ) -> Result<bool, StoreError>;
    /// The effort a thread of `faculty` resumed on `native` keeps.
    fn incarnation_effort(&self, faculty: &Faculty, native: &str) -> Result<String, StoreError>;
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
        faculty: &Faculty,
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
            None => match self.faculty_directory()?.named(faculty) {
                Some(entry) => self.native_of(&entry.model)?.as_deref() == Some(native),
                None => false,
            },
        })
    }

    fn incarnation_effort(&self, faculty: &Faculty, native: &str) -> Result<String, StoreError> {
        use super::effort_configuration::ReadsEffort;
        match self.model_running(native)? {
            Some(model) => self.effort_of_model(faculty, &model),
            None => self.configured_effort(faculty),
        }
    }
}
