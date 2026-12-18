//! A send observation is one committed view, not a reason to stop writers.
//! The cursor and every row it describes come from the same read transaction.
use super::{DeliveryAdmission, DeliverySnapshot, KeysDeliveryRecord, LogicalDeliveryTables};
use crate::observe_sends::SendSelection;
use sema::ReadTransaction;
use signal_flow::{DeliveryCursor, DeliveryId};
use std::collections::HashMap;
use std::ops::Bound::{Excluded, Unbounded};

pub(super) trait ReadsObservations {
    fn observe(
        &self,
        read: &ReadTransaction,
        selection: &SendSelection,
        after: Option<i64>,
    ) -> sema::Result<(DeliveryCursor, Vec<DeliverySnapshot>)>;
}

impl ReadsObservations for LogicalDeliveryTables {
    fn observe(
        &self,
        read: &ReadTransaction,
        selection: &SendSelection,
        after: Option<i64>,
    ) -> sema::Result<(DeliveryCursor, Vec<DeliverySnapshot>)> {
        let highwater = self
            .counter
            .sema_table()
            .get(read, super::COUNTER_KEY.to_owned())?
            .map_or(0, |counter| counter.next_cursor.0.saturating_sub(1));
        let current = self.current.sema_table();
        let mut snapshots = Vec::new();
        match after {
            None => {
                for (_, row) in current.iter(read)? {
                    if row.archived_cursor.0.is_some() {
                        continue;
                    }
                    let selected = match selection {
                        SendSelection::Every => true,
                        SendSelection::Sent(sender) => row.delivery_snapshot.sent_by == *sender,
                        SendSelection::Message => {
                            row.delivery_admission == DeliveryAdmission::Message
                        }
                    };
                    if selected {
                        snapshots.push(row.delivery_snapshot);
                    }
                }
                // Current rows are keyed by delivery, not by last change.
                snapshots.sort_by_key(|snapshot| snapshot.delivery_cursor);
            }
            Some(cursor) if cursor < highwater => {
                // Event keys already sort by cursor. The storage range seeks
                // to the suffix; QueryPlan::key_range scans the entire table.
                let bounds = (Excluded(DeliveryCursor(cursor).record_key()), Unbounded);
                // Only current rows record admission, even for archived
                // deliveries. Consult them only for Message, once per id.
                let mut admissions = HashMap::new();
                let mut from_message = |id: DeliveryId| -> sema::Result<bool> {
                    if let Some(&admitted) = admissions.get(&id) {
                        return Ok(admitted);
                    }
                    let admitted = current
                        .get(read, id.record_key())?
                        .is_some_and(|row| row.delivery_admission == DeliveryAdmission::Message);
                    admissions.insert(id, admitted);
                    Ok(admitted)
                };
                for (_, event) in self.events.sema_table().range(read, bounds)? {
                    let snapshot = event.delivery_snapshot;
                    let selected = match selection {
                        SendSelection::Every => true,
                        SendSelection::Sent(sender) => snapshot.sent_by == *sender,
                        SendSelection::Message => from_message(snapshot.delivery_id)?,
                    };
                    if selected {
                        snapshots.push(snapshot);
                    }
                }
            }
            Some(_) => {} // Already caught up, including unrelated wakeups.
        }
        Ok((DeliveryCursor(highwater), snapshots))
    }
}
