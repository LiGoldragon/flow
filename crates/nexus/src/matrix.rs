//! What the Flow Nexus remembers, in its one Matrix file.

use std::io;

use matrix_engine::{
    Assertion, Engine, EngineOpen, EngineRecord, EngineStoredRecord, FamilyName, Mutation,
    QueryPlan, RecordIdentifier, RecordKey, Retraction, SchemaHash, SchemaVersion, TableDescriptor,
    TableName, TableReference,
};
use rkyv::Archive;
use rkyv::Deserialize;
use rkyv::api::high::{HighDeserializer, HighValidator};
use rkyv::bytecheck::CheckBytes;
use rkyv::rancor;
use signal_flow::id::Id;
use signal_flow::{MatrixFault, Refusal};

#[rustfmt::skip]
#[path = "generated/matrix.rs"]
mod generated;

pub use generated::{Due, Moment, Row};

/// The Matrix, open.
pub struct Matrix {
    engine: Engine,
    rows: TableReference<Row>,
    due: TableReference<Due>,
}

/// Its file, in the Nexus's place.
const FILE: &str = "flow.memory";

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
    /// What its records are written as: another name for each other form.
    const FORMAT: &'static str;

    fn table(matrix: &Matrix) -> TableReference<Self>;

    fn descriptor() -> TableDescriptor<Self> {
        TableDescriptor::new(
            TableName::new(Self::FORMAT),
            FamilyName::new(Self::FORMAT),
            SchemaHash::for_label(Self::FORMAT),
        )
    }
}

trait Keyed {
    fn key(&self) -> RecordKey;
}

impl Keyed for Id {
    fn key(&self) -> RecordKey {
        RecordKey::identifier(RecordIdentifier::new(self.0.into()))
    }
}

impl EngineRecord for Row {
    fn record_key(&self) -> RecordKey {
        self.0.permaflow_id.0.key()
    }
}

impl Tabled for Row {
    const FORMAT: &'static str = "permaflows";

    fn table(matrix: &Matrix) -> TableReference<Self> {
        matrix.rows
    }
}

impl EngineRecord for Due {
    fn record_key(&self) -> RecordKey {
        self.request_id.0.key()
    }
}

impl Tabled for Due {
    const FORMAT: &'static str = "reminders";

    fn table(matrix: &Matrix) -> TableReference<Self> {
        matrix.due
    }
}

/// What is done with a Matrix.
pub trait Remembering: Sized {
    fn open() -> io::Result<Self>;

    fn every<Record: Tabled>(&self) -> Result<Vec<Record>, Refusal>;

    fn one<Record: Tabled>(&self, id: &Id) -> Result<Option<Record>, Refusal>;

    /// Writes the record, in the place of the one under its key.
    fn write<Record: Tabled>(&self, record: Record) -> Result<(), Refusal>;

    /// Takes the record under this id away: false, where there is none.
    fn take<Record: Tabled>(&self, id: &Id) -> Result<bool, Refusal>;
}

impl Remembering for Matrix {
    fn open() -> io::Result<Self> {
        let mut engine = Engine::open(
            EngineOpen::new(FILE, SchemaVersion::new(1))
                .with_family(&Row::descriptor())
                .with_family(&Due::descriptor()),
        )
        .map_err(io::Error::other)?;
        Ok(Self {
            rows: engine
                .register_table(Row::descriptor())
                .map_err(io::Error::other)?,
            due: engine
                .register_table(Due::descriptor())
                .map_err(io::Error::other)?,
            engine,
        })
    }

    fn every<Record: Tabled>(&self) -> Result<Vec<Record>, Refusal> {
        self.found(QueryPlan::all(Record::table(self)))
    }

    fn one<Record: Tabled>(&self, id: &Id) -> Result<Option<Record>, Refusal> {
        let plan = QueryPlan::key(Record::table(self), id.key());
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
        written.map_err(|_| Refusal::MatrixFault(MatrixFault::Unwritten))
    }

    fn take<Record: Tabled>(&self, id: &Id) -> Result<bool, Refusal> {
        let there = self.one::<Record>(id)?.is_some();
        if there {
            self.engine
                .retract(Retraction::new(Record::table(self), id.key()))
                .map_err(|_| Refusal::MatrixFault(MatrixFault::Unwritten))?;
        }
        Ok(there)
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
            .map_err(|_| Refusal::MatrixFault(MatrixFault::Unread))?;
        Ok(snapshot.records().to_vec())
    }
}
