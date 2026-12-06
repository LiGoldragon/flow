//! The queue attempt's schema labels: v11 is the current one, and v10 is the
//! label 0.60.4 wrote before an attempt could be Abandoned, which the
//! recognition of a store still names.

pub(super) const TABLE: &str = "flow_nexus_queue_delivery_attempts";
pub(super) const FAMILY: &str = "flow-nexus-queue-delivery-attempt";
pub(super) const SCHEMA_V10: &str = "flow-nexus-queue-delivery-attempt-v10";
pub(super) const SCHEMA_V11: &str = "flow-nexus-queue-delivery-attempt-v11";
