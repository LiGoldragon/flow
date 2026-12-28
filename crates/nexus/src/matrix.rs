//! What the Flow Nexus remembers, in its one Matrix file.

use std::io;

use matrix_engine::{
    Assertion, Engine, EngineOpen, EngineRecord, EngineStoredRecord, FamilyName, MatrixUpgrades,
    Mutation, QueryPlan, RecordIdentifier, RecordKey, Retraction, SchemaHash, SchemaVersion,
    TableDescriptor, TableName, TableReference,
};
use rkyv::Archive;
use rkyv::Deserialize;
use rkyv::api::high::{HighDeserializer, HighValidator};
use rkyv::bytecheck::CheckBytes;
use rkyv::rancor;
use signal_flow::id::Id;
use signal_flow::{MatrixFault, Permaflow, PermaflowId, Refusal};

use crate::index::Drawing;

#[rustfmt::skip]
#[path = "generated/matrix.rs"]
mod generated;

pub use generated::{Due, Letter, Mailbox, Moment, Offered, Row};

#[path = "upgrade.rs"]
mod upgrade;
use upgrade::Carried;

/// The Matrix, open.
pub struct Matrix {
    engine: Engine,
    rows: TableReference<Row>,
    due: TableReference<Due>,
    mail: TableReference<Mailbox>,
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
    const TABLE: &'static str;

    /// What its records are written as: another name for each other form.
    const FORMAT: &'static str;

    fn table(matrix: &Matrix) -> TableReference<Self>;

    fn descriptor() -> TableDescriptor<Self> {
        TableDescriptor::new(
            TableName::new(Self::TABLE),
            FamilyName::new(Self::TABLE),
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
    const TABLE: &'static str = "permaflows";
    const FORMAT: &'static str = "permaflows 6";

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
    const TABLE: &'static str = "reminders";
    const FORMAT: &'static str = "reminders 2";

    fn table(matrix: &Matrix) -> TableReference<Self> {
        matrix.due
    }
}

impl EngineRecord for Mailbox {
    fn record_key(&self) -> RecordKey {
        self.permaflow_id.0.key()
    }
}

impl Tabled for Mailbox {
    const TABLE: &'static str = "mail";
    const FORMAT: &'static str = "mail 1";

    fn table(matrix: &Matrix) -> TableReference<Self> {
        matrix.mail
    }
}

/// What is done with a Matrix.
pub trait Remembering: Sized {
    fn open() -> io::Result<Self>;

    fn every<Record: Tabled>(&self) -> Result<Vec<Record>, Refusal>;

    fn one<Record: Tabled>(&self, id: &Id) -> Result<Option<Record>, Refusal>;

    /// Writes the record, in the place of the one under its key.
    fn write<Record: Tabled>(&self, record: Record) -> Result<(), Refusal>;

    /// Takes the record under this id away.
    fn take<Record: Tabled>(&self, id: &Id) -> Result<(), Refusal>;

    /// An id that no record of the table has.
    fn unused<Record: Tabled>(&self) -> Result<Id, Refusal>;

    /// Reads a permaflow, changes it and writes it.
    fn change<Answer>(
        &self,
        id: &PermaflowId,
        change: impl FnOnce(&mut Permaflow) -> Answer,
    ) -> Result<Answer, Refusal>;

    fn mailbox(&self, id: &PermaflowId) -> Result<Mailbox, Refusal>;

    fn mail<Answer>(
        &self,
        id: &PermaflowId,
        change: impl FnOnce(&mut Mailbox) -> Answer,
    ) -> Result<Answer, Refusal>;
}

impl Remembering for Matrix {
    fn open() -> io::Result<Self> {
        let rows = Row::descriptor().with_predecessor::<generated::OldRow>();
        let mut engine = Engine::open(
            EngineOpen::new(FILE, SchemaVersion::new(1))
                .with_family(&rows)
                .with_family(&Due::descriptor())
                .with_family(&Mailbox::descriptor()),
        )
        .map_err(io::Error::other)?;
        Ok(Self {
            rows: engine.upgrade_table(rows).carried()?,
            due: engine
                .register_table(Due::descriptor())
                .map_err(io::Error::other)?,
            mail: engine
                .register_table(Mailbox::descriptor())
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

    fn take<Record: Tabled>(&self, id: &Id) -> Result<(), Refusal> {
        if self.one::<Record>(id)?.is_some() {
            self.engine
                .retract(Retraction::new(Record::table(self), id.key()))
                .map_err(|_| Refusal::MatrixFault(MatrixFault::Unwritten))?;
        }
        Ok(())
    }

    fn unused<Record: Tabled>(&self) -> Result<Id, Refusal> {
        let mut id = Id::drawn();
        while self.one::<Record>(&id)?.is_some() {
            id = Id::drawn();
        }
        Ok(id)
    }

    fn change<Answer>(
        &self,
        id: &PermaflowId,
        change: impl FnOnce(&mut Permaflow) -> Answer,
    ) -> Result<Answer, Refusal> {
        let Some(Row(mut row)) = self.one::<Row>(&id.0)? else {
            return Err(Refusal::UnknownPermaflow(id.clone()));
        };
        let answer = change(&mut row);
        self.write(Row(row))?;
        Ok(answer)
    }

    fn mailbox(&self, id: &PermaflowId) -> Result<Mailbox, Refusal> {
        Ok(self.one::<Mailbox>(&id.0)?.unwrap_or_else(|| Mailbox {
            permaflow_id: id.clone(),
            letter_vector: Vec::new(),
            offered_vector: Vec::new(),
        }))
    }

    fn mail<Answer>(
        &self,
        id: &PermaflowId,
        change: impl FnOnce(&mut Mailbox) -> Answer,
    ) -> Result<Answer, Refusal> {
        let mut mailbox = self.mailbox(id)?;
        let answer = change(&mut mailbox);
        if mailbox.letter_vector.is_empty() && mailbox.offered_vector.is_empty() {
            self.take::<Mailbox>(&id.0)?;
        } else {
            self.write(mailbox)?;
        }
        Ok(answer)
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
