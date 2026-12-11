//! Effort is configuration, stored per model and per permaflow. An effort is
//! the harness's own spelling, kept as written and judged by the harness
//! alone; the code holds no level. A Model with no effort declared starts at
//! the harness's own level.
use super::metaflow_declaration::ReadsMetaflowDeclarations;
use super::{FlowStore, ReadsFlowMemory, StoreError};
pub(crate) use crate::generated::memory::StoredModelEffort;
use meta_signal_flow::Effort;
use sema_engine::{
    Engine, EngineRecord, FamilyName, MemoryDefinition, MemoryVersion, QueryPlan, RecordKey,
    SchemaHash, TableDescriptor, TableName, TableReference,
};
use signal_flow::{Faculty, Model};

pub(crate) const TABLE: &str = "flow_nexus_model_effort";
pub(crate) const FAMILY: &str = "flow-nexus-model-effort";
pub(crate) const SCHEMA: &str = "flow-nexus-model-effort-v3";

impl EngineRecord for StoredModelEffort {
    fn record_key(&self) -> RecordKey {
        RecordKey::new(FlowStore::model_record_key(&self.model_effort.model))
    }
}
impl MemoryDefinition for StoredModelEffort {
    fn memory_version() -> MemoryVersion {
        MemoryVersion::new(3)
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
        Ok(engine.register_table(TableDescriptor::new(
            TableName::new(TABLE),
            FamilyName::new(FAMILY),
            Self::schema_hash(),
        ))?)
    }
}

/// The text a launch carries: the harness's own spelling, and nothing for
/// Default, which leaves the level to the harness.
pub(crate) trait NativeEffort {
    fn native_effort(&self) -> &str;
}

impl NativeEffort for Effort {
    fn native_effort(&self) -> &str {
        match self {
            Self::Default => "",
            Self::Native(spelling) => spelling,
        }
    }
}

pub(crate) trait ReadsEffort {
    /// The effort of the faculty's next fresh thread, on its next model.
    fn configured_effort(&self, faculty: &Faculty) -> Result<String, StoreError>;
    /// The effort a thread at `faculty` running `model` takes: its
    /// permaflow's own, else that model's, else the harness's.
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
            // Default in a permaflow is its model's own.
            Effort::Default => {
                let rows = self.engine.match_records(QueryPlan::key(
                    self.meta_configuration_tables.model_efforts,
                    RecordKey::new(Self::model_record_key(model)),
                ))?;
                match rows.records() {
                    [] => Effort::Default,
                    [row] => row.model_effort.effort.clone(),
                    _ => return Err(StoreError::StateInvariant),
                }
            }
            effort => effort,
        };
        Ok(effort.native_effort().to_owned())
    }
}
