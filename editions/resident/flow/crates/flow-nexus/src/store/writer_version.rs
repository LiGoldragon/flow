use super::*;
use crate::generated::memory::{Major, NexusVersion, Revision, Subversion};

pub(super) const OLD_STATE: &str = "flow-nexus-state-v2";
pub(super) const CURRENT_STATE: &str = "flow-nexus-state-v3";

pub(crate) trait VersionsState {
    fn writer() -> NexusVersion;
    fn valid_writer(&self) -> bool;
    fn descriptor() -> TableDescriptor<FlowStoreState>;
}

impl VersionsState for FlowStoreState {
    fn writer() -> NexusVersion {
        NexusVersion {
            major: Major(
                env!("CARGO_PKG_VERSION_MAJOR")
                    .parse()
                    .expect("Cargo version major"),
            ),
            subversion: Subversion(
                env!("CARGO_PKG_VERSION_MINOR")
                    .parse()
                    .expect("Cargo version minor"),
            ),
            revision: Revision(
                env!("CARGO_PKG_VERSION_PATCH")
                    .parse()
                    .expect("Cargo version patch"),
            ),
        }
    }

    fn valid_writer(&self) -> bool {
        let v = &self.nexus_version;
        v.major.0 >= 0
            && v.subversion.0 >= 0
            && v.revision.0 >= 0
            && (v.major.0, v.subversion.0) >= (0, 67)
    }

    fn descriptor() -> TableDescriptor<Self> {
        TableDescriptor::new(
            FLOW_STATE_TABLE_NAME,
            FamilyName::new("flow-nexus-state"),
            Self::schema_hash(),
        )
    }
}

/// The Matrix format a Flow version writes is its major and subversion:
/// a revision leaves the format as it is.
pub(crate) trait NamesMatrixFormat {
    /// Whether a store this version wrote is of `running`'s format.
    fn shares_format_with(&self, running: &NexusVersion) -> bool;
}

impl NamesMatrixFormat for NexusVersion {
    fn shares_format_with(&self, running: &NexusVersion) -> bool {
        (self.major.0, self.subversion.0) == (running.major.0, running.subversion.0)
    }
}

/// What a Matrix file says it was last written by, read without writing.
pub(crate) trait ReadsStampedWriter {
    /// The writer the state row of the Matrix at `path` names, read through
    /// a read-only database: none of the open's writes, no recovery, no
    /// stamp. `Ok(None)` is a file that is absent, or holds no stamp the
    /// open could upgrade (not a Flow Matrix, or a state that names no
    /// writer): the open refuses it as it always did. A Matrix a writer did
    /// not close cleanly is read through a repaired copy beside it, which is
    /// removed, so the original is left as it was.
    fn stamped_writer(path: &Path) -> Result<Option<NexusVersion>, StoreError>;
}

impl ReadsStampedWriter for FlowStore {
    fn stamped_writer(path: &Path) -> Result<Option<NexusVersion>, StoreError> {
        /// The repaired copy is removed however the read ends.
        struct RepairedCopy(std::path::PathBuf);
        impl Drop for RepairedCopy {
            fn drop(&mut self) {
                let _ = std::fs::remove_file(&self.0);
            }
        }
        if !path.exists() {
            return Ok(None);
        }
        let unreadable = |reason: String| StoreError::UnrecognizedMemory {
            path: path.display().to_string(),
            reason,
        };
        match redb::ReadOnlyDatabase::open(path) {
            Ok(database) => Ok(Self::stamped_writer_of(&database)),
            Err(redb::DatabaseError::RepairAborted) => {
                let name = path
                    .file_name()
                    .ok_or(StoreError::InvalidStorePath)?
                    .to_string_lossy();
                let nanos = std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .map(|elapsed| elapsed.as_nanos())
                    .unwrap_or_default();
                let copy = RepairedCopy(
                    path.with_file_name(format!(".{name}.stamp-{}-{nanos}", std::process::id())),
                );
                std::fs::copy(path, &copy.0).map_err(|error| {
                    unreadable(format!(
                        "cannot copy flagged store to read its stamp: {error}"
                    ))
                })?;
                redb::Database::create(&copy.0).map(drop).map_err(|error| {
                    unreadable(format!("flagged store copy cannot be repaired: {error}"))
                })?;
                let database = redb::ReadOnlyDatabase::open(&copy.0)
                    .map_err(|error| unreadable(format!("repaired store copy: {error}")))?;
                let stamped = Self::stamped_writer_of(&database);
                drop(database);
                Ok(stamped)
            }
            Err(redb::DatabaseError::DatabaseAlreadyOpen) => Err(StoreError::StoreHeld {
                path: path.display().to_string(),
            }),
            Err(_) => Ok(None),
        }
    }
}

trait ReadsStampedWriterOfDatabase {
    fn stamped_writer_of(database: &redb::ReadOnlyDatabase) -> Option<NexusVersion>;
}

impl ReadsStampedWriterOfDatabase for FlowStore {
    fn stamped_writer_of(database: &redb::ReadOnlyDatabase) -> Option<NexusVersion> {
        use redb::ReadableDatabase as _;
        let read = database.begin_read().ok()?;
        let table = read.open_table(FLOW_STATE_RAW_TABLE).ok()?;
        let bytes = table.get(STATE_KEY.to_owned()).ok()??;
        rkyv::from_bytes::<FlowStoreState, rkyv::rancor::Error>(bytes.value())
            .ok()
            .map(|state| state.nexus_version)
    }
}

/// Rewrites the writer a Matrix's state names, as an earlier Flow left it.
#[cfg(test)]
pub(crate) trait StampsWriterForTest {
    fn stamp_writer(path: &Path, version: NexusVersion);
}

#[cfg(test)]
impl StampsWriterForTest for FlowStore {
    fn stamp_writer(path: &Path, version: NexusVersion) {
        use redb::ReadableTable as _;
        let database = redb::Database::open(path).expect("store opens directly");
        let write = database.begin_write().expect("state transaction starts");
        {
            let mut table = write
                .open_table(FLOW_STATE_RAW_TABLE)
                .expect("state table opens");
            let mut state = rkyv::from_bytes::<FlowStoreState, rkyv::rancor::Error>(
                table
                    .get(STATE_KEY.to_owned())
                    .expect("state reads")
                    .expect("state is present")
                    .value(),
            )
            .expect("state decodes");
            state.nexus_version = version;
            let bytes = rkyv::to_bytes::<rkyv::rancor::Error>(&state).expect("state encodes");
            table
                .insert(STATE_KEY.to_owned(), bytes.as_slice())
                .expect("state writes");
        }
        write.commit().expect("state commits");
    }
}

// All normal Flow writes go through this view. Opening/upgrading uses the
// engine directly while it exclusively owns the private opening generation.
pub(crate) struct WritingEngine {
    engine: Engine,
    identity: Option<TableReference<FlowStoreState>>,
    writes: Mutex<WriterGate>,
}

impl std::ops::Deref for WritingEngine {
    type Target = Engine;
    fn deref(&self) -> &Engine {
        &self.engine
    }
}

type ArchivedCheck<'a> = rkyv::rancor::Strategy<
    rkyv::validation::Validator<
        rkyv::validation::archive::ArchiveValidator<'a>,
        rkyv::validation::shared::SharedValidator,
    >,
    rkyv::rancor::Error,
>;

pub(super) trait StampsWrites {
    fn new(engine: Engine, identity: Option<TableReference<FlowStoreState>>) -> Self;
    fn pending_stamp(
        &self,
    ) -> sema_engine::Result<Option<(TableReference<FlowStoreState>, FlowStoreState)>>;
    fn commit_atomic(
        &self,
        commit: sema_engine::AtomicCommit,
    ) -> sema_engine::Result<sema_engine::AtomicCommitReceipt>;
    fn commit_counter(
        &self,
        commit: sema_engine::AtomicCommit,
    ) -> sema_engine::Result<sema_engine::AtomicCommitReceipt>;
    fn assert<T>(&self, assertion: Assertion<T>) -> sema_engine::Result<()>
    where
        T: sema_engine::EngineStoredRecord + Send + Sync + 'static,
        T::Archived: rkyv::Deserialize<T, rkyv::api::high::HighDeserializer<rkyv::rancor::Error>>
            + for<'a> rkyv::bytecheck::CheckBytes<ArchivedCheck<'a>>;
    fn mutate_keyed<T>(&self, mutation: KeyedMutation<T>) -> sema_engine::Result<()>
    where
        T: sema_engine::EngineStoredRecord + Send + Sync + 'static,
        T::Archived: rkyv::Deserialize<T, rkyv::api::high::HighDeserializer<rkyv::rancor::Error>>
            + for<'a> rkyv::bytecheck::CheckBytes<ArchivedCheck<'a>>;
    fn retract<T>(&self, retraction: Retraction<T>) -> sema_engine::Result<()>
    where
        T: sema_engine::EngineStoredValue + Send + Sync + 'static,
        T::Archived: rkyv::Deserialize<T, rkyv::api::high::HighDeserializer<rkyv::rancor::Error>>
            + for<'a> rkyv::bytecheck::CheckBytes<ArchivedCheck<'a>>;
}

impl StampsWrites for WritingEngine {
    fn new(engine: Engine, identity: Option<TableReference<FlowStoreState>>) -> Self {
        Self {
            engine,
            identity,
            writes: Mutex::new(WriterGate::Open),
        }
    }

    fn pending_stamp(
        &self,
    ) -> sema_engine::Result<Option<(TableReference<FlowStoreState>, FlowStoreState)>> {
        let Some(table) = self.identity else {
            return Ok(None);
        };
        let rows = self
            .engine
            .match_records(QueryPlan::key(table, RecordKey::new(STATE_KEY)))?;
        let [state] = rows.records() else {
            return Err(sema_engine::Error::RecordNotFound {
                table: table.name().as_str().into(),
                key: STATE_KEY.into(),
            });
        };
        let writer = FlowStoreState::writer();
        Ok((state.nexus_version != writer).then_some({
            (
                table,
                FlowStoreState {
                    next_flow_number: state.next_flow_number,
                    nexus_version: writer,
                },
            )
        }))
    }

    fn commit_atomic(
        &self,
        commit: sema_engine::AtomicCommit,
    ) -> sema_engine::Result<sema_engine::AtomicCommitReceipt> {
        let _write = self.write_gate()?;
        let commit = match (commit.operation_count(), self.pending_stamp()?) {
            (0, _) | (_, None) => commit,
            (_, Some((table, state))) => commit.mutate(table, state),
        };
        self.engine.commit_atomic(commit)
    }

    fn commit_counter(
        &self,
        commit: sema_engine::AtomicCommit,
    ) -> sema_engine::Result<sema_engine::AtomicCommitReceipt> {
        // This commit already carries its counter and package writer as one
        // record. The pending FlowId assertion protects the counter against
        // another reservation that read the same number.
        let _write = self.write_gate()?;
        self.engine.commit_atomic(commit)
    }

    fn assert<T>(&self, assertion: Assertion<T>) -> sema_engine::Result<()>
    where
        T: sema_engine::EngineStoredRecord + Send + Sync + 'static,
        T::Archived: rkyv::Deserialize<T, rkyv::api::high::HighDeserializer<rkyv::rancor::Error>>
            + for<'a> rkyv::bytecheck::CheckBytes<ArchivedCheck<'a>>,
    {
        let _write = self.write_gate()?;
        if let Some((state, writer)) = self.pending_stamp()? {
            self.engine.commit_atomic(
                self.engine
                    .begin_atomic_commit()
                    .assert(*assertion.table(), assertion.record().clone())
                    .mutate(state, writer),
            )?;
        } else {
            self.engine.assert(assertion)?;
        }
        Ok(())
    }

    fn mutate_keyed<T>(&self, mutation: KeyedMutation<T>) -> sema_engine::Result<()>
    where
        T: sema_engine::EngineStoredRecord + Send + Sync + 'static,
        T::Archived: rkyv::Deserialize<T, rkyv::api::high::HighDeserializer<rkyv::rancor::Error>>
            + for<'a> rkyv::bytecheck::CheckBytes<ArchivedCheck<'a>>,
    {
        let _write = self.write_gate()?;
        if let Some((state, writer)) = self.pending_stamp()? {
            if &mutation.record().record_key() != mutation.key() {
                return Err(sema_engine::Error::RecordNotFound {
                    table: mutation.table().name().as_str().into(),
                    key: mutation.key().to_owned_string(),
                });
            }
            self.engine.commit_atomic(
                self.engine
                    .begin_atomic_commit()
                    .mutate(*mutation.table(), mutation.record().clone())
                    .mutate(state, writer),
            )?;
        } else {
            self.engine.mutate_keyed(mutation)?;
        }
        Ok(())
    }

    fn retract<T>(&self, retraction: Retraction<T>) -> sema_engine::Result<()>
    where
        T: sema_engine::EngineStoredValue + Send + Sync + 'static,
        T::Archived: rkyv::Deserialize<T, rkyv::api::high::HighDeserializer<rkyv::rancor::Error>>
            + for<'a> rkyv::bytecheck::CheckBytes<ArchivedCheck<'a>>,
    {
        let _write = self.write_gate()?;
        if let Some((state, writer)) = self.pending_stamp()? {
            self.engine.commit_atomic(
                self.engine
                    .begin_atomic_commit()
                    .retract(*retraction.table(), retraction.key().clone())
                    .mutate(state, writer),
            )?;
        } else {
            self.engine.retract(retraction)?;
        }
        Ok(())
    }
}

enum WriterGate {
    Open,
    Sealed,
}

trait OpensWriterGate {
    fn write_gate(&self) -> sema_engine::Result<std::sync::MutexGuard<'_, WriterGate>>;
}

impl OpensWriterGate for WritingEngine {
    fn write_gate(&self) -> sema_engine::Result<std::sync::MutexGuard<'_, WriterGate>> {
        let gate = self
            .writes
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        match *gate {
            WriterGate::Open => Ok(gate),
            WriterGate::Sealed => Err(sema_engine::Error::Sema(sema::Error::Io(
                std::io::Error::other(StoreError::SwitchWriterFenced),
            ))),
        }
    }
}

pub(super) trait GatesDurableWriterOperations {
    fn seal_commit_not_attempted(&self) -> bool;
    fn commit_final<Proof>(
        &self,
        prepare: impl FnOnce(&Engine) -> Result<(Proof, sema_engine::AtomicCommit), StoreError>,
    ) -> Result<(Proof, sema_engine::AtomicCommitReceipt), StoreError>;

    fn subscribe_durably<T>(
        &self,
        plan: QueryPlan<T>,
        sink: Arc<dyn sema_engine::SubscriptionSink<T>>,
    ) -> sema_engine::Result<sema_engine::SubscriptionReceipt<T>>
    where
        T: sema_engine::EngineStoredRecord + Send + Sync + 'static,
        T::Archived: rkyv::Deserialize<T, rkyv::api::high::HighDeserializer<rkyv::rancor::Error>>
            + for<'a> rkyv::bytecheck::CheckBytes<ArchivedCheck<'a>>;
}

impl GatesDurableWriterOperations for WritingEngine {
    fn seal_commit_not_attempted(&self) -> bool {
        self.write_gate().is_ok()
    }
    fn commit_final<Proof>(
        &self,
        prepare: impl FnOnce(&Engine) -> Result<(Proof, sema_engine::AtomicCommit), StoreError>,
    ) -> Result<(Proof, sema_engine::AtomicCommitReceipt), StoreError> {
        let mut gate = self.write_gate()?;
        let (proof, commit) = prepare(&self.engine)?;
        let commit = match self.pending_stamp()? {
            None => commit,
            Some((table, state)) => commit.mutate(table, state),
        };
        // Even an ambiguous commit must not be followed by another A write.
        *gate = WriterGate::Sealed;
        Ok((proof, self.engine.commit_atomic(commit)?))
    }

    fn subscribe_durably<T>(
        &self,
        plan: QueryPlan<T>,
        sink: Arc<dyn sema_engine::SubscriptionSink<T>>,
    ) -> sema_engine::Result<sema_engine::SubscriptionReceipt<T>>
    where
        T: sema_engine::EngineStoredRecord + Send + Sync + 'static,
        T::Archived: rkyv::Deserialize<T, rkyv::api::high::HighDeserializer<rkyv::rancor::Error>>
            + for<'a> rkyv::bytecheck::CheckBytes<ArchivedCheck<'a>>,
    {
        let _write = self.write_gate()?;
        self.engine.subscribe(plan, sink)
    }
}
