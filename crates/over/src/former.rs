//! The store of a Flow before 1.20.0, and what was in it as it is now: by its words,
//! for they are the same, but of a configuration, which has one member less.

use std::io;

use flow_nexus::{By, FORMER, Tabling};
use matrix_engine::{
    Engine, EngineOpen, EngineRecord, FamilyName, QueryPlan, RecordIdentifier, RecordKey,
    SchemaHash, SchemaVersion, TableDescriptor, TableName,
};
use signal_flow::{Configuration, FlowId, Permaflow};
use translator::Worded;

#[rustfmt::skip]
#[path = "generated/former.rs"]
mod generated;

use generated::{Begun, Row, Stand};

pub struct Former {
    pub rows: Vec<flow_nexus::Row>,
    pub begun: Vec<flow_nexus::Begun>,
    pub stands: Vec<flow_nexus::Stand>,
}

pub trait Remembered: Sized {
    fn read() -> io::Result<Self>;
}

impl Remembered for Former {
    fn read() -> io::Result<Self> {
        let open = EngineOpen::new(FORMER, SchemaVersion::new(1))
            .with_family(&Row::table())
            .with_family(&Begun::table())
            .with_family(&Stand::table());
        let mut engine = Engine::open(open).map_err(io::Error::other)?;
        let table = engine.register_table(Row::table());
        let table = table.map_err(io::Error::other)?;
        let rows = engine.match_records(QueryPlan::all(table));
        let rows = rows.map_err(io::Error::other)?;
        let table = engine.register_table(Begun::table());
        let table = table.map_err(io::Error::other)?;
        let begun = engine.match_records(QueryPlan::all(table));
        let begun = begun.map_err(io::Error::other)?;
        let table = engine.register_table(Stand::table());
        let table = table.map_err(io::Error::other)?;
        let stands = engine.match_records(QueryPlan::all(table));
        let stands = stands.map_err(io::Error::other)?;
        let mut former = Self {
            rows: Vec::new(),
            begun: Vec::new(),
            stands: Vec::new(),
        };
        for row in rows.records() {
            former.rows.push(flow_nexus::Row {
                permaflow: row.permaflow.kept()?,
                address_vector: Vec::new(),
                due_vector: row.due_vector.renewed()?,
            });
        }
        for stand in stands.records() {
            let flow_id = FlowId(stand.flow_id.0.clone());
            let turning = stand.turning_option.as_ref().map(Renewing::renewed);
            let turning_option = turning.transpose()?;
            let row = former.rows.place(By::AnyFlow(&flow_id)).ok();
            let row = row.and_then(|place| former.rows[place].permaflow.current_option.as_ref());
            let in_turn = row.is_some_and(|row| row.flow_id == flow_id && !row.turn.0.is_empty());
            // A release before 1.19.0 that ran on this since did not know of that table:
            // it is not known then in which turn this is.
            if turning_option.is_some() || !in_turn {
                former.stands.push(flow_nexus::Stand {
                    flow_id,
                    turning_option,
                    left_option: None,
                });
            }
        }
        // Each flow was told the address that its permaflow has here.
        for begun in begun.records() {
            let flow_id = FlowId(begun.flow_id.0.clone());
            let row = former.rows.place(By::AnyFlow(&flow_id));
            let row = row.ok().map(|place| &former.rows[place].permaflow);
            if let Some(address) = row.and_then(|row| row.address_option.clone()) {
                former.begun.push(flow_nexus::Begun {
                    flow_id,
                    address,
                    model_record: begun.model_record.renewed()?,
                });
            }
        }
        Ok(former)
    }
}

/// What has the same words in both.
trait Renewing {
    fn renewed<New: Worded>(&self) -> io::Result<New>;
}

impl<Old: Worded> Renewing for Old {
    fn renewed<New: Worded>(&self) -> io::Result<New> {
        New::read(&self.word()).map_err(|error| io::Error::other(error.word()))
    }
}

/// A permaflow with all it had, its Purpose aside.
trait Keeping {
    fn kept(&self) -> io::Result<Permaflow>;
}

impl Keeping for signal_flow_former::Permaflow {
    fn kept(&self) -> io::Result<Permaflow> {
        let configuration = &self.configuration;
        Ok(Permaflow {
            permaflow_id: self.permaflow_id.renewed()?,
            address_option: self.address_option.renewed()?,
            configuration: Configuration {
                model_option: configuration.model_option.renewed()?,
                effort: configuration.effort.renewed()?,
                modules: configuration.modules.renewed()?,
                features: configuration.features.renewed()?,
                root_option: configuration.root_option.renewed()?,
                continuity: configuration.continuity.renewed()?,
            },
            handover_option: self.handover_option.renewed()?,
            current_option: self.current_option.renewed()?,
            next_option: self.next_option.renewed()?,
            previous_flows: self.previous_flows.renewed()?,
            waiting: self.waiting.renewed()?,
            pending: self.pending.renewed()?,
        })
    }
}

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
