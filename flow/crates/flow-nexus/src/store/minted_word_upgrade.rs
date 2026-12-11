//! Before the Signal 13 train, Flow archived an added Role or Domain as a
//! capitalized word. The new codec checks the lowercase initial on restore.
//! The old typed rows decode those leaves through the historical word reader;
//! no free text or opaque bytes in a row are searched or edited. Re-archiving
//! the decoded row then yields its current type. EngineRecord supplies its
//! key, including the families with composite keys. The two families that
//! held a typed effort cross by hand: the effort becomes the harness's
//! spelling, and the rest of the row is re-archived as every other row is.

use self::catalog::ConvertsWordFamilies as _;
use super::writer_version::{ReadsStampedWriter as _, VersionsState as _};
use super::{
    FLOW_SCHEMA_VERSION, FlowStore, FlowStoreState, ReadsFlowMemory as _, STATE_KEY, StoreError,
};
use rkyv::api::high::{HighDeserializer, HighValidator};
use rkyv::{bytecheck::CheckBytes, rancor};
use sema_engine::{
    AtomicEvolution, Engine, EngineOpen, EngineRecord, EngineStoredValue, FamilyName,
    MemoryDefinition, MemoryVersion, QueryPlan, RecordKey, SchemaHash, SchemaVersion,
    TableDescriptor, TableName,
};
use std::path::Path;

mod catalog;
mod frozen;
#[cfg(test)]
pub(super) use catalog::{TABLES, cross_archived};

struct MintedWordUpgrade<'a> {
    engine: &'a Engine,
    registered: &'a [(String, SchemaHash)],
    evolution: AtomicEvolution,
    changed: usize,
}

/// The faculty row of a turn end carries its key twice: as the engine key and
/// as a string inside the value. Rebuild the embedded key before EngineRecord
/// supplies the table key. The separate per-harness record keeps its own key.
trait RebuildsTurnEndKey {
    fn with_current_key(self) -> Self;
}

impl RebuildsTurnEndKey for crate::generated::memory::TurnEndRecord {
    fn with_current_key(mut self) -> Self {
        use super::turn_end::KeysFacultyTurnEnd as _;
        if self.turn_end_key.0.starts_with("faculty/") {
            self.turn_end_key.0 = self.turn_end.faculty.turn_end_key();
        }
        self
    }
}

/// An old row re-archived as its current type: the layout is the current
/// one, but for the words the historical reader has normalized on restore.
fn rearchived<Old, New>(old: &Old) -> Result<New, rancor::Error>
where
    Old: EngineStoredValue,
    Old::Archived: rkyv::Deserialize<Old, HighDeserializer<rancor::Error>>
        + for<'v> CheckBytes<HighValidator<'v, rancor::Error>>,
    New: EngineStoredValue,
    New::Archived: rkyv::Deserialize<New, HighDeserializer<rancor::Error>>
        + for<'v> CheckBytes<HighValidator<'v, rancor::Error>>,
{
    rkyv::to_bytes::<rancor::Error>(old)
        .and_then(|archive| rkyv::from_bytes::<New, rancor::Error>(&archive))
}

trait ConvertsWordRows: Sized {
    fn convert<Old, New>(
        self,
        table: &'static str,
        cross: fn(&Old) -> Result<New, rancor::Error>,
    ) -> Result<Self, StoreError>
    where
        Old: MemoryDefinition + EngineStoredValue + Send + Sync + 'static,
        Old::Archived: rkyv::Deserialize<Old, HighDeserializer<rancor::Error>>
            + for<'v> CheckBytes<HighValidator<'v, rancor::Error>>,
        New: MemoryDefinition + EngineRecord + EngineStoredValue + Send + Sync + 'static,
        New::Archived: rkyv::Deserialize<New, HighDeserializer<rancor::Error>>
            + for<'v> CheckBytes<HighValidator<'v, rancor::Error>>;
}

impl ConvertsWordRows for MintedWordUpgrade<'_> {
    // Each predecessor inventory is checked before its rows are staged.
    // An error in any family drops the entire uncommitted evolution.
    fn convert<Old, New>(
        mut self,
        table: &'static str,
        cross: fn(&Old) -> Result<New, rancor::Error>,
    ) -> Result<Self, StoreError>
    where
        Old: MemoryDefinition + EngineStoredValue + Send + Sync + 'static,
        Old::Archived: rkyv::Deserialize<Old, HighDeserializer<rancor::Error>>
            + for<'v> CheckBytes<HighValidator<'v, rancor::Error>>,
        New: MemoryDefinition + EngineRecord + EngineStoredValue + Send + Sync + 'static,
        New::Archived: rkyv::Deserialize<New, HighDeserializer<rancor::Error>>
            + for<'v> CheckBytes<HighValidator<'v, rancor::Error>>,
    {
        let Some((_, old_schema)) = self.registered.iter().find(|(name, _)| name == table) else {
            return Ok(self);
        };
        if *old_schema != Old::schema_hash() {
            return Err(StoreError::MintedWordUpgrade(format!(
                "{table}: not the old family identity"
            )));
        }
        let (family, new_schema) = FlowStore::current_flow_family_identity(table)
            .ok_or_else(|| StoreError::MintedWordUpgrade(format!("unknown family: {table}")))?;
        let descriptor =
            TableDescriptor::<New>::new(TableName::new(table), FamilyName::new(family), new_schema)
                .with_predecessor::<Old>();
        let inventory = self.engine.inspect_predecessor::<Old, New>(&descriptor)?;
        let rows = inventory
            .rows()
            .iter()
            .map(|(key, old)| {
                cross(old).map_err(|error| {
                    StoreError::MintedWordUpgrade(format!("{table} {key:?}: {error}"))
                })
            })
            .collect::<Result<Vec<_>, _>>()?;
        self.evolution = self.evolution.evolve(inventory, descriptor, rows);
        self.changed += 1;
        Ok(self)
    }
}

pub(super) trait StagesMintedWords {
    fn stage_minted_words(
        &self,
        registered: &[(String, SchemaHash)],
        evolution: AtomicEvolution,
        from_faculty_key: bool,
    ) -> Result<(AtomicEvolution, usize), StoreError>;
}

impl StagesMintedWords for Engine {
    fn stage_minted_words(
        &self,
        registered: &[(String, SchemaHash)],
        evolution: AtomicEvolution,
        from_faculty_key: bool,
    ) -> Result<(AtomicEvolution, usize), StoreError> {
        let plan = MintedWordUpgrade {
            engine: self,
            registered,
            evolution,
            changed: 0,
        };
        let plan = plan.convert_families(from_faculty_key)?;
        Ok((plan.evolution, plan.changed))
    }
}

trait UpgradesCapitalizedWords {
    fn upgrade(path: &Path) -> Result<(), StoreError>;
}

impl UpgradesCapitalizedWords for FlowStore {
    fn upgrade(path: &Path) -> Result<(), StoreError> {
        let mut engine = Engine::open(EngineOpen::new(
            path,
            SchemaVersion::new(FLOW_SCHEMA_VERSION),
        ))?;
        let registered: Vec<_> = engine
            .list_tables()
            .iter()
            .map(|registration| {
                let identity = registration.identity();
                (identity.table_name().to_owned(), identity.schema_hash())
            })
            .collect();
        let (evolution, changed) =
            engine.stage_minted_words(&registered, engine.begin_atomic_evolution(), false)?;
        let state = engine.register_table(FlowStoreState::descriptor())?;
        let view = engine.match_records(QueryPlan::key(state, RecordKey::new(STATE_KEY)))?;
        let [old] = view.records() else {
            return Err(StoreError::StateInvariant);
        };
        let next = FlowStoreState {
            next_flow_number: old.next_flow_number,
            nexus_version: FlowStoreState::writer(),
        };
        if changed == 0 {
            engine.commit_atomic(engine.begin_atomic_commit().mutate(state, next))?;
        } else {
            engine.commit_atomic_evolution(evolution.mutate(state, next))?;
        }
        Ok(())
    }
}

pub(crate) trait UpgradesHistoricalMemory {
    fn upgrade_historical(path: &Path) -> Result<(), StoreError>;
}

impl UpgradesHistoricalMemory for FlowStore {
    fn upgrade_historical(path: &Path) -> Result<(), StoreError> {
        use super::faculty_key_upgrade::UpgradesBeforeFacultyKey as _;
        let Some(writer) = Self::stamped_writer(path)? else {
            return Ok(());
        };
        match (writer.major.0, writer.subversion.0) {
            (0, 98) => <Self as UpgradesCapitalizedWords>::upgrade(path),
            (0, 97) => Self::upgrade_before_faculty_key(path).map(|_| ()),
            _ => Ok(()),
        }
    }
}

#[cfg(test)]
pub(super) const PREVIOUS_MATRIX: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/tests/fixtures/minted-word/flow-0.98.4.sema"
);

#[cfg(test)]
#[path = "../../tests/unit/minted_word_witness.rs"]
mod witness;
