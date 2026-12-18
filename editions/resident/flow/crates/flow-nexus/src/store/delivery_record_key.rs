//! The key a store table holds a delivery's record under.

/// What a delivery id is, as the key of the store's rows about it: its
/// integer, zero padded to the width of an `i64`, so the keys sort as the
/// ids do.
pub(crate) trait KeysDeliveryRecord {
    fn record_key(&self) -> String;
}

impl KeysDeliveryRecord for flow_ethos::DeliveryId {
    fn record_key(&self) -> String {
        format!("{:020}", self.0)
    }
}

// The event writer and the exclusive lower bound of a replay must use
// exactly the same padding.
impl KeysDeliveryRecord for signal_flow::DeliveryCursor {
    fn record_key(&self) -> String {
        format!("{:020}", self.0)
    }
}

/// What a closed request's row is keyed by: the delivery it was bound to,
/// by its record key; a reminder not yet sent, which has no delivery, by
/// its request id under its own prefix. The key is only ever a key, never
/// read back into an id.
pub(crate) trait KeysClosedRequest {
    fn closed_request_key(&self, request_id: &flow_ethos::RequestId) -> String;
}

impl KeysClosedRequest for crate::generated::memory::RequestBinding {
    fn closed_request_key(&self, request_id: &flow_ethos::RequestId) -> String {
        match self {
            crate::generated::memory::RequestBinding::Delivered(delivery_id) => {
                delivery_id.record_key()
            }
            crate::generated::memory::RequestBinding::Scheduled => {
                format!("scheduled:{}", request_id.0)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::generated::memory::RequestBinding;

    #[test]
    fn a_delivery_id_keys_its_rows_by_its_padded_integer() {
        assert_eq!(
            flow_ethos::DeliveryId(7).record_key(),
            "00000000000000000007"
        );
    }

    #[test]
    fn a_closed_request_is_keyed_by_its_delivery_or_its_scheduled_request_id() {
        let request_id = flow_ethos::RequestId("ab12".into());
        assert_eq!(
            RequestBinding::Delivered(flow_ethos::DeliveryId(7)).closed_request_key(&request_id),
            "00000000000000000007"
        );
        assert_eq!(
            RequestBinding::Scheduled.closed_request_key(&request_id),
            "scheduled:ab12"
        );
    }
}
