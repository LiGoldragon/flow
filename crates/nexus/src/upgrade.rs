//! The formats of 1.3.0, and how their records carry forward.

use std::{convert::Infallible, error::Error, fmt};

use matrix_engine::{
    Decision, MatrixDefinition, MatrixVersion, SchemaHash, StorageFailure, TableReference,
    UpgradeFrom, UpgradeOutcome,
};
use meta_signal_flow::Settings;
use signal_flow::{
    BeforeAsk, Current, Draining, Handover, HandoverState, Investigation, Permaflow, PreviousFlow,
    PreviousFlows, Text,
};

use super::{
    Kept, Row, Tabled,
    generated::{OldKept, OldRow},
};

impl MatrixDefinition for OldRow {
    fn matrix_version() -> MatrixVersion {
        MatrixVersion::new(3)
    }

    fn schema_hash() -> SchemaHash {
        SchemaHash::for_label("permaflows 3")
    }
}

impl MatrixDefinition for Row {
    fn matrix_version() -> MatrixVersion {
        MatrixVersion::new(4)
    }

    fn schema_hash() -> SchemaHash {
        SchemaHash::for_label(Self::FORMAT)
    }
}

impl UpgradeFrom<OldRow> for Row {
    type Refusal = Infallible;

    fn upgrade_from(OldRow(old): OldRow) -> Decision<Self, Infallible> {
        let mut previous_flows: Vec<PreviousFlow> = old
            .old_flows
            .0
            .into_iter()
            .map(|flow_id| PreviousFlow {
                flow_id_option: Some(flow_id),
                handover_option: None,
            })
            .collect();
        let mut handover = old
            .old_handover_option
            .map(|old| Handover::Text(Text(old.0)));
        let given = old
            .old_current_option
            .as_ref()
            .is_some_and(|flow| flow.handover_state == HandoverState::Given);
        if !given && let Some(handover) = handover.take() {
            if let Some(previous) = previous_flows.first_mut() {
                previous.handover_option = Some(handover);
            } else {
                previous_flows.push(PreviousFlow {
                    flow_id_option: None,
                    handover_option: Some(handover),
                });
            }
        }
        Decision::Ready(Self(Permaflow {
            permaflow_id: old.permaflow_id,
            address_option: old.address_option,
            configuration: old.configuration,
            handover_option: handover,
            current_option: old.old_current_option.map(|flow| Current {
                flow_id: flow.flow_id,
                session_id: flow.session_id,
                pane_id: flow.pane_id,
                handover_state: flow.handover_state,
                activity: flow.activity,
                investigation: Investigation::Untold,
                before_ask: BeforeAsk(0),
            }),
            previous_flows: PreviousFlows(previous_flows),
            draining: Draining(Vec::new()),
            pending: old.pending,
        }))
    }
}

impl MatrixDefinition for OldKept {
    fn matrix_version() -> MatrixVersion {
        MatrixVersion::new(3)
    }

    fn schema_hash() -> SchemaHash {
        SchemaHash::for_label("settings 3")
    }
}

impl MatrixDefinition for Kept {
    fn matrix_version() -> MatrixVersion {
        MatrixVersion::new(4)
    }

    fn schema_hash() -> SchemaHash {
        SchemaHash::for_label(Self::FORMAT)
    }
}

impl UpgradeFrom<OldKept> for Kept {
    type Refusal = Infallible;

    fn upgrade_from(OldKept(old): OldKept) -> Decision<Self, Infallible> {
        Decision::Ready(Self(Settings {
            herdr: old.herdr,
            curriculum: old.curriculum,
            directory: old.directory,
            root: old.root,
            outsider: old.outsider,
            system_kinds: old.system_kinds,
            handover_request: old.handover_request,
            go_on: old.go_on,
            previous_flows_kept: old.previous_flows_kept,
            hook_program: old.hook_program,
            tool: old.tool,
            harness_vector: old.harness_vector,
            model_record_vector: old.model_record_vector,
            investigator_option: None,
        }))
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
