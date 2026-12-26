//! The permaflows of 1.5, carried forward.

use std::{convert::Infallible, error::Error, fmt};

use matrix_engine::{
    Decision, MatrixDefinition, MatrixVersion, SchemaHash, StorageFailure, TableReference,
    UpgradeFrom, UpgradeOutcome,
};
use signal_flow::{Activity, Current, Model, Permaflow, Refreshing, Using};

use super::{
    Row, Tabled,
    generated::{OldActivity, OldCurrent, OldHandoverState, OldRow},
};

impl MatrixDefinition for OldRow {
    fn matrix_version() -> MatrixVersion {
        MatrixVersion::new(5)
    }

    fn schema_hash() -> SchemaHash {
        SchemaHash::for_label("permaflows 5")
    }
}

impl MatrixDefinition for Row {
    fn matrix_version() -> MatrixVersion {
        MatrixVersion::new(6)
    }

    fn schema_hash() -> SchemaHash {
        SchemaHash::for_label(Self::FORMAT)
    }
}

impl UpgradeFrom<OldRow> for Row {
    type Refusal = Infallible;

    fn upgrade_from(OldRow(old): OldRow) -> Decision<Self, Infallible> {
        Decision::Ready(Self(Permaflow {
            permaflow_id: old.permaflow_id,
            address_option: old.address_option,
            handover_option: old.handover_option,
            current_option: old
                .old_current_option
                .zip(old.configuration.model_option.clone())
                .map(|(flow, model)| flow.current(model)),
            configuration: old.configuration,
            previous_flows: old.previous_flows,
            pending: old.pending,
        }))
    }
}

/// A flow of 1.5, with the model its permaflow has now.
trait Older {
    fn current(self, model: Model) -> Current;
}

impl Older for OldCurrent {
    fn current(self, model: Model) -> Current {
        use OldHandoverState::*;
        Current {
            flow_id: self.flow_id,
            session_id: self.session_id,
            pane_id: self.pane_id,
            model,
            activity: match self.old_activity {
                OldActivity::Working | OldActivity::Mended => Activity::Working,
                OldActivity::Resting | OldActivity::Left | OldActivity::Waiting => {
                    Activity::Resting
                }
            },
            refreshing: match self.old_handover_state {
                Unasked | Asked | Given | AskAgain => Refreshing::Unasked,
                AskedAtSize => Refreshing::Asked,
                AskAgainAtSize => Refreshing::Missed,
                GivenAtSize | ReadyAtSize => Refreshing::Due(Using::Kept),
            },
        }
    }
}

pub(super) trait Carried<Record> {
    fn carried(self) -> Result<TableReference<Record>, Box<dyn Error>>;
}

impl<Record> Carried<Record> for UpgradeOutcome<Record, Infallible> {
    fn carried(self) -> Result<TableReference<Record>, Box<dyn Error>> {
        match self {
            Self::Upgraded(receipt) => Ok(receipt.table()),
            Self::AlreadyCurrent(table) => Ok(table),
            Self::Refused(refusal) => match *refusal.reason() {},
            Self::Failed(failure) => Err(Box::new(Failed(failure))),
        }
    }
}

#[derive(Debug)]
struct Failed(StorageFailure);

impl fmt::Display for Failed {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(self.0.cause(), formatter)
    }
}

impl Error for Failed {}
