//! Effort is stored per model and per permaflow. The first model records
//! preserve the behavior of stores written before effort was configurable.
use super::metaflow_declaration::ReadsMetaflowDeclarations;
use super::{
    ConfigurationCommit, FlowStore, MetaConfigurationTables, ReadsFlowMemory, StoreError,
    StoredMetaModelConfiguration, WritingEngine,
};
pub(crate) use crate::generated::memory::StoredModelEffort;
use meta_signal_flow::{
    AstraEffort, ConfigureModel, Effort, FableEffort, HaikuEffort, LunaEffort, ModelEffort,
    ModelEffortRange, OpusEffort, SolEffort, SonnetEffort, TerraEffort,
};
use sema_engine::{
    Assertion, EngineRecord, FamilyName, MemoryDefinition, MemoryVersion, QueryPlan, RecordKey,
    SchemaHash, TableDescriptor, TableName, TableReference,
};
use signal_flow::{Address, Model};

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
    fn register(
        engine: &mut impl super::running_tables::RegistersStoreTables,
    ) -> Result<TableReference<StoredModelEffort>, StoreError>;
}
impl RegistersModelEfforts for StoredModelEffort {
    fn register(
        engine: &mut impl super::running_tables::RegistersStoreTables,
    ) -> Result<TableReference<Self>, StoreError> {
        let table = engine.register_table(TableDescriptor::new(
            TableName::new(TABLE),
            FamilyName::new(FAMILY),
            Self::schema_hash(),
        ))?;
        let Some(engine) = engine.initialization_engine() else {
            return Ok(table);
        };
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

/// First selected effort only, not a model catalog.
trait SeedsSelectedEffort {
    fn seed_effort(&self) -> Effort;
}

/// The native launch wire carries text; only Default omits the setting.
pub(crate) trait NativeEffort {
    fn native_effort(&self) -> &'static str;
    fn check_model(&self, expected: &Model) -> Result<(), StoreError>;
}

macro_rules! declares_model_efforts {
    ($($model:ident $effort:ident $seed:ident {
        $($choice:ident => $spelling:literal),+ $(,)?
    })+) => {
        impl SeedsSelectedEffort for Model {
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

// Stable typed effort spellings, not a declaration of any native model's range.
declares_model_efforts! {
    Fable FableEffort Medium {
        Low => "low", Medium => "medium", High => "high", ExtraHigh => "xhigh", Max => "max"
    }
    Opus OpusEffort Medium {
        Low => "low", Medium => "medium", High => "high", ExtraHigh => "xhigh", Max => "max"
    }
    Sonnet SonnetEffort Medium {
        Low => "low", Medium => "medium", High => "high", ExtraHigh => "xhigh", Max => "max"
    }
    Haiku HaikuEffort Medium {
        Low => "low", Medium => "medium", High => "high", ExtraHigh => "xhigh", Max => "max"
    }
    Astra AstraEffort Medium {
        Low => "low", Medium => "medium", High => "high", ExtraHigh => "xhigh", Max => "max", Ultra => "ultra"
    }
    Sol SolEffort Medium {
        Low => "low", Medium => "medium", High => "high", ExtraHigh => "xhigh", Max => "max", Ultra => "ultra"
    }
    Luna LunaEffort Medium {
        Low => "low", Medium => "medium", High => "high", ExtraHigh => "xhigh", Max => "max"
    }
    Terra TerraEffort Low {
        Low => "low", Medium => "medium", High => "high", ExtraHigh => "xhigh", Max => "max", Ultra => "ultra"
    }
}

pub(crate) trait ReadsEffort {
    fn model_effort_range(&self, model: &Model) -> Result<ModelEffortRange, StoreError>;
    /// The effort of the faculty's next fresh thread, on its next model.
    fn configured_effort(&self, address: &Address) -> Result<String, StoreError>;
    /// The effort a thread at `address` running `model` takes: the
    /// declared one where it is that model's, else that model's own.
    fn effort_of_model(&self, address: &Address, model: &Model) -> Result<String, StoreError>;
}
impl ReadsEffort for FlowStore {
    fn model_effort_range(&self, model: &Model) -> Result<ModelEffortRange, StoreError> {
        let key = RecordKey::new(Self::model_record_key(model));
        loop {
            let configured = self.engine.match_records(QueryPlan::key(
                self.meta_configuration_tables.models,
                key.clone(),
            ))?;
            let native = match configured.records() {
                [row] => row.configure_model.native.clone(),
                [] => return Err(StoreError::ModelNotConfigured(model.clone())),
                _ => return Err(StoreError::StateInvariant),
            };
            let choices = self.engine.match_records(QueryPlan::key(
                self.meta_configuration_tables.model_effort_choices,
                key.clone(),
            ))?;
            if choices.database_marker() != configured.database_marker() {
                continue;
            }
            let [row] = choices.records() else {
                return Err(StoreError::StateInvariant);
            };
            return Ok(ModelEffortRange {
                model: model.clone(),
                native,
                effort_vector: row.choices.clone(),
            });
        }
    }

    fn configured_effort(&self, address: &Address) -> Result<String, StoreError> {
        use super::faculties::ReadsFaculties;
        self.effort_of_model(address, &self.next_model(address)?)
    }

    fn effort_of_model(&self, address: &Address, model: &Model) -> Result<String, StoreError> {
        let declared = self
            .metaflow_declaration(address)?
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

pub(super) const CHOICES_TABLE: &str = "flow_nexus_model_effort_choices";
pub(super) const CHOICES_FAMILY: &str = "flow-nexus-model-effort-choices";
pub(super) const CHOICES_SCHEMA: &str = "flow-nexus-model-effort-choices-v1";

#[derive(Clone, Debug, PartialEq, rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
pub(crate) struct StoredModelEffortChoices {
    pub(super) model: Model,
    pub(super) choices: Vec<Effort>,
}

impl EngineRecord for StoredModelEffortChoices {
    fn record_key(&self) -> RecordKey {
        RecordKey::new(FlowStore::model_record_key(&self.model))
    }
}

impl MemoryDefinition for StoredModelEffortChoices {
    fn memory_version() -> MemoryVersion {
        MemoryVersion::new(1)
    }

    fn schema_hash() -> SchemaHash {
        SchemaHash::for_label(CHOICES_SCHEMA)
    }
}

pub(super) trait RegistersModelEffortChoices {
    fn register(
        engine: &mut impl super::running_tables::RegistersStoreTables,
    ) -> Result<TableReference<StoredModelEffortChoices>, StoreError>;
}

impl RegistersModelEffortChoices for StoredModelEffortChoices {
    fn register(
        engine: &mut impl super::running_tables::RegistersStoreTables,
    ) -> Result<TableReference<Self>, StoreError> {
        let table = engine.register_table(TableDescriptor::<Self>::new(
            TableName::new(CHOICES_TABLE),
            FamilyName::new(CHOICES_FAMILY),
            Self::schema_hash(),
        ))?;
        let Some(engine) = engine.initialization_engine() else {
            return Ok(table);
        };
        let rows = engine.match_records(QueryPlan::all(table))?;
        // The seed is data built from Datom, not a fallback at readback.
        // It adds only missing choices and does not declare native models.
        let seed = rkyv::from_bytes::<Vec<ModelEffortRange>, rkyv::rancor::Error>(include_bytes!(
            concat!(env!("OUT_DIR"), "/model-effort-choices.signal")
        ))
        .map_err(|_| StoreError::StateInvariant)?;
        let mut commit = engine.begin_atomic_commit();
        let mut missing = false;
        for range in seed {
            if !rows.records().iter().any(|row| row.model == range.model) {
                missing = true;
                commit = commit.assert(
                    table,
                    Self {
                        model: range.model,
                        choices: range.effort_vector,
                    },
                );
            }
        }
        if missing {
            engine.commit_atomic(commit)?;
        }
        Ok(table)
    }
}

pub(super) trait ConfiguresModelEffortChoices {
    fn set_model_with_efforts(
        engine: &WritingEngine,
        tables: &MetaConfigurationTables,
        range: ModelEffortRange,
    ) -> Result<ConfigurationCommit, StoreError>;
}

impl ConfiguresModelEffortChoices for FlowStore {
    fn set_model_with_efforts(
        engine: &WritingEngine,
        tables: &MetaConfigurationTables,
        range: ModelEffortRange,
    ) -> Result<ConfigurationCommit, StoreError> {
        for (index, effort) in range.effort_vector.iter().enumerate() {
            effort.check_model(&range.model)?;
            if effort == &Effort::Default {
                return Err(StoreError::EffortModelMismatch(range.model));
            }
            if range.effort_vector[..index].contains(effort) {
                return Err(StoreError::DuplicateConfigurationEntry);
            }
        }
        let names = tables.models;
        let choices = tables.model_effort_choices;
        let model_row = StoredMetaModelConfiguration {
            configure_model: ConfigureModel {
                model: range.model.clone(),
                native: range.native,
            },
        };
        let choice_row = StoredModelEffortChoices {
            model: range.model,
            choices: range.effort_vector,
        };
        let mut commit = engine.begin_atomic_commit();
        let mut changed = false;
        match engine
            .match_records(QueryPlan::key(names, model_row.record_key()))?
            .records()
        {
            [] => {
                commit = commit.assert(names, model_row);
                changed = true;
            }
            [row] if row == &model_row => {}
            [_] => {
                commit = commit.mutate(names, model_row);
                changed = true;
            }
            _ => return Err(StoreError::StateInvariant),
        }
        match engine
            .match_records(QueryPlan::key(choices, choice_row.record_key()))?
            .records()
        {
            [] => {
                commit = commit.assert(choices, choice_row);
                changed = true;
            }
            [row] if row == &choice_row => {}
            [_] => {
                commit = commit.mutate(choices, choice_row);
                changed = true;
            }
            _ => return Err(StoreError::StateInvariant),
        }
        if !changed {
            return Ok(ConfigurationCommit::Unchanged);
        }
        engine.commit_atomic(commit)?;
        Ok(ConfigurationCommit::Written)
    }
}
