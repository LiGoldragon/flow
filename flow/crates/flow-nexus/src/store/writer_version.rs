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
pub(super) trait NamesMatrixFormat {
    /// Whether a store this version wrote is of `running`'s format.
    fn shares_format_with(&self, running: &NexusVersion) -> bool;
}

impl NamesMatrixFormat for NexusVersion {
    fn shares_format_with(&self, running: &NexusVersion) -> bool {
        (self.major.0, self.subversion.0) == (running.major.0, running.subversion.0)
    }
}

// All normal Flow writes go through this view. Opening/upgrading uses the
// engine directly while it exclusively owns the private opening generation.
pub(crate) struct WritingEngine {
    engine: Engine,
    identity: Option<TableReference<FlowStoreState>>,
    writes: Mutex<()>,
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
            writes: Mutex::new(()),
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
        let _write = self.writes.lock().unwrap_or_else(|p| p.into_inner());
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
        let _write = self.writes.lock().unwrap_or_else(|p| p.into_inner());
        self.engine.commit_atomic(commit)
    }

    fn assert<T>(&self, assertion: Assertion<T>) -> sema_engine::Result<()>
    where
        T: sema_engine::EngineStoredRecord + Send + Sync + 'static,
        T::Archived: rkyv::Deserialize<T, rkyv::api::high::HighDeserializer<rkyv::rancor::Error>>
            + for<'a> rkyv::bytecheck::CheckBytes<ArchivedCheck<'a>>,
    {
        let _write = self.writes.lock().unwrap_or_else(|p| p.into_inner());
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
        let _write = self.writes.lock().unwrap_or_else(|p| p.into_inner());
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
        let _write = self.writes.lock().unwrap_or_else(|p| p.into_inner());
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
