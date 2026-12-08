//! The launch-outcome family: its current descriptor, and its schema label
//! as 0.54.7 to 0.56.x wrote it (v10), which the recognition of a store
//! still names.

use super::{FLOW_LAUNCH_OUTCOME_TABLE_NAME, FlowStore, StoredLaunchOutcome};
use sema_engine::{FamilyName, MemoryDefinition, TableDescriptor};

/// The launch-outcome family's schema label from 0.54.7 to 0.56.x.
pub(crate) const LAUNCH_OUTCOME_SCHEMA_V10: &str = "flow-nexus-launch-outcome-v10";

/// The launch-outcome family's descriptor.
pub(crate) trait DescribesLaunchOutcomeTables {
    /// The current family.
    fn launch_outcome_descriptor() -> TableDescriptor<StoredLaunchOutcome>;
}

impl DescribesLaunchOutcomeTables for FlowStore {
    fn launch_outcome_descriptor() -> TableDescriptor<StoredLaunchOutcome> {
        TableDescriptor::<StoredLaunchOutcome>::new(
            FLOW_LAUNCH_OUTCOME_TABLE_NAME,
            FamilyName::new("flow-nexus-launch-outcome"),
            StoredLaunchOutcome::schema_hash(),
        )
        .with_predecessor::<super::feature_name_upgrade::frozen::StoredLaunchOutcomeBefore>()
        .with_predecessor::<super::refusal_shape_upgrade::frozen::StoredLaunchOutcome092>()
    }
}
