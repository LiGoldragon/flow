//! Effort is stored per model and per permaflow. The first model records
//! preserve the behavior of stores written before effort was configurable.
use super::metaflow_declaration::ReadsMetaflowDeclarations;
use super::{FlowStore, ReadsFlowMemory, StoreError};
pub(crate) use crate::generated::memory::StoredModelEffort;
use meta_signal_flow::{
    AstraEffort, Effort, FableEffort, HaikuEffort, LunaEffort, ModelEffort, ModelEffortRange,
    Native, OpusEffort, SolEffort, SonnetEffort, TerraEffort,
};
use sema_engine::{
    Assertion, Engine, EngineRecord, FamilyName, MemoryDefinition, MemoryVersion, QueryPlan,
    RecordKey, SchemaHash, TableDescriptor, TableName, TableReference,
};
use signal_flow::{Faculty, Model};

pub(crate) const TABLE: &str = "flow_nexus_model_effort";
pub(crate) const FAMILY: &str = "flow-nexus-model-effort";
pub(crate) const SCHEMA: &str = "flow-nexus-model-effort-v2";

impl EngineRecord for StoredModelEffort {
    fn record_key(&self) -> RecordKey {
        RecordKey::new(FlowStore::model_record_key(&self.model_effort.model))
    }
}
impl MemoryDefinition for StoredModelEffort {
    fn memory_version() -> MemoryVersion {
        MemoryVersion::new(2)
    }
    fn schema_hash() -> SchemaHash {
        SchemaHash::for_label(SCHEMA)
    }
}
pub(crate) trait RegistersModelEfforts {
    fn register(engine: &mut Engine) -> Result<TableReference<StoredModelEffort>, StoreError>;
}
impl RegistersModelEfforts for StoredModelEffort {
    fn register(engine: &mut Engine) -> Result<TableReference<Self>, StoreError> {
        let table = engine.register_table(TableDescriptor::new(
            TableName::new(TABLE),
            FamilyName::new(FAMILY),
            Self::schema_hash(),
        ))?;
        // Complete missing rows individually, so an interrupted initial upgrade
        // can resume without replacing any value already configured.
        for model in [
            Model::Fable,
            Model::Opus,
            Model::Sonnet,
            Model::Haiku,
            Model::Astra,
            Model::Sol,
            Model::Luna,
            Model::Terra,
        ] {
            let key = RecordKey::new(FlowStore::model_record_key(&model));
            if engine
                .match_records(QueryPlan::key(table, key))?
                .records()
                .is_empty()
            {
                let effort = model.seed_effort();
                engine.assert(Assertion::new(
                    table,
                    Self {
                        model_effort: ModelEffort { model, effort },
                    },
                ))?;
            }
        }
        Ok(table)
    }
}

/// A model owns its qualified native name, concrete choices, and initial default.
pub(crate) trait DeclaresEffortRange {
    fn declared_effort_range(&self) -> ModelEffortRange;
    fn seed_effort(&self) -> Effort;
}

/// The native launch wire carries text; only Default omits the setting.
pub(crate) trait NativeEffort {
    fn native_effort(&self) -> &'static str;
    fn check_model(&self, expected: &Model) -> Result<(), StoreError>;
}

macro_rules! declares_model_efforts {
    ($($model:ident $effort:ident $native:literal $seed:ident {
        $($choice:ident => $spelling:literal),+ $(,)?
    })+) => {
        impl DeclaresEffortRange for Model {
            fn declared_effort_range(&self) -> ModelEffortRange {
                match self {
                    $(Self::$model => ModelEffortRange {
                        model: self.clone(),
                        native: Native($native.into()),
                        effort_vector: vec![$(Effort::$model($effort::$choice)),+],
                    }),+
                }
            }

            fn seed_effort(&self) -> Effort {
                match self {
                    $(Self::$model => Effort::$model($effort::$seed)),+
                }
            }
        }

        impl NativeEffort for Effort {
            fn native_effort(&self) -> &'static str {
                match self {
                    Self::Default => "",
                    $($(Self::$model($effort::$choice) => $spelling,)+)+
                }
            }

            fn check_model(&self, expected: &Model) -> Result<(), StoreError> {
                if matches!((self, expected),
                    (Self::Default, _) $(| (Self::$model(_), Model::$model))+
                ) {
                    Ok(())
                } else {
                    Err(StoreError::EffortModelMismatch(expected.clone()))
                }
            }
        }
    };
}

// Exact IDs, not family aliases. Claude Code's model table and the pinned
// Codex 0.171.0 catalog declare these levels; they are not turn receipts.
declares_model_efforts! {
    Fable FableEffort "claude-fable-5-2" Medium {
        Low => "low", Medium => "medium", High => "high", ExtraHigh => "xhigh", Max => "max"
    }
    Opus OpusEffort "claude-opus-5-5" Medium {
        Low => "low", Medium => "medium", High => "high", ExtraHigh => "xhigh", Max => "max"
    }
    Sonnet SonnetEffort "claude-sonnet-5-5" Medium {
        Low => "low", Medium => "medium", High => "high", ExtraHigh => "xhigh", Max => "max"
    }
    Haiku HaikuEffort "claude-haiku-5-5" Medium {
        Low => "low", Medium => "medium", High => "high", ExtraHigh => "xhigh", Max => "max"
    }
    Astra AstraEffort "gpt-6.2-astra" Medium {
        Low => "low", Medium => "medium", High => "high", ExtraHigh => "xhigh", Max => "max", Ultra => "ultra"
    }
    Sol SolEffort "gpt-6.2-sol" Medium {
        Low => "low", Medium => "medium", High => "high", ExtraHigh => "xhigh", Max => "max", Ultra => "ultra"
    }
    Luna LunaEffort "gpt-6-luna" Medium {
        Low => "low", Medium => "medium", High => "high", ExtraHigh => "xhigh", Max => "max"
    }
    Terra TerraEffort "gpt-6.1-terra" Low {
        Low => "low", Medium => "medium", High => "high", ExtraHigh => "xhigh", Max => "max", Ultra => "ultra"
    }
}

pub(crate) trait ReadsEffort {
    /// The effort of the faculty's next fresh thread, on its next model.
    fn configured_effort(&self, faculty: &Faculty) -> Result<String, StoreError>;
    /// The effort a thread at `faculty` running `model` takes: the
    /// declared one where it is that model's, else that model's own.
    fn effort_of_model(&self, faculty: &Faculty, model: &Model) -> Result<String, StoreError>;
}
impl ReadsEffort for FlowStore {
    fn configured_effort(&self, faculty: &Faculty) -> Result<String, StoreError> {
        use super::faculties::ReadsFaculties;
        self.effort_of_model(faculty, &self.next_model(faculty)?)
    }

    fn effort_of_model(&self, faculty: &Faculty, model: &Model) -> Result<String, StoreError> {
        let declared = self
            .metaflow_declaration(faculty)?
            .map(|value| value.effort)
            .unwrap_or(Effort::Default);
        let effort = match declared {
            // A declared effort of the model the faculty ran before its
            // NextModel gives way to its new model's own.
            Effort::Default => None,
            effort if effort.check_model(model).is_err() => None,
            effort => Some(effort),
        };
        let effort = match effort {
            Some(effort) => effort,
            None => {
                let rows = self.engine.match_records(QueryPlan::key(
                    self.meta_configuration_tables.model_efforts,
                    RecordKey::new(Self::model_record_key(model)),
                ))?;
                match rows.records() {
                    [row] => row.model_effort.effort.clone(),
                    _ => return Err(StoreError::StateInvariant),
                }
            }
        };
        effort.check_model(model)?;
        Ok(effort.native_effort().to_owned())
    }
}
