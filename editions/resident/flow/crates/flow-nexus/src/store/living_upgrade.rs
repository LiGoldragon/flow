//! The identities of the families as 0.54.2 wrote them, which the
//! recognition of a store still names.

use sema_engine::SchemaHash;

/// The 0.54.2 identity of a family 0.54.3 changed, by its table.
pub(crate) trait NamesIdentityBeforeLiving {
    fn identity_before_living(table_key: &str) -> Option<(&'static str, SchemaHash)>;
}

impl NamesIdentityBeforeLiving for super::FlowStore {
    fn identity_before_living(table_key: &str) -> Option<(&'static str, SchemaHash)> {
        let (family, label) = match table_key {
            "flow_nexus_metaflows" => ("flow-nexus-metaflow", "flow-nexus-metaflow-v8"),
            "flow_nexus_address_holds" => ("flow-nexus-address-hold", "flow-nexus-address-hold-v7"),
            "flow_nexus_queue_delivery_requests" => (
                "flow-nexus-queue-delivery-request",
                "flow-nexus-queue-delivery-request-v8",
            ),
            "flow_nexus_queue_delivery_attempts" => (
                "flow-nexus-queue-delivery-attempt",
                "flow-nexus-queue-delivery-attempt-v9",
            ),
            "flow_nexus_send_calls" => ("flow-nexus-send-call", "flow-nexus-send-call-v8"),
            "flow_nexus_send_outcomes" => ("flow-nexus-send-outcome", "flow-nexus-send-outcome-v8"),
            "flow_nexus_meta_nexus_configuration" => (
                "flow-nexus-meta-nexus-configuration",
                "flow-nexus-meta-nexus-configuration-v4",
            ),
            _ => return None,
        };
        Some((family, SchemaHash::for_label(label)))
    }
}
