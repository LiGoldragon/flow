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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_delivery_id_keys_its_rows_by_its_padded_integer() {
        assert_eq!(
            flow_ethos::DeliveryId(7).record_key(),
            "00000000000000000007"
        );
    }
}
