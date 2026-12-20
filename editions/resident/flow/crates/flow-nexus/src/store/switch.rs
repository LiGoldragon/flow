//! A Switch is custody of one Matrix, not an import or a second authority.

#[path = "switch/owner_recovery.rs"]
mod owner_recovery;
use owner_recovery::RepairsOwnedSeal as _;

use std::collections::{BTreeMap, BTreeSet};
use std::fs::File;
use std::os::fd::AsRawFd as _;
use std::os::unix::{ffi::OsStrExt as _, fs::MetadataExt as _};
use std::path::PathBuf;

use redb::{ReadableDatabase as _, ReadableTable as _, TableHandle as _};
use sema_engine::{
    AtomicCommitReceipt, CommitSequence, DatabaseMarker, OpensFinalizedImage as _,
    SnapshotIdentifier,
};

use super::running_tables::{PreparedTables, PreparesRunningTables, RegistersStoreTables};
use super::writer_version::GatesDurableWriterOperations as _;
use super::*;
use crate::socket_link::MovesSwitchLinks as _;

pub(super) const TABLE: &str = "flow_nexus_switch_custody";
pub(super) const FAMILY: &str = "flow-nexus-switch-custody";
pub(super) const SCHEMA: &str = "flow-nexus-switch-custody-v1";

const RAW_CUSTODY: redb::TableDefinition<String, &[u8]> = redb::TableDefinition::new(TABLE);
const LATEST_SEQUENCE: &str = "latest_commit_sequence";
const LATEST_SNAPSHOT: &str = "latest_snapshot";

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq)]
struct MatrixIdentity {
    canonical_path: Vec<u8>,
    device: u64,
    inode: u64,
}

#[cfg(test)]
impl SwitchRecord {
    pub(super) fn corpus() -> [(&'static str, Self); 3] {
        let handoff = SealedHandoff {
            matrix: MatrixIdentity {
                canonical_path: b"/matrix/flow.sema".to_vec(),
                device: 37,
                inode: 413,
            },
            incumbent_socket: "/runtime/a/flow.sock".into(),
            successor_socket: "/runtime/b/flow.sock".into(),
            link_paths: vec!["/links/abc123.sock".into(), "/links/abc124.sock".into()],
            marker: DatabaseMarker::new(CommitSequence::new(72), SnapshotIdentifier::new(83)),
        };
        [
            ("switch_custody/Sealed", Self::Sealed(handoff.clone())),
            ("switch_custody/Taken", Self::Taken(handoff.clone())),
            ("switch_custody/Unsealed", Self::Unsealed(handoff)),
        ]
    }
}

/// Exact durable evidence of the incumbent's final Matrix write.
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct SealedHandoff {
    matrix: MatrixIdentity,
    pub(crate) incumbent_socket: String,
    pub(crate) link_paths: Vec<String>,
    pub successor_socket: String,
    marker: DatabaseMarker,
}

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq)]
pub(super) enum SwitchRecord {
    Sealed(SealedHandoff),
    Taken(SealedHandoff),
    Unsealed(SealedHandoff),
}

pub(super) trait DescribesCustodyRecord {
    fn handoff(&self) -> &SealedHandoff;
    fn descriptor() -> TableDescriptor<SwitchRecord>;
}

impl DescribesCustodyRecord for SwitchRecord {
    fn handoff(&self) -> &SealedHandoff {
        match self {
            Self::Sealed(handoff) | Self::Taken(handoff) | Self::Unsealed(handoff) => handoff,
        }
    }

    fn descriptor() -> TableDescriptor<Self> {
        TableDescriptor::new(
            TableName::new(TABLE),
            FamilyName::new(FAMILY),
            Self::schema_hash(),
        )
    }
}

impl EngineRecord for SwitchRecord {
    fn record_key(&self) -> RecordKey {
        let role = match self {
            Self::Sealed(_) => "seal",
            Self::Taken(_) | Self::Unsealed(_) => "resolution",
        };
        RecordKey::new(format!(
            "{role}:{}",
            self.handoff().marker.commit_sequence().value()
        ))
    }
}

impl MemoryDefinition for SwitchRecord {
    fn memory_version() -> MemoryVersion {
        MemoryVersion::new(1)
    }

    fn schema_hash() -> SchemaHash {
        SchemaHash::for_label(SCHEMA)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SwitchView {
    Open,
    Sealed(SealedHandoff),
    Taken(SealedHandoff),
    Owned(SealedHandoff),
}

pub trait CustodiesFlowMatrix: Sized {
    fn seal_commit_not_attempted(&self, matrix: &Path) -> bool;
    fn seal(
        &self,
        matrix: &Path,
        incumbent_socket: &str,
        successor_socket: &str,
        link_paths: Vec<String>,
    ) -> Result<SealedHandoff, StoreError>;

    fn switch_view(matrix: &Path, local_socket: &str) -> Result<SwitchView, StoreError>;
    fn complete_seal(
        matrix: &Path,
        local_socket: &str,
        expected: &SealedHandoff,
    ) -> Result<(), StoreError>;
    fn take(
        matrix: &Path,
        local_socket: &str,
        curriculum: meta_signal_flow::CurriculumNexusPath,
    ) -> Result<Self, StoreError>;
    fn unseal(
        matrix: &Path,
        local_socket: &str,
        expected: &SealedHandoff,
    ) -> Result<Self, StoreError>;
    fn open_switch_owner(matrix: &Path, local_socket: &str) -> Result<Self, StoreError>;
    fn recover_switch_owner(matrix: &Path, local_socket: &str) -> Result<SwitchView, StoreError>;
}

/// A descriptor is kept beside the Engine so its open cannot cross onto a
/// replacement image with coincidentally equal Matrix counters.
pub(super) struct MatrixFile {
    file: File,
    identity: MatrixIdentity,
}

pub(super) trait PinsMatrixFile: Sized {
    fn open(path: &Path) -> Result<Self, StoreError>;
    fn pinned_path(&self) -> PathBuf;
    fn verify_at(&self, path: &Path) -> Result<(), StoreError>;
}

impl PinsMatrixFile for MatrixFile {
    fn open(path: &Path) -> Result<Self, StoreError> {
        if !path.is_absolute() || path.file_name().is_none() {
            return Err(StoreError::InvalidStorePath);
        }
        let canonical = path.canonicalize().map_err(StoreError::switch_image)?;
        let file = File::open(&canonical).map_err(StoreError::switch_image)?;
        let metadata = file.metadata().map_err(StoreError::switch_image)?;
        if !metadata.is_file() {
            return Err(StoreError::InvalidStorePath);
        }
        let matrix = Self {
            file,
            identity: MatrixIdentity {
                canonical_path: canonical.as_os_str().as_bytes().to_vec(),
                device: metadata.dev(),
                inode: metadata.ino(),
            },
        };
        matrix.verify_at(path)?;
        Ok(matrix)
    }

    /// redb opens the same inode exclusively via this descriptor, not via
    /// another traversal of the configured path. Its lock remains redb's.
    fn pinned_path(&self) -> PathBuf {
        Path::new("/proc/self/fd").join(self.file.as_raw_fd().to_string())
    }

    fn verify_at(&self, path: &Path) -> Result<(), StoreError> {
        let canonical = path
            .canonicalize()
            .map_err(|_| StoreError::SwitchPlaceMismatch)?;
        let metadata = canonical
            .metadata()
            .map_err(|_| StoreError::SwitchPlaceMismatch)?;
        if self.identity.canonical_path != canonical.as_os_str().as_bytes()
            || self.identity.device != metadata.dev()
            || self.identity.inode != metadata.ino()
        {
            return Err(StoreError::SwitchPlaceMismatch);
        }
        Ok(())
    }
}

trait DescribesUnreadableSwitchImage {
    fn switch_image(error: impl std::fmt::Display) -> Self;
}

impl DescribesUnreadableSwitchImage for StoreError {
    fn switch_image(error: impl std::fmt::Display) -> Self {
        Self::SwitchImage(error.to_string())
    }
}

trait AdvancesDatabaseMarker {
    fn next_committed(self) -> Result<DatabaseMarker, StoreError>;
}

impl AdvancesDatabaseMarker for DatabaseMarker {
    fn next_committed(self) -> Result<DatabaseMarker, StoreError> {
        let sequence = self.commit_sequence().value().checked_add(1);
        let snapshot = self.snapshot().value().checked_add(1);
        match (sequence, snapshot) {
            (Some(sequence), Some(snapshot)) => Ok(DatabaseMarker::new(
                CommitSequence::new(sequence),
                SnapshotIdentifier::new(snapshot),
            )),
            _ => Err(StoreError::switch_image("Matrix marker exhausted")),
        }
    }
}

trait NamesReceiptMarker {
    fn marker(&self) -> DatabaseMarker;
}

impl NamesReceiptMarker for AtomicCommitReceipt {
    fn marker(&self) -> DatabaseMarker {
        DatabaseMarker::new(self.commit_sequence(), self.snapshot())
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum Custody {
    Open,
    Sealed(SealedHandoff),
    Taken(SealedHandoff),
    Unsealed(SealedHandoff),
}

trait InterpretsCustody: Sized {
    fn owner(&self) -> Option<&str>;
    fn view(self, local_socket: &str) -> Result<SwitchView, StoreError>;
    fn from_rows(
        rows: Vec<(String, SwitchRecord)>,
        file: &MatrixFile,
        current: DatabaseMarker,
    ) -> Result<Self, StoreError>;
}

impl InterpretsCustody for Custody {
    fn owner(&self) -> Option<&str> {
        match self {
            Self::Taken(handoff) => Some(&handoff.successor_socket),
            Self::Unsealed(handoff) => Some(&handoff.incumbent_socket),
            Self::Open | Self::Sealed(_) => None,
        }
    }

    fn view(self, local_socket: &str) -> Result<SwitchView, StoreError> {
        match self {
            Self::Open => Ok(SwitchView::Open),
            Self::Sealed(handoff)
                if local_socket == handoff.incumbent_socket
                    || local_socket == handoff.successor_socket =>
            {
                Ok(SwitchView::Sealed(handoff))
            }
            Self::Taken(handoff) if local_socket == handoff.incumbent_socket => {
                Ok(SwitchView::Taken(handoff))
            }
            Self::Taken(handoff) if local_socket == handoff.successor_socket => {
                Ok(SwitchView::Owned(handoff))
            }
            Self::Unsealed(handoff) if local_socket == handoff.incumbent_socket => {
                Ok(SwitchView::Owned(handoff))
            }
            // The former passive seat knows only that it cannot Take. No
            // outsider or other owner is authenticated by an absent Seal.
            Self::Unsealed(handoff) if local_socket == handoff.successor_socket => {
                Err(StoreError::SwitchNotSealed)
            }
            _ => Err(StoreError::SwitchPlaceMismatch),
        }
    }

    fn from_rows(
        rows: Vec<(String, SwitchRecord)>,
        file: &MatrixFile,
        current: DatabaseMarker,
    ) -> Result<Self, StoreError> {
        let mut seals = BTreeMap::new();
        let mut resolutions = BTreeMap::new();
        for (key, row) in rows {
            let handoff = row.handoff();
            if key != row.record_key().to_owned_string() {
                return Err(StoreError::switch_image(
                    "custody record key differs from its coordinate",
                ));
            }
            if handoff.matrix != file.identity
                || handoff.incumbent_socket.is_empty()
                || handoff.successor_socket.is_empty()
                || handoff.incumbent_socket == handoff.successor_socket
            {
                return Err(StoreError::SwitchPlaceMismatch);
            }
            let coordinate = handoff.marker.commit_sequence();
            let previous = match row {
                SwitchRecord::Sealed(handoff) => seals.insert(coordinate, handoff).is_some(),
                row => resolutions.insert(coordinate, row).is_some(),
            };
            if previous {
                return Err(StoreError::switch_image("duplicate custody coordinate"));
            }
        }

        let mut state = Self::Open;
        let mut settled = DatabaseMarker::genesis();
        for (coordinate, seal) in seals {
            if matches!(state, Self::Sealed(_))
                || state
                    .owner()
                    .is_some_and(|owner| owner != seal.incumbent_socket)
                || seal.marker.commit_sequence() <= settled.commit_sequence()
                || seal.marker.snapshot() <= settled.snapshot()
                || seal.marker.commit_sequence() > current.commit_sequence()
                || seal.marker.snapshot() > current.snapshot()
            {
                return Err(StoreError::switch_image(
                    "custody sequence does not follow the prior owner",
                ));
            }
            state = match resolutions.remove(&coordinate) {
                None if seal.marker == current => Self::Sealed(seal),
                None => {
                    return Err(StoreError::switch_image(
                        "unresolved Seal is not the final Matrix write",
                    ));
                }
                Some(resolution) if resolution.handoff() == &seal => {
                    settled = seal.marker.next_committed()?;
                    if settled.commit_sequence() > current.commit_sequence()
                        || settled.snapshot() > current.snapshot()
                    {
                        return Err(StoreError::switch_image(
                            "custody resolution lies beyond the Matrix",
                        ));
                    }
                    match resolution {
                        SwitchRecord::Taken(_) => Self::Taken(seal),
                        SwitchRecord::Unsealed(_) => Self::Unsealed(seal),
                        SwitchRecord::Sealed(_) => unreachable!("seals collected separately"),
                    }
                }
                Some(_) => {
                    return Err(StoreError::switch_image(
                        "custody resolution differs from its Seal",
                    ));
                }
            };
        }
        if !resolutions.is_empty() {
            return Err(StoreError::switch_image("custody resolution has no Seal"));
        }
        Ok(state)
    }
}

pub(super) trait ReadsSwitchRecords {
    fn switch_rows(&self) -> Result<Vec<(String, SwitchRecord)>, StoreError>;

    fn reject_marked(&self) -> Result<(), StoreError> {
        if self.switch_rows()?.is_empty() {
            Ok(())
        } else {
            Err(StoreError::SwitchAuthorityRequired)
        }
    }
}

impl ReadsSwitchRecords for redb::ReadTransaction {
    fn switch_rows(&self) -> Result<Vec<(String, SwitchRecord)>, StoreError> {
        let table = match self.open_table(RAW_CUSTODY) {
            Ok(table) => table,
            Err(redb::TableError::TableDoesNotExist(_)) => return Ok(Vec::new()),
            Err(error) => return Err(StoreError::switch_image(error)),
        };
        table
            .iter()
            .map_err(StoreError::switch_image)?
            .map(|entry| {
                let (key, value) = entry.map_err(StoreError::switch_image)?;
                let row = rkyv::from_bytes::<SwitchRecord, rkyv::rancor::Error>(value.value())
                    .map_err(StoreError::switch_image)?;
                Ok((key.value(), row))
            })
            .collect()
    }
}

impl ReadsSwitchRecords for Engine {
    fn switch_rows(&self) -> Result<Vec<(String, SwitchRecord)>, StoreError> {
        let table = TableReference::<SwitchRecord>::new(TableName::new(TABLE));
        Ok(self
            .storage_reader()
            .read(|read| table.sema_table().iter(read))
            .map_err(sema_engine::Error::from)?)
    }
}

struct Inspection {
    file: Arc<MatrixFile>,
    catalog: BTreeMap<String, TableRegistration>,
    marker: DatabaseMarker,
    custody: Custody,
}

trait InspectsSwitchMatrix: Sized {
    fn read(path: &Path) -> Result<Self, StoreError>;
    fn read_checking(
        path: &Path,
        check: impl FnOnce(&Custody) -> Result<(), StoreError>,
    ) -> Result<Self, StoreError>;
    fn read_checkpoint(
        file: Arc<MatrixFile>,
        read: &redb::ReadTransaction,
    ) -> Result<Self, StoreError>;
    fn prepare(self, path: &Path, acquire: Acquisition) -> FinalizedOpen;
}

impl InspectsSwitchMatrix for Inspection {
    fn read(path: &Path) -> Result<Self, StoreError> {
        Self::read_checking(path, |_| Ok(()))
    }

    fn read_checking(
        path: &Path,
        check: impl FnOnce(&Custody) -> Result<(), StoreError>,
    ) -> Result<Self, StoreError> {
        let file = MatrixFile::open(path)?;
        let database = match redb::ReadOnlyDatabase::open(file.pinned_path()) {
            Ok(database) => database,
            Err(redb::DatabaseError::DatabaseAlreadyOpen | redb::DatabaseError::RepairAborted) => {
                return Err(StoreError::SwitchTakeUncertain);
            }
            Err(error) => return Err(StoreError::switch_image(error)),
        };
        let read = database.begin_read().map_err(StoreError::switch_image)?;
        let inspected = Self::read_checkpoint(Arc::new(file), &read)?;
        check(&inspected.custody)?;
        inspected.file.verify_at(path)?;
        Ok(inspected)
    }

    fn read_checkpoint(
        file: Arc<MatrixFile>,
        read: &redb::ReadTransaction,
    ) -> Result<Self, StoreError> {
        let rows = read.switch_rows()?;
        if rows.is_empty() {
            return Ok(Self {
                file,
                catalog: BTreeMap::new(),
                marker: DatabaseMarker::genesis(),
                custody: Custody::Open,
            });
        }

        let meta = read
            .open_table(SEMA_META_TABLE)
            .map_err(StoreError::switch_image)?;
        if meta
            .get(SEMA_SCHEMA_VERSION_KEY)
            .map_err(StoreError::switch_image)?
            .map(|value| value.value())
            != Some(u64::from(FLOW_SCHEMA_VERSION))
        {
            return Err(StoreError::switch_image(
                "Matrix schema differs from this Nexus",
            ));
        }
        let marker = read.matrix_marker()?;
        let state_table = read
            .open_table(FLOW_STATE_RAW_TABLE)
            .map_err(StoreError::switch_image)?;
        let state_bytes = state_table
            .get(STATE_KEY.to_owned())
            .map_err(StoreError::switch_image)?
            .ok_or_else(|| StoreError::switch_image("Matrix has no Flow identity"))?;
        let state = rkyv::from_bytes::<FlowStoreState, rkyv::rancor::Error>(state_bytes.value())
            .map_err(StoreError::switch_image)?;
        if !state.valid_writer()
            || !state
                .nexus_version
                .shares_format_with(&FlowStoreState::writer())
        {
            return Err(StoreError::switch_image(
                "Matrix writer format is not a Switch peer",
            ));
        }
        let catalog_table = read
            .open_table(SEMA_CATALOG_TABLE)
            .map_err(StoreError::switch_image)?;
        let catalog: BTreeMap<_, _> = catalog_table
            .iter()
            .map_err(StoreError::switch_image)?
            .map(|entry| {
                let (key, value) = entry.map_err(StoreError::switch_image)?;
                let row = rkyv::from_bytes::<TableRegistration, rkyv::rancor::Error>(value.value())
                    .map_err(StoreError::switch_image)?;
                if !FlowStore::is_exact_current_flow_registration(key.value(), &row) {
                    return Err(StoreError::switch_image(format!(
                        "incompatible Matrix family {:?}",
                        key.value()
                    )));
                }
                Ok((key.value().to_owned(), row))
            })
            .collect::<Result<_, _>>()?;
        let names: BTreeSet<_> = catalog.keys().cloned().collect();
        if !FlowStore::has_expected_flow_catalog(&names) {
            return Err(StoreError::switch_image(
                "Matrix catalog does not match Flow",
            ));
        }
        for physical in read.list_tables().map_err(StoreError::switch_image)? {
            if physical.name().starts_with("flow_nexus_") && !names.contains(physical.name()) {
                return Err(StoreError::switch_image(format!(
                    "unregistered Flow family {:?}",
                    physical.name()
                )));
            }
        }
        let custody = Custody::from_rows(rows, &file, marker)?;
        Ok(Self {
            file,
            catalog,
            marker,
            custody,
        })
    }

    fn prepare(self, path: &Path, acquire: Acquisition) -> FinalizedOpen {
        let request = EngineOpen::new(
            self.file.pinned_path(),
            SchemaVersion::new(FLOW_SCHEMA_VERSION),
        );
        FinalizedOpen {
            file: self.file,
            path: path.to_path_buf(),
            origin: self.custody,
            marker: self.marker,
            prepared: PreparedTables::new(self.catalog, request),
            acquire,
        }
    }
}

enum Acquisition {
    Take(SealedHandoff, meta_signal_flow::CurriculumNexusPath),
    Unseal(SealedHandoff),
    Restart,
}

pub(super) enum RunningOpen {
    Normal(MatrixFile),
    Finalized(Box<FinalizedOpen>),
}

pub(super) struct FinalizedOpen {
    file: Arc<MatrixFile>,
    path: PathBuf,
    origin: Custody,
    marker: DatabaseMarker,
    prepared: PreparedTables,
    acquire: Acquisition,
}

trait AcquiresFinalizedMatrix {
    fn acquire(self) -> Result<OpenedMatrix, StoreError>;
}

impl AcquiresFinalizedMatrix for FinalizedOpen {
    fn acquire(self) -> Result<OpenedMatrix, StoreError> {
        self.file.verify_at(&self.path)?;
        let engine = Engine::open_finalized(self.prepared.into_request(), self.marker)
            .map_err(|_| StoreError::SwitchTakeUncertain)?;
        let actual = engine.current_database_marker()?;
        if actual != self.marker
            || Custody::from_rows(engine.switch_rows()?, &self.file, actual)? != self.origin
        {
            return Err(StoreError::SwitchTakeUncertain);
        }
        self.file.verify_at(&self.path)?;
        let initialization = match self.acquire {
            Acquisition::Take(handoff, curriculum) => {
                if !handoff
                    .all_at_successor()
                    .map_err(|_| StoreError::SwitchLinksUnmoved)?
                {
                    return Err(StoreError::SwitchLinksUnmoved);
                }
                let table = TableReference::new(META_NEXUS_CONFIGURATION_TABLE_NAME);
                let rows =
                    engine.match_records(QueryPlan::<StoredMetaNexusConfiguration>::all(table))?;
                let [configuration] = rows.records() else {
                    return Err(StoreError::NexusUnconfigured);
                };
                let mut configuration = configuration.clone();
                configuration.configure_nexus.curriculum_nexus_path = curriculum;
                let commit = engine
                    .begin_atomic_commit()
                    .assert(
                        TableReference::new(TableName::new(TABLE)),
                        SwitchRecord::Taken(handoff),
                    )
                    .mutate(table, configuration);
                let expected = self.marker.next_committed()?;
                let receipt = engine
                    .commit_atomic(commit)
                    .map_err(|_| StoreError::SwitchTakeUncertain)?;
                if receipt.operation_count() != 2 || receipt.marker() != expected {
                    return Err(StoreError::SwitchTakeUncertain);
                }
                OpenInitialization::Take
            }
            Acquisition::Unseal(handoff) => {
                let expected = self.marker.next_committed()?;
                // Nothing can Take while these exact recorded links are moved.
                handoff
                    .to_incumbent()
                    .map_err(|_| StoreError::SwitchLinksUnmoved)?;
                let commit = engine.begin_atomic_commit().assert(
                    TableReference::new(TableName::new(TABLE)),
                    SwitchRecord::Unsealed(handoff),
                );
                let receipt = engine
                    .commit_atomic(commit)
                    .map_err(|_| StoreError::SwitchTakeUncertain)?;
                if receipt.operation_count() != 1 || receipt.marker() != expected {
                    return Err(StoreError::SwitchTakeUncertain);
                }
                OpenInitialization::Unseal
            }
            Acquisition::Restart => OpenInitialization::Normal,
        };
        Ok(OpenedMatrix {
            engine,
            file: self.file,
            initialization,
        })
    }
}

pub(super) enum RunningTables {
    Normal {
        engine: Box<Engine>,
        file: Arc<MatrixFile>,
    },
    Finalized(Box<FinalizedOpen>),
}

pub(super) trait FinishesRunningTables {
    fn finish(self) -> Result<OpenedMatrix, StoreError>;
}

impl FinishesRunningTables for RunningTables {
    fn finish(self) -> Result<OpenedMatrix, StoreError> {
        match self {
            Self::Normal { engine, file } => Ok(OpenedMatrix {
                engine: *engine,
                file,
                initialization: OpenInitialization::Normal,
            }),
            Self::Finalized(finalized) => finalized.acquire(),
        }
    }
}

impl RegistersStoreTables for RunningTables {
    fn register_table<T>(
        &mut self,
        descriptor: TableDescriptor<T>,
    ) -> Result<TableReference<T>, StoreError>
    where
        T: sema_engine::EngineStoredValue + Send + Sync + 'static,
        T::Archived: rkyv::Deserialize<T, rkyv::api::high::HighDeserializer<rkyv::rancor::Error>>
            + for<'a> rkyv::bytecheck::CheckBytes<super::running_tables::ArchiveValidation<'a>>,
    {
        match self {
            Self::Normal { engine, .. } => Ok(engine.register_table(descriptor)?),
            Self::Finalized(finalized) => finalized.prepared.register_table(descriptor),
        }
    }

    fn initialization_engine(&self) -> Option<&Engine> {
        match self {
            Self::Normal { engine, .. } => Some(engine),
            Self::Finalized(_) => None,
        }
    }
}

pub(super) struct OpenedMatrix {
    pub(super) engine: Engine,
    pub(super) file: Arc<MatrixFile>,
    pub(super) initialization: OpenInitialization,
}

pub(super) enum OpenInitialization {
    Normal,
    Take,
    Unseal,
}

impl CustodiesFlowMatrix for FlowStore {
    fn seal_commit_not_attempted(&self, matrix: &Path) -> bool {
        self.engine.seal_commit_not_attempted()
            && self
                .matrix_file
                .as_ref()
                .is_some_and(|file| file.verify_at(matrix).is_ok())
    }
    fn seal(
        &self,
        matrix: &Path,
        incumbent_socket: &str,
        successor_socket: &str,
        link_paths: Vec<String>,
    ) -> Result<SealedHandoff, StoreError> {
        let file = self
            .matrix_file
            .as_ref()
            .ok_or(StoreError::SwitchPlaceMismatch)?;
        file.verify_at(matrix)?;
        if incumbent_socket.is_empty()
            || successor_socket.is_empty()
            || incumbent_socket == successor_socket
        {
            return Err(StoreError::SwitchPlaceMismatch);
        }
        let (handoff, receipt) = self.engine.commit_final(|engine| {
            let current = engine.current_database_marker()?;
            let custody = Custody::from_rows(engine.switch_rows()?, file, current)?;
            match custody {
                Custody::Open => {}
                ref custody if custody.owner() == Some(incumbent_socket) => {}
                _ => return Err(StoreError::SwitchAuthorityRequired),
            }
            let handoff = SealedHandoff {
                matrix: file.identity.clone(),
                incumbent_socket: incumbent_socket.to_owned(),
                link_paths,
                successor_socket: successor_socket.to_owned(),
                marker: current.next_committed()?,
            };
            let commit = engine
                .begin_atomic_commit()
                .assert(self.switch_custody, SwitchRecord::Sealed(handoff.clone()));
            Ok((handoff, commit))
        })?;
        if receipt.marker() != handoff.marker {
            return Err(StoreError::SwitchTakeUncertain);
        }
        Ok(handoff)
    }

    fn switch_view(matrix: &Path, local_socket: &str) -> Result<SwitchView, StoreError> {
        Inspection::read(matrix)?.custody.view(local_socket)
    }

    fn complete_seal(
        matrix: &Path,
        local_socket: &str,
        expected: &SealedHandoff,
    ) -> Result<(), StoreError> {
        let file = MatrixFile::open(matrix)?;
        if expected.incumbent_socket != local_socket || expected.matrix != file.identity {
            return Err(StoreError::SwitchPlaceMismatch);
        }
        let schema = sema::Schema {
            version: SchemaVersion::new(FLOW_SCHEMA_VERSION),
        };
        let database = sema::Sema::open_finalized(&file.pinned_path(), &schema)
            .map_err(|_| StoreError::SwitchTakeUncertain)?;
        let (rows, marker) = database
            .read(|read| Ok((read.switch_rows(), read.matrix_marker())))
            .map_err(StoreError::switch_image)?;
        match Custody::from_rows(rows?, &file, marker?)? {
            Custody::Sealed(handoff) if &handoff == expected => {
                file.verify_at(matrix)?;
                handoff
                    .to_successor()
                    .map_err(|_| StoreError::SwitchLinksUnmoved)
            }
            Custody::Taken(handoff) if &handoff == expected => Err(StoreError::SwitchTakenAlready),
            _ => Err(StoreError::SwitchNotSealed),
        }
    }

    fn take(
        matrix: &Path,
        local_socket: &str,
        curriculum: meta_signal_flow::CurriculumNexusPath,
    ) -> Result<Self, StoreError> {
        let inspected = Inspection::read_checking(matrix, |custody| {
            if let Custody::Sealed(handoff) = custody
                && handoff.successor_socket == local_socket
                && !handoff
                    .all_at_successor()
                    .map_err(|_| StoreError::SwitchLinksUnmoved)?
            {
                return Err(StoreError::SwitchLinksUnmoved);
            }
            Ok(())
        })?;
        let Custody::Sealed(handoff) = &inspected.custody else {
            return Err(StoreError::SwitchNotSealed);
        };
        if handoff.successor_socket != local_socket {
            return Err(StoreError::SwitchPlaceMismatch);
        }
        let acquire = Acquisition::Take(handoff.clone(), curriculum);
        Self::open_running(RunningOpen::Finalized(Box::new(
            inspected.prepare(matrix, acquire),
        )))
    }

    fn unseal(
        matrix: &Path,
        local_socket: &str,
        expected: &SealedHandoff,
    ) -> Result<Self, StoreError> {
        let inspected = Inspection::read(matrix)?;
        if expected.incumbent_socket != local_socket || expected.matrix != inspected.file.identity {
            return Err(StoreError::SwitchPlaceMismatch);
        }
        match &inspected.custody {
            Custody::Taken(handoff) if handoff == expected => {
                return Err(StoreError::SwitchTakenAlready);
            }
            Custody::Sealed(handoff) if handoff == expected => {}
            _ => return Err(StoreError::SwitchNotSealed),
        }
        let acquire = Acquisition::Unseal(expected.clone());
        match Self::open_running(RunningOpen::Finalized(Box::new(
            inspected.prepare(matrix, acquire),
        ))) {
            Err(StoreError::SwitchTakeUncertain) => match Inspection::read(matrix) {
                Ok(inspected) if matches!(&inspected.custody, Custody::Taken(handoff) if handoff == expected) => {
                    Err(StoreError::SwitchTakenAlready)
                }
                _ => Err(StoreError::SwitchTakeUncertain),
            },
            result => result,
        }
    }

    fn recover_switch_owner(matrix: &Path, local_socket: &str) -> Result<SwitchView, StoreError> {
        matrix.recover_owned_seal(local_socket)
    }

    fn open_switch_owner(matrix: &Path, local_socket: &str) -> Result<Self, StoreError> {
        let inspected = Inspection::read(matrix)?;
        match inspected.custody.owner() {
            Some(owner) if owner == local_socket => {}
            Some(_) => return Err(StoreError::SwitchPlaceMismatch),
            None => return Err(StoreError::SwitchAuthorityRequired),
        }
        Self::open_running(RunningOpen::Finalized(Box::new(
            inspected.prepare(matrix, Acquisition::Restart),
        )))
    }
}

trait ReadsMatrixMarker {
    fn matrix_marker(&self) -> Result<DatabaseMarker, StoreError>;
}

impl ReadsMatrixMarker for redb::ReadTransaction {
    fn matrix_marker(&self) -> Result<DatabaseMarker, StoreError> {
        let counters = self
            .open_table(SEMA_ENGINE_COUNTERS_TABLE)
            .map_err(StoreError::switch_image)?;
        let counter = |key| -> Result<u64, StoreError> {
            let value = counters
                .get(key)
                .map_err(StoreError::switch_image)?
                .ok_or_else(|| {
                    StoreError::switch_image(format!("Matrix counter {key:?} is absent"))
                })?;
            rkyv::from_bytes::<u64, rkyv::rancor::Error>(value.value())
                .map_err(StoreError::switch_image)
        };
        if counter(SEMA_ENGINE_STORAGE_LAYOUT_KEY)? != FLOW_ENGINE_STORAGE_LAYOUT {
            return Err(StoreError::switch_image(
                "Matrix storage layout differs from this Nexus",
            ));
        }
        Ok(DatabaseMarker::new(
            CommitSequence::new(counter(LATEST_SEQUENCE)?),
            SnapshotIdentifier::new(counter(LATEST_SNAPSHOT)?),
        ))
    }
}

impl ReadsSwitchRecords for Path {
    fn switch_rows(&self) -> Result<Vec<(String, SwitchRecord)>, StoreError> {
        let database = match redb::ReadOnlyDatabase::open(self) {
            Ok(database) => database,
            Err(redb::DatabaseError::RepairAborted) => {
                self.reject_unclean_marked()?;
                return Ok(Vec::new());
            }
            Err(error) => return Err(StoreError::switch_image(error)),
        };
        let read = database.begin_read().map_err(StoreError::switch_image)?;
        read.switch_rows()
    }
}

#[cfg(test)]
mod tests {
    use std::os::unix::fs::symlink;
    use std::os::unix::net::UnixListener;
    use std::sync::Barrier;

    use super::super::metaflow_watch::WatchesMetaflows as _;
    use super::*;

    const A: &str = "/test-flow/a.sock";
    const B: &str = "/test-flow/b.sock";
    const C: &str = "/test-flow/c.sock";

    fn curriculum() -> meta_signal_flow::CurriculumNexusPath {
        meta_signal_flow::CurriculumNexusPath("/test-flow/curriculum-b.sock".into())
    }

    fn running() -> (tempfile::TempDir, PathBuf, FlowStore) {
        let directory = tempfile::tempdir().unwrap();
        let matrix = directory.path().join("matrix.redb");
        let defaults = DefaultConfiguration {
            home: directory.path().join("home"),
            runtime_directory: directory.path().join("runtime"),
        }
        .configuration();
        let config = ConfigurationOnlyStore::open_in_place(&matrix).unwrap();
        config
            .configure_change(meta_signal_flow::ConfigurationChange::Nexus(
                meta_signal_flow::ConfigureNexus {
                    herdr_config_root: meta_signal_flow::HerdrConfigRoot(
                        defaults.source_root.clone(),
                    ),
                    source_root: flow_ethos::SourceRoot(defaults.source_root),
                    first_codex_endpoint: defaults.stable_codex,
                    second_codex_endpoint: defaults.next_codex,
                    harness_profiles: flow_ethos::HarnessProfiles(defaults.harness_profile_vector),
                    meta_aspects: flow_ethos::MetaAspects(defaults.meta_aspects),
                    message_nexus_path_option: None,
                    message_nexus_binary_option: None,
                    curriculum_nexus_path: meta_signal_flow::CurriculumNexusPath(
                        "/test-flow/curriculum-a.sock".into(),
                    ),
                    lease: flow_ethos::Lease(60),
                    presentation_prompt_option: None,
                    herdr_session_name: signal_flow::HerdrSessionName("switch".into()),
                },
            ))
            .unwrap();
        drop(config);
        let store = FlowStore::open_configured(&matrix).unwrap();
        (directory, matrix, store)
    }

    #[test]
    fn switch_seal_is_last_and_take_is_first_on_the_retained_writer() {
        let (_directory, matrix, incumbent) = running();
        let before = incumbent.engine.current_database_marker().unwrap();
        let handoff = incumbent.seal(&matrix, A, B, Vec::new()).unwrap();
        assert_eq!(handoff.marker, before.next_committed().unwrap());

        let write = incumbent.engine.begin_atomic_commit();
        assert!(incumbent.engine.commit_counter(write).is_err());
        assert!(incumbent.watch_metaflows().is_err());
        assert_eq!(
            incumbent.engine.current_database_marker().unwrap(),
            handoff.marker
        );
        assert!(matches!(
            FlowStore::take(&matrix, B, curriculum()),
            Err(StoreError::SwitchTakeUncertain)
        ));
        drop(incumbent);

        assert_eq!(
            FlowStore::switch_view(&matrix, A).unwrap(),
            SwitchView::Sealed(handoff.clone())
        );
        assert!(matches!(
            FlowStore::open_configured(&matrix),
            Err(StoreError::SwitchAuthorityRequired)
        ));
        assert!(matches!(
            ConfigurationOnlyStore::open(&matrix),
            Err(StoreError::SwitchAuthorityRequired)
        ));
        assert!(matches!(
            FlowStore::open_switch_owner(&matrix, A),
            Err(StoreError::SwitchAuthorityRequired)
        ));
        assert!(matches!(
            FlowStore::take(&matrix, C, curriculum()),
            Err(StoreError::SwitchPlaceMismatch)
        ));
        let successor = FlowStore::take(&matrix, B, curriculum()).unwrap();
        assert_eq!(
            successor
                .configuration_snapshot()
                .unwrap()
                .unwrap()
                .configured_nexus
                .0
                .curriculum_nexus_path,
            curriculum(),
        );
        assert_eq!(
            successor.engine.current_database_marker().unwrap(),
            handoff.marker.next_committed().unwrap()
        );
        assert_eq!(successor.engine.switch_rows().unwrap().len(), 2);
        assert!(matches!(
            FlowStore::unseal(&matrix, A, &handoff),
            Err(StoreError::SwitchTakeUncertain)
        ));
        drop(successor);

        assert_eq!(
            FlowStore::switch_view(&matrix, A).unwrap(),
            SwitchView::Taken(handoff.clone())
        );
        assert_eq!(
            FlowStore::switch_view(&matrix, B).unwrap(),
            SwitchView::Owned(handoff.clone())
        );
        assert!(matches!(
            FlowStore::unseal(&matrix, A, &handoff),
            Err(StoreError::SwitchTakenAlready)
        ));
        assert!(matches!(
            FlowStore::open_switch_owner(&matrix, A),
            Err(StoreError::SwitchPlaceMismatch)
        ));
        let owner = FlowStore::open_switch_owner(&matrix, B).unwrap();
        assert_eq!(
            owner
                .configuration_snapshot()
                .unwrap()
                .unwrap()
                .configured_nexus
                .0
                .curriculum_nexus_path,
            curriculum()
        );
        let next = owner.seal(&matrix, B, C, Vec::new()).unwrap();
        drop(owner);
        assert_eq!(
            FlowStore::take(&matrix, C, curriculum())
                .unwrap()
                .engine
                .current_database_marker()
                .unwrap(),
            next.marker.next_committed().unwrap()
        );
    }

    #[test]
    fn switch_copy_or_replacement_is_not_authority() {
        let (directory, matrix, incumbent) = running();
        let handoff = incumbent.seal(&matrix, A, B, Vec::new()).unwrap();
        drop(incumbent);

        let copied = directory.path().join("copied.redb");
        std::fs::copy(&matrix, &copied).unwrap();
        assert!(matches!(
            FlowStore::take(&copied, B, curriculum()),
            Err(StoreError::SwitchPlaceMismatch)
        ));
        std::fs::rename(&copied, &matrix).unwrap();
        assert!(matches!(
            FlowStore::take(&matrix, B, curriculum()),
            Err(StoreError::SwitchPlaceMismatch)
        ));
        assert!(matches!(
            FlowStore::unseal(&matrix, A, &handoff),
            Err(StoreError::SwitchPlaceMismatch)
        ));
    }

    #[test]
    fn switch_requires_the_current_final_marker() {
        let (_directory, matrix, incumbent) = running();
        let handoff = incumbent.seal(&matrix, A, B, Vec::new()).unwrap();
        drop(incumbent);
        let database = redb::Database::open(&matrix).unwrap();
        let write = database.begin_write().unwrap();
        {
            let mut counters = write.open_table(SEMA_ENGINE_COUNTERS_TABLE).unwrap();
            let later = rkyv::to_bytes::<rkyv::rancor::Error>(
                &handoff.marker.next_committed().unwrap().snapshot().value(),
            )
            .unwrap();
            counters.insert(LATEST_SNAPSHOT, later.as_slice()).unwrap();
        }
        write.commit().unwrap();
        drop(database);
        assert!(matches!(
            FlowStore::take(&matrix, B, curriculum()),
            Err(StoreError::SwitchImage(_))
        ));
    }

    #[test]
    fn switch_repeat_moves_only_its_recorded_links_before_take() {
        let (directory, matrix, incumbent) = running();
        let ordinary_a = directory.path().join("a.sock");
        let ordinary_b = directory.path().join("b.sock");
        let _a = UnixListener::bind(&ordinary_a).unwrap();
        let _b = UnixListener::bind(&ordinary_b).unwrap();
        let a = ordinary_a.to_str().unwrap();
        let b = ordinary_b.to_str().unwrap();
        let link = directory.path().join("caller.sock");
        let other = directory.path().join("not-in-handoff.sock");
        symlink(a, &link).unwrap();
        symlink(a, &other).unwrap();
        let handoff = incumbent
            .seal(&matrix, a, b, vec![link.to_str().unwrap().into()])
            .unwrap();
        drop(incumbent);
        assert!(matches!(
            FlowStore::take(&matrix, b, curriculum()),
            Err(StoreError::SwitchLinksUnmoved)
        ));
        FlowStore::complete_seal(&matrix, a, &handoff).unwrap();
        FlowStore::complete_seal(&matrix, a, &handoff).unwrap();
        assert_eq!(std::fs::read_link(&link).unwrap(), Path::new(b));
        assert_eq!(std::fs::read_link(&other).unwrap(), Path::new(a));
        assert_eq!(Inspection::read(&matrix).unwrap().marker, handoff.marker);
        let successor = FlowStore::take(&matrix, b, curriculum()).unwrap();
        assert_eq!(
            successor.engine.current_database_marker().unwrap(),
            handoff.marker.next_committed().unwrap()
        );
    }

    #[test]
    fn take_preserves_a_fresh_cohort_but_an_owned_restart_recovers_it() {
        use super::super::fresh_launch::TracksFreshLaunches;
        let (_directory, matrix, incumbent) = running();
        let address = Address {
            aspect: Aspect::Field,
            topic: flow_ethos::Topic("switchRestart".into()),
            model: signal_flow::Model::Luna,
        };
        let cohort = crate::generated::memory::FreshLaunchCohort {
            address: address.clone(),
            launch_request_id: signal_flow::LaunchRequestId("switch-recovery".into()),
            delivery_id_vector: Vec::new(),
        };
        incumbent
            .engine
            .commit_atomic(
                incumbent
                    .engine
                    .begin_atomic_commit()
                    .assert(incumbent.fresh_launch_cohorts, cohort.clone()),
            )
            .unwrap();
        incumbent.seal(&matrix, A, B, Vec::new()).unwrap();
        drop(incumbent);
        let successor = FlowStore::take(&matrix, B, curriculum()).unwrap();
        assert_eq!(successor.fresh_cohort(&address).unwrap(), Some(cohort));
        drop(successor);
        let restarted = FlowStore::open_switch_owner(&matrix, B).unwrap();
        assert_eq!(restarted.fresh_cohort(&address).unwrap(), None);
    }

    #[test]
    fn a_failed_reverse_link_move_leaves_the_seal_as_the_final_commit() {
        let (directory, matrix, incumbent) = running();
        let source = directory.path().join("a.sock");
        let target = directory.path().join("b.sock");
        let _source = UnixListener::bind(&source).unwrap();
        let _target = UnixListener::bind(&target).unwrap();
        let a = source.to_str().unwrap();
        let b = target.to_str().unwrap();
        let link = directory.path().join("caller.sock");
        symlink(C, &link).unwrap();
        let handoff = incumbent
            .seal(&matrix, a, b, vec![link.to_str().unwrap().into()])
            .unwrap();
        drop(incumbent);
        assert!(matches!(
            FlowStore::unseal(&matrix, a, &handoff),
            Err(StoreError::SwitchLinksUnmoved)
        ));
        assert_eq!(Inspection::read(&matrix).unwrap().marker, handoff.marker);
        assert_eq!(
            FlowStore::switch_view(&matrix, a).unwrap(),
            SwitchView::Sealed(handoff.clone())
        );
        std::fs::remove_file(&link).unwrap();
        symlink(b, &link).unwrap();
        let _owner = FlowStore::unseal(&matrix, a, &handoff).unwrap();
        assert_eq!(std::fs::read_link(link).unwrap(), source);
    }

    #[test]
    fn switch_take_and_unseal_resolve_one_coordinate() {
        let (_directory, matrix, incumbent) = running();
        let handoff = incumbent.seal(&matrix, A, B, Vec::new()).unwrap();
        drop(incumbent);

        // Both requests saw the same finalized image before competing
        // for its exclusive writer.
        let take = Inspection::read(&matrix)
            .unwrap()
            .prepare(&matrix, Acquisition::Take(handoff.clone(), curriculum()));
        let unseal = Inspection::read(&matrix)
            .unwrap()
            .prepare(&matrix, Acquisition::Unseal(handoff.clone()));
        let starting = &Barrier::new(2);
        let (taken, unsealed) = std::thread::scope(|scope| {
            let take = scope.spawn(move || {
                starting.wait();
                FlowStore::open_running(RunningOpen::Finalized(Box::new(take)))
            });
            let unseal = scope.spawn(move || {
                starting.wait();
                FlowStore::open_running(RunningOpen::Finalized(Box::new(unseal)))
            });
            (take.join().unwrap(), unseal.join().unwrap())
        });
        let (owner, taken) = match (taken, unsealed) {
            (Ok(owner), Err(_)) => (owner, true),
            (Err(_), Ok(owner)) => (owner, false),
            _ => panic!("exactly one writer resolves Seal"),
        };
        assert_eq!(
            owner.engine.current_database_marker().unwrap(),
            handoff.marker.next_committed().unwrap()
        );
        assert_eq!(owner.engine.switch_rows().unwrap().len(), 2);
        drop(owner);
        let route = if taken { B } else { A };
        assert_eq!(
            FlowStore::switch_view(&matrix, route).unwrap(),
            SwitchView::Owned(handoff)
        );
        drop(FlowStore::open_switch_owner(&matrix, route).unwrap());
    }
}
