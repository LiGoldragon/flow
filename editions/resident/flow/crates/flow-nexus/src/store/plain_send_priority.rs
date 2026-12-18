//! The priority a plain Send is admitted at: one row, set by
//! Configure.PlainSendPriority. Its values are MiddleAbrupt and Soft alone,
//! so no configuration makes a Send an Escape; an Interrupt is always
//! HardAbrupt and is not configured here. On the first open of a store
//! without the row it is written MiddleAbrupt, the priority the code held.

use super::{
    ConfigurationCommit, EngineRecord, FamilyName, FlowStore, MemoryDefinition, MemoryVersion,
    MetaConfigurationTables, QueryPlan, ReadsFlowMemory, RecordKey, SchemaHash, StoreError,
    TableDescriptor, TableName, WritingEngine,
};
use meta_signal_flow::PlainPriority;

pub(super) const TABLE: &str = "flow_nexus_meta_plain_send_priority";
pub(super) const FAMILY: &str = "flow-nexus-meta-plain-send-priority";
pub(super) const SCHEMA: &str = "flow-nexus-meta-plain-send-priority-v1";

#[derive(Clone, Debug, PartialEq, rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
pub(crate) struct StoredPlainSendPriority {
    pub(crate) priority: PlainPriority,
}

impl EngineRecord for StoredPlainSendPriority {
    fn record_key(&self) -> RecordKey {
        RecordKey::new(FAMILY)
    }
}

impl MemoryDefinition for StoredPlainSendPriority {
    fn memory_version() -> MemoryVersion {
        MemoryVersion::new(1)
    }

    fn schema_hash() -> SchemaHash {
        SchemaHash::for_label(SCHEMA)
    }
}

pub(super) trait DescribesPlainSendPriorityTable: Sized {
    fn descriptor() -> TableDescriptor<Self>;
}

impl DescribesPlainSendPriorityTable for StoredPlainSendPriority {
    fn descriptor() -> TableDescriptor<Self> {
        TableDescriptor::new(
            TableName::new(TABLE),
            FamilyName::new(FAMILY),
            Self::schema_hash(),
        )
    }
}

pub(crate) trait ReadsPlainSendPriority {
    fn plain_send_priority(&self) -> Result<PlainPriority, StoreError>;
}

impl ReadsPlainSendPriority for FlowStore {
    fn plain_send_priority(&self) -> Result<PlainPriority, StoreError> {
        let rows = self.engine.match_records(QueryPlan::all(
            self.meta_configuration_tables.plain_send_priority,
        ))?;
        match rows.records() {
            [row] => Ok(row.priority.clone()),
            _ => Err(StoreError::StateInvariant),
        }
    }
}

pub(crate) trait SeedsPlainSendPriority {
    fn seed_plain_send_priority(&self) -> Result<ConfigurationCommit, StoreError>;
}

impl SeedsPlainSendPriority for FlowStore {
    fn seed_plain_send_priority(&self) -> Result<ConfigurationCommit, StoreError> {
        let table = self.meta_configuration_tables.plain_send_priority;
        if !self
            .engine
            .match_records(QueryPlan::all(table))?
            .records()
            .is_empty()
        {
            return Ok(ConfigurationCommit::Unchanged);
        }
        Self::configure_plain_send_priority(
            &self.engine,
            &self.meta_configuration_tables,
            PlainPriority::MiddleAbrupt,
        )
    }
}

pub(super) trait ConfiguresPlainSendPriority {
    fn configure_plain_send_priority(
        engine: &WritingEngine,
        tables: &MetaConfigurationTables,
        priority: PlainPriority,
    ) -> Result<ConfigurationCommit, StoreError>;
}

impl ConfiguresPlainSendPriority for FlowStore {
    fn configure_plain_send_priority(
        engine: &WritingEngine,
        tables: &MetaConfigurationTables,
        priority: PlainPriority,
    ) -> Result<ConfigurationCommit, StoreError> {
        Self::replace_configuration_family(
            engine,
            tables.plain_send_priority,
            vec![StoredPlainSendPriority { priority }],
        )
    }
}
