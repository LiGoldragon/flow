//! A Matrix of version 1.0, upgraded as it is opened.

use std::convert::Infallible;
use std::error::Error;

use matrix_engine::{
    Decision, MatrixDefinition, MatrixVersion, SchemaHash, TableReference, UpgradeFrom,
    UpgradeOutcome,
};
use meta_signal_flow::{After, Again, Before, GoOn, Harness, Interrupting, Keys, New, Settings};
use signal_flow::{Activity, Current, Permaflow, PreviousFlows, SessionId};

use crate::matrix::{Kept, Row, Tabled};

#[rustfmt::skip]
#[path = "generated/former.rs"]
pub mod former;

impl MatrixDefinition for former::Row {
    fn matrix_version() -> MatrixVersion {
        MatrixVersion::new(1)
    }

    fn schema_hash() -> SchemaHash {
        SchemaHash::for_label(Row::TABLE)
    }
}

impl MatrixDefinition for Row {
    fn matrix_version() -> MatrixVersion {
        MatrixVersion::new(2)
    }

    fn schema_hash() -> SchemaHash {
        SchemaHash::for_label(Self::FORMAT)
    }
}

impl MatrixDefinition for former::Kept {
    fn matrix_version() -> MatrixVersion {
        MatrixVersion::new(1)
    }

    fn schema_hash() -> SchemaHash {
        SchemaHash::for_label(Kept::TABLE)
    }
}

impl MatrixDefinition for Kept {
    fn matrix_version() -> MatrixVersion {
        MatrixVersion::new(2)
    }

    fn schema_hash() -> SchemaHash {
        SchemaHash::for_label(Self::FORMAT)
    }
}

/// The permaflow's handover is the last its flows gave. A running flow's
/// session is known by its beginning, the FlowId, until its harness next
/// reports.
impl UpgradeFrom<former::Row> for Row {
    type Refusal = Infallible;

    fn upgrade_from(former: former::Row) -> Decision<Self, Infallible> {
        let running = former.current_option.iter().map(|current| &current.flow);
        let handover = running
            .chain(&former.previous_flows.0)
            .find_map(|flow| flow.handover_option.clone());
        let previous = former.previous_flows.0.into_iter();
        Decision::Ready(Self(Permaflow {
            permaflow_id: former.permaflow_id,
            address_option: former.address_option,
            configuration: former.configuration,
            handover_option: handover,
            current_option: former.current_option.map(|current| Current {
                session_id: SessionId(current.flow.flow_id.0.clone()),
                flow_id: current.flow.flow_id,
                pane_id: current.pane_id,
                handover_state: current.handover_state,
                activity: Activity::Resting,
            }),
            previous_flows: PreviousFlows(previous.map(|flow| flow.flow_id).collect()),
            pending: former.pending,
        }))
    }
}

/// The words and the keys a harness had none of are a person's to set.
impl UpgradeFrom<former::Kept> for Kept {
    type Refusal = Infallible;

    fn upgrade_from(former: former::Kept) -> Decision<Self, Infallible> {
        let harnesses = former.harness_vector.into_iter().map(|harness| Harness {
            harness_name: harness.harness_name,
            target: harness.target,
            new: New(Vec::new()),
            again: Again(Vec::new()),
            word_vector: harness.word_vector,
            effect_vector: harness.effect_vector,
            feature_vector: harness.feature_vector,
            interrupting: Interrupting(harness.keys),
            before: Before(Keys(Vec::new())),
            after: After(Keys(Vec::new())),
        });
        Decision::Ready(Self(Settings {
            herdr: former.herdr,
            curriculum: former.curriculum,
            directory: former.directory,
            root: former.root,
            outsider: former.outsider,
            system_kinds: former.system_kinds,
            handover_request: former.handover_request,
            go_on: GoOn(String::new()),
            previous_flows_kept: former.previous_flows_kept,
            harness_vector: harnesses.collect(),
            model_record_vector: former.model_record_vector,
        }))
    }
}

/// The table of an upgrade that refuses nothing.
pub trait Upgraded<Record> {
    fn table(self) -> Result<TableReference<Record>, Box<dyn Error>>;
}

impl<Record> Upgraded<Record> for UpgradeOutcome<Record, Infallible> {
    fn table(self) -> Result<TableReference<Record>, Box<dyn Error>> {
        match self {
            Self::Upgraded(receipt) => Ok(receipt.table()),
            Self::AlreadyCurrent(table) => Ok(table),
            Self::Refused(refusal) => match *refusal.reason() {},
            Self::Failed(failure) => Err(failure.cause().to_string().into()),
        }
    }
}
