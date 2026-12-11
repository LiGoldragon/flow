//! Genuine populated Matrices crossing the address and minted-word upgrades.

use crate::store::faculties::ReadsFaculties as _;
use crate::store::metaflow::SleepsMetaflows as _;
use crate::store::{FlowStore, OpensFlowStore as _};
use flow_ethos::{Domain, Faculty, Message, OpenEnum as _, QueueEntry, Request, Role, SentBy};
use std::path::{Path, PathBuf};

const PURPOSE: &str = "arbitrary prose keeps ExtraordinarilyLongRoleHeapBacked and ExtraordinarilyLongDomainHeapBacked unchanged";
const NOTICE: &str =
    "arbitrary text ExtraordinarilyLongRoleHeapBacked ExtraordinarilyLongDomainHeapBacked Oak Rex";

type Readback = (
    meta_signal_flow::FacultyDirectory,
    Vec<meta_signal_flow::Permaflow>,
    flow_ethos::Metaflow,
    Option<Faculty>,
);

fn source() -> PathBuf {
    PathBuf::from(super::PREVIOUS_MATRIX)
}

fn faculty(role: &str, domain: &str) -> Faculty {
    Faculty {
        role: Role::named(role, ()).expect("a fixed role or camel ID"),
        domain: Domain::named(domain, ()).expect("a fixed domain or camel ID"),
    }
}

fn asserted(store: &FlowStore) -> Readback {
    let fixed = faculty("Design", "System");
    let short = faculty("rex", "oak");
    let long = faculty(
        "extraordinarilyLongRoleHeapBacked",
        "extraordinarilyLongDomainHeapBacked",
    );

    let answer = store
        .faculties_answer()
        .expect("the faculty registry reads");
    let roles = answer
        .added_roles
        .0
        .iter()
        .map(AsRef::<str>::as_ref)
        .collect::<Vec<_>>();
    assert_eq!(roles, ["rex", "extraordinarilyLongRoleHeapBacked"]);
    let domains = answer
        .added_domains
        .0
        .iter()
        .map(AsRef::<str>::as_ref)
        .collect::<Vec<_>>();
    assert_eq!(
        domains,
        [
            "atomicTrialAlphaMindSol",
            "atomicTrialBetaPsycheOpus",
            "oak",
            "extraordinarilyLongDomainHeapBacked",
        ]
    );

    assert_eq!(
        answer.directory.0.len(),
        4,
        "only the four declared faculties"
    );
    assert!(
        answer
            .directory
            .0
            .iter()
            .any(|entry| entry.faculty == fixed)
    );
    let entry = answer
        .directory
        .0
        .iter()
        .find(|entry| entry.faculty == long)
        .expect("the long faculty key crossed");
    assert_eq!(entry.former.0.as_slice(), std::slice::from_ref(&short));
    let resolved = store
        .resolve_faculty(&short)
        .expect("the former key resolves");
    assert_eq!(resolved, Some(long.clone()));

    let definitions = store
        .permaflow_definitions()
        .expect("the keyed declarations read");
    assert_eq!(definitions.len(), 4);
    let declaration = definitions
        .iter()
        .find(|definition| definition.faculty == long)
        .expect("the current long declaration reads by its converted key");
    assert_eq!(
        declaration.purpose.0, PURPOSE,
        "arbitrary prose is untouched"
    );

    let metaflow = store
        .metaflow(&long)
        .expect("the keyed Metaflow reads")
        .expect("the keyed Metaflow is present");
    assert_eq!(metaflow.faculty, long);
    assert_eq!(metaflow.state, flow_ethos::State::Asleep);
    assert!(metaflow.past.0.is_empty());
    let [
        QueueEntry {
            delivery_id,
            request_id,
            sent_by,
            delivery,
            message,
        },
    ] = metaflow.queue.0.as_slice()
    else {
        panic!("the nested queue has exactly its witness entry")
    };
    assert_eq!(*delivery_id, flow_ethos::DeliveryId(9804));
    assert_eq!(request_id.0, "old1");
    assert_eq!(sent_by, &SentBy::Sender(short));
    assert_eq!(delivery, &flow_ethos::Delivery::Queue);
    assert_eq!(message, &Message::Soft(Request::Notice(NOTICE.into())));

    (answer, definitions, metaflow, resolved)
}

fn copy(source: &Path, destination: &Path) {
    std::fs::copy(source, destination).expect("the witness Matrix copies");
}

#[test]
fn populated_0984_matrix_opens_and_reopens_logically_idempotently() {
    let source = source();
    let source_before = std::fs::read(&source).expect("the old Matrix reads");
    let directory = tempfile::tempdir().expect("an isolated upgrade directory");
    let upgraded = directory.path().join("flow.sema");
    copy(&source, &upgraded);

    let store =
        FlowStore::open_configured(&upgraded).expect("the populated 0.98.4 Matrix upgrades");
    let first = asserted(&store);
    drop(store);

    let reopened = FlowStore::open_configured(&upgraded).expect("the upgraded Matrix reopens");
    let second = asserted(&reopened);
    drop(reopened);
    assert_eq!(
        second, first,
        "the second open is logically identical to the upgraded open"
    );
    assert_eq!(
        std::fs::read(&source).expect("the old source Matrix still reads"),
        source_before,
        "only the isolated copy was upgraded"
    );
}

#[derive(Debug, PartialEq, Eq)]
struct RawProof {
    writer: crate::generated::memory::NexusVersion,
    families: Vec<RawFamily>,
}

#[derive(Debug, PartialEq, Eq)]
struct RawFamily {
    name: String,
    identity: Vec<u8>,
    rows: Option<Vec<(String, Vec<u8>)>>,
}

fn raw_proof(path: &Path) -> RawProof {
    use redb::{ReadableDatabase as _, ReadableTable as _};
    let database = redb::ReadOnlyDatabase::open(path).expect("the raw witness opens");
    let read = database.begin_read().expect("the raw witness reads");
    let state = read
        .open_table(super::super::FLOW_STATE_RAW_TABLE)
        .expect("the state table opens");
    let state = rkyv::from_bytes::<super::super::FlowStoreState, rkyv::rancor::Error>(
        state
            .get(super::super::STATE_KEY.to_owned())
            .expect("the state reads")
            .expect("the state exists")
            .value(),
    )
    .expect("the state restores");
    let catalog = read
        .open_table(super::super::SEMA_CATALOG_TABLE)
        .expect("the catalog opens");
    let mut families = Vec::new();
    for &name in super::TABLES {
        let Some(identity) = catalog.get(name).expect("the catalog entry reads") else {
            continue;
        };
        let rows = match read.open_table(redb::TableDefinition::<String, &[u8]>::new(name)) {
            Ok(table) => Some(
                table
                    .iter()
                    .expect("the rows iterate")
                    .map(|row| {
                        let (key, value) = row.expect("a raw row reads");
                        (key.value(), value.value().to_vec())
                    })
                    .collect(),
            ),
            Err(redb::TableError::TableDoesNotExist(_)) => None,
            Err(error) => panic!("{name}: {error}"),
        };
        families.push(RawFamily {
            name: name.into(),
            identity: identity.value().to_vec(),
            rows,
        });
    }
    RawProof {
        writer: state.nexus_version,
        families,
    }
}

fn corrupt_registry(path: &Path) {
    use redb::ReadableTable as _;
    let database = redb::Database::open(path).expect("the witness opens for corruption");
    let write = database.begin_write().expect("the corruption starts");
    {
        let mut table = write
            .open_table(redb::TableDefinition::<String, &[u8]>::new(
                super::super::faculties::SETTINGS_TABLE,
            ))
            .expect("the registry table opens");
        let key = super::super::faculties::SETTINGS_FAMILY.to_owned();
        assert!(
            table
                .get(key.clone())
                .expect("the registry row reads")
                .is_some()
        );
        table
            .insert(key, &[0xff_u8][..])
            .expect("the corrupt registry row writes");
    }
    write.commit().expect("the corruption commits");
}

#[test]
fn corrupt_late_registry_row_rolls_back_the_whole_upgrade() {
    let source = source();
    let directory = tempfile::tempdir().expect("an isolated rollback directory");
    let corrupt = directory.path().join("flow.sema");
    copy(&source, &corrupt);
    corrupt_registry(&corrupt);
    let proof = raw_proof(&corrupt);

    let error = FlowStore::open_configured(&corrupt)
        .err()
        .expect("the corrupt registry refuses the upgrade");
    let refusal = format!("{error:?}");
    assert!(
        refusal.contains("RkyvDecode") && refusal.contains(super::super::faculties::SETTINGS_TABLE),
        "unexpected refusal: {refusal}"
    );
    assert_eq!(
        raw_proof(&corrupt),
        proof,
        "writer, registered identities and all affected keys and row bytes stay exact"
    );
}

/// The old writer recorded the very same event twice, once by harness and
/// once by faculty. Its second row holds a copy of the old faculty key inside
/// its archived value, not just in the redb index.
#[test]
fn previous_faculty_turn_end_is_rekeyed_and_its_harness_key_is_unchanged() {
    use crate::store::turn_end::RecordsTurnEnds as _;
    let keys = |path: &Path| -> Vec<String> {
        raw_proof(path)
            .families
            .into_iter()
            .find(|family| family.name == "flow_nexus_turn_ends")
            .expect("the turn-end family is registered")
            .rows
            .expect("both old-writer rows exist")
            .into_iter()
            .map(|(key, _)| key)
            .collect()
    };
    let original = source();
    assert_eq!(
        keys(&original),
        [
            "2-Codex",
            "faculty/ExtraordinarilyLongRoleHeapBacked:ExtraordinarilyLongDomainHeapBacked",
        ]
    );
    let expected = signal_flow::TurnEnd {
        faculty: faculty(
            "extraordinarilyLongRoleHeapBacked",
            "extraordinarilyLongDomainHeapBacked",
        ),
        harness_kind: signal_flow::HarnessKind::Codex,
        flow_id: signal_flow::FlowId("abc123".into()),
        observed_at: signal_flow::ObservedAt(8079),
    };
    let temp = tempfile::tempdir().unwrap();
    let path = temp.path().join("flow.sema");
    copy(&original, &path);
    for _ in 0..2 {
        let store = FlowStore::open_configured(&path).expect("the old turn ends cross on open");
        assert_eq!(
            store.last_turn_end_of(&expected.faculty).unwrap().as_ref(),
            Some(&expected)
        );
        assert_eq!(
            store.last_turn_ends().unwrap().as_slice(),
            std::slice::from_ref(&expected)
        );
        drop(store);
        assert_eq!(
            keys(&path),
            [
                "2-Codex",
                "faculty/extraordinarilyLongRoleHeapBacked:extraordinarilyLongDomainHeapBacked",
            ]
        );
    }
}

/// The direct 0.97 route must resolve the old Address and convert the
/// independent domain registry in the same Matrix upgrade.
#[test]
fn configured_0974_converts_the_registry_and_the_address_hold_together() {
    use crate::store::faculty_hold::HoldsLaunchFaculty as _;
    use crate::store::writer_version::{ReadsStampedWriter as _, VersionsState as _};

    let old = source().with_file_name("flow-0.97.4.sema");
    let version = FlowStore::stamped_writer(&old).unwrap().unwrap();
    assert_eq!(
        (version.major.0, version.subversion.0, version.revision.0),
        (0, 97, 4)
    );
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("flow.sema");
    copy(&old, &path);
    let expected = faculty("Code", "gardening");

    for _ in 0..2 {
        let store = FlowStore::open_configured(&path).expect("the configured 0.97.4 copy opens");
        let answer = store.faculties_answer().unwrap();
        assert!(
            answer
                .added_domains
                .0
                .iter()
                .any(|name| name.as_ref() == "gardening")
        );
        let entry = answer
            .directory
            .0
            .iter()
            .find(|entry| entry.faculty == expected)
            .expect("the address-to-faculty row survives");
        assert_eq!(entry.faculty_id.0, "real-faculty");
        let hold = store
            .faculty_hold("real-flow")
            .unwrap()
            .expect("the old Address hold survives");
        assert_eq!(hold.faculty, expected);
        drop(store);
        assert_eq!(
            FlowStore::stamped_writer(&path).unwrap(),
            Some(crate::store::FlowStoreState::writer())
        );
    }
}
