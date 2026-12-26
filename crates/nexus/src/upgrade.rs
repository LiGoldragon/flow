//! The formats of 1.4, and how their module kinds carry forward.

use std::{convert::Infallible, error::Error, fmt};

use matrix_engine::{
    Decision, MatrixDefinition, MatrixVersion, SchemaHash, StorageFailure, TableReference,
    UpgradeFrom, UpgradeOutcome,
};
use meta_signal_flow::{Settings, SystemKinds};
use signal_curriculum_nexus::{ModuleKind, ModuleReference};
use signal_flow::{Configuration, Modules, Permaflow};

use super::{
    Kept, Row, Tabled,
    generated::{OldKept, OldModuleKind, OldRow},
};

macro_rules! kinds_as_text {
    ($($word:ident),+ $(,)?) => {
        impl From<OldModuleKind> for ModuleKind {
            fn from(before: OldModuleKind) -> Self {
                Self(match before { $(OldModuleKind::$word => stringify!($word)),+ }.into())
            }
        }
    };
}

kinds_as_text!(
    Spirit,
    Intent,
    Vision,
    Knowledge,
    Inquiry,
    Compensation,
    Role,
    Raw,
    Notion,
    State,
    Rationale
);

impl MatrixDefinition for OldRow {
    fn matrix_version() -> MatrixVersion {
        MatrixVersion::new(4)
    }

    fn schema_hash() -> SchemaHash {
        SchemaHash::for_label("permaflows 4")
    }
}

impl MatrixDefinition for Row {
    fn matrix_version() -> MatrixVersion {
        MatrixVersion::new(5)
    }

    fn schema_hash() -> SchemaHash {
        SchemaHash::for_label(Self::FORMAT)
    }
}

impl UpgradeFrom<OldRow> for Row {
    type Refusal = Infallible;

    fn upgrade_from(OldRow(old): OldRow) -> Decision<Self, Infallible> {
        let selection = old.old_configuration;
        Decision::Ready(Self(Permaflow {
            permaflow_id: old.permaflow_id,
            address_option: old.address_option,
            configuration: Configuration {
                model_option: selection.model_option,
                effort: selection.effort,
                purpose_option: selection.purpose_option,
                modules: Modules(
                    selection
                        .old_modules
                        .0
                        .into_iter()
                        .map(|reference| ModuleReference {
                            module_kind: reference.old_module_kind.into(),
                            module_subject: reference.module_subject,
                            reference_version: reference.reference_version,
                        })
                        .collect(),
                ),
                features: selection.features,
                root_option: selection.root_option,
            },
            handover_option: old.handover_option,
            current_option: old.current_option,
            previous_flows: old.previous_flows,
            draining: old.draining,
            pending: old.pending,
        }))
    }
}

impl MatrixDefinition for OldKept {
    fn matrix_version() -> MatrixVersion {
        MatrixVersion::new(4)
    }

    fn schema_hash() -> SchemaHash {
        SchemaHash::for_label("settings 4")
    }
}

impl MatrixDefinition for Kept {
    fn matrix_version() -> MatrixVersion {
        MatrixVersion::new(5)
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
            system_kinds: SystemKinds(old.old_system_kinds.0.into_iter().map(Into::into).collect()),
            handover_request: old.handover_request,
            go_on: old.go_on,
            previous_flows_kept: old.previous_flows_kept,
            hook_program: old.hook_program,
            tool: old.tool,
            harness_vector: old.harness_vector,
            model_record_vector: old.model_record_vector,
            investigator_option: old.investigator_option,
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
