//! The upgrade of a store 0.95 wrote: the faculty directory and the permaflow
//! declarations, which held a faculty's name as a Role carrying its Domain,
//! are upgraded on open to the identities 0.96 gives them, every row kept and
//! each name read as the Faculty of two fields it is now.
//!
//! A frozen row is the 0.95 value, built from the frozen crates; the current
//! row beside it is written out by hand, so that the test compares the
//! upgrade with what the rule says and not with itself.

use super::feature_name_upgrade::fixtures::{remove_tables, stamp, version};
use crate::generated::memory::NexusVersion;
use crate::store::faculties::ReadsFaculties as _;
use crate::store::faculty_struct_upgrade::{
    NamesIdentityBeforeFacultyStruct as _, StoredFacultyV1, StoredMetaMetaflowConfigurationV11,
};
use crate::store::metaflow_declaration::ReadsMetaflowDeclarations as _;
use crate::store::writer_version::VersionsState as _;
use crate::store::{
    ConfigurationOnlyStore, ConfiguresOnlyStore as _, FLOW_SCHEMA_VERSION, FlowStore,
    FlowStoreState, OpensFlowStore as _, STATE_KEY, StoreError,
};
use ::meta_signal_flow_138 as meta_0_138;
use flow_ethos::OpenEnum as _;
use retained_flow_ethos_role_names as role_names;
use sema_engine::{
    Assertion, Engine, EngineOpen, EngineRecord, FamilyName, MemoryDefinition, QueryPlan,
    RecordKey, SchemaHash, SchemaVersion, TableDescriptor, TableName,
};
use std::collections::BTreeMap;

const FACULTIES: &str = "flow_nexus_meta_faculties";
const DECLARATIONS: &str = "flow_nexus_meta_metaflow_configuration";

fn former_role(role_word: &str, domain_word: &str) -> role_names::Role {
    role_names::Role::named(
        role_word,
        role_names::Domain::named(domain_word, ()).expect("a domain word"),
    )
    .expect("a role word")
}

fn faculty(role_word: &str, domain_word: &str) -> flow_ethos::Faculty {
    flow_ethos::Faculty {
        role: flow_ethos::Role::named(role_word, ()).expect("a role word"),
        domain: flow_ethos::Domain::named(domain_word, ()).expect("a domain word"),
    }
}

fn address(topic: &str, model: flow_ethos::Model) -> flow_ethos::Address {
    flow_ethos::Address {
        aspect: flow_ethos::Aspect::Mind,
        topic: flow_ethos::Topic(topic.into()),
        model,
    }
}

fn former_address(topic: &str, model: role_names::Model) -> role_names::Address {
    role_names::Address {
        aspect: role_names::Aspect::Mind,
        topic: role_names::Topic(topic.into()),
        model,
    }
}

/// A declaration as 0.95 stored it, the name given and everything else the
/// current declaration's, crossed by its archive.
fn declaration_before(
    address: role_names::Address,
    name: role_names::Role,
) -> Result<meta_0_138::ConfigureMetaflow, rkyv::rancor::Error> {
    use crate::retained_ordinary::cross;
    use meta_signal_flow as meta;
    use signal_flow as ordinary;
    Ok(meta_0_138::ConfigureMetaflow {
        address,
        role: name,
        root_option: Some(cross!(&meta::Root("/home/li/primary".into()))),
        leave_outs: cross!(&ordinary::LeaveOuts(vec![])),
        system_modules: cross!(&ordinary::SystemModules(vec![ordinary::ModuleIdentity(
            "spirit:core:0".into()
        )])),
        prompt_modules: cross!(&ordinary::PromptModules(vec![])),
        flow_kind: cross!(&ordinary::FlowKind::Regular),
        tool_set: cross!(&ordinary::ToolSet::Default),
        continuity: cross!(&meta::Continuity::Maintained),
        refresh_mode: cross!(&meta::RefreshMode::Automatic),
        purpose: cross!(&meta::Purpose("the work".into())),
        records: cross!(&meta::Records(vec![])),
        effort: cross!(&meta::Effort::Default),
    })
}

/// What a store 0.95 holds, and what 0.96 reads of it.
struct Planted {
    faculties: Vec<StoredFacultyV1>,
    declarations: Vec<StoredMetaMetaflowConfigurationV11>,
    expected_faculties: Vec<flow_ethos::FacultyDirectoryEntry>,
    expected_names: Vec<(flow_ethos::Address, flow_ethos::Faculty)>,
}

fn planted() -> Planted {
    let design = (
        "designer",
        role_names::Model::Fable,
        flow_ethos::Model::Fable,
    );
    let code = ("coder", role_names::Model::Sol, flow_ethos::Model::Sol);
    let mut planted = Planted {
        faculties: Vec::new(),
        declarations: Vec::new(),
        expected_faculties: Vec::new(),
        expected_names: Vec::new(),
    };
    for (id, (topic, old_model, model), (role, domain), formers) in [
        (
            "faculty-one",
            design,
            ("Design", "System"),
            vec![("Code", "System")],
        ),
        (
            "faculty-two",
            code,
            ("Code", "Added"),
            vec![("Design", "Gardening"), ("Audit", "System")],
        ),
    ] {
        planted.faculties.push(StoredFacultyV1 {
            entry: role_names::FacultyDirectoryEntry {
                faculty_id: role_names::FacultyId(id.into()),
                address: former_address(topic, old_model.clone()),
                role: former_role(role, domain),
                former: role_names::Former(
                    formers
                        .iter()
                        .map(|(role, domain)| former_role(role, domain))
                        .collect(),
                ),
                model: old_model.clone(),
                codex_server_option: Some(role_names::CodexServer::Second),
            },
        });
        planted
            .declarations
            .push(StoredMetaMetaflowConfigurationV11 {
                configure_metaflow: declaration_before(
                    former_address(topic, old_model.clone()),
                    former_role(role, domain),
                )
                .expect("the declaration crosses"),
            });
        planted
            .expected_faculties
            .push(flow_ethos::FacultyDirectoryEntry {
                faculty_id: flow_ethos::FacultyId(id.into()),
                address: address(topic, model.clone()),
                faculty: faculty(role, domain),
                former: flow_ethos::Former(
                    formers
                        .iter()
                        .map(|(role, domain)| faculty(role, domain))
                        .collect(),
                ),
                model,
                codex_server_option: Some(flow_ethos::CodexServer::Second),
            });
        let expected = planted.expected_faculties.last().expect("just pushed");
        planted
            .expected_names
            .push((expected.address.clone(), expected.faculty.clone()));
    }
    planted
}

fn plant_rows<Row>(engine: &mut Engine, table: &'static str, rows: &[Row])
where
    Row: EngineRecord
        + MemoryDefinition
        + Clone
        + Send
        + Sync
        + 'static
        + rkyv::Archive
        + for<'a> rkyv::Serialize<
            rkyv::api::high::HighSerializer<
                rkyv::util::AlignedVec,
                rkyv::ser::allocator::ArenaHandle<'a>,
                rkyv::rancor::Error,
            >,
        >,
    Row::Archived: rkyv::Deserialize<Row, rkyv::api::high::HighDeserializer<rkyv::rancor::Error>>
        + for<'a> rkyv::bytecheck::CheckBytes<rkyv::api::high::HighValidator<'a, rkyv::rancor::Error>>,
{
    let (family, schema_hash) = FlowStore::identity_before_faculty_struct(table)
        .unwrap_or_else(|| panic!("{table} has a 0.95 identity"));
    let reference = engine
        .register_table(TableDescriptor::<Row>::new(
            TableName::new(table),
            FamilyName::new(family),
            schema_hash,
        ))
        .expect("the 0.95 family registers");
    for row in rows {
        engine
            .assert(Assertion::new(reference, row.clone()))
            .expect("row writes");
    }
}

/// Puts a store the current Flow just made into the shape 0.95 wrote: the two
/// families under their 0.95 identities holding `planted`, stamped with
/// `writer`.
fn plant_0_95_store(path: &std::path::Path, writer: NexusVersion, planted: &Planted) {
    drop(ConfigurationOnlyStore::open(path).expect("a fresh store opens"));
    drop(FlowStore::open_configured(path).expect("its running open"));
    remove_tables(path, &[FACULTIES, DECLARATIONS]);
    let mut engine = Engine::open(EngineOpen::new(
        path,
        SchemaVersion::new(FLOW_SCHEMA_VERSION),
    ))
    .expect("store opens");
    plant_rows(&mut engine, FACULTIES, &planted.faculties);
    plant_rows(&mut engine, DECLARATIONS, &planted.declarations);
    drop(engine);
    stamp(path, writer);
}

/// The identity of each family and the writer, read without registering a
/// family, so that a store not yet upgraded reads too.
fn state_at(path: &std::path::Path) -> (NexusVersion, BTreeMap<String, SchemaHash>) {
    let mut engine = Engine::open(EngineOpen::new(
        path,
        SchemaVersion::new(FLOW_SCHEMA_VERSION),
    ))
    .expect("store opens for reading");
    let labels = engine
        .list_tables()
        .iter()
        .map(|table| {
            (
                table.identity().table_name().to_owned(),
                table.identity().schema_hash(),
            )
        })
        .collect();
    let state = engine
        .register_table(FlowStoreState::descriptor())
        .expect("state registers");
    let writer = engine
        .match_records(QueryPlan::key(state, RecordKey::new(STATE_KEY)))
        .expect("state reads")
        .records()[0]
        .nexus_version
        .clone();
    (writer, labels)
}

fn assert_labels(labels: &BTreeMap<String, SchemaHash>, faculties: &str, declarations: &str) {
    assert_eq!(
        labels[FACULTIES],
        SchemaHash::for_label(faculties),
        "the faculties"
    );
    assert_eq!(
        labels[DECLARATIONS],
        SchemaHash::for_label(declarations),
        "the declarations"
    );
}

fn assert_read_as_faculties(path: &std::path::Path, planted: &Planted) {
    let store = FlowStore::open_configured(path).expect("the running open");
    let mut held = store
        .faculties_answer()
        .expect("the directory reads")
        .directory
        .0;
    held.sort_by(|left, right| left.faculty_id.cmp(&right.faculty_id));
    assert_eq!(held, planted.expected_faculties);
    for (declared_at, name) in &planted.expected_names {
        let declaration = store
            .metaflow_declaration(declared_at)
            .expect("the declaration reads")
            .unwrap_or_else(|| panic!("{declared_at:?} holds its declaration"));
        assert_eq!(&declaration.faculty, name);
        assert_eq!(&declaration.address, declared_at);
        assert_eq!(declaration.purpose.0, "the work");
    }
}

type Open = fn(&std::path::Path) -> Option<StoreError>;

fn openers() -> [(&'static str, Open); 2] {
    [
        ("the configuration open", |path| {
            ConfigurationOnlyStore::open(path).err()
        }),
        ("the running open", |path| {
            FlowStore::open_configured(path).err()
        }),
    ]
}

/// A store 0.95 wrote opens under this release: each open upgrades the
/// faculty directory and the permaflow declarations, every row kept, each name
/// read as its Faculty. The running open stamps this release's version; a
/// reopen changes nothing.
#[test]
fn a_store_0_95_wrote_is_upgraded_by_each_open_and_stamped_by_the_running_one() {
    for (opener, open) in openers() {
        let planted = planted();
        let directory = tempfile::tempdir().expect("temporary store directory");
        let path = directory.path().join("flow.sema");
        plant_0_95_store(&path, version(95, 3), &planted);
        let (writer, labels) = state_at(&path);
        assert_eq!(writer, version(95, 3));
        assert_labels(
            &labels,
            "flow-nexus-meta-faculties-v1",
            "flow-nexus-meta-metaflow-configuration-v11",
        );

        assert!(open(&path).is_none(), "{opener}: the 0.95 store opens");
        let (_, labels) = state_at(&path);
        assert_labels(
            &labels,
            "flow-nexus-meta-faculties-v2",
            "flow-nexus-meta-metaflow-configuration-v12",
        );
        assert_read_as_faculties(&path, &planted);

        let (writer, labels) = state_at(&path);
        assert_eq!(
            writer,
            FlowStoreState::writer(),
            "{opener}: stamped by the running release"
        );
        assert_labels(
            &labels,
            "flow-nexus-meta-faculties-v2",
            "flow-nexus-meta-metaflow-configuration-v12",
        );

        // A reopen by either opener changes nothing.
        assert!(FlowStore::open_configured(&path).is_ok());
        assert!(open(&path).is_none());
        let (again, labels_again) = state_at(&path);
        assert_eq!(again, writer, "{opener}: a reopen stamps nothing");
        assert_eq!(
            labels_again, labels,
            "{opener}: a reopen changes no identity"
        );
        assert_read_as_faculties(&path, &planted);
    }
}

/// Every writer before 0.96 whose store holds the two families as 0.95 left
/// them and no other family of an earlier identity is upgraded the same: 0.92,
/// 0.93, 0.94 and 0.95. (0.78, 0.79, 0.80, 0.81 and 0.86 hold the registration
/// role as role v1 as well, which another step takes first; 0.78 and 0.79 hold
/// the declarations as v10, which their own step takes straight to the
/// current identity. The accepted chain is pinned in the module's own test.)
#[test]
fn the_stores_of_every_admitted_writer_holding_the_two_families_are_upgraded_alike() {
    for (subversion, revision) in [(92, 3), (93, 15), (94, 10), (95, 0), (95, 3)] {
        let planted = planted();
        let directory = tempfile::tempdir().expect("temporary store directory");
        let path = directory.path().join("flow.sema");
        plant_0_95_store(&path, version(subversion, revision), &planted);
        if let Err(error) = ConfigurationOnlyStore::open(&path) {
            panic!("0.{subversion}.{revision} opens: {error}");
        }
        assert_read_as_faculties(&path, &planted);
    }
}

/// A store this format stamped, holding either family under the 0.95
/// identity, is refused before any write, as every family under an earlier
/// identity is: nothing upgrades it, and its stamp says every family is
/// current.
#[test]
fn a_store_stamped_0_96_holding_a_0_95_identity_is_refused_before_any_write() {
    let planted = planted();
    let directory = tempfile::tempdir().expect("temporary store directory");
    let path = directory.path().join("flow.sema");
    plant_0_95_store(&path, FlowStoreState::writer(), &planted);
    let before = std::fs::read(&path).expect("store reads");
    for (opener, open) in openers() {
        match open(&path) {
            Some(StoreError::UnrecognizedMemory { reason, .. }) => {
                assert!(
                    reason.contains("earlier identity"),
                    "{opener}: the refusal names the cause: {reason}"
                );
            }
            other => panic!("{opener}: the store is refused as unrecognized, not {other:?}"),
        }
        assert_eq!(
            std::fs::read(&path).expect("store rereads"),
            before,
            "{opener}: nothing was written"
        );
    }
}
