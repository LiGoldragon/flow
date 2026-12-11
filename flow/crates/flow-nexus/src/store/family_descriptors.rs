//! The descriptors of the families whose identity no other store module
//! declares: the registration role, the launch attempts and the launch
//! outcomes, each at the identity 0.98 gives it.

use super::{
    FLOW_LAUNCH_ATTEMPT_TABLE_NAME, FLOW_LAUNCH_OUTCOME_TABLE_NAME, FLOW_ROLE_TABLE_NAME,
    FlowStore, StoredLaunchAttempt, StoredLaunchOutcome,
};
use crate::generated::memory::StoredRole;
use sema_engine::{FamilyName, MemoryDefinition, MemoryVersion, SchemaHash, TableDescriptor};

pub(crate) const ROLE_FAMILY: &str = "flow-nexus-role";
pub(crate) const ROLE_SCHEMA: &str = "flow-nexus-role-v4";

impl MemoryDefinition for StoredRole {
    fn memory_version() -> MemoryVersion {
        MemoryVersion::new(4)
    }

    fn schema_hash() -> SchemaHash {
        SchemaHash::for_label(ROLE_SCHEMA)
    }
}

/// The role table's descriptor.
pub(crate) trait DescribesRegistrationRoleTable {
    fn registration_role_descriptor() -> TableDescriptor<StoredRole>;
}

impl DescribesRegistrationRoleTable for FlowStore {
    fn registration_role_descriptor() -> TableDescriptor<StoredRole> {
        TableDescriptor::new(
            FLOW_ROLE_TABLE_NAME,
            FamilyName::new(ROLE_FAMILY),
            StoredRole::schema_hash(),
        )
    }
}

/// The launch attempts' descriptor.
pub(crate) trait DescribesLaunchAttemptTable {
    fn descriptor() -> TableDescriptor<StoredLaunchAttempt>;
}

impl DescribesLaunchAttemptTable for StoredLaunchAttempt {
    fn descriptor() -> TableDescriptor<StoredLaunchAttempt> {
        TableDescriptor::<StoredLaunchAttempt>::new(
            FLOW_LAUNCH_ATTEMPT_TABLE_NAME,
            FamilyName::new("flow-nexus-launch-attempt"),
            StoredLaunchAttempt::schema_hash(),
        )
    }
}

/// The launch outcomes' descriptor.
pub(crate) trait DescribesLaunchOutcomeTables {
    fn launch_outcome_descriptor() -> TableDescriptor<StoredLaunchOutcome>;
}

impl DescribesLaunchOutcomeTables for FlowStore {
    fn launch_outcome_descriptor() -> TableDescriptor<StoredLaunchOutcome> {
        TableDescriptor::<StoredLaunchOutcome>::new(
            FLOW_LAUNCH_OUTCOME_TABLE_NAME,
            FamilyName::new("flow-nexus-launch-outcome"),
            StoredLaunchOutcome::schema_hash(),
        )
    }
}
