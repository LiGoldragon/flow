pub(crate) use crate::generated::memory::StoredHandoverConfiguration;
use meta_signal_flow::{
    Duration, HandoverArchiveConfiguration, HandoverCountConfiguration,
    HandoverPoliciesConfiguration, SuccessorRecoveryText,
};
use sema_engine::TableName;
use sema_engine::{
    EngineRecord, FamilyName, MemoryDefinition, MemoryVersion, RecordKey, SchemaHash,
    TableDescriptor,
};
const HANDOVER_CONFIGURATION_TABLE_NAME: TableName =
    TableName::new("flow_nexus_meta_handover_configuration");
pub(crate) trait SeedsSuccessorRecoveryText {
    fn initial() -> Self;
}
impl SeedsSuccessorRecoveryText for SuccessorRecoveryText {
    fn initial() -> Self {
        Self("Your predecessor reached its emergency context threshold and was refreshed at rest without writing a handover. Recover what your open requests need from its transcript before you continue.".into())
    }
}
impl EngineRecord for StoredHandoverConfiguration {
    fn record_key(&self) -> RecordKey {
        RecordKey::new("handover")
    }
}
impl MemoryDefinition for StoredHandoverConfiguration {
    fn memory_version() -> MemoryVersion {
        MemoryVersion::new(3)
    }
    fn schema_hash() -> SchemaHash {
        SchemaHash::for_label("flow-nexus-handover-configuration-v3")
    }
}
/// The current family.
pub(crate) trait DescribesHandoverConfiguration {
    fn descriptor() -> TableDescriptor<StoredHandoverConfiguration>;
}
impl DescribesHandoverConfiguration for StoredHandoverConfiguration {
    fn descriptor() -> TableDescriptor<StoredHandoverConfiguration> {
        TableDescriptor::new(
            HANDOVER_CONFIGURATION_TABLE_NAME,
            FamilyName::new("flow-nexus-handover-configuration"),
            Self::schema_hash(),
        )
    }
}
pub(crate) trait DefaultsToUnconfigured {
    fn unconfigured() -> Self;
}
impl DefaultsToUnconfigured for StoredHandoverConfiguration {
    fn unconfigured() -> Self {
        StoredHandoverConfiguration {
            handover_policies_configuration: HandoverPoliciesConfiguration::Unconfigured,
            handover_archive_configuration: HandoverArchiveConfiguration::Unconfigured,
            handover_count_configuration: HandoverCountConfiguration::Unconfigured,
            duration: meta_signal_flow::Duration(60_000),
            successor_recovery_text: SuccessorRecoveryText::initial(),
        }
    }
}

pub(crate) trait ReadsHandoverConfiguration {
    fn successor_recovery_text(&self) -> Result<SuccessorRecoveryText, super::StoreError>;
    fn handover_policies(&self) -> Result<HandoverPoliciesConfiguration, super::StoreError>;
    fn handover_archive(&self) -> Result<HandoverArchiveConfiguration, super::StoreError>;
    fn handover_count(&self) -> Result<HandoverCountConfiguration, super::StoreError>;
    fn publication_deadline(&self) -> Result<Duration, super::StoreError>;
}

impl ReadsHandoverConfiguration for super::FlowStore {
    fn successor_recovery_text(&self) -> Result<SuccessorRecoveryText, super::StoreError> {
        let rows = self.engine.match_records(sema_engine::QueryPlan::key(
            self.meta_configuration_tables.handover,
            RecordKey::new("handover"),
        ))?;
        match rows.records() {
            [row] => Ok(row.successor_recovery_text.clone()),
            _ => Err(super::StoreError::StateInvariant),
        }
    }

    fn handover_policies(&self) -> Result<HandoverPoliciesConfiguration, super::StoreError> {
        use sema_engine::{QueryPlan, RecordKey};
        let rows = self
            .engine
            .match_records(QueryPlan::key(
                self.meta_configuration_tables.handover,
                RecordKey::new("handover"),
            ))?
            .records()
            .to_vec();
        Ok(rows
            .first()
            .map(|row| row.handover_policies_configuration.clone())
            .unwrap_or(HandoverPoliciesConfiguration::Unconfigured))
    }

    fn handover_archive(&self) -> Result<HandoverArchiveConfiguration, super::StoreError> {
        use sema_engine::{QueryPlan, RecordKey};
        let rows = self
            .engine
            .match_records(QueryPlan::key(
                self.meta_configuration_tables.handover,
                RecordKey::new("handover"),
            ))?
            .records()
            .to_vec();
        Ok(rows
            .first()
            .map(|row| row.handover_archive_configuration.clone())
            .unwrap_or(HandoverArchiveConfiguration::Unconfigured))
    }

    fn handover_count(&self) -> Result<HandoverCountConfiguration, super::StoreError> {
        use sema_engine::{QueryPlan, RecordKey};
        let rows = self
            .engine
            .match_records(QueryPlan::key(
                self.meta_configuration_tables.handover,
                RecordKey::new("handover"),
            ))?
            .records()
            .to_vec();
        Ok(rows
            .first()
            .map(|row| row.handover_count_configuration.clone())
            .unwrap_or(HandoverCountConfiguration::Unconfigured))
    }
    fn publication_deadline(&self) -> Result<Duration, super::StoreError> {
        use sema_engine::{QueryPlan, RecordKey};
        let rows = self
            .engine
            .match_records(QueryPlan::key(
                self.meta_configuration_tables.handover,
                RecordKey::new("handover"),
            ))?
            .records()
            .to_vec();
        Ok(rows
            .first()
            .map(|row| row.duration)
            .unwrap_or(meta_signal_flow::Duration(60_000)))
    }
}
