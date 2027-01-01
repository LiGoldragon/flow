//! What the Flow Nexus remembers, in its one Matrix file.

use std::fs::exists;
use std::io;

use matrix_engine::{
    AtomicCommit, Engine, EngineOpen, EngineRecord, FamilyName, QueryPlan, RecordIdentifier,
    RecordKey, SchemaHash, SchemaVersion, TableDescriptor, TableName, TableReference,
};
use meta_signal_flow::ModelRecord;
use signal_flow::{FlowId, MatrixFault, Refusal};

use crate::index::{By, Tabling};

#[rustfmt::skip]
#[path = "generated/matrix.rs"]
mod generated;

pub use generated::{Began, Begun, Due, Moment, Row, Stand, Turning, Waits};

/// The Matrix, open, and what is kept there.
pub struct Matrix {
    engine: Engine,
    table: TableReference<Row>,
    rows: Vec<Row>,
    begun_table: TableReference<Begun>,
    begun: Vec<Begun>,
    stands_table: TableReference<Stand>,
    stands: Vec<Stand>,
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

impl Tabled for Stand {
    const TABLE: &str = "stands";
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

impl EngineRecord for Stand {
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
    ) -> Result<Answer, Refusal> {
        self.change_with(|rows| Ok((change(rows)?, None)))
    }

    /// Changes them so, and with that what is kept of the turn of one flow.
    fn change_with<Answer>(
        &mut self,
        change: impl FnOnce(&mut Vec<Row>) -> Result<(Answer, Option<Stand>), Refusal>,
    ) -> Result<Answer, Refusal>;

    /// What was kept of the turn of this flow.
    fn stand(&self, flow: &FlowId) -> Option<&Stand>;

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
            .with_family(&Begun::table())
            .with_family(&Stand::table());
        let mut engine = Engine::open(open).map_err(io::Error::other)?;
        let table = engine.register_table(Row::table());
        let table = table.map_err(io::Error::other)?;
        let rows = engine.match_records(QueryPlan::all(table));
        let rows = rows.map_err(io::Error::other)?.records().to_vec();
        let begun_table = engine.register_table(Begun::table());
        let begun_table = begun_table.map_err(io::Error::other)?;
        let begun = engine.match_records(QueryPlan::all(begun_table));
        let begun = begun.map_err(io::Error::other)?.records().to_vec();
        let stands_table = engine.register_table(Stand::table());
        let stands_table = stands_table.map_err(io::Error::other)?;
        let stands = engine.match_records(QueryPlan::all(stands_table));
        let stands = stands.map_err(io::Error::other)?.records().to_vec();
        Ok(Self {
            engine,
            table,
            rows,
            begun_table,
            begun,
            stands_table,
            stands,
        })
    }

    fn rows(&self) -> &[Row] {
        &self.rows
    }

    fn change_with<Answer>(
        &mut self,
        change: impl FnOnce(&mut Vec<Row>) -> Result<(Answer, Option<Stand>), Refusal>,
    ) -> Result<Answer, Refusal> {
        let (mut rows, mut stands) = (self.rows.clone(), self.stands.clone());
        let (answer, turn) = change(&mut rows)?;
        let mut commit = self.engine.begin_atomic_commit();
        for (place, row) in rows.iter().enumerate() {
            commit = match self.rows.get(place) {
                Some(kept) if kept == row => commit,
                Some(_) => commit.mutate(self.table, row.clone()),
                None => commit.assert(self.table, row.clone()),
            };
        }
        if let Some(turn) = turn {
            let mut all = stands.iter_mut();
            match all.find(|kept| kept.flow_id == turn.flow_id) {
                Some(kept) if *kept == turn => {}
                Some(kept) => {
                    commit = commit.mutate(self.stands_table, turn.clone());
                    *kept = turn;
                }
                None => {
                    commit = commit.assert(self.stands_table, turn.clone());
                    stands.push(turn);
                }
            }
        }
        self.commit(commit)?;
        (self.rows, self.stands) = (rows, stands);
        Ok(answer)
    }

    fn stand(&self, flow: &FlowId) -> Option<&Stand> {
        let mut stands = self.stands.iter();
        stands.find(|stand| stand.flow_id == *flow)
    }

    fn begun(&self, flow: &FlowId) -> Option<&ModelRecord> {
        let mut begun = self.begun.iter();
        let begun = begun.find(|begun| begun.flow_id == *flow);
        begun.map(|begun| &begun.model_record)
    }

    fn begin(&mut self, begun: Begun) -> Result<(), Refusal> {
        let held = |flow: &FlowId| self.rows.place(By::AnyFlow(flow)).is_ok();
        let all = self.begun.iter().cloned();
        let (mut held_begun, over): (Vec<_>, Vec<_>) = all.partition(|it| held(&it.flow_id));
        let all = self.stands.iter().cloned();
        let (stands, over_stands): (Vec<_>, Vec<_>) = all.partition(|it| held(&it.flow_id));
        let mut commit = self.engine.begin_atomic_commit();
        commit = commit.assert(self.begun_table, begun.clone());
        for over in over {
            commit = commit.retract(self.begun_table, over.record_key());
        }
        for over in over_stands {
            commit = commit.retract(self.stands_table, over.record_key());
        }
        self.commit(commit)?;
        held_begun.push(begun);
        (self.begun, self.stands) = (held_begun, stands);
        Ok(())
    }
}

trait Committing {
    /// Writes all of it, or nothing.
    fn commit(&self, commit: AtomicCommit) -> Result<(), Refusal>;
}

impl Committing for Matrix {
    fn commit(&self, commit: AtomicCommit) -> Result<(), Refusal> {
        if commit.operation_count() > 0 {
            let kept = self.engine.commit_atomic(commit);
            kept.map_err(|_| Refusal::MatrixFault(MatrixFault::Unwritten))?;
        }
        Ok(())
    }
}
