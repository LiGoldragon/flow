//! What the Flow Nexus remembers, in its one Matrix file.

use std::path::Path;

use matrix_engine::{
    Assertion, Engine, EngineOpen, EngineRecord, EngineStoredRecord, Error, FamilyName,
    MatrixUpgrades, Mutation, QueryPlan, RecordKey, Retraction, SchemaHash, SchemaVersion,
    TableDescriptor, TableName, TableReference,
};
use rkyv::Archive;
use rkyv::Deserialize;
use rkyv::api::high::{HighDeserializer, HighValidator};
use rkyv::bytecheck::CheckBytes;
use rkyv::rancor;
use signal_flow::Refusal;

use crate::upgrade::{Upgraded, former};

#[rustfmt::skip]
#[path = "generated/matrix.rs"]
mod generated;

pub use generated::{Due, Kept, Moment, Row};

/// The Matrix, open.
pub struct Matrix {
    engine: Engine,
    rows: TableReference<Row>,
    due: TableReference<Due>,
    kept: TableReference<Kept>,
}

/// A record in a table of its own.
pub trait Tabled:
    EngineStoredRecord
    + Archive<
        Archived: Deserialize<Self, HighDeserializer<rancor::Error>>
                      + for<'read> CheckBytes<HighValidator<'read, rancor::Error>>,
    > + Send
    + Sync
    + 'static
{
    const TABLE: &'static str;

    /// What its records are written as: another name for each other form.
    const FORMAT: &'static str = Self::TABLE;

    fn table(matrix: &Matrix) -> TableReference<Self>;

    fn descriptor() -> TableDescriptor<Self> {
        TableDescriptor::new(
            TableName::new(Self::TABLE),
            FamilyName::new(Self::TABLE),
            SchemaHash::for_label(Self::FORMAT),
        )
    }
}

impl EngineRecord for Row {
    fn record_key(&self) -> RecordKey {
        RecordKey::new(&*self.0.permaflow_id.0)
    }
}

impl Tabled for Row {
    const TABLE: &'static str = "permaflows";
    const FORMAT: &'static str = "permaflows 2";

    fn table(matrix: &Matrix) -> TableReference<Self> {
        matrix.rows
    }
}

impl EngineRecord for Due {
    fn record_key(&self) -> RecordKey {
        RecordKey::new(&*self.request_id.0)
    }
}

impl Tabled for Due {
    const TABLE: &'static str = "reminders";

    fn table(matrix: &Matrix) -> TableReference<Self> {
        matrix.due
    }
}

/// The settings are one record, under its table's name.
impl EngineRecord for Kept {
    fn record_key(&self) -> RecordKey {
        RecordKey::new(Self::TABLE)
    }
}

impl Tabled for Kept {
    const TABLE: &'static str = "settings";
    const FORMAT: &'static str = "settings 2";

    fn table(matrix: &Matrix) -> TableReference<Self> {
        matrix.kept
    }
}

/// What is done with a Matrix.
pub trait Remembering: Sized {
    /// Opens the Matrix in this file, new or of either version.
    fn open(path: &Path) -> Result<Self, Box<dyn std::error::Error>>;

    fn every<Record: Tabled>(&self) -> Result<Vec<Record>, Refusal>;

    fn one<Record: Tabled>(&self, key: &str) -> Result<Option<Record>, Refusal>;

    /// Writes the record, in the place of the one under its key.
    fn write<Record: Tabled>(&self, record: Record) -> Result<(), Refusal>;

    /// Takes the record under this key away, and gives it back.
    fn take<Record: Tabled>(&self, key: &str) -> Result<Option<Record>, Refusal>;
}

impl Remembering for Matrix {
    fn open(path: &Path) -> Result<Self, Box<dyn std::error::Error>> {
        let rows = Row::descriptor().with_predecessor::<former::Row>();
        let kept = Kept::descriptor().with_predecessor::<former::Kept>();
        let mut engine = Engine::open(
            EngineOpen::new(path, SchemaVersion::new(1))
                .with_family(&rows)
                .with_family(&Due::descriptor())
                .with_family(&kept),
        )?;
        Ok(Self {
            rows: engine.upgrade_table::<former::Row, _>(rows).table()?,
            due: engine.register_table(Due::descriptor())?,
            kept: engine.upgrade_table::<former::Kept, _>(kept).table()?,
            engine,
        })
    }

    fn every<Record: Tabled>(&self) -> Result<Vec<Record>, Refusal> {
        self.found(QueryPlan::all(Record::table(self)))
    }

    fn one<Record: Tabled>(&self, key: &str) -> Result<Option<Record>, Refusal> {
        let plan = QueryPlan::key(Record::table(self), RecordKey::new(key));
        Ok(self.found(plan)?.pop())
    }

    fn write<Record: Tabled>(&self, record: Record) -> Result<(), Refusal> {
        let table = Record::table(self);
        let written = if self
            .found(QueryPlan::key(table, record.record_key()))?
            .is_empty()
        {
            self.engine.assert(Assertion::new(table, record)).map(drop)
        } else {
            self.engine.mutate(Mutation::new(table, record)).map(drop)
        };
        written.map_err(Unwritten::refusal)
    }

    fn take<Record: Tabled>(&self, key: &str) -> Result<Option<Record>, Refusal> {
        let taken = self.one::<Record>(key)?;
        if taken.is_some() {
            self.engine
                .retract(Retraction::new(Record::table(self), RecordKey::new(key)))
                .map_err(Unwritten::refusal)?;
        }
        Ok(taken)
    }
}

/// The records a query finds.
trait Finding {
    fn found<Record: Tabled>(&self, plan: QueryPlan<Record>) -> Result<Vec<Record>, Refusal>;
}

impl Finding for Matrix {
    fn found<Record: Tabled>(&self, plan: QueryPlan<Record>) -> Result<Vec<Record>, Refusal> {
        let snapshot = self
            .engine
            .match_records(plan)
            .map_err(Unwritten::refusal)?;
        Ok(snapshot.records().to_vec())
    }
}

/// The engine's fault, as the Nexus answers it.
trait Unwritten {
    fn refusal(self) -> Refusal;
}

impl Unwritten for Error {
    fn refusal(self) -> Refusal {
        Refusal::Matrix(self.to_string())
    }
}
