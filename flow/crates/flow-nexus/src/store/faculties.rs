//! The faculty directory: one additive Memory family of faculties, keyed by
//! their FacultyId, and one row of the names added while the Nexus runs and
//! the default Codex server. Every faculty is named by its declaration: a
//! permaflow declared at a new Address becomes a faculty under the name its
//! declaration gives, and no faculty is made without one. The names a
//! Configure declares are checked whole before anything is written, and a
//! declaration that gives a declared faculty another name is refused: Rename
//! alone changes a name.
//!
//! The Address a faculty was stored under stays its storage key: every
//! other family keeps reading and writing it as before. A Target, a name or
//! that Address, is resolved to it before anything else is done.

use super::codex_endpoint_settings::{DescribesCodexEndpointSettings, StoredCodexEndpointSetting};
use super::effort_configuration::NativeEffort;
use super::readdress::ReadsAddressFootprint;
use super::{
    ConfigurationCommit, EngineRecord, FamilyName, FlowStore, MemoryDefinition, MemoryVersion,
    MetaConfigurationTables, QueryPlan, ReadsFlowMemory, RecordKey, SchemaHash, StoreError,
    TableDescriptor, TableName, WritingEngine,
};
use flow_ethos::{
    Address, CodexServer, Domain, Faculty, FacultyDirectoryEntry, FacultyId, Former, Model,
    NameOrdering, OpenEnum, OpenEnumRegistering, OpenEnumVariants, Registry, State, Target,
    VariantName,
};
use meta_signal_flow::{
    Change, ConfigurationChange, ConfigureMetaflow, ConfigureRefusal, Permaflow,
};

pub(super) const TABLE: &str = "flow_nexus_meta_faculties";
pub(super) const FAMILY: &str = "flow-nexus-meta-faculties";
pub(super) const SCHEMA: &str = "flow-nexus-meta-faculties-v2";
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
        MemoryVersion::new(2)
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
        .with_predecessor::<super::faculty_struct_upgrade::StoredFacultyV1>()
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
pub(crate) struct FacultyDirectory(Vec<FacultyDirectoryEntry>);

pub(crate) trait ResolvesInDirectory {
    /// The faculty a Target names: by its Address, its name, or a name it
    /// has had.
    fn resolve(&self, target: &Target) -> Option<&FacultyDirectoryEntry>;
    /// The faculty that holds `role`, as its name or a former one.
    fn holder_of(&self, role: &Faculty) -> Option<&FacultyDirectoryEntry>;
    fn stored_under(&self, address: &Address) -> Option<&FacultyDirectoryEntry>;
}

impl ResolvesInDirectory for FacultyDirectory {
    fn resolve(&self, target: &Target) -> Option<&FacultyDirectoryEntry> {
        match target {
            Target::Addressed(address) => self.stored_under(address),
            Target::Named(role) => self.holder_of(role),
        }
    }

    fn holder_of(&self, role: &Faculty) -> Option<&FacultyDirectoryEntry> {
        self.0
            .iter()
            .find(|entry| &entry.faculty == role || entry.former.0.contains(role))
    }

    fn stored_under(&self, address: &Address) -> Option<&FacultyDirectoryEntry> {
        self.0.iter().find(|entry| &entry.address == address)
    }
}

/// A faculty given `name` by Rename: the name it leaves is kept in Former,
/// and a former name taken back leaves Former.
trait TakesName {
    fn named(&self, name: Faculty) -> FacultyDirectoryEntry;
}

impl TakesName for FacultyDirectoryEntry {
    fn named(&self, name: Faculty) -> FacultyDirectoryEntry {
        let mut renamed = self.clone();
        if renamed.faculty != name {
            let left = std::mem::replace(&mut renamed.faculty, name);
            renamed.former.0.retain(|former| former != &renamed.faculty);
            renamed.former.0.push(left);
        }
        renamed
    }
}

/// What the rest of the Nexus asks of the directory.
impl crate::title::NamesFacultyAt for FlowStore {
    fn faculty_at(&self, address: &Address) -> Option<Faculty> {
        // An unread directory names no faculty: the flow is titled by its
        // Address, and the reason is reported.
        self.faculty_name(address).unwrap_or_else(|error| {
            eprintln!("flow-nexus: the faculty at {address:?} is not read for its title: {error}");
            None
        })
    }
}

pub(crate) trait ReadsFaculties {
    fn faculty_directory(&self) -> Result<FacultyDirectory, StoreError>;
    /// The Address a Target names, the faculty's storage key; None when no
    /// faculty answers to it.
    fn resolve_target(&self, target: &Target) -> Result<Option<Address>, StoreError>;
    /// The name of the faculty stored under `address`, if a faculty is
    /// stored there.
    fn faculty_name(&self, address: &Address) -> Result<Option<Faculty>, StoreError>;
    /// The model the faculty's next fresh thread runs: its own, or, for an
    /// Address with no faculty yet, the Address's.
    fn next_model(&self, address: &Address) -> Result<Model, StoreError>;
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

    fn resolve_target(&self, target: &Target) -> Result<Option<Address>, StoreError> {
        let directory = self.faculty_directory()?;
        Ok(match (directory.resolve(target), target) {
            (Some(entry), _) => Some(entry.address.clone()),
            // An Address no faculty holds yet is read as itself, as before.
            (None, Target::Addressed(address)) => Some(address.clone()),
            (None, Target::Named(_)) => None,
        })
    }

    fn faculty_name(&self, address: &Address) -> Result<Option<Faculty>, StoreError> {
        Ok(self
            .faculty_directory()?
            .stored_under(address)
            .map(|entry| entry.faculty.clone()))
    }

    fn next_model(&self, address: &Address) -> Result<Model, StoreError> {
        Ok(self
            .faculty_directory()?
            .stored_under(address)
            .map(|entry| entry.model.clone())
            .unwrap_or_else(|| address.model.clone()))
    }

    fn permaflow_definitions(&self) -> Result<Vec<Permaflow>, StoreError> {
        let directory = self.faculty_directory()?;
        let mut definitions =
            Self::faculty_declarations(&self.engine, &self.meta_configuration_tables)?
                .into_iter()
                .filter_map(|declaration| {
                    let faculty = directory.stored_under(&declaration.address)?;
                    Some(declaration.named_definition(faculty))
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
    fn listed_with_ids(
        &self,
        project: impl Fn(&Address, State) -> Result<State, StoreError>,
    ) -> Result<Vec<signal_flow::Metaflow>, StoreError>;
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

    fn listed_with_ids(
        &self,
        project: impl Fn(&Address, State) -> Result<State, StoreError>,
    ) -> Result<Vec<signal_flow::Metaflow>, StoreError> {
        let running = self.engine.match_records(QueryPlan::all(self.metaflows))?;
        let marker = running.database_marker();
        let mut entries = self.faculty_directory()?.0;
        entries.sort_by_key(|entry| entry.faculty.listing_place());
        let mut listed = Vec::with_capacity(entries.len());
        for entry in entries {
            let state = running
                .records()
                .iter()
                .find(|stored| stored.metaflow.address == entry.address)
                .map(|stored| stored.metaflow.state.clone())
                .unwrap_or(State::Asleep);
            listed.push(signal_flow::Metaflow {
                faculty: entry.faculty,
                state: project(&entry.address, state)?,
            });
        }
        if self.engine.current_database_marker()? != marker {
            return Err(StoreError::MetaflowReadViewChanged);
        }
        Ok(listed)
    }
}

/// The directory follows the declarations. A permaflow declared at an
/// Address no faculty is stored under becomes a faculty under the name its
/// declaration gives: a fresh id, the Address's model and no server of its
/// own. A declared faculty is left as it is: its declaration was checked to
/// give the name it holds. A running metaflow with no declaration is no
/// faculty. One atomic commit; nothing is written when every declared
/// Address has its faculty.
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
            if held
                .iter()
                .any(|entry| entry.address == declaration.address)
            {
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
                model: declaration.address.model.clone(),
                address: declaration.address,
                faculty: declaration.faculty,
                former: Former(Vec::new()),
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
/// set. Neither can take a name already held in the directory.
pub(super) enum FacultyDeclarations<'a> {
    One(&'a ConfigureMetaflow),
    All(&'a [ConfigureMetaflow]),
}

pub(super) trait NamesFacultyChange {
    fn declarations(&self) -> Option<FacultyDeclarations<'_>>;
}

impl NamesFacultyChange for ConfigurationChange {
    fn declarations(&self) -> Option<FacultyDeclarations<'_>> {
        match self {
            ConfigurationChange::PermaflowAtAddress(declaration) => {
                Some(FacultyDeclarations::One(declaration))
            }
            ConfigurationChange::Metaflows(declarations) => {
                Some(FacultyDeclarations::All(declarations))
            }
            _ => None,
        }
    }
}

/// Whether a faculty stored under `address` may bear `name`: the registry
/// holds its role and its domain, and no faculty stored under another
/// Address holds it, as its name or a former one.
trait AdmitsName {
    fn admits_name(
        &self,
        registry: &Registry,
        name: &Faculty,
        address: &Address,
    ) -> Result<(), StoreError>;
}

impl AdmitsName for FacultyDirectory {
    fn admits_name(
        &self,
        registry: &Registry,
        name: &Faculty,
        address: &Address,
    ) -> Result<(), StoreError> {
        if let Err(never) = registry.admits(name) {
            return Err(ConfigureRefusal::NameUnregistered(never.0).refused());
        }
        match self.holder_of(name) {
            Some(holder) if &holder.address != address => {
                Err(ConfigureRefusal::NameTaken(name.clone()).refused())
            }
            _ => Ok(()),
        }
    }
}

/// The names a Configure declares, checked whole before anything is
/// written: a declared faculty is declared under the name it holds, each
/// new name is admitted for its Address, and no two surviving declarations
/// give one name, even before the directory is seeded.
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
        let (declarations, retained) = match change {
            FacultyDeclarations::One(declaration) => (
                std::slice::from_ref(declaration),
                Self::faculty_declarations(engine, tables)?,
            ),
            FacultyDeclarations::All(declarations) => (declarations, Vec::new()),
        };
        for (index, declaration) in declarations.iter().enumerate() {
            // Only Rename changes the name a declared faculty holds.
            if let Some(entry) = directory.stored_under(&declaration.address)
                && entry.faculty != declaration.faculty
            {
                return Err(
                    ConfigureRefusal::NameDiffers(meta_signal_flow::DeclaredNameDiffers {
                        address: declaration.address.clone(),
                        declared_name: meta_signal_flow::DeclaredName(declaration.faculty.clone()),
                        held_name: meta_signal_flow::HeldName(entry.faculty.clone()),
                    })
                    .refused(),
                );
            }
            directory.admits_name(&registry, &declaration.faculty, &declaration.address)?;
            if declarations[..index].iter().chain(&retained).any(|other| {
                other.faculty == declaration.faculty && other.address != declaration.address
            }) {
                return Err(ConfigureRefusal::NameTaken(declaration.faculty.clone()).refused());
            }
        }
        Ok(())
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
        before: &FacultyDirectoryEntry,
        after: FacultyDirectoryEntry,
        cleared_endpoint_preference: Option<RecordKey>,
    ) -> Result<ConfigurationCommit, StoreError>;
    /// A faculty's new name, written in one atomic commit with its
    /// declaration's, so the declaration read back names it as it is.
    fn write_name(
        engine: &WritingEngine,
        tables: &MetaConfigurationTables,
        renamed: FacultyDirectoryEntry,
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
        if before != &after {
            commit = commit.mutate(tables.faculties, StoredFaculty { entry: after });
        }
        engine.commit_atomic(commit)?;
        Ok(ConfigurationCommit::Written)
    }

    fn write_name(
        engine: &WritingEngine,
        tables: &MetaConfigurationTables,
        renamed: FacultyDirectoryEntry,
    ) -> Result<ConfigurationCommit, StoreError> {
        let declared = engine
            .match_records(QueryPlan::key(
                tables.metaflows,
                RecordKey::new(FlowStore::address_record_key(&renamed.address)),
            ))?
            .records()
            .to_vec();
        let mut commit = engine.begin_atomic_commit();
        if let [stored] = declared.as_slice() {
            let mut declaration = stored.clone();
            declaration.configure_metaflow.faculty = renamed.faculty.clone();
            commit = commit.mutate(tables.metaflows, declaration);
        }
        commit = commit.mutate(tables.faculties, StoredFaculty { entry: renamed });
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
        let found = |target: &Target| {
            directory
                .resolve(target)
                .cloned()
                .ok_or_else(|| ConfigureRefusal::UnknownFaculty(target.clone()).refused())
        };
        match change {
            // Rename changes the name of a faculty that is; it makes none.
            ConfigurationChange::Rename(rename) => {
                let entry = found(&rename.target)?;
                let name = rename.faculty;
                directory.admits_name(&settings.registry, &name, &entry.address)?;
                if entry.faculty == name {
                    return Ok(ConfigurationCommit::Unchanged);
                }
                Self::write_name(engine, tables, entry.named(name))
            }
            ConfigurationChange::NextModel(next) => {
                let faculty = found(&next.target)?;
                let mut changed = faculty.clone();
                changed.model = next.model;
                Self::write_faculty(engine, tables, &faculty, changed, None)
            }
            ConfigurationChange::NextCodexServer(next) => {
                let faculty = found(&next.target)?;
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
                let faculty = found(&Target::Named(next.faculty))?;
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

/// Translate only at the configuration boundary. Neither the directory
/// entry nor the address-keyed declaration changes shape.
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

trait StoresDefinition {
    fn stored_definition(self, faculty: &FacultyDirectoryEntry) -> ConfigureMetaflow;
}

impl StoresDefinition for Permaflow {
    fn stored_definition(self, faculty: &FacultyDirectoryEntry) -> ConfigureMetaflow {
        ConfigureMetaflow {
            address: faculty.address.clone(),
            faculty: faculty.faculty.clone(),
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
    fn replace_named_permaflow(
        engine: &WritingEngine,
        tables: &MetaConfigurationTables,
        definition: Permaflow,
    ) -> Result<ConfigurationCommit, StoreError>;
    fn amend_named_permaflow(
        engine: &WritingEngine,
        tables: &MetaConfigurationTables,
        amendment: meta_signal_flow::Amend_Data,
        modules: &dyn crate::context::ResolvesModule,
    ) -> Result<ConfigurationCommit, StoreError>;
    fn remove_named_permaflow(&self, faculty: Faculty) -> Result<ConfigurationCommit, StoreError>;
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
        let entry = directory.holder_of(faculty).ok_or_else(unknown)?;
        let declarations = engine.match_records(QueryPlan::key(
            tables.metaflows,
            RecordKey::new(Self::address_record_key(&entry.address)),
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
    fn replace_named_permaflow(
        engine: &WritingEngine,
        tables: &MetaConfigurationTables,
        definition: Permaflow,
    ) -> Result<ConfigurationCommit, StoreError> {
        let (entry, stored) = Self::named_permaflow(engine, tables, &definition.faculty)?;
        definition.effort.check_model(&definition.model)?;
        Self::check_leave_outs(engine, tables, &definition.model, &definition.leave_outs.0)?;
        let model = definition.model.clone();
        let next = super::metaflow_declaration::StoredMetaMetaflowConfiguration {
            configure_metaflow: definition.stored_definition(&entry),
        };
        let mut commit = engine.begin_atomic_commit();
        let definition_changed = Some(&next) != stored.as_ref();
        if definition_changed {
            commit = match stored {
                Some(_) => commit.mutate(tables.metaflows, next),
                None => commit.assert(tables.metaflows, next),
            };
        }
        let model_changed = model != entry.model;
        if model_changed {
            commit = commit.mutate(
                tables.faculties,
                StoredFaculty {
                    entry: FacultyDirectoryEntry { model, ..entry },
                },
            );
        }
        if !definition_changed && !model_changed {
            return Ok(ConfigurationCommit::Unchanged);
        }
        engine.commit_atomic(commit)?;
        Ok(ConfigurationCommit::Written)
    }

    fn amend_named_permaflow(
        engine: &WritingEngine,
        tables: &MetaConfigurationTables,
        amendment: meta_signal_flow::Amend_Data,
        modules: &dyn crate::context::ResolvesModule,
    ) -> Result<ConfigurationCommit, StoreError> {
        let (entry, stored) = Self::named_permaflow(engine, tables, &amendment.faculty)?;
        let stored = stored
            .ok_or_else(|| ConfigureRefusal::UnknownPermaflow(amendment.faculty).refused())?;
        match amendment.change {
            Change::Name(name) => Self::configure_faculty(
                engine,
                tables,
                ConfigurationChange::Rename(meta_signal_flow::Rename_Data {
                    target: Target::Named(entry.faculty),
                    faculty: name,
                }),
            ),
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
                meta_signal_flow::AmendAtAddress_Data {
                    address: entry.address,
                    change,
                },
                &entry.model,
                modules,
            ),
        }
    }

    fn remove_named_permaflow(&self, faculty: Faculty) -> Result<ConfigurationCommit, StoreError> {
        let engine = &self.engine;
        let tables = &self.meta_configuration_tables;
        let (entry, definition) = Self::named_permaflow(engine, tables, &faculty)?;
        // A directory-only name with no earlier names or use is no lineage
        // to retain. This also covers a definition removed by an older
        // Flow. Former names never retire the identity they still resolve to.
        let retire = entry.faculty == faculty
            && entry.former.0.is_empty()
            && !self.has_address_footprint(&entry.address)?
            && !engine
                .match_records(QueryPlan::all(self.launch_attempts))?
                .records()
                .iter()
                .any(|row| row.launch_attempt.launch_profile.address == entry.address);
        if !retire && definition.is_none() {
            return Ok(ConfigurationCommit::Unchanged);
        }
        let mut commit = engine.begin_atomic_commit();
        if definition.is_some() {
            commit = commit.retract(
                tables.metaflows,
                RecordKey::new(Self::address_record_key(&entry.address)),
            );
        }
        if retire {
            commit = commit.retract(
                tables.faculties,
                RecordKey::new(entry.faculty_id.0.as_str()),
            );
            let endpoint = StoredCodexEndpointSetting::faculty_key(&entry.faculty_id);
            if !engine
                .match_records(QueryPlan::key(
                    tables.codex_endpoint_settings,
                    endpoint.clone(),
                ))?
                .records()
                .is_empty()
            {
                commit = commit.retract(tables.codex_endpoint_settings, endpoint);
            }
        }
        engine.commit_atomic(commit)?;
        Ok(ConfigurationCommit::Written)
    }
}

/// Which of the two extensible enums a Configure adds to.
enum Registers {
    Roles,
    Domains,
}

pub(super) trait RemovesRegisteredDomain {
    /// Remove one runtime word, retaining the other registrations in order.
    /// Faculty identity and historical rows are not registry entries.
    fn remove_registered_domain(
        engine: &WritingEngine,
        tables: &MetaConfigurationTables,
        domain: VariantName,
    ) -> Result<ConfigurationCommit, StoreError>;
}

impl RemovesRegisteredDomain for FlowStore {
    fn remove_registered_domain(
        engine: &WritingEngine,
        tables: &MetaConfigurationTables,
        domain: VariantName,
    ) -> Result<ConfigurationCommit, StoreError> {
        if Domain::FIXED.contains(&domain.as_ref()) {
            return Err(ConfigureRefusal::VariantFixed(domain).refused());
        }
        let mut settings = Self::faculty_settings(engine, tables)?;
        let registered = settings.registry.domains.added();
        if !registered.contains(&domain) {
            return Ok(ConfigurationCommit::Unchanged);
        }
        let mut domains = OpenEnumVariants::default();
        for word in registered.iter().filter(|word| *word != &domain) {
            domains
                .add(word.as_ref())
                .map_err(|_| StoreError::StateInvariant)?;
        }
        settings.registry.domains = domains;
        Self::write_settings(engine, tables, settings, None)
    }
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
