//! What the Flow Nexus remembers, in its one Matrix file.

use std::fs::exists;
use std::io;

use matrix_engine::{
    CommitRequest, Engine, EngineOpen, EngineRecord, FamilyName, QueryPlan, RecordIdentifier,
    RecordKey, SchemaHash, SchemaVersion, TableDescriptor, TableName, TableReference,
};
use meta_signal_flow::ModelRecord;
use signal_flow::{FlowId, MatrixFault, Refusal};

use crate::index::{By, Tabling};

#[rustfmt::skip]
#[path = "generated/matrix.rs"]
mod generated;

pub use generated::{Begun, Due, Moment, Row};

/// The Matrix, open, and what is kept there.
pub struct Matrix {
    engine: Engine,
    table: TableReference<Row>,
    rows: Vec<Row>,
    begun_table: TableReference<Begun>,
    begun: Vec<Begun>,
}

/// Its file, in the Nexus's place, and that of each release before 1.16.0,
/// which is of another form.
const FILE: &str = "permaflows.matrix";
const FORMER: &str = "flow.memory";

/// What a table is of.
trait Tabled: Sized {
    const TABLE: &str;

    fn table() -> TableDescriptor<Self> {
        TableDescriptor::new(
            TableName::new(Self::TABLE),
            FamilyName::new(Self::TABLE),
            SchemaHash::for_label(Self::TABLE),
        )
    }
}

impl Tabled for Row {
    const TABLE: &str = "permaflows";
}

impl Tabled for Begun {
    const TABLE: &str = "begun";
}

impl EngineRecord for Row {
    fn record_key(&self) -> RecordKey {
        let id = self.permaflow.permaflow_id.0;
        RecordKey::identifier(RecordIdentifier::new(id.0.into()))
    }
}

impl EngineRecord for Begun {
    fn record_key(&self) -> RecordKey {
        RecordKey::new(&self.flow_id.0)
    }
}

/// What is done with a Matrix.
pub trait Remembering: Sized {
    fn open() -> io::Result<Self>;

    fn rows(&self) -> &[Row];

    /// Changes the rows as one step: all of it is kept, or none. A row may be
    /// added, and none is taken away.
    fn change<Answer>(
        &mut self,
        change: impl FnOnce(&mut Vec<Row>) -> Result<Answer, Refusal>,
    ) -> Result<Answer, Refusal>;

    /// What this flow was started with, where that was kept.
    fn begun(&self, flow: &FlowId) -> Option<&ModelRecord>;

    /// Keeps what a flow is started with, and what others were that run no more
    /// no longer.
    fn begin(&mut self, begun: Begun) -> Result<(), Refusal>;
}

impl Remembering for Matrix {
    fn open() -> io::Result<Self> {
        if exists(FORMER)? && !exists(FILE)? {
            eprintln!(
                "{FORMER} is the store of a Flow before 1.16.0: it is not read, and is left as it is. {FILE} is begun beside it, with nothing in it."
            );
        }
        let open = EngineOpen::new(FILE, SchemaVersion::new(1))
            .with_family(&Row::table())
            .with_family(&Begun::table());
        let mut engine = Engine::open(open).map_err(io::Error::other)?;
        let table = engine.register_table(Row::table());
        let table = table.map_err(io::Error::other)?;
        let rows = engine.match_records(QueryPlan::all(table));
        let rows = rows.map_err(io::Error::other)?.records().to_vec();
        let begun_table = engine.register_table(Begun::table());
        let begun_table = begun_table.map_err(io::Error::other)?;
        let begun = engine.match_records(QueryPlan::all(begun_table));
        let begun = begun.map_err(io::Error::other)?.records().to_vec();
        Ok(Self {
            engine,
            table,
            rows,
            begun_table,
            begun,
        })
    }

    fn rows(&self) -> &[Row] {
        &self.rows
    }

    fn change<Answer>(
        &mut self,
        change: impl FnOnce(&mut Vec<Row>) -> Result<Answer, Refusal>,
    ) -> Result<Answer, Refusal> {
        let mut rows = self.rows.clone();
        let answer = change(&mut rows)?;
        let mut commit = CommitRequest::new(self.table);
        for (place, row) in rows.iter().enumerate() {
            commit = match self.rows.get(place) {
                Some(kept) if kept == row => commit,
                Some(_) => commit.mutate(row.clone()),
                None => commit.assert(row.clone()),
            };
        }
        if commit.operation_count() > 0 {
            let kept = self.engine.commit(commit);
            kept.map_err(|_| Refusal::MatrixFault(MatrixFault::Unwritten))?;
        }
        self.rows = rows;
        Ok(answer)
    }

    fn begun(&self, flow: &FlowId) -> Option<&ModelRecord> {
        let mut begun = self.begun.iter();
        let begun = begun.find(|begun| begun.flow_id == *flow);
        begun.map(|begun| &begun.model_record)
    }

    fn begin(&mut self, begun: Begun) -> Result<(), Refusal> {
        let held = |begun: &Begun| self.rows.place(By::AnyFlow(&begun.flow_id)).is_ok();
        let (mut held, over): (Vec<_>, Vec<_>) = self.begun.iter().cloned().partition(held);
        let mut commit = CommitRequest::new(self.begun_table).assert(begun.clone());
        for over in over {
            commit = commit.retract(over.record_key());
        }
        let kept = self.engine.commit(commit);
        kept.map_err(|_| Refusal::MatrixFault(MatrixFault::Unwritten))?;
        held.push(begun);
        self.begun = held;
        Ok(())
    }
}
