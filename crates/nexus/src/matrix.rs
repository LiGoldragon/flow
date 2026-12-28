//! What the Flow Nexus remembers, in its one Matrix file.

use std::io;

use matrix_engine::{
    CommitRequest, Engine, EngineOpen, EngineRecord, FamilyName, QueryPlan, RecordIdentifier,
    RecordKey, SchemaHash, SchemaVersion, TableDescriptor, TableName, TableReference,
};
use signal_flow::{MatrixFault, Refusal};

#[rustfmt::skip]
#[path = "generated/matrix.rs"]
mod generated;

pub use generated::{Due, Moment, Row};

/// The Matrix, open, and its rows as they are kept there.
pub struct Matrix {
    engine: Engine,
    table: TableReference<Row>,
    rows: Vec<Row>,
}

/// Its file, in the Nexus's place.
const FILE: &str = "flow.memory";
const TABLE: &str = "permaflows";

impl EngineRecord for Row {
    fn record_key(&self) -> RecordKey {
        let id = self.permaflow.permaflow_id.0;
        RecordKey::identifier(RecordIdentifier::new(id.0.into()))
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
}

impl Remembering for Matrix {
    fn open() -> io::Result<Self> {
        let descriptor = || {
            TableDescriptor::new(
                TableName::new(TABLE),
                FamilyName::new(TABLE),
                SchemaHash::for_label(TABLE),
            )
        };
        let open = EngineOpen::new(FILE, SchemaVersion::new(1)).with_family(&descriptor());
        let mut engine = Engine::open(open).map_err(io::Error::other)?;
        let table = engine
            .register_table(descriptor())
            .map_err(io::Error::other)?;
        let rows = engine
            .match_records(QueryPlan::all(table))
            .map_err(io::Error::other)?
            .records()
            .to_vec();
        Ok(Self {
            engine,
            table,
            rows,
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
}
