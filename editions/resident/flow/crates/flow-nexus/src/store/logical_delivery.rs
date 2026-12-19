//! Durable logical delivery lifecycle, distinct from individual native
//! hand-over attempts. The event table is append-only; the current table is
//! a materialized view used for sender-filtered reconnect snapshots.

use super::ManagesMetaflowState;
use super::delivery::RecordsDeliveries;
use super::delivery_record_key::KeysDeliveryRecord;
use super::handover::HoldsHandovers;
use super::handover_reminders::SchedulesHandoverReminders;
use super::metaflow::SleepsMetaflows;
use super::queue_delivery::{AccountsQueueDelivery, QueueDeliveryAttempt, RequestState};
use super::reminder::RecordsReminders;
use super::writer_version::StampsWrites as _;
use super::*;
pub(crate) use crate::generated::memory::StoredStoreIdentity;
pub(crate) use crate::generated::memory::{
    ArchivedCursor, CurrentLogicalDelivery, DeliverCall, DeliveryAdmission, LogicalDeliveryCounter,
    LogicalDeliveryEvent, LogicalDeliveryPurpose, NextCursor, RequestBinding, RequestClosure,
    RequestIdBinding, SimplifiedReplyBinding,
};
use crate::generated::memory::{LateReceipt, Read_Data};
use crate::generated::send_tool::{
    Accepted_Data, SendCall, SendOutcome as ToolSendOutcome, SendRefusal as ToolSendRefusal,
    Target, ToolCallKey,
};
use datom_codec::Datomizable;
use flow_ethos::{Delivery, Message, QueueEntry};
use protos::{Compactable, Protosizable};
use sema_engine::AtomicCommit;
use signal_flow::{
    Address, DeliveryId, DeliverySnapshot, DeliveryState, Lock, NativeReceipt, Refusal, Request,
    SendAcceptance, SendObservation, SentBy, Unknown_Data,
};

/// The existing launch settlement and the two exits of a marked pane write
/// share one atomic queue/lifecycle commit.
enum QueueOutcome<'a> {
    #[cfg(test)]
    FixtureHandOver(&'a str, DeliveryState),
    Written(&'a str, Option<DeliveryState>),
    Interrupted(Vec<QueueDeliveryAttempt>),
}

pub(crate) trait RecordsQueueWrites {
    fn queue_entry_is_writable(&self, entry: &QueueEntry) -> Result<bool, StoreError>;
    fn begin_queue_write(
        &self,
        address: &Address,
        flow_id: &str,
        entries: &[QueueEntry],
    ) -> Result<bool, StoreError>;
    fn finish_queue_write(
        &self,
        address: &Address,
        flow_id: &str,
        entries: &[QueueEntry],
        state: Option<DeliveryState>,
    ) -> Result<bool, StoreError>;
    fn recover_queue_writes(&self) -> Result<(), StoreError>;
    /// Remove only entries that never crossed a native-write boundary.
    /// The terminal sender-visible update and queue removal are atomic.
    /// False means the exact queue isn't free of unresolved custody.
    fn reject_down_queue(&self, address: &Address, flow_id: &str) -> Result<bool, StoreError>;
}

impl RecordsQueueWrites for FlowStore {
    fn queue_entry_is_writable(&self, entry: &QueueEntry) -> Result<bool, StoreError> {
        Ok(matches!(
            self.queue_request_state(&entry.delivery_id.record_key())?,
            None | Some(RequestState::Queued | RequestState::Unsent)
        ) && self
            .logical_delivery_snapshot(&entry.delivery_id)?
            .is_none_or(|snapshot| {
                matches!(
                    snapshot.delivery_state,
                    DeliveryState::Queued | DeliveryState::Retryable(_)
                )
            }))
    }

    fn begin_queue_write(
        &self,
        address: &Address,
        flow_id: &str,
        entries: &[QueueEntry],
    ) -> Result<bool, StoreError> {
        let _guard = self
            .logical_deliveries
            .write_gate
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        let Some(stored) = self.stored_metaflow(address)? else {
            return Ok(false);
        };
        use super::fresh_launch::TracksFreshLaunches;
        if self.fresh_cohort(address)?.is_some()
            || entries.is_empty()
            || stored.metaflow.state
                != flow_ethos::State::Awake(flow_ethos::FlowId(flow_id.to_owned()))
            || !stored.metaflow.queue.0.starts_with(entries)
        {
            return Ok(false);
        }
        // The same gate fences authenticated activity changing this seat.
        // A stale dry read must not overwrite an invalidation with a claim.
        let _transitions = self
            .transitions_gate
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        let mut commit = self.engine.begin_atomic_commit();
        if self.dry_available(flow_id)?
            && let Some(mut dry) = self.dry_seat(flow_id)?
        {
            use crate::request_waking::WakesSleepingPermaflow;
            let Some(first_ask) = entries
                .iter()
                .find(|entry| entry.wakes_sleeping_permaflow())
            else {
                return Ok(false);
            };
            dry.standing = DrySeatStanding::Claimed {
                delivery_id: first_ask.delivery_id,
                delivery_ids: entries.iter().map(|entry| entry.delivery_id).collect(),
            };
            commit = commit.mutate(self.logical_deliveries.dry_seats, dry);
        }
        for entry in entries {
            if !self.queue_entry_is_writable(entry)? {
                return Ok(false);
            }
        }
        // From here the text may reach the seat at any moment, so the record
        // reads Attempting until the write's outcome is observed; it never
        // reads Queued for a request that may already be placed.
        let (commit, _) = self.stage_queue_states(
            commit,
            address,
            entries,
            &DeliveryState::Attempting,
            Some(&RequestState::InFlight),
        )?;
        self.engine.commit_atomic(commit)?;
        Ok(true)
    }

    fn finish_queue_write(
        &self,
        address: &Address,
        flow_id: &str,
        entries: &[QueueEntry],
        state: Option<DeliveryState>,
    ) -> Result<bool, StoreError> {
        self.commit_queue_outcome(address, entries, QueueOutcome::Written(flow_id, state))
    }

    fn reject_down_queue(&self, address: &Address, flow_id: &str) -> Result<bool, StoreError> {
        use super::fresh_launch::TracksFreshLaunches;
        let _guard = self
            .logical_deliveries
            .write_gate
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        let Some(mut stored) = self.stored_metaflow(address)? else {
            return Ok(false);
        };
        let exact = match &stored.metaflow.state {
            flow_ethos::State::Awake(id) => id.0 == flow_id,
            flow_ethos::State::Asleep => stored
                .metaflow
                .past
                .0
                .last()
                .is_some_and(|id| id.0 == flow_id),
        };
        if !exact || self.fresh_cohort(address)?.is_some() {
            return Ok(false);
        }
        let (commit, cleared) =
            self.stage_down_queue(address, &mut stored, self.engine.begin_atomic_commit())?;
        if commit.operation_count() != 0 {
            self.engine
                .commit_atomic(commit.mutate(self.metaflows, stored))?;
            self.launch_changes.announce();
        }
        Ok(cleared)
    }

    fn recover_queue_writes(&self) -> Result<(), StoreError> {
        use super::unregistration::ParksUnregisteredSeats;

        let mut by_request = std::collections::HashMap::<_, Vec<_>>::new();
        for attempt in self.unfinished_queue_attempts()? {
            if let meta_signal_flow::QueueEvidence::Logical(entry) = &attempt.queue_evidence {
                by_request
                    .entry((attempt.address.clone(), entry.delivery_id))
                    .or_default()
                    .push(attempt);
            }
        }
        for metaflow in self.list_metaflows()? {
            // A parked queue is not recovered as a running seat. Its
            // delivery evidence remains for the next explicit binding.
            if self.parked_owner(&metaflow.address)?.is_some() {
                continue;
            }
            let current_flow_id = match &metaflow.state {
                flow_ethos::State::Awake(flow_id) => Some(flow_id.0.clone()),
                flow_ethos::State::Asleep => None,
            };
            let address = metaflow.address;
            let mut queue = metaflow.queue.0;
            // A failed read is not proof that the pane was never touched.
            // Refuse recovery rather than rearming a possible native write.
            if let Some(mut dry) = current_flow_id
                .as_deref()
                .map(|id| self.dry_seat(id))
                .transpose()?
                .flatten()
                && let DrySeatStanding::Claimed {
                    delivery_id,
                    delivery_ids: ids,
                } = dry.standing.clone()
                && self.delivery(&delivery_id.record_key())?.is_none()
                && self.pane_lease(&delivery_id.record_key())?.is_none()
                && !ids.is_empty()
                && queue
                    .iter()
                    .take(ids.len())
                    .map(|entry| &entry.delivery_id)
                    .eq(ids.iter())
                && ids.iter().try_fold(true, |valid, id| {
                    self.queue_request_state(&id.record_key())
                        .map(|state| valid && state == Some(RequestState::InFlight))
                })?
            {
                dry.standing = DrySeatStanding::Available;
                let commit = self
                    .engine
                    .begin_atomic_commit()
                    .mutate(self.logical_deliveries.dry_seats, dry);
                // Nothing reached a pane: the claimed requests queue again,
                // their records back from Attempting to Queued.
                let (commit, _) = self.stage_queue_states(
                    commit,
                    &address,
                    &queue[..ids.len()],
                    &DeliveryState::Queued,
                    Some(&RequestState::Queued),
                )?;
                self.engine.commit_atomic(commit)?;
            }
            let mut interrupted = Vec::new();
            let mut attempts = Vec::new();
            for entry in queue.drain(..) {
                let stock = by_request.remove(&(address.clone(), entry.delivery_id));
                if stock.is_some()
                    || self.queue_request_state(&entry.delivery_id.record_key())?
                        == Some(RequestState::InFlight)
                {
                    interrupted.push(entry);
                    attempts.extend(stock.into_iter().flatten());
                }
            }
            if !interrupted.is_empty()
                && !self.commit_queue_outcome(
                    &address,
                    &interrupted,
                    QueueOutcome::Interrupted(attempts),
                )?
            {
                return Err(StoreError::StateInvariant);
            }
        }
        Ok(())
    }
}

/// Adds terminal outcomes to a caller's transaction without writing the
/// metaflow itself; the caller owns that one mutation under the queue gate.
pub(super) trait StagesDownQueue {
    fn stage_down_queue(
        &self,
        address: &Address,
        stored: &mut StoredMetaflow,
        commit: AtomicCommit,
    ) -> Result<(AtomicCommit, bool), StoreError>;
}

impl StagesDownQueue for FlowStore {
    fn stage_down_queue(
        &self,
        address: &Address,
        stored: &mut StoredMetaflow,
        commit: AtomicCommit,
    ) -> Result<(AtomicCommit, bool), StoreError> {
        let unsettled = self.unsettled_deliveries(address)?;
        let mut rejected = Vec::new();
        for entry in &stored.metaflow.queue.0 {
            if self.queue_entry_is_writable(entry)?
                && !unsettled
                    .iter()
                    .any(|attempt| match &attempt.queue_evidence {
                        meta_signal_flow::QueueEvidence::Logical(held) => {
                            held.delivery_id == entry.delivery_id
                        }
                        // An old attempt without logical identity cannot safely
                        // be distinguished from a queue entry in this address.
                        _ => true,
                    })
            {
                rejected.push(entry.clone());
            }
        }
        if rejected.is_empty() {
            return Ok((commit, stored.metaflow.queue.0.is_empty()));
        }
        let ids: std::collections::HashSet<_> =
            rejected.iter().map(|entry| &entry.delivery_id).collect();
        stored
            .metaflow
            .queue
            .0
            .retain(|entry| !ids.contains(&entry.delivery_id));
        let cleared = stored.metaflow.queue.0.is_empty();
        // This is an admitted delivery's terminal outcome, not a new
        // Send's synchronous Down response. Failed.Asleep is the durable
        // delivery state projected to the sender as RecipientUnavailable.
        let (mut commit, _) = self.stage_queue_states(
            commit,
            address,
            &rejected,
            &DeliveryState::Failed(Refusal::Asleep),
            Some(&RequestState::Parked),
        )?;
        for entry in &rejected {
            if self.reminder(&entry.delivery_id.record_key())?.is_some() {
                commit = commit.retract(
                    self.reminders,
                    RecordKey::new(entry.delivery_id.record_key()),
                );
            }
        }
        Ok((commit, cleared))
    }
}

trait CommitsQueueOutcomes {
    fn commit_queue_outcome(
        &self,
        address: &Address,
        handed: &[QueueEntry],
        outcome: QueueOutcome<'_>,
    ) -> Result<bool, StoreError>;
}

impl CommitsQueueOutcomes for FlowStore {
    fn commit_queue_outcome(
        &self,
        address: &Address,
        handed: &[QueueEntry],
        outcome: QueueOutcome<'_>,
    ) -> Result<bool, StoreError> {
        let _guard = self
            .logical_deliveries
            .write_gate
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        let Some(mut stored) = self.stored_metaflow(address)? else {
            return Ok(false);
        };
        let queue = &mut stored.metaflow.queue.0;
        let (state, flow_id, request_state, attempts) = match outcome {
            #[cfg(test)]
            QueueOutcome::FixtureHandOver(flow_id, state) => {
                if stored.metaflow.state
                    != flow_ethos::State::Awake(flow_ethos::FlowId(flow_id.to_owned()))
                    || !queue.starts_with(handed)
                {
                    return Ok(false);
                }
                (state, Some(flow_id), None, Vec::new())
            }
            QueueOutcome::Written(flow_id, state) => {
                if !queue.starts_with(handed) {
                    return Ok(false);
                }
                for entry in handed {
                    if self.queue_request_state(&entry.delivery_id.record_key())?
                        != Some(RequestState::InFlight)
                    {
                        return Ok(false);
                    }
                }
                let (state, request_state) = match state {
                    Some(state) => (state, RequestState::Settled),
                    None => (DeliveryState::Queued, RequestState::Queued),
                };
                (state, Some(flow_id), Some(request_state), Vec::new())
            }
            QueueOutcome::Interrupted(attempts) => {
                if !handed.iter().all(|entry| queue.contains(entry)) {
                    return Ok(false);
                }
                (
                    DeliveryState::Uncertain,
                    None,
                    Some(RequestState::Settled),
                    attempts,
                )
            }
        };
        let mut commit = self.engine.begin_atomic_commit();
        for attempt in attempts {
            commit = self.stage_interrupted_queue_attempt(attempt, commit)?;
        }
        let (mut commit, arrived) =
            self.stage_queue_states(commit, address, handed, &state, request_state.as_ref())?;
        let _transitions = self
            .transitions_gate
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        let current_flow_id = match &stored.metaflow.state {
            flow_ethos::State::Awake(flow_id) => Some(flow_id.0.as_str()),
            flow_ethos::State::Asleep => None,
        };
        if let Some(mut dry) = current_flow_id
            .map(|id| self.dry_seat(id))
            .transpose()?
            .flatten()
            && let DrySeatStanding::Claimed {
                delivery_id,
                delivery_ids,
            } = &dry.standing
            && handed
                .iter()
                .map(|entry| &entry.delivery_id)
                .eq(delivery_ids.iter())
        {
            dry.standing = if state == DeliveryState::Queued {
                DrySeatStanding::Available
            } else {
                DrySeatStanding::Consumed(*delivery_id)
            };
            commit = commit.mutate(self.logical_deliveries.dry_seats, dry);
        }
        let receiver_is_current = flow_id.is_some_and(|id| {
            matches!(&stored.metaflow.state, flow_ethos::State::Awake(current) if current.0 == id)
        });
        if state != DeliveryState::Queued {
            let ids: std::collections::HashSet<_> =
                handed.iter().map(|entry| &entry.delivery_id).collect();
            queue.retain(|entry| !ids.contains(&entry.delivery_id));
            commit = commit.mutate(self.metaflows, stored);
        }
        commit =
            self.stage_queue_arrivals(commit, address, flow_id, receiver_is_current, arrived)?;
        self.engine.commit_atomic(commit)?;
        self.launch_changes.announce();
        Ok(true)
    }
}

/// Stages lifecycle snapshots and stock request states without committing.
pub(super) trait StagesQueueStates {
    fn stage_queue_arrivals(
        &self,
        commit: AtomicCommit,
        address: &Address,
        flow_id: Option<&str>,
        receiver_is_current: bool,
        arrived: Vec<signal_flow::RequestId>,
    ) -> Result<AtomicCommit, StoreError>;
    fn stage_queue_states(
        &self,
        commit: AtomicCommit,
        address: &Address,
        handed: &[QueueEntry],
        state: &DeliveryState,
        request_state: Option<&RequestState>,
    ) -> Result<(AtomicCommit, Vec<signal_flow::RequestId>), StoreError>;
}
impl StagesQueueStates for FlowStore {
    fn stage_queue_arrivals(
        &self,
        mut commit: AtomicCommit,
        address: &Address,
        flow_id: Option<&str>,
        receiver_is_current: bool,
        arrived: Vec<signal_flow::RequestId>,
    ) -> Result<AtomicCommit, StoreError> {
        if let Some(flow_id) = flow_id
            && !arrived.is_empty()
        {
            use crate::generated::transitions::{
                Arrival, AskedFlow, Caused, ReceiptTurn, RecordsTransitions, TransitionWrite,
            };
            let moment = crate::generated::memory::Moment(
                crate::reminding::CountsUnixSeconds::seconds_since_epoch(
                    &std::time::SystemTime::now(),
                ),
            );
            let seat = crate::generated::overriding::Seat {
                flow_id: signal_flow::FlowId(flow_id.to_owned()),
                address: address.clone(),
            };
            // An exit can win the dispatch gate while Herdr writes. The
            // receipt still belongs to its original seat, but cannot put
            // that ended seat back into an acting state.
            let receipt_turn = if !receiver_is_current
                || self.state_of(AskedFlow(seat.flow_id.clone()))?
                    == Some(meta_signal_flow::State::Asleep)
            {
                ReceiptTurn::Ended
            } else {
                ReceiptTurn::Running
            };
            let arrivals = arrived
                .into_iter()
                .map(|request_id| Arrival {
                    caused: Caused {
                        seat: seat.clone(),
                        cause: crate::generated::memory::Cause::Arrived(request_id),
                        moment,
                    },
                    receipt_turn: receipt_turn.clone(),
                })
                .collect();
            for write in self.arrivals(arrivals)? {
                commit = match write {
                    TransitionWrite::Appended(flow) => commit.mutate(self.flow_transitions, flow),
                    TransitionWrite::Opened(flow) => commit.assert(self.flow_transitions, flow),
                };
            }
        }
        Ok(commit)
    }

    fn stage_queue_states(
        &self,
        mut commit: AtomicCommit,
        address: &Address,
        handed: &[QueueEntry],
        state: &DeliveryState,
        request_state: Option<&RequestState>,
    ) -> Result<(AtomicCommit, Vec<signal_flow::RequestId>), StoreError> {
        let allocation = self.allocate_logical_cursor()?;
        let mut next_cursor = allocation.cursor;
        let mut changed = false;
        let mut seen = std::collections::HashSet::new();
        // Each request Delivered to the flow arrives there.
        let mut arrived = Vec::new();
        for entry in handed {
            if let Some(request_state) = request_state {
                commit =
                    self.stage_queue_request_state(address, entry, request_state.clone(), commit)?;
            }
            let records = self.engine.match_records(QueryPlan::key(
                self.logical_deliveries.current,
                RecordKey::new(entry.delivery_id.record_key()),
            ))?;
            let Some(current) = records.records().first() else {
                // A legacy queue entry has no logical lifecycle row. Its
                // exact prefix position is still taken by this hand-over.
                continue;
            };
            if !seen.insert(entry.delivery_id) {
                return Err(StoreError::StateInvariant);
            }
            if records.records().len() != 1 {
                return Err(StoreError::StateInvariant);
            }
            if current.delivery_snapshot.address != *address {
                return Err(StoreError::StateInvariant);
            }
            // A request whose record is already final, as a hand-over a
            // crash left unrecorded may find it, keeps that record.
            if matches!(
                current.delivery_snapshot.delivery_state,
                DeliveryState::Uncertain
                    | DeliveryState::Delivered(_)
                    | DeliveryState::Read
                    | DeliveryState::Failed(_)
                    | DeliveryState::Withdrawn
                    | DeliveryState::Archived
                    | DeliveryState::Abandoned
            ) || &current.delivery_snapshot.delivery_state == state
            {
                continue;
            }
            let mut snapshot = current.delivery_snapshot.clone();
            snapshot.delivery_cursor = signal_flow::DeliveryCursor(next_cursor);
            snapshot.delivery_state = state.clone();
            if matches!(state, DeliveryState::Delivered(_)) {
                arrived.push(snapshot.request_id.clone());
            }
            next_cursor = next_cursor
                .checked_add(1)
                .ok_or(StoreError::StateInvariant)?;
            commit = commit
                .mutate(
                    self.logical_deliveries.current,
                    CurrentLogicalDelivery {
                        delivery_snapshot: snapshot.clone(),
                        archived_cursor: crate::generated::memory::ArchivedCursor(None),
                        delivery_admission: current.delivery_admission.clone(),
                    },
                )
                .assert(
                    self.logical_deliveries.events,
                    LogicalDeliveryEvent {
                        delivery_snapshot: snapshot,
                    },
                );
            changed = true;
        }
        if changed {
            let counter = LogicalDeliveryCounter {
                next_cursor: crate::generated::memory::NextCursor(next_cursor),
            };
            commit = if allocation.existing {
                commit.mutate(self.logical_deliveries.counter, counter)
            } else {
                commit.assert(self.logical_deliveries.counter, counter)
            };
        }
        Ok((commit, arrived))
    }
}

const COUNTER_KEY: &str = "counter";
const COUNTER_TABLE_NAME: TableName = TableName::new("flow_nexus_logical_delivery_counter");
pub(super) const CURRENT_TABLE_NAME: TableName =
    TableName::new("flow_nexus_logical_delivery_current");
pub(super) const EVENT_TABLE_NAME: TableName = TableName::new("flow_nexus_logical_delivery_events");
pub(super) const CURRENT_FAMILY: &str = "flow-nexus-logical-delivery-current";
pub(super) const CURRENT_SCHEMA: &str = "flow-nexus-logical-delivery-current-v9";
pub(super) const EVENT_FAMILY: &str = "flow-nexus-logical-delivery-event";
pub(super) const EVENT_SCHEMA: &str = "flow-nexus-logical-delivery-event-v8";
pub(super) const DELIVER_CALL_FAMILY: &str = "flow-nexus-deliver-call";
pub(super) const DELIVER_CALL_SCHEMA: &str = "flow-nexus-deliver-call-v3";
const SIMPLIFIED_REPLY_TABLE_NAME: TableName =
    TableName::new("flow_nexus_simplified_reply_bindings");
pub(super) const DRY_SEAT_TABLE: &str = "flow_nexus_dry_seats";
pub(super) const DRY_SEAT_FAMILY: &str = "flow-nexus-dry-seat";
pub(super) const DRY_SEAT_SCHEMA: &str = "flow-nexus-dry-seat-v1";
const PURPOSE_TABLE_NAME: TableName = TableName::new("flow_nexus_logical_delivery_purposes");
const REQUEST_ID_TABLE_NAME: TableName = TableName::new("flow_nexus_request_ids");
pub(super) const DELIVER_CALL_TABLE_NAME: TableName = TableName::new("flow_nexus_deliver_calls");

/// The entropy boundary for request ids.  Production draws from the operating
/// system; tests can replace it with a deterministic sequence without changing
/// admission or collision handling.
pub(crate) trait DrawsRequestId: Send + Sync {
    fn draw_request_id(&self) -> Result<flow_ethos::RequestId, StoreError>;
}

pub(crate) struct SystemRequestIdDrawer;

impl DrawsRequestId for SystemRequestIdDrawer {
    fn draw_request_id(&self) -> Result<flow_ethos::RequestId, StoreError> {
        const ALPHABET: &[u8; 36] = b"0123456789abcdefghijklmnopqrstuvwxyz";
        // 252 is the greatest multiple of 36 representable by one byte.  The
        // rejection keeps every base36 character equiprobable.
        let mut id = String::with_capacity(4);
        while id.len() < 4 {
            let mut byte = [0_u8; 1];
            getrandom::fill(&mut byte).map_err(|_| StoreError::StateInvariant)?;
            if byte[0] < 252 {
                id.push(ALPHABET[(byte[0] % 36) as usize] as char);
            }
        }
        Ok(flow_ethos::RequestId(id))
    }
}
const STORE_IDENTITY_TABLE_NAME: TableName = TableName::new("flow_nexus_store_identity");
const STORE_IDENTITY_KEY: &str = "store";

impl EngineRecord for StoredStoreIdentity {
    fn record_key(&self) -> RecordKey {
        RecordKey::new(STORE_IDENTITY_KEY)
    }
}
impl MemoryDefinition for StoredStoreIdentity {
    fn memory_version() -> MemoryVersion {
        MemoryVersion::new(1)
    }
    fn schema_hash() -> SchemaHash {
        SchemaHash::for_label("flow-nexus-store-identity-v1")
    }
}

impl EngineRecord for RequestIdBinding {
    fn record_key(&self) -> RecordKey {
        RecordKey::new(self.request_id.clone().0)
    }
}
impl MemoryDefinition for RequestIdBinding {
    fn memory_version() -> MemoryVersion {
        MemoryVersion::new(1)
    }
    fn schema_hash() -> SchemaHash {
        SchemaHash::for_label("flow-nexus-request-id-v1")
    }
}

/// The logical delivery a request id is bound to: a scheduled reminder not
/// yet sent is bound to none.
pub(crate) trait NamesDelivery {
    fn delivered(&self) -> Option<&DeliveryId>;
}

impl NamesDelivery for RequestIdBinding {
    fn delivered(&self) -> Option<&DeliveryId> {
        match &self.request_binding {
            RequestBinding::Delivered(delivery_id) => Some(delivery_id),
            RequestBinding::Scheduled => None,
        }
    }
}

/// The durable binding an answer may still close. This check is pure and
/// precedes every answer mutation, so a delayed duplicate against an
/// evolved closed binding is `Unresolved` and writes nothing.
pub(crate) trait OpensAnswerBinding {
    fn open_answer_binding(self) -> Result<RequestIdBinding, Refusal>;
}

impl OpensAnswerBinding for Option<RequestIdBinding> {
    fn open_answer_binding(self) -> Result<RequestIdBinding, Refusal> {
        match self {
            Some(binding) if binding.request_closure == RequestClosure::Open => Ok(binding),
            _ => Err(Refusal::Unresolved),
        }
    }
}

pub(super) trait KeysDeliverCalls {
    fn deliver_call_record_key(&self) -> RecordKey;
}
impl KeysDeliverCalls for signal_flow::DeliverKey {
    fn deliver_call_record_key(&self) -> RecordKey {
        // The engine key is the canonical Datom projection of the typed key;
        // one codec owns its representation and both fields remain distinct.
        RecordKey::new(self.datomize(Vec::new()).protosize().compact())
    }
}
impl EngineRecord for DeliverCall {
    fn record_key(&self) -> RecordKey {
        self.deliver_key.deliver_call_record_key()
    }
}
impl MemoryDefinition for DeliverCall {
    fn memory_version() -> MemoryVersion {
        MemoryVersion::new(3)
    }
    fn schema_hash() -> SchemaHash {
        SchemaHash::for_label(DELIVER_CALL_SCHEMA)
    }
}

impl EngineRecord for LogicalDeliveryPurpose {
    fn record_key(&self) -> RecordKey {
        RecordKey::new(self.delivery_id.record_key())
    }
}

impl MemoryDefinition for LogicalDeliveryPurpose {
    fn memory_version() -> MemoryVersion {
        MemoryVersion::new(2)
    }
    fn schema_hash() -> SchemaHash {
        SchemaHash::for_label("flow-nexus-logical-delivery-purpose-v2")
    }
}

pub(crate) trait CorePresentationRoute {
    fn is_core_presentation(&self) -> bool;
}

impl CorePresentationRoute for Address {
    fn is_core_presentation(&self) -> bool {
        self.aspect == signal_flow::Aspect::Psyche
            && self.topic.0 == "core"
            && self.model == signal_flow::Model::Fable
    }
}

/// A lock that the caller has authenticated and checked for expiry while
/// holding the serial dispatch gate. The store consumes it with admission.
pub(crate) struct VerifiedDeliveryLock {
    pub(crate) lock: Lock,
    pub(crate) now: i64,
}

struct LogicalCursorAllocation {
    cursor: i64,
    existing: bool,
}

impl EngineRecord for LogicalDeliveryCounter {
    fn record_key(&self) -> RecordKey {
        RecordKey::new(COUNTER_KEY)
    }
}
impl MemoryDefinition for LogicalDeliveryCounter {
    fn memory_version() -> MemoryVersion {
        MemoryVersion::new(1)
    }
    fn schema_hash() -> SchemaHash {
        SchemaHash::for_label("flow-nexus-logical-delivery-counter-v1")
    }
}

impl EngineRecord for CurrentLogicalDelivery {
    fn record_key(&self) -> RecordKey {
        RecordKey::new(self.delivery_snapshot.delivery_id.record_key())
    }
}

impl MemoryDefinition for CurrentLogicalDelivery {
    fn memory_version() -> MemoryVersion {
        MemoryVersion::new(9)
    }
    fn schema_hash() -> SchemaHash {
        SchemaHash::for_label(CURRENT_SCHEMA)
    }
}

impl EngineRecord for LogicalDeliveryEvent {
    fn record_key(&self) -> RecordKey {
        RecordKey::new(format!("{:020}", self.delivery_snapshot.delivery_cursor.0))
    }
}

impl MemoryDefinition for LogicalDeliveryEvent {
    fn memory_version() -> MemoryVersion {
        MemoryVersion::new(8)
    }
    fn schema_hash() -> SchemaHash {
        SchemaHash::for_label(EVENT_SCHEMA)
    }
}

/// What a simplified flow's reply binding owes now.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum SimplifiedReplyStanding {
    /// No binding, or its answer already queued to its recipient.
    NoneOwed,
    /// The bound input is not yet Delivered: no native receipt anchors an
    /// answer.
    Unreceived(SimplifiedReplyBinding),
    /// The bound input is Delivered under this receipt; its answer is owed.
    Received(SimplifiedReplyBinding, NativeReceipt),
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) enum SimplifiedReplyDestination {
    Queued(Address),
    Kept,
}

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq)]
pub(crate) enum DrySeatStanding {
    Available,
    Claimed {
        delivery_id: DeliveryId,
        delivery_ids: Vec<DeliveryId>,
    },
    Consumed(DeliveryId),
    Invalidated,
}
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq)]
pub(crate) struct DrySeat {
    pub(crate) flow_id: flow_ethos::FlowId,
    pub(crate) launch_request_id: signal_flow::LaunchRequestId,
    pub(crate) native_session_id: signal_flow::NativeSessionId,
    pub(crate) standing: DrySeatStanding,
}
impl EngineRecord for DrySeat {
    fn record_key(&self) -> RecordKey {
        RecordKey::new(self.flow_id.0.clone())
    }
}
impl MemoryDefinition for DrySeat {
    fn memory_version() -> MemoryVersion {
        MemoryVersion::new(1)
    }
    fn schema_hash() -> SchemaHash {
        SchemaHash::for_label(DRY_SEAT_SCHEMA)
    }
}

impl EngineRecord for SimplifiedReplyBinding {
    fn record_key(&self) -> RecordKey {
        RecordKey::new(self.flow_id.0.clone())
    }
}

impl MemoryDefinition for SimplifiedReplyBinding {
    fn memory_version() -> MemoryVersion {
        MemoryVersion::new(2)
    }
    fn schema_hash() -> SchemaHash {
        SchemaHash::for_label("flow-nexus-simplified-reply-binding-v2")
    }
}

pub(crate) struct LogicalDeliveryTables {
    pub(crate) counter: TableReference<LogicalDeliveryCounter>,
    pub(crate) current: TableReference<CurrentLogicalDelivery>,
    pub(crate) events: TableReference<LogicalDeliveryEvent>,
    pub(crate) simplified_replies: TableReference<SimplifiedReplyBinding>,
    pub(crate) dry_seats: TableReference<DrySeat>,
    pub(crate) purposes: TableReference<LogicalDeliveryPurpose>,
    pub(crate) request_ids: TableReference<RequestIdBinding>,
    pub(crate) deliver_calls: TableReference<DeliverCall>,
    pub(crate) store_identity: TableReference<StoredStoreIdentity>,
    pub(crate) write_gate: Mutex<()>,
    pending_answers: std::sync::Arc<PendingAdmissionAnswers>,
    pending_pane_inputs: std::sync::Arc<PendingAdmissionAnswers>,
}

#[derive(Default)]
struct PendingAdmissionAnswers {
    request_ids: Mutex<std::collections::HashMap<flow_ethos::RequestId, usize>>,
}

/// One admitted call whose answer has not finished writing to its caller.
/// The hold is process-local by design: after a restart no call is still
/// being answered by the old process.
pub(crate) struct PendingAnswerHold {
    pending: std::sync::Arc<PendingAdmissionAnswers>,
    request_id: flow_ethos::RequestId,
}

impl Drop for PendingAnswerHold {
    fn drop(&mut self) {
        let mut held = self
            .pending
            .request_ids
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let Some(count) = held.get_mut(&self.request_id) else {
            return;
        };
        if *count == 1 {
            held.remove(&self.request_id);
        } else {
            *count -= 1;
        }
    }
}
pub(crate) struct LogicalDeliveryDescriptors {
    pub(crate) counter: TableDescriptor<LogicalDeliveryCounter>,
    pub(crate) current: TableDescriptor<CurrentLogicalDelivery>,
    pub(crate) events: TableDescriptor<LogicalDeliveryEvent>,
    pub(crate) simplified_replies: TableDescriptor<SimplifiedReplyBinding>,
    pub(crate) dry_seats: TableDescriptor<DrySeat>,
    pub(crate) purposes: TableDescriptor<LogicalDeliveryPurpose>,
    pub(crate) request_ids: TableDescriptor<RequestIdBinding>,
    pub(crate) deliver_calls: TableDescriptor<DeliverCall>,
    pub(crate) store_identity: TableDescriptor<StoredStoreIdentity>,
}
pub(crate) trait DeclaresLogicalDeliveryTables {
    fn descriptors() -> LogicalDeliveryDescriptors;
    fn register(
        engine: &mut impl super::running_tables::RegistersStoreTables,
        descriptors: LogicalDeliveryDescriptors,
    ) -> Result<LogicalDeliveryTables, StoreError>;
}
impl DeclaresLogicalDeliveryTables for LogicalDeliveryTables {
    fn descriptors() -> LogicalDeliveryDescriptors {
        LogicalDeliveryDescriptors {
            counter: TableDescriptor::new(
                COUNTER_TABLE_NAME,
                FamilyName::new("flow-nexus-logical-delivery-counter"),
                LogicalDeliveryCounter::schema_hash(),
            ),
            current: TableDescriptor::new(
                CURRENT_TABLE_NAME,
                FamilyName::new(CURRENT_FAMILY),
                CurrentLogicalDelivery::schema_hash(),
            )
            .with_predecessor::<super::refusal_shape_upgrade::frozen::CurrentLogicalDelivery092>(),
            events: TableDescriptor::new(
                EVENT_TABLE_NAME,
                FamilyName::new(EVENT_FAMILY),
                LogicalDeliveryEvent::schema_hash(),
            )
            .with_predecessor::<super::refusal_shape_upgrade::frozen::LogicalDeliveryEvent092>(),
            simplified_replies: TableDescriptor::new(
                SIMPLIFIED_REPLY_TABLE_NAME,
                FamilyName::new("flow-nexus-simplified-reply-binding"),
                SimplifiedReplyBinding::schema_hash(),
            ),
            dry_seats: TableDescriptor::new(
                TableName::new(DRY_SEAT_TABLE),
                FamilyName::new(DRY_SEAT_FAMILY),
                DrySeat::schema_hash(),
            ),
            purposes: TableDescriptor::new(
                PURPOSE_TABLE_NAME,
                FamilyName::new("flow-nexus-logical-delivery-purpose"),
                LogicalDeliveryPurpose::schema_hash(),
            ),
            request_ids: TableDescriptor::new(
                REQUEST_ID_TABLE_NAME,
                FamilyName::new("flow-nexus-request-id"),
                RequestIdBinding::schema_hash(),
            ),
            deliver_calls: TableDescriptor::new(
                DELIVER_CALL_TABLE_NAME,
                FamilyName::new(DELIVER_CALL_FAMILY),
                DeliverCall::schema_hash(),
            )
            .with_predecessor::<super::delivery_cursor_upgrade::DeliverCallBeforeNoCursor>()
            .with_predecessor::<super::refusal_shape_upgrade::frozen::DeliverCall092>(),
            store_identity: TableDescriptor::new(
                STORE_IDENTITY_TABLE_NAME,
                FamilyName::new("flow-nexus-store-identity"),
                StoredStoreIdentity::schema_hash(),
            ),
        }
    }
    fn register(
        engine: &mut impl super::running_tables::RegistersStoreTables,
        descriptors: LogicalDeliveryDescriptors,
    ) -> Result<LogicalDeliveryTables, StoreError> {
        Ok(LogicalDeliveryTables {
            counter: engine.register_table(descriptors.counter)?,
            current: engine.register_table(descriptors.current)?,
            events: engine.register_table(descriptors.events)?,
            simplified_replies: engine.register_table(descriptors.simplified_replies)?,
            dry_seats: engine.register_table(descriptors.dry_seats)?,
            purposes: engine.register_table(descriptors.purposes)?,
            request_ids: engine.register_table(descriptors.request_ids)?,
            deliver_calls: engine.register_table(descriptors.deliver_calls)?,
            store_identity: engine.register_table(descriptors.store_identity)?,
            write_gate: Mutex::new(()),
            pending_answers: Default::default(),
            pending_pane_inputs: Default::default(),
        })
    }
}

pub(crate) trait HoldsAdmissionAnswers {
    fn hold_admission_answer(&self, request_id: &flow_ethos::RequestId) -> PendingAnswerHold;
    fn admission_answer_is_pending(&self, request_id: &flow_ethos::RequestId) -> bool;
    fn reserve_pane_input_until_reply(
        &self,
        request_id: &flow_ethos::RequestId,
    ) -> PendingAnswerHold;
    fn pane_input_waits_for_reply(&self, request_id: &flow_ethos::RequestId) -> bool;
}

impl HoldsAdmissionAnswers for FlowStore {
    fn hold_admission_answer(&self, request_id: &flow_ethos::RequestId) -> PendingAnswerHold {
        self.logical_deliveries.pending_answers.reserve(request_id)
    }

    fn admission_answer_is_pending(&self, request_id: &flow_ethos::RequestId) -> bool {
        self.logical_deliveries.pending_answers.held(request_id)
    }

    fn reserve_pane_input_until_reply(
        &self,
        request_id: &flow_ethos::RequestId,
    ) -> PendingAnswerHold {
        self.logical_deliveries
            .pending_pane_inputs
            .reserve(request_id)
    }

    fn pane_input_waits_for_reply(&self, request_id: &flow_ethos::RequestId) -> bool {
        self.logical_deliveries.pending_pane_inputs.held(request_id)
    }
}

trait ReservesPendingAdmissions {
    fn reserve(&self, request_id: &flow_ethos::RequestId) -> PendingAnswerHold;
    fn held(&self, request_id: &flow_ethos::RequestId) -> bool;
}

impl ReservesPendingAdmissions for std::sync::Arc<PendingAdmissionAnswers> {
    fn reserve(&self, request_id: &flow_ethos::RequestId) -> PendingAnswerHold {
        *self
            .request_ids
            .lock()
            .unwrap_or_else(|error| error.into_inner())
            .entry(request_id.clone())
            .or_default() += 1;
        PendingAnswerHold {
            pending: self.clone(),
            request_id: request_id.clone(),
        }
    }

    fn held(&self, request_id: &flow_ethos::RequestId) -> bool {
        self.request_ids
            .lock()
            .unwrap_or_else(|error| error.into_inner())
            .contains_key(request_id)
    }
}

/// Mutations are assembled into the caller's AtomicCommit so metaflow queue
/// changes and lifecycle transitions have one durability boundary.
pub(crate) struct LogicalDeliveryTransition {
    pub(crate) purpose: crate::heartbeat::DeliveryPurpose,
    pub(crate) context_warning: Option<super::context_warnings::ContextWarningAdmission>,
    pub(crate) caller_only: Option<meta_signal_flow::CallerOnlyIdentity>,
    pub(crate) handover_reminder: Option<crate::store::handover_reminders::HandoverReminder>,
    pub(crate) deliver_call: Option<DeliverCallSpec>,
}

#[derive(Clone)]
pub(crate) struct DeliverCallSpec {
    pub key: signal_flow::DeliverKey,
    pub sender: Address,
    pub digest: String,
}

pub(crate) trait MintsRequestIds {
    fn mint_request_id(&self) -> Result<Result<flow_ethos::RequestId, Refusal>, StoreError>;
    fn mint_request_id_with_held_count(
        &self,
        held_count: usize,
    ) -> Result<Result<flow_ethos::RequestId, Refusal>, StoreError>;
    fn request_binding(
        &self,
        id: &flow_ethos::RequestId,
    ) -> Result<Option<RequestIdBinding>, StoreError>;
    /// Whether the retained request is answerable: a delivered Question
    /// for a Result, or a delivered Task for a Done. Binding history alone
    /// does not imply an outstanding answer obligation. A retained request
    /// of another kind refuses the answer as WrongAnswer, naming its kind;
    /// anything else unanswerable is Unresolved.
    fn answerable_by(
        &self,
        binding: &RequestIdBinding,
        task: bool,
    ) -> Result<Result<(), Refusal>, StoreError>;
    fn store_identity(&self) -> Result<signal_flow::StoreIdentity, StoreError>;
}

impl MintsRequestIds for FlowStore {
    fn store_identity(&self) -> Result<signal_flow::StoreIdentity, StoreError> {
        let rows = self.engine.match_records(QueryPlan::key(
            self.logical_deliveries.store_identity,
            RecordKey::new(STORE_IDENTITY_KEY),
        ))?;
        match rows.records() {
            [row] => Ok(row.store_identity.clone()),
            [] => {
                self.seed_store_identity()?;
                let seeded = self.engine.match_records(QueryPlan::key(
                    self.logical_deliveries.store_identity,
                    RecordKey::new(STORE_IDENTITY_KEY),
                ))?;
                match seeded.records() {
                    [row] => Ok(row.store_identity.clone()),
                    _ => Err(StoreError::StateInvariant),
                }
            }
            _ => Err(StoreError::StateInvariant),
        }
    }
    fn request_binding(
        &self,
        id: &flow_ethos::RequestId,
    ) -> Result<Option<RequestIdBinding>, StoreError> {
        let rows = self.engine.match_records(QueryPlan::key(
            self.logical_deliveries.request_ids,
            RecordKey::new(id.clone().0),
        ))?;
        Ok(rows.records().first().cloned())
    }
    fn answerable_by(
        &self,
        binding: &RequestIdBinding,
        task: bool,
    ) -> Result<Result<(), Refusal>, StoreError> {
        use signal_flow::{Refusal_WrongAnswer_Data, RequestKind};
        let Some(delivery_id) = binding.delivered() else {
            return Ok(Err(Refusal::Unresolved));
        };
        let Some(retained) = self
            .retained_logical_requests()?
            .into_iter()
            .find(|value| value.entry.delivery_id == *delivery_id)
        else {
            return Ok(Err(Refusal::Unresolved));
        };
        let request = match &retained.entry.message {
            Message::HardAbrupt(value) | Message::MiddleAbrupt(value) | Message::Soft(value) => {
                value
            }
        };
        let kind = match request {
            Request::Order(_) => RequestKind::Order,
            Request::Question(_) => RequestKind::Question,
            Request::Living(_) => RequestKind::Living,
            Request::Result(_) => RequestKind::Result,
            Request::Notice(_) => RequestKind::Notice,
            Request::Task(_) => RequestKind::Task,
            Request::Done(_) => RequestKind::Done,
            Request::Reminder(_) => RequestKind::Reminder,
        };
        let answered = if task {
            RequestKind::Task
        } else {
            RequestKind::Question
        };
        if kind != answered {
            return Ok(Err(Refusal::WrongAnswer(Refusal_WrongAnswer_Data {
                request_id: binding.request_id.clone(),
                request_kind: kind,
            })));
        }
        Ok(if self.delivered_to_be_answered(delivery_id)? {
            Ok(())
        } else {
            Err(Refusal::Unresolved)
        })
    }
    fn mint_request_id(&self) -> Result<Result<flow_ethos::RequestId, Refusal>, StoreError> {
        let held = self
            .engine
            .match_records(QueryPlan::all(self.logical_deliveries.request_ids))?;
        self.mint_request_id_with_held_count(held.records().len())
    }
    fn mint_request_id_with_held_count(
        &self,
        held_count: usize,
    ) -> Result<Result<flow_ethos::RequestId, Refusal>, StoreError> {
        const SPACE: usize = 36usize.pow(4);
        if held_count == SPACE {
            return Ok(Err(Refusal::RequestIdSpaceFull));
        }
        if held_count > SPACE {
            return Err(StoreError::StateInvariant);
        }
        let draws = self.request_id_draws()?;
        for _ in 0..draws {
            let id = self.request_id_drawer.draw_request_id()?;
            if id.0.len() != 4
                || !id
                    .0
                    .bytes()
                    .all(|byte| byte.is_ascii_digit() || byte.is_ascii_lowercase())
            {
                return Err(StoreError::StateInvariant);
            }
            let exists = self.engine.match_records(QueryPlan::key(
                self.logical_deliveries.request_ids,
                RecordKey::new(id.clone().0),
            ))?;
            if exists.records().is_empty() {
                return Ok(Ok(id));
            }
        }
        Ok(Err(Refusal::RequestIdDrawsCollided))
    }
}

/// Whether a message's request is answered at all. A Question and a Task
/// are, by a Result and a Done; every other kind (an Order, a Living, a
/// Result, a Notice, a Done, a Reminder) takes no answer and is finished
/// once it reaches its recipient. This is the one set of kinds that rule
/// names.
pub(crate) trait TakesAnswer {
    fn takes_answer(&self) -> bool;
}

impl TakesAnswer for Message {
    fn takes_answer(&self) -> bool {
        let (Message::HardAbrupt(request)
        | Message::MiddleAbrupt(request)
        | Message::Soft(request)) = self;
        match request {
            Request::Question(_) | Request::Task(_) => true,
            Request::Order(_)
            | Request::Living(_)
            | Request::Result(_)
            | Request::Notice(_)
            | Request::Done(_)
            | Request::Reminder(_) => false,
        }
    }
}

/// The requests a permaflow owes an answer. A request is open from its
/// delivery until the Result or Done that answers it, and it is the
/// permaflow's, not the flow's: a Question or Task a sender's
/// delivery reached any flow of the Address, its id still bound to it and
/// open. Every fact read is Memory's (the retained request, its delivery's
/// current state, its id's binding), so a refresh, a restart and an upgrade
/// keep it.
pub(crate) trait HoldsOpenRequests {
    /// Whether the delivery has reached its recipient as far as an answer
    /// may close it: delivered, uncertain, or carried as open after abandonment.
    fn delivered_to_be_answered(&self, id: &DeliveryId) -> Result<bool, StoreError>;
    /// The Address's open requests, oldest first, each as it was delivered,
    /// under the id it was delivered with.
    fn open_requests(&self, address: &Address) -> Result<Vec<QueueEntry>, StoreError>;
}

impl HoldsOpenRequests for FlowStore {
    fn delivered_to_be_answered(&self, id: &DeliveryId) -> Result<bool, StoreError> {
        Ok(self.logical_delivery_snapshot(id)?.is_some_and(|value| {
            matches!(
                value.delivery_state,
                DeliveryState::Delivered(_) | DeliveryState::Uncertain | DeliveryState::Abandoned
            )
        }))
    }

    fn open_requests(&self, address: &Address) -> Result<Vec<QueueEntry>, StoreError> {
        let mut open = Vec::new();
        for retained in self.retained_logical_requests()? {
            if retained.address != *address
                || !matches!(retained.entry.sent_by, SentBy::Sender(_) | SentBy::Unbound)
            {
                continue;
            }
            if !retained.entry.message.takes_answer() {
                continue;
            }
            let bound_open = self
                .request_binding(&retained.entry.request_id)?
                .is_some_and(|binding| {
                    binding.delivered() == Some(&retained.entry.delivery_id)
                        && binding.request_closure == RequestClosure::Open
                });
            if bound_open && self.delivered_to_be_answered(&retained.entry.delivery_id)? {
                open.push(retained.entry);
            }
        }
        // A delivery id is its admission cursor: its order is the order the
        // requests were sent in.
        open.sort_by_key(|entry| entry.delivery_id.0);
        Ok(open)
    }
}

/// The seat whose receipt establishes arrival.
pub(crate) enum DeliveryRecipient<'flow> {
    Current,
    Exact(&'flow flow_ethos::FlowId),
}

pub(crate) trait RecordsLogicalDeliveries {
    fn deliver_call(
        &self,
        key: &signal_flow::DeliverKey,
    ) -> Result<Option<DeliverCall>, StoreError>;
    fn acknowledge_deliver_calls(&self, keys: &[signal_flow::DeliverKey])
    -> Result<(), StoreError>;
    fn debug_delivery(
        &self,
        request_id: &flow_ethos::RequestId,
    ) -> Result<Option<meta_signal_flow::DeliveryDebugged_Data>, StoreError>;
    fn seed_store_identity(&self) -> Result<(), StoreError>;
    /// Archives the request of `request_id`, whoever asks: its delivery
    /// settled, its id and a Task's reminder retracted.
    fn archive_request(
        &self,
        request_id: &str,
    ) -> Result<Result<(), signal_flow::ArchiveRejection>, StoreError>;
    fn commit_archive_request(
        &self,
        request_id: &str,
        commit: AtomicCommit,
        ending: Option<&super::closed_request::RequestEnding>,
    ) -> Result<Result<(), signal_flow::ArchiveRejection>, StoreError>;
    #[cfg(test)]
    fn archive_request_with_injected_commit_failure(
        &self,
        request_id: &str,
    ) -> Result<Result<(), signal_flow::ArchiveRejection>, StoreError>;
    fn seed_missing_queued_deliveries(&self) -> Result<(), StoreError>;
    /// Resolves a public message against durable private evidence; answer
    /// correlation is exact typed data. The request a Send carries, as Flow holds it: a Result or Done is
    /// resolved to the request it names, which must be open, delivered and
    /// of its kind, whatever Address the Send writes; the Nexus routes it.
    fn resolve_sendable_message(
        &self,
        message: signal_flow::SendableMessage,
    ) -> Result<Result<Message, Refusal>, StoreError>;
    fn accept_tool_send(
        &self,
        key: &ToolCallKey,
        content_sha256: &str,
        sender: SentBy,
        target: &Target,
        message: Message,
        now: i64,
    ) -> Result<ToolSendOutcome, StoreError>;
    fn accept_logical_delivery(
        &self,
        address: &Address,
        sent_by: SentBy,
        delivery: Delivery,
        message: Message,
        held_lock: Option<VerifiedDeliveryLock>,
    ) -> Result<signal_flow::PrivateSendResponse, StoreError> {
        self.accept_logical_delivery_for(
            address,
            sent_by,
            delivery,
            message,
            held_lock,
            crate::heartbeat::DeliveryPurpose::Ordinary,
        )
    }
    fn accept_deliver_call(
        &self,
        address: &Address,
        sender: Address,
        delivery: Delivery,
        message: Message,
        held_lock: VerifiedDeliveryLock,
        spec: DeliverCallSpec,
    ) -> Result<signal_flow::PrivateSendResponse, StoreError>;
    fn accept_logical_delivery_for(
        &self,
        address: &Address,
        sent_by: SentBy,
        delivery: Delivery,
        message: Message,
        held_lock: Option<VerifiedDeliveryLock>,
        purpose: crate::heartbeat::DeliveryPurpose,
    ) -> Result<signal_flow::PrivateSendResponse, StoreError>;
    fn accept_handover_reminder(
        &self,
        address: &Address,
        message: Message,
        reminder: crate::store::handover_reminders::HandoverReminder,
    ) -> Result<signal_flow::PrivateSendResponse, StoreError>;
    fn accept_logical_delivery_for_with_transition(
        &self,
        address: &Address,
        sent_by: SentBy,
        delivery: Delivery,
        message: Message,
        held_lock: Option<VerifiedDeliveryLock>,
        transition: LogicalDeliveryTransition,
    ) -> Result<signal_flow::PrivateSendResponse, StoreError>;
    #[cfg(test)]
    fn transition_logical_delivery(
        &self,
        id: &DeliveryId,
        state: DeliveryState,
    ) -> Result<DeliverySnapshot, StoreError>;
    /// Moves the request to `state` in `commit`. A Delivered or Read state
    /// makes the request arrive at the flow its metaflow is Awake as, in
    /// the same commit, folded with `receipt_turn`, the turn its receipt
    /// lies in; any other state reads no receipt turn.
    fn commit_logical_transition(
        &self,
        id: &DeliveryId,
        state: DeliveryState,
        receipt_turn: crate::generated::transitions::ReceiptTurn,
        commit: AtomicCommit,
    ) -> Result<DeliverySnapshot, StoreError> {
        self.commit_logical_transition_at(
            id,
            state,
            receipt_turn,
            commit,
            DeliveryRecipient::Current,
        )
    }

    fn commit_logical_transition_at(
        &self,
        id: &DeliveryId,
        state: DeliveryState,
        receipt_turn: crate::generated::transitions::ReceiptTurn,
        commit: AtomicCommit,
        recipient: DeliveryRecipient<'_>,
    ) -> Result<DeliverySnapshot, StoreError>;
    fn logical_delivery_snapshot(
        &self,
        id: &DeliveryId,
    ) -> Result<Option<DeliverySnapshot>, StoreError>;
    /// Under one durable commit, takes `handed`, the head of the metaflow's
    /// queue one hand-over to flow `flow_id` carried, out of the queue and
    /// records `state`, the pane writer's own result, on each request it
    /// carried. A Delivered request arrives at the flow in the same commit,
    /// in a turn that runs. A request whose record is already final keeps
    /// it. False, and nothing written, when the metaflow is not Awake as
    /// the flow or its queue does not start with `handed`.
    #[cfg(test)]
    fn record_hand_over(
        &self,
        address: &Address,
        flow_id: &str,
        handed: &[QueueEntry],
        state: DeliveryState,
    ) -> Result<bool, StoreError>;
    /// The deliveries of one sender.
    fn read_logical_delivery_snapshots(
        &self,
        sender: &impl crate::sending::SendsAs,
        after_cursor: Option<i64>,
    ) -> Result<SendObservation, StoreError> {
        self.read_delivery_snapshots_of(Some(&sender.sent_by()), after_cursor)
    }
    /// The deliveries of every sender.
    fn read_every_delivery_snapshot(
        &self,
        after_cursor: Option<i64>,
    ) -> Result<SendObservation, StoreError> {
        self.read_delivery_snapshots_of(None, after_cursor)
    }
    /// The deliveries of one sender, or of every sender with None.
    fn read_delivery_snapshots_of(
        &self,
        sender: Option<&SentBy>,
        after_cursor: Option<i64>,
    ) -> Result<SendObservation, StoreError>;
    fn read_message_delivery_snapshots(
        &self,
        after_cursor: Option<i64>,
    ) -> Result<SendObservation, StoreError>;
    fn debug_snapshot(
        &self,
        address: &Address,
    ) -> Result<meta_signal_flow::DebugSnapshot, StoreError>;
    fn delivery_purposes(&self) -> Result<Vec<LogicalDeliveryPurpose>, StoreError>;
    fn dry_seat(&self, flow_id: &str) -> Result<Option<DrySeat>, StoreError>;
    fn dry_available(&self, flow_id: &str) -> Result<bool, StoreError>;
    fn dry_claims(&self, flow_id: &str, typing_idempotency_key: &str) -> Result<bool, StoreError>;
    /// Atomically revalidates a Dry batch and acquires its durable pre-effect lease.
    fn acquire_dry_lease(
        &self,
        lease: super::delivery::PaneLease,
        expected_route: &signal_flow::HerdrRoute,
    ) -> Result<bool, StoreError>;
    fn bind_simplified_reply(&self, binding: SimplifiedReplyBinding) -> Result<(), StoreError>;
    /// What the flow's reply binding owes: nothing, or an answer to an
    /// input not yet received, or one to an input received under its
    /// native receipt.
    fn simplified_reply_receipt(
        &self,
        flow_id: &str,
    ) -> Result<SimplifiedReplyStanding, StoreError>;
    fn deliver_simplified_reply(
        &self,
        flow_id: &str,
        input_delivery_id: &DeliveryId,
        native_session_id: &str,
        native_prompt_id: &str,
        body: &str,
    ) -> Result<Option<SimplifiedReplyDestination>, StoreError>;
}
impl RecordsLogicalDeliveries for FlowStore {
    fn debug_delivery(
        &self,
        request_id: &flow_ethos::RequestId,
    ) -> Result<Option<meta_signal_flow::DeliveryDebugged_Data>, StoreError> {
        use super::queue_delivery::{NativeDeliveryReceipt, QueueDeliveryPhase};
        let Some(binding) = self.request_binding(request_id)? else {
            return Ok(None);
        };
        // A scheduled reminder has no delivery to debug.
        let RequestBinding::Delivered(delivery_id) = &binding.request_binding else {
            return Err(StoreError::StateInvariant);
        };
        let Some(snapshot) = self.logical_delivery_snapshot(delivery_id)? else {
            return Err(StoreError::StateInvariant);
        };
        let attempts = self.delivery_attempts_for(delivery_id)?;
        let receipt = attempts.iter().find_map(|attempt| {
            let recorded: &NativeDeliveryReceipt = match &attempt.queue_delivery_phase {
                QueueDeliveryPhase::ReceiptRecorded(value) | QueueDeliveryPhase::Settled(value) => {
                    value
                }
                QueueDeliveryPhase::Read(Read_Data {
                    late_receipt: LateReceipt(Some(value)),
                    ..
                }) => value,
                _ => return None,
            };
            Some(NativeReceipt {
                harness_kind: attempt.harness_kind.clone(),
                native_session_id: signal_flow::NativeSessionId(attempt.thread_id.0.clone()),
                native_prompt_id: signal_flow::NativePromptId(recorded.turn_id.0.clone()),
            })
        });
        let read_by = match binding.request_closure {
            RequestClosure::Answered(answer) => Some(answer),
            RequestClosure::Open
            | RequestClosure::Kept
            | RequestClosure::Cancelled
            | RequestClosure::Closed
            | RequestClosure::Unsent => None,
        };
        Ok(Some(meta_signal_flow::DeliveryDebugged_Data {
            delivery_snapshot: snapshot,
            receipt: meta_signal_flow::Receipt(receipt),
            read_by: meta_signal_flow::ReadBy(read_by),
        }))
    }

    fn deliver_call(
        &self,
        key: &signal_flow::DeliverKey,
    ) -> Result<Option<DeliverCall>, StoreError> {
        let rows = self.engine.match_records(QueryPlan::key(
            self.logical_deliveries.deliver_calls,
            key.deliver_call_record_key(),
        ))?;
        match rows.records() {
            [] => Ok(None),
            [row] => Ok(Some(row.clone())),
            _ => Err(StoreError::StateInvariant),
        }
    }

    fn acknowledge_deliver_calls(
        &self,
        keys: &[signal_flow::DeliverKey],
    ) -> Result<(), StoreError> {
        let _guard = self
            .logical_deliveries
            .write_gate
            .lock()
            .unwrap_or_else(|error| error.into_inner());
        // Keys already acknowledged, or never held, write nothing.
        let mut commit = self.engine.begin_atomic_commit();
        let mut held = false;
        for key in keys {
            if self.deliver_call(key)?.is_some() {
                commit = commit.retract(
                    self.logical_deliveries.deliver_calls,
                    key.deliver_call_record_key(),
                );
                held = true;
            }
        }
        if held {
            self.engine.commit_atomic(commit)?;
        }
        Ok(())
    }

    fn accept_deliver_call(
        &self,
        address: &Address,
        sender: Address,
        delivery: Delivery,
        message: Message,
        held_lock: VerifiedDeliveryLock,
        spec: DeliverCallSpec,
    ) -> Result<signal_flow::PrivateSendResponse, StoreError> {
        self.accept_logical_delivery_for_with_transition(
            address,
            SentBy::Sender(sender),
            delivery,
            message,
            Some(held_lock),
            LogicalDeliveryTransition {
                purpose: crate::heartbeat::DeliveryPurpose::Ordinary,
                handover_reminder: None,
                deliver_call: Some(spec),
                context_warning: None,
                caller_only: None,
            },
        )
    }
    fn archive_request(
        &self,
        request_id: &str,
    ) -> Result<Result<(), signal_flow::ArchiveRejection>, StoreError> {
        self.commit_archive_request(request_id, self.engine.begin_atomic_commit(), None)
    }

    fn commit_archive_request(
        &self,
        request_id: &str,
        commit: AtomicCommit,
        ending: Option<&super::closed_request::RequestEnding>,
    ) -> Result<Result<(), signal_flow::ArchiveRejection>, StoreError> {
        use signal_flow::{ArchiveHold, ArchiveRejection};
        let _guard = self
            .logical_deliveries
            .write_gate
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        let Some(binding) = self.request_binding(&flow_ethos::RequestId(request_id.to_owned()))?
        else {
            return Ok(Err(ArchiveRejection::UnknownRequest));
        };
        // A scheduled reminder has no delivery to retain: no request in the
        // archive path is bound to one.
        let RequestBinding::Delivered(delivery_id) = binding.request_binding.clone() else {
            return Err(StoreError::StateInvariant);
        };
        let Some(retained) = self
            .retained_logical_requests()?
            .into_iter()
            .find(|value| value.entry.delivery_id == delivery_id)
        else {
            return Err(StoreError::StateInvariant);
        };
        if self.admission_answer_is_pending(&binding.request_id) {
            return Ok(Err(ArchiveRejection::NotYet(ArchiveHold::AdmissionPending)));
        }
        let queue_state = self.queue_request_state(&delivery_id.record_key())?;
        use super::fresh_launch::TracksFreshLaunches;
        if queue_state == Some(RequestState::InFlight)
            || self
                .fresh_cohort(&retained.address)?
                .is_some_and(|claim| claim.delivery_id_vector.contains(&delivery_id))
        {
            return Ok(Err(ArchiveRejection::NotYet(
                ArchiveHold::AttemptUnfinished,
            )));
        }
        use super::queue_delivery::EndsQueueDeliveryPhase;
        let unfinished: Vec<_> = self
            .delivery_attempts_for(&delivery_id)?
            .into_iter()
            .filter(|attempt| !attempt.queue_delivery_phase.is_finished())
            .collect();
        if !unfinished.is_empty() && ending.is_none() && queue_state != Some(RequestState::Settled)
        {
            return Ok(Err(ArchiveRejection::NotYet(
                ArchiveHold::AttemptUnfinished,
            )));
        }
        let replies = self
            .engine
            .match_records(QueryPlan::all(self.logical_deliveries.simplified_replies))?;
        if replies
            .records()
            .iter()
            .any(|reply| !reply.completed.0 && reply.input_delivery_id.0 == delivery_id)
        {
            return Ok(Err(ArchiveRejection::NotYet(
                ArchiveHold::SimplifiedReplyOpen,
            )));
        }
        let mut request_named = false;
        for held in self.retained_logical_requests()? {
            if held.entry.delivery_id == delivery_id {
                continue;
            }
            let names = match &held.entry.message {
                Message::HardAbrupt(request)
                | Message::MiddleAbrupt(request)
                | Message::Soft(request) => match request {
                    Request::Result(flow_ethos::ResultPayload::Answered(answer)) => {
                        answer.request_id.0 == request_id
                    }
                    Request::Done(flow_ethos::DonePayload::Answered(answer)) => {
                        answer.request_id.0 == request_id
                    }
                    Request::Reminder(reminder) => reminder.request_id.0 == request_id,
                    _ => false,
                },
            };
            if names
                && self
                    .logical_delivery_snapshot(&held.entry.delivery_id)?
                    .is_some_and(|snapshot| {
                        !matches!(
                            snapshot.delivery_state,
                            DeliveryState::Delivered(_)
                                | DeliveryState::Read
                                | DeliveryState::Failed(_)
                                | DeliveryState::Withdrawn
                                | DeliveryState::Abandoned
                                | DeliveryState::Archived
                        )
                    })
            {
                request_named = true;
                break;
            }
        }
        if request_named {
            return Ok(Err(ArchiveRejection::NotYet(
                ArchiveHold::AnswerUndelivered,
            )));
        }
        let deliver_calls = self
            .engine
            .match_records(QueryPlan::all(self.logical_deliveries.deliver_calls))?;
        if deliver_calls
            .records()
            .iter()
            .any(|call| call.send_acceptance.delivery_id == delivery_id)
        {
            return Ok(Err(ArchiveRejection::NotYet(
                ArchiveHold::DirectSendInFlight,
            )));
        }
        let rows = self.engine.match_records(QueryPlan::key(
            self.logical_deliveries.current,
            RecordKey::new(delivery_id.record_key()),
        ))?;
        let [current] = rows.records() else {
            return Err(StoreError::StateInvariant);
        };
        if current.archived_cursor.0.is_some() {
            return Err(StoreError::StateInvariant);
        }
        let (commit, terminal) = match ending {
            Some(_) => {
                use crate::reminding::CountsUnixSeconds;
                use meta_signal_flow::{
                    AbandonmentCause, AbandonmentRecord, QueueResolutionReason, UnixSeconds,
                };
                let abandoned = AbandonmentRecord {
                    abandonment_cause: AbandonmentCause::RequestEnded(binding.request_id.clone()),
                    queue_resolution_reason: QueueResolutionReason("The request ended.".into()),
                    unix_seconds: UnixSeconds(std::time::SystemTime::now().seconds_since_epoch()),
                };
                self.stage_request_end(&retained, unfinished, abandoned, commit)?
            }
            None => (commit, None),
        };
        // A request handed over Uncertain holds no attempt and no queue
        // entry: ending it abandons it.
        let terminal = match (&terminal, &current.delivery_snapshot.delivery_state) {
            (None, DeliveryState::Uncertain) if ending.is_some() => Some(DeliveryState::Abandoned),
            _ => terminal,
        };
        if !matches!(
            current.delivery_snapshot.delivery_state,
            DeliveryState::Delivered(_)
                | DeliveryState::Read
                | DeliveryState::Failed(_)
                | DeliveryState::Withdrawn
                | DeliveryState::Abandoned
        ) && terminal.is_none()
        {
            return Ok(Err(ArchiveRejection::NotYet(ArchiveHold::DeliveryNotEnded)));
        }
        let allocation = self.allocate_logical_cursor()?;
        let mut cursor = allocation.cursor;
        let is_task = matches!(
            &retained.entry.message,
            Message::HardAbrupt(Request::Task(_))
                | Message::MiddleAbrupt(Request::Task(_))
                | Message::Soft(Request::Task(_))
        );
        let task_reminder = if is_task {
            let reminders = self.engine.match_records(QueryPlan::key(
                self.reminders,
                RecordKey::new(delivery_id.record_key()),
            ))?;
            match reminders.records() {
                [] => false,
                [_] => true,
                _ => return Err(StoreError::StateInvariant),
            }
        } else {
            false
        };
        let mut archived = current.clone();
        let commit = if let Some(terminal) = terminal {
            archived.delivery_snapshot.delivery_state = terminal;
            archived.delivery_snapshot.delivery_cursor = signal_flow::DeliveryCursor(cursor);
            cursor = cursor.checked_add(1).ok_or(StoreError::StateInvariant)?;
            commit.assert(
                self.logical_deliveries.events,
                LogicalDeliveryEvent {
                    delivery_snapshot: archived.delivery_snapshot.clone(),
                },
            )
        } else {
            commit
        };
        archived.archived_cursor = ArchivedCursor(Some(signal_flow::DeliveryCursor(cursor)));
        let mut event = archived.delivery_snapshot.clone();
        event.delivery_cursor = signal_flow::DeliveryCursor(cursor);
        event.delivery_state = DeliveryState::Archived;
        let next_counter = LogicalDeliveryCounter {
            next_cursor: crate::generated::memory::NextCursor(
                cursor.checked_add(1).ok_or(StoreError::StateInvariant)?,
            ),
        };
        let commit = commit
            .mutate(self.logical_deliveries.current, archived)
            .assert(
                self.logical_deliveries.events,
                LogicalDeliveryEvent {
                    delivery_snapshot: event,
                },
            )
            .retract(
                self.logical_deliveries.request_ids,
                RecordKey::new(request_id.to_owned()),
            );
        let commit = if allocation.existing {
            commit.mutate(self.logical_deliveries.counter, next_counter)
        } else {
            commit.assert(self.logical_deliveries.counter, next_counter)
        };
        let commit = if task_reminder {
            commit.retract(self.reminders, RecordKey::new(delivery_id.record_key()))
        } else {
            commit
        };
        self.engine.commit_atomic(commit)?;
        self.launch_changes.announce();
        Ok(Ok(()))
    }

    #[cfg(test)]
    fn archive_request_with_injected_commit_failure(
        &self,
        request_id: &str,
    ) -> Result<Result<(), signal_flow::ArchiveRejection>, StoreError> {
        let failing = self.engine.begin_atomic_commit().retract(
            self.logical_deliveries.current,
            RecordKey::new("missing-archive-row"),
        );
        self.commit_archive_request(request_id, failing, None)
    }

    fn seed_store_identity(&self) -> Result<(), StoreError> {
        let rows = self.engine.match_records(QueryPlan::key(
            self.logical_deliveries.store_identity,
            RecordKey::new(STORE_IDENTITY_KEY),
        ))?;
        if !rows.records().is_empty() {
            return Ok(());
        }
        let mut store_identity = String::with_capacity(16);
        for _ in 0..4 {
            store_identity.push_str(&self.request_id_drawer.draw_request_id()?.0);
        }
        self.engine.assert(Assertion::new(
            self.logical_deliveries.store_identity,
            StoredStoreIdentity {
                store_identity: signal_flow::StoreIdentity(store_identity),
            },
        ))?;
        Ok(())
    }
    fn delivery_purposes(&self) -> Result<Vec<LogicalDeliveryPurpose>, StoreError> {
        Ok(self
            .engine
            .match_records(QueryPlan::all(self.logical_deliveries.purposes))?
            .records()
            .to_vec())
    }
    fn debug_snapshot(
        &self,
        address: &Address,
    ) -> Result<meta_signal_flow::DebugSnapshot, StoreError> {
        let mut flow_id_vector = Vec::new();
        if let Some(metaflow) = self.metaflow(address)? {
            flow_id_vector.extend(metaflow.past.0);
            if let flow_ethos::State::Awake(flow_id) = metaflow.state {
                flow_id_vector.push(flow_id);
            }
        }
        let current = self
            .engine
            .match_records(QueryPlan::all(self.logical_deliveries.current))?;
        let delivery_id_vector = current
            .records()
            .iter()
            .filter(|row| row.delivery_snapshot.address == *address)
            .map(|row| row.delivery_snapshot.delivery_id)
            .collect();
        Ok(meta_signal_flow::DebugSnapshot {
            address: address.clone(),
            flow_id_vector,
            delivery_id_vector,
        })
    }
    #[cfg(test)]
    fn record_hand_over(
        &self,
        address: &Address,
        flow_id: &str,
        handed: &[QueueEntry],
        state: DeliveryState,
    ) -> Result<bool, StoreError> {
        self.commit_queue_outcome(
            address,
            handed,
            QueueOutcome::FixtureHandOver(flow_id, state),
        )
    }
    fn dry_seat(&self, flow_id: &str) -> Result<Option<DrySeat>, StoreError> {
        let rows = self.engine.match_records(QueryPlan::key(
            self.logical_deliveries.dry_seats,
            RecordKey::new(flow_id.to_owned()),
        ))?;
        match rows.records() {
            [] => Ok(None),
            [row] => Ok(Some(row.clone())),
            _ => Err(StoreError::StateInvariant),
        }
    }
    fn dry_available(&self, flow_id: &str) -> Result<bool, StoreError> {
        use super::current_seat::SeatDecision;
        let Some(dry) = self.dry_seat(flow_id)? else {
            return Ok(false);
        };
        let Some(node) = self.flow_node(flow_id)? else {
            return Ok(false);
        };
        let bound = self.launch_requests_bound_to(flow_id)?;
        let identity =
            node.flow_lifecycle == signal_flow::FlowLifecycle::Active
                && node.session_id.0 == dry.native_session_id.0
                && matches!(self.seat_decision(flow_id), Ok(SeatDecision::NoRecord))
                && matches!(
                    super::metaflow::SleepsMetaflows::metaflow_awake_as(self, flow_id),
                    Ok(Some(_))
                )
                && bound == vec![dry.launch_request_id.0.clone()]
                && self
                    .launch_attempt(&dry.launch_request_id.0)?
                    .is_some_and(|attempt| {
                        attempt.launch_request_id == dry.launch_request_id
                            && attempt.native_launch_binding_option.as_ref().is_some_and(
                                |binding| {
                                    binding.flow_id.0 == flow_id
                                        && binding.native_session_id == dry.native_session_id
                                },
                            )
                            && attempt
                                .native_launch_intent_option
                                .as_ref()
                                .is_some_and(|intent| intent.prompt_sha256_vector.is_empty())
                            && attempt.prompt_delivery_intent_option.as_ref().is_some_and(
                                |intent| {
                                    intent.prompt_sha256_vector.is_empty()
                                        && intent.parts_submitted == signal_flow::PartsSubmitted(0)
                                },
                            )
                    });
        Ok(identity && dry.standing == DrySeatStanding::Available)
    }
    fn dry_claims(&self, flow_id: &str, typing_idempotency_key: &str) -> Result<bool, StoreError> {
        let Some(dry) = self.dry_seat(flow_id)? else {
            return Ok(false);
        };
        let claimed = matches!(&dry.standing,
        DrySeatStanding::Claimed { delivery_id: id, delivery_ids }
            if id.record_key() == typing_idempotency_key
                && !delivery_ids.is_empty()
                && delivery_ids.iter().all(|logical_id| {
                    self.queue_request_state(&logical_id.record_key()).ok()
                        == Some(Some(RequestState::InFlight))
                }));
        if !claimed {
            return Ok(false);
        }
        use super::current_seat::SeatDecision;
        let Some(node) = self.flow_node(flow_id)? else {
            return Ok(false);
        };
        Ok(node.flow_lifecycle == signal_flow::FlowLifecycle::Active
            && node.session_id.0 == dry.native_session_id.0
            && matches!(self.seat_decision(flow_id), Ok(SeatDecision::NoRecord))
            && self.launch_requests_bound_to(flow_id)? == vec![dry.launch_request_id.0.clone()]
            && matches!(
                super::metaflow::SleepsMetaflows::metaflow_awake_as(self, flow_id),
                Ok(Some(_))
            ))
    }

    fn acquire_dry_lease(
        &self,
        lease: super::delivery::PaneLease,
        expected_route: &signal_flow::HerdrRoute,
    ) -> Result<bool, StoreError> {
        let _state = self
            .transitions_gate
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        if lease.lease_step != super::delivery::LeaseStep::Acquired
            || !self.dry_claims(&lease.flow_id.0, &lease.typing_idempotency_key.0)?
            || self.pane_lease(&lease.typing_idempotency_key.0)?.is_some()
            || self.delivery(&lease.typing_idempotency_key.0)?.is_some()
        {
            return Ok(false);
        }
        let Some(node) = self.flow_node(&lease.flow_id.0)? else {
            return Ok(false);
        };
        let signal_flow::HerdrRouteSelection::Available(route) = node.herdr_route_selection else {
            return Ok(false);
        };
        if route != *expected_route || route.herdr_pane_id != lease.herdr_pane_id {
            return Ok(false);
        }
        self.engine
            .assert(Assertion::new(self.delivery_tables.pane_leases, lease))?;
        Ok(true)
    }

    fn bind_simplified_reply(&self, binding: SimplifiedReplyBinding) -> Result<(), StoreError> {
        let _guard = self
            .logical_deliveries
            .write_gate
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        let key = RecordKey::new(binding.flow_id.0.clone());
        let existing = self.engine.match_records(QueryPlan::key(
            self.logical_deliveries.simplified_replies,
            key.clone(),
        ))?;
        if let [record] = existing.records() {
            if record == &binding {
                return Ok(());
            }
            if record.completed.0 {
                let commit = self
                    .engine
                    .begin_atomic_commit()
                    .mutate(self.logical_deliveries.simplified_replies, binding);
                self.engine.commit_atomic(commit)?;
                return Ok(());
            }
            return Err(StoreError::StateInvariant);
        }
        self.engine.assert(Assertion::new(
            self.logical_deliveries.simplified_replies,
            binding,
        ))?;
        Ok(())
    }

    fn simplified_reply_receipt(
        &self,
        flow_id: &str,
    ) -> Result<SimplifiedReplyStanding, StoreError> {
        let binding = self.engine.match_records(QueryPlan::key(
            self.logical_deliveries.simplified_replies,
            RecordKey::new(flow_id.to_owned()),
        ))?;
        let Some(binding) = binding.records().first().cloned() else {
            return Ok(SimplifiedReplyStanding::NoneOwed);
        };
        if binding.completed.0 {
            return Ok(SimplifiedReplyStanding::NoneOwed);
        }
        let input = self.engine.match_records(QueryPlan::key(
            self.logical_deliveries.current,
            RecordKey::new(binding.input_delivery_id.0.record_key()),
        ))?;
        let receipt = input.records().first().and_then(|record| {
            match &record.delivery_snapshot.delivery_state {
                DeliveryState::Delivered(receipt) => Some(receipt.clone()),
                _ => None,
            }
        });
        Ok(match receipt {
            Some(receipt) => SimplifiedReplyStanding::Received(binding, receipt),
            None => SimplifiedReplyStanding::Unreceived(binding),
        })
    }

    fn deliver_simplified_reply(
        &self,
        flow_id: &str,
        input_delivery_id: &DeliveryId,
        native_session_id: &str,
        native_prompt_id: &str,
        body: &str,
    ) -> Result<Option<SimplifiedReplyDestination>, StoreError> {
        let _guard = self
            .logical_deliveries
            .write_gate
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        let key = RecordKey::new(flow_id.to_owned());
        let binding = self.engine.match_records(QueryPlan::key(
            self.logical_deliveries.simplified_replies,
            key.clone(),
        ))?;
        let Some(mut binding) = binding.records().first().cloned() else {
            return Ok(None);
        };
        if binding.completed.0
            || binding.input_delivery_id.0 != *input_delivery_id
            || body.is_empty()
        {
            return Ok(None);
        }
        let input = self.engine.match_records(QueryPlan::key(
            self.logical_deliveries.current,
            RecordKey::new(binding.input_delivery_id.0.record_key()),
        ))?;
        let Some(snapshot) = input
            .records()
            .first()
            .map(|record| &record.delivery_snapshot)
        else {
            return Ok(None);
        };
        if !matches!(
            &snapshot.delivery_state,
            DeliveryState::Delivered(receipt)
                if receipt.native_session_id.0 == native_session_id
                    && receipt.native_prompt_id.0 == native_prompt_id
        ) {
            return Ok(None);
        }
        use super::caller_only::RecognizesCallerOnly;
        if self.pull_only_return(&snapshot.request_id)?.is_some() {
            use super::kept_answer::{RoutesAnswers, StagesKeptAnswers};
            let request = self
                .request_binding(&snapshot.request_id)?
                .ok_or(StoreError::StateInvariant)?;
            if request.delivered() != Some(input_delivery_id) {
                return Err(StoreError::StateInvariant);
            }
            let retained = self
                .retained_logical_requests()?
                .into_iter()
                .find(|retained| retained.entry.delivery_id == *input_delivery_id)
                .ok_or(StoreError::StateInvariant)?;
            let original = match retained.entry.message {
                Message::HardAbrupt(request)
                | Message::MiddleAbrupt(request)
                | Message::Soft(request) => request,
            };
            let answer = Message::Soft(match original {
                Request::Task(_) => Request::Done(flow_ethos::DonePayload::Answered(
                    flow_ethos::DonePayload_Answered_Data {
                        request_id: snapshot.request_id.clone(),
                        delivery_id: *input_delivery_id,
                        string: body.to_owned(),
                    },
                )),
                _ => Request::Result(flow_ethos::ResultPayload::Answered(
                    flow_ethos::ResultPayload_Answered_Data {
                        request_id: snapshot.request_id.clone(),
                        delivery_id: *input_delivery_id,
                        string: body.to_owned(),
                    },
                )),
            });
            let answerer = SentBy::Sender(binding.source.0.clone());
            binding.completed = crate::generated::memory::Completed(true);
            let commit = self
                .engine
                .begin_atomic_commit()
                .mutate(self.logical_deliveries.simplified_replies, binding);
            let commit = match request.request_closure {
                RequestClosure::Open => {
                    self.stage_kept_answer(commit, request, &answerer, &answer)?
                }
                _ => commit,
            };
            self.engine.commit_atomic(commit)?;
            self.launch_changes.announce();
            return Ok(self
                .kept_answer(&snapshot.request_id)?
                .map(|_| SimplifiedReplyDestination::Kept));
        }
        let core_presentation = binding.source.0.is_core_presentation();
        let destination = if core_presentation {
            Address {
                aspect: signal_flow::Aspect::Psyche,
                topic: signal_flow::Topic("book".into()),
                model: signal_flow::Model::Sonnet,
            }
        } else {
            binding.recipient.0.clone()
        };
        let Some(mut target) = self.stored_metaflow(&destination)? else {
            return Ok(None);
        };
        let allocation = self.allocate_logical_cursor()?;
        let cursor = allocation.cursor;
        let request_id = self
            .mint_request_id()?
            .map_err(|_| StoreError::StateInvariant)?;
        let id = DeliveryId(cursor);
        let source = binding.source.0.clone();
        target.metaflow.queue.0.push(QueueEntry {
            delivery_id: id,
            request_id: request_id.clone(),
            sent_by: SentBy::Sender(source.clone()),
            delivery: flow_ethos::Delivery::Wake,
            message: Message::Soft(if core_presentation {
                Request::Order(body.to_owned())
            } else {
                Request::Result(flow_ethos::ResultPayload::Historical(body.to_owned()))
            }),
        });
        let snapshot = DeliverySnapshot {
            delivery_cursor: signal_flow::DeliveryCursor(cursor),
            delivery_id: id,
            request_id: request_id.clone(),
            sent_by: SentBy::Sender(source),
            address: destination.clone(),
            delivery_state: DeliveryState::Queued,
        };
        binding.completed = crate::generated::memory::Completed(true);
        let mut commit = self
            .engine
            .begin_atomic_commit()
            .mutate(self.metaflows, target);
        let next_cursor = cursor.checked_add(1).ok_or(StoreError::StateInvariant)?;
        let counter = LogicalDeliveryCounter {
            next_cursor: crate::generated::memory::NextCursor(next_cursor),
        };
        commit = if allocation.existing {
            commit.mutate(self.logical_deliveries.counter, counter)
        } else {
            commit.assert(self.logical_deliveries.counter, counter)
        };
        self.engine.commit_atomic(
            commit
                .mutate(self.logical_deliveries.simplified_replies, binding)
                .assert(
                    self.logical_deliveries.current,
                    CurrentLogicalDelivery {
                        delivery_snapshot: snapshot.clone(),
                        archived_cursor: crate::generated::memory::ArchivedCursor(None),
                        delivery_admission: DeliveryAdmission::Ordinary,
                    },
                )
                .assert(
                    self.logical_deliveries.events,
                    LogicalDeliveryEvent {
                        delivery_snapshot: snapshot.clone(),
                    },
                )
                .assert(
                    self.logical_deliveries.request_ids,
                    RequestIdBinding {
                        request_id,
                        request_binding: RequestBinding::Delivered(snapshot.delivery_id),
                        request_closure: RequestClosure::Open,
                    },
                ),
        )?;
        self.launch_changes.announce();
        Ok(Some(SimplifiedReplyDestination::Queued(destination)))
    }

    fn accept_tool_send(
        &self,
        key: &ToolCallKey,
        content_sha256: &str,
        sender: SentBy,
        target: &Target,
        message: Message,
        now: i64,
    ) -> Result<ToolSendOutcome, StoreError> {
        use crate::store::send_call::KeysToolCall;
        let _guard = self
            .logical_deliveries
            .write_gate
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        let call_key = RecordKey::new(key.record_key_text());
        let prior = self
            .engine
            .match_records(QueryPlan::key(self.send_calls, call_key))?;
        match prior.records() {
            [record] if record.content_sha256.0 == content_sha256 => {
                if let ToolSendOutcome::Accepted(accepted) = &record.send_outcome {
                    let logical_id = &accepted.send_acceptance.delivery_id;
                    let binding = self.request_binding(&accepted.send_acceptance.request_id)?;
                    if binding
                        .as_ref()
                        .is_some_and(|binding| binding.delivered() == Some(logical_id))
                    {
                        return Ok(record.send_outcome.clone());
                    }
                    let current = self.engine.match_records(QueryPlan::key(
                        self.logical_deliveries.current,
                        RecordKey::new(logical_id.record_key()),
                    ))?;
                    let [current] = current.records() else {
                        return Err(StoreError::StateInvariant);
                    };
                    if current.archived_cursor.0.is_none() {
                        return Err(StoreError::StateInvariant);
                    }
                    return Ok(ToolSendOutcome::Archived(
                        crate::generated::send_tool::Archived_Data {
                            sent_by: accepted.sent_by.clone(),
                            target: accepted.target.clone(),
                        },
                    ));
                }
                return Ok(record.send_outcome.clone());
            }
            [_] => return Ok(ToolSendOutcome::Refused(ToolSendRefusal::KeyReused)),
            [] => {}
            _ => return Err(StoreError::StateInvariant),
        }
        let record = |send_outcome| SendCall {
            tool_call_key: key.clone(),
            content_sha256: crate::generated::send_tool::ContentSha256(content_sha256.to_owned()),
            send_outcome,
        };
        let Some(mut stored) = self.stored_metaflow(&target.0)? else {
            let outcome =
                ToolSendOutcome::Refused(ToolSendRefusal::UnknownRecipient(target.clone()));
            self.engine
                .assert(Assertion::new(self.send_calls, record(outcome.clone())))?;
            return Ok(outcome);
        };
        if self
            .stored_metaflow_lock(&target.0)?
            .is_some_and(|held| held.lock.until > flow_ethos::generated::library::Until(now))
        {
            let outcome = ToolSendOutcome::Refused(ToolSendRefusal::Held);
            self.engine
                .assert(Assertion::new(self.send_calls, record(outcome.clone())))?;
            return Ok(outcome);
        }
        let request = match &message {
            Message::HardAbrupt(request)
            | Message::MiddleAbrupt(request)
            | Message::Soft(request) => request.clone(),
        };
        let request_id = match self.mint_request_id()? {
            Ok(value) => value,
            Err(refusal) => {
                let outcome = ToolSendOutcome::Refused(match refusal {
                    Refusal::RequestIdSpaceFull => ToolSendRefusal::RequestIdSpaceFull,
                    Refusal::RequestIdDrawsCollided => ToolSendRefusal::RequestIdDrawsCollided,
                    _ => ToolSendRefusal::Store,
                });
                self.engine
                    .assert(Assertion::new(self.send_calls, record(outcome.clone())))?;
                return Ok(outcome);
            }
        };
        let answered_binding = match &request {
            Request::Result(flow_ethos::ResultPayload::Answered(answered)) => Some(
                self.request_binding(&answered.request_id)?
                    .ok_or(StoreError::StateInvariant)?,
            ),
            Request::Done(flow_ethos::DonePayload::Answered(answered)) => Some(
                self.request_binding(&answered.request_id)?
                    .ok_or(StoreError::StateInvariant)?,
            ),
            _ => None,
        };
        let answered_uncertain = match &answered_binding {
            Some(binding) => match binding.delivered() {
                Some(delivery_id) => self
                    .logical_delivery_snapshot(delivery_id)?
                    .is_some_and(|snapshot| snapshot.delivery_state == DeliveryState::Uncertain),
                None => false,
            },
            None => false,
        };
        let allocation = self.allocate_logical_cursor()?;
        let cursor = allocation.cursor;
        let create_counter = !allocation.existing;
        let id = DeliveryId(cursor);
        let delivery = {
            use crate::request_waking::WakesSleepingPermaflow;
            message.queued_delivery()
        };
        let entry = QueueEntry {
            delivery_id: id,
            request_id: request_id.clone(),
            sent_by: sender.clone(),
            delivery,
            message,
        };
        stored.metaflow.queue.0.push(entry.clone());
        let snapshot = DeliverySnapshot {
            delivery_cursor: signal_flow::DeliveryCursor(cursor),
            delivery_id: id,
            request_id: request_id.clone(),
            sent_by: sender.clone(),
            address: stored.metaflow.address.clone(),
            delivery_state: DeliveryState::Queued,
        };
        let acceptance = SendAcceptance {
            delivery_id: id,
            request_id: request_id.clone(),
            delivery_state: DeliveryState::Queued,
        };
        let accepted_logical_id = acceptance.delivery_id;
        let outcome = ToolSendOutcome::Accepted(Accepted_Data {
            sent_by: sender.clone(),
            target: target.clone(),
            send_acceptance: acceptance,
        });
        let next_counter = LogicalDeliveryCounter {
            next_cursor: NextCursor(
                cursor
                    .checked_add(if answered_uncertain { 2 } else { 1 })
                    .ok_or(StoreError::StateInvariant)?,
            ),
        };
        // The target's metaflow row is written once, last: an answer to an
        // Uncertain request of the same Address takes that request out of
        // this row's queue before it is written.
        let commit = self.engine.begin_atomic_commit();
        let commit = if create_counter {
            commit.assert(self.logical_deliveries.counter, next_counter)
        } else {
            commit.mutate(self.logical_deliveries.counter, next_counter)
        };
        let commit = self.assert_logical_request(&target.0, entry, commit);
        let commit = if let Some(mut binding) = answered_binding {
            // A scheduled reminder has no delivery to answer.
            let Some(answered_logical_id) = binding.delivered().cloned() else {
                return Err(StoreError::StateInvariant);
            };
            let rows = self.engine.match_records(QueryPlan::key(
                self.logical_deliveries.current,
                RecordKey::new(answered_logical_id.record_key()),
            ))?;
            let [current] = rows.records() else {
                return Err(StoreError::StateInvariant);
            };
            if current.archived_cursor.0.is_some() {
                return Err(StoreError::StateInvariant);
            }
            binding.request_closure = RequestClosure::Answered(accepted_logical_id);
            let commit = commit.mutate(self.logical_deliveries.request_ids, binding);
            if answered_uncertain {
                let mut read = current.clone();
                read.delivery_snapshot.delivery_cursor = signal_flow::DeliveryCursor(cursor + 1);
                read.delivery_snapshot.delivery_state = DeliveryState::Read;
                self.read_uncertain_delivery(
                    &answered_logical_id,
                    &accepted_logical_id,
                    &mut stored,
                    commit,
                )?
                .mutate(self.logical_deliveries.current, read.clone())
                .assert(
                    self.logical_deliveries.events,
                    LogicalDeliveryEvent {
                        delivery_snapshot: read.delivery_snapshot,
                    },
                )
            } else {
                commit
            }
        } else {
            commit
        };
        #[cfg(test)]
        crate::test_faults::PausesToolAdmission::await_tool_admission(&self.faults);
        self.engine.commit_atomic(
            commit
                .mutate(self.metaflows, stored)
                .assert(
                    self.logical_deliveries.current,
                    CurrentLogicalDelivery {
                        delivery_snapshot: snapshot.clone(),
                        archived_cursor: crate::generated::memory::ArchivedCursor(None),
                        delivery_admission: DeliveryAdmission::Ordinary,
                    },
                )
                .assert(
                    self.logical_deliveries.events,
                    LogicalDeliveryEvent {
                        delivery_snapshot: snapshot,
                    },
                )
                .assert(
                    self.logical_deliveries.request_ids,
                    RequestIdBinding {
                        request_id,
                        request_binding: RequestBinding::Delivered(accepted_logical_id),
                        request_closure: RequestClosure::Open,
                    },
                )
                .assert(
                    self.logical_deliveries.purposes,
                    LogicalDeliveryPurpose {
                        delivery_id: id,
                        address: target.clone().0,
                        delivery_purpose: crate::heartbeat::DeliveryPurpose::Ordinary,
                    },
                )
                .assert(self.send_calls, record(outcome.clone())),
        )?;
        self.launch_changes.announce();
        Ok(outcome)
    }
    fn resolve_sendable_message(
        &self,
        message: signal_flow::SendableMessage,
    ) -> Result<Result<Message, Refusal>, StoreError> {
        use flow_ethos::{ResultPayload, ResultPayload_Answered_Data};
        use signal_flow::{SendableMessage, SendableRequest};

        let (priority, request) = match message {
            SendableMessage::HardAbrupt(request) => (0_u8, request),
            SendableMessage::MiddleAbrupt(request) => (1_u8, request),
            SendableMessage::Soft(request) => (2_u8, request),
        };
        let private = match request {
            SendableRequest::Order(value) => Request::Order(value),
            SendableRequest::Question(value) => Request::Question(value),
            SendableRequest::Living(value) => Request::Living(flow_ethos::Living_Data {
                context: value.context,
                verbatim: value.verbatim,
            }),
            SendableRequest::Notice(value) => Request::Notice(value),
            SendableRequest::Task(value) => Request::Task(value),
            SendableRequest::Result(result) => {
                let binding = match self
                    .request_binding(&result.request_id)?
                    .open_answer_binding()
                {
                    Ok(binding) => binding,
                    Err(refusal) => return Ok(Err(refusal)),
                };
                if let Err(refusal) = self.answerable_by(&binding, false)? {
                    return Ok(Err(refusal));
                }
                let Some(delivery_id) = binding.delivered().cloned() else {
                    return Ok(Err(Refusal::Unresolved));
                };
                Request::Result(ResultPayload::Answered(ResultPayload_Answered_Data {
                    delivery_id,
                    request_id: result.request_id,
                    string: result.string,
                }))
            }
            SendableRequest::Done(done) => {
                let binding = match self
                    .request_binding(&done.request_id)?
                    .open_answer_binding()
                {
                    Ok(binding) => binding,
                    Err(refusal) => return Ok(Err(refusal)),
                };
                if let Err(refusal) = self.answerable_by(&binding, true)? {
                    return Ok(Err(refusal));
                }
                let Some(delivery_id) = binding.delivered().cloned() else {
                    return Ok(Err(Refusal::Unresolved));
                };
                Request::Done(flow_ethos::DonePayload::Answered(
                    flow_ethos::DonePayload_Answered_Data {
                        delivery_id,
                        request_id: done.request_id,
                        string: done.string,
                    },
                ))
            }
        };
        Ok(Ok(match priority {
            0 => Message::HardAbrupt(private),
            1 => Message::MiddleAbrupt(private),
            _ => Message::Soft(private),
        }))
    }
    fn seed_missing_queued_deliveries(&self) -> Result<(), StoreError> {
        let _guard = self
            .logical_deliveries
            .write_gate
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        let metaflows = self.engine.match_records(QueryPlan::all(self.metaflows))?;
        let current = self
            .engine
            .match_records(QueryPlan::all(self.logical_deliveries.current))?;
        let mut present = current
            .records()
            .iter()
            .map(|row| row.delivery_snapshot.delivery_id)
            .collect::<std::collections::HashSet<_>>();
        let allocation = self.allocate_logical_cursor()?;
        let mut cursor = allocation.cursor;
        let create_counter = !allocation.existing;
        let mut snapshots = Vec::new();
        for metaflow in metaflows.records() {
            for entry in &metaflow.metaflow.queue.0 {
                if !present.insert(entry.delivery_id) {
                    continue;
                }
                snapshots.push(DeliverySnapshot {
                    delivery_cursor: signal_flow::DeliveryCursor(cursor),
                    delivery_id: entry.delivery_id,
                    request_id: entry.request_id.clone(),
                    sent_by: entry.sent_by.clone(),
                    address: metaflow.metaflow.address.clone(),
                    delivery_state: DeliveryState::Queued,
                });
                cursor = cursor.checked_add(1).ok_or(StoreError::StateInvariant)?;
            }
        }
        if snapshots.is_empty() {
            return Ok(());
        }
        let next = LogicalDeliveryCounter {
            next_cursor: crate::generated::memory::NextCursor(cursor),
        };
        let mut commit = self.engine.begin_atomic_commit();
        commit = if create_counter {
            commit.assert(self.logical_deliveries.counter, next)
        } else {
            commit.mutate(self.logical_deliveries.counter, next)
        };
        for snapshot in &snapshots {
            commit = commit
                .assert(
                    self.logical_deliveries.current,
                    CurrentLogicalDelivery {
                        delivery_snapshot: snapshot.clone(),
                        archived_cursor: crate::generated::memory::ArchivedCursor(None),
                        delivery_admission: DeliveryAdmission::Ordinary,
                    },
                )
                .assert(
                    self.logical_deliveries.events,
                    LogicalDeliveryEvent {
                        delivery_snapshot: snapshot.clone(),
                    },
                )
                .assert(
                    self.logical_deliveries.request_ids,
                    RequestIdBinding {
                        request_id: snapshot.request_id.clone(),
                        request_binding: RequestBinding::Delivered(snapshot.delivery_id),
                        request_closure: RequestClosure::Open,
                    },
                );
        }
        self.engine.commit_atomic(commit)?;
        self.launch_changes.announce();
        Ok(())
    }
    fn accept_logical_delivery_for(
        &self,
        address: &Address,
        sent_by: SentBy,
        delivery: Delivery,
        message: Message,
        held_lock: Option<VerifiedDeliveryLock>,
        purpose: crate::heartbeat::DeliveryPurpose,
    ) -> Result<signal_flow::PrivateSendResponse, StoreError> {
        self.accept_logical_delivery_for_with_transition(
            address,
            sent_by,
            delivery,
            message,
            held_lock,
            LogicalDeliveryTransition {
                purpose,
                handover_reminder: None,
                deliver_call: None,
                context_warning: None,
                caller_only: None,
            },
        )
    }
    fn accept_handover_reminder(
        &self,
        address: &Address,
        message: Message,
        reminder: crate::store::handover_reminders::HandoverReminder,
    ) -> Result<signal_flow::PrivateSendResponse, StoreError> {
        self.accept_logical_delivery_for_with_transition(
            address,
            SentBy::Flow,
            if *address == reminder.address {
                Delivery::Queue
            } else {
                Delivery::Wake
            },
            message,
            None,
            LogicalDeliveryTransition {
                purpose: crate::heartbeat::DeliveryPurpose::Ordinary,
                handover_reminder: Some(reminder),
                deliver_call: None,
                context_warning: None,
                caller_only: None,
            },
        )
    }
    fn accept_logical_delivery_for_with_transition(
        &self,
        address: &Address,
        sent_by: SentBy,
        delivery: Delivery,
        message: Message,
        held_lock: Option<VerifiedDeliveryLock>,
        transition: LogicalDeliveryTransition,
    ) -> Result<signal_flow::PrivateSendResponse, StoreError> {
        let _guard = self
            .logical_deliveries
            .write_gate
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        use super::down::{DownPhase, RecordsDown};
        if self
            .down(address)?
            .is_some_and(|row| row.phase == DownPhase::Down)
        {
            return Ok(signal_flow::PrivateSendResponse::Down(address.clone()));
        }
        // Reminder admission follows the global order logical -> handover.
        // Keep/Drop takes only the handover gate, so its mutation cannot race
        // the green check and the atomic Notice/state commit below.
        let _handover_guard = self
            .handover_write_gate
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        let LogicalDeliveryTransition {
            purpose,
            handover_reminder,
            deliver_call,
            context_warning,
            caller_only,
        } = transition;
        let admission = if deliver_call.is_some() {
            DeliveryAdmission::Message
        } else {
            DeliveryAdmission::Ordinary
        };
        // A retry may present the same pre-commit snapshot after the prior
        // atomic commit succeeded. The durable sent count is the expected
        // state witness; refuse the stale attempt before creating a second
        // logical Notice.
        if let Some(expected) = handover_reminder.as_ref() {
            use super::context_warnings::ReadsContextWarningConfiguration;
            use super::metaflow_declaration::ReadsMetaflowDeclarations;
            let manual =
                self.refresh_mode(&expected.address)? == meta_signal_flow::RefreshMode::Manual;
            let stale = || {
                signal_flow::PrivateSendResponse::Refused(Refusal::Unknown(Unknown_Data::Address(
                    expected.address.clone(),
                )))
            };
            let Some(live) = self.handover_memory(&expected.address)? else {
                return Ok(stale());
            };
            let Some(owner) = live.flow_id_option.as_ref() else {
                return Ok(stale());
            };
            if live.handover_generation != expected.handover_generation {
                return Ok(stale());
            }
            if manual {
                use super::context::RecordsContextSize;
                let at_threshold = match (
                    self.configured_threshold(&expected.model_name.0)?,
                    self.context_size(&owner.0)?,
                ) {
                    (Some(threshold), Some(tokens)) => tokens >= threshold.refresh_threshold.0,
                    _ => false,
                };
                if !at_threshold
                    || !matches!(self.stored_metaflow(&expected.address)?,
                        Some(row) if row.metaflow.state == flow_ethos::State::Awake(owner.clone()))
                    || !match expected.sent.0 {
                        1 => *address == expected.address,
                        2 => {
                            *address != expected.address
                                && self.configured_investigator()?.as_ref() == Some(address)
                        }
                        _ => false,
                    }
                {
                    return Ok(stale());
                }
            } else {
                if *address != expected.address
                    || expected.sent.0 != 1
                    || self
                        .context_warning_policy(&expected.model_name.0)?
                        .is_some()
                {
                    return Ok(stale());
                }
                // Keep and admission share the handover gate. An Automatic
                // warning whose Keep won that gate is already superseded.
                if let Some(threshold) = self.configured_threshold(&expected.model_name.0)?
                    && self.handover_green(
                        &expected.address,
                        &owner.0,
                        threshold.refresh_threshold.0,
                    )?
                {
                    return Ok(stale());
                }
            }
            if self
                .handover_reminder(&expected.address, expected.handover_generation.0)?
                .map_or(0, |held| held.sent.0)
                != expected.sent.0 - 1
            {
                return Ok(stale());
            }
        }
        let Some(mut stored) = self.stored_metaflow(address)? else {
            return Ok(signal_flow::PrivateSendResponse::Refused(Refusal::Unknown(
                Unknown_Data::Address(address.clone()),
            )));
        };
        // Dispatch is held by the observation caller. These store gates then
        // keep the live policy/progress judgment and admission one transition.
        let warning = match context_warning {
            Some(observation) => {
                use super::context_warnings::PreparesContextWarningAdmission;
                let Some(prepared) = self.prepare_context_warning(&stored.metaflow, observation)?
                else {
                    return Ok(signal_flow::PrivateSendResponse::Refused(
                        Refusal::Unresolved,
                    ));
                };
                Some(prepared)
            }
            None => None,
        };
        let message = warning
            .as_ref()
            .map_or(message, |prepared| prepared.message.clone());
        let request = match &message {
            Message::HardAbrupt(request)
            | Message::MiddleAbrupt(request)
            | Message::Soft(request) => request.clone(),
        };
        if let Request::Done(flow_ethos::DonePayload::Answered(done)) = &request
            && self.reminder(&done.delivery_id.record_key())?.is_none()
        {
            return Ok(signal_flow::PrivateSendResponse::Refused(
                Refusal::Unresolved,
            ));
        }
        // Flow owns the Minutes rule at admission: above zero, and every
        // deadline its reminders reach, computed with checked arithmetic,
        // inside the clock. No policy maximum exists.
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|elapsed| elapsed.as_secs() as i64)
            .unwrap_or(0);
        let task_due = match &request {
            Request::Task(task) => {
                use super::reminder::RulesMinutes;
                match task.minutes.0.ruled_interval(now) {
                    Ok(interval) => Some(now + interval),
                    Err(refusal) => {
                        return Ok(signal_flow::PrivateSendResponse::Refused(
                            Refusal::MinutesRefused(refusal),
                        ));
                    }
                }
            }
            _ => None,
        };
        let task_sender = sent_by.clone();
        let lock = if let Some(held) = held_lock {
            let Some(existing) = self.stored_metaflow_lock(address)? else {
                return Ok(signal_flow::PrivateSendResponse::Refused(Refusal::Unknown(
                    Unknown_Data::Lock(held.lock),
                )));
            };
            if existing.lock != held.lock {
                return Ok(signal_flow::PrivateSendResponse::Refused(Refusal::Unknown(
                    Unknown_Data::Lock(held.lock),
                )));
            }
            if held.lock.until <= flow_ethos::generated::library::Until(held.now) {
                return Ok(signal_flow::PrivateSendResponse::Refused(Refusal::Lapsed));
            }
            Some(held.lock)
        } else {
            None
        };
        let request_id = match self.mint_request_id()? {
            Ok(value) => value,
            Err(refusal) => return Ok(signal_flow::PrivateSendResponse::Refused(refusal)),
        };
        let answered_binding = match &request {
            Request::Result(flow_ethos::ResultPayload::Answered(answered)) => Some(
                self.request_binding(&answered.request_id)?
                    .ok_or(StoreError::StateInvariant)?,
            ),
            Request::Done(flow_ethos::DonePayload::Answered(answered)) => Some(
                self.request_binding(&answered.request_id)?
                    .ok_or(StoreError::StateInvariant)?,
            ),
            _ => None,
        };
        let answered_uncertain = match &answered_binding {
            Some(binding) => match binding.delivered() {
                Some(delivery_id) => self
                    .logical_delivery_snapshot(delivery_id)?
                    .is_some_and(|snapshot| snapshot.delivery_state == DeliveryState::Uncertain),
                None => false,
            },
            None => false,
        };
        let allocation = self.allocate_logical_cursor()?;
        let next = allocation.cursor;
        let create = !allocation.existing;
        let id = DeliveryId(next);
        let entry = QueueEntry {
            delivery_id: id,
            request_id: request_id.clone(),
            sent_by: sent_by.clone(),
            delivery,
            message,
        };
        stored.metaflow.queue.0.push(entry.clone());
        let snapshot = DeliverySnapshot {
            delivery_cursor: signal_flow::DeliveryCursor(next),
            delivery_id: id,
            request_id: request_id.clone(),
            sent_by,
            address: stored.metaflow.address.clone(),
            delivery_state: DeliveryState::Queued,
        };
        let next_counter = LogicalDeliveryCounter {
            next_cursor: NextCursor(
                next.checked_add(if answered_uncertain { 2 } else { 1 })
                    .ok_or(StoreError::StateInvariant)?,
            ),
        };
        // The recipient's metaflow row is written once, after the answered
        // request is settled: an answer to an Uncertain request of the same
        // Address takes that request out of this row's queue first.
        let commit = self.engine.begin_atomic_commit();
        let commit = if create {
            commit.assert(self.logical_deliveries.counter, next_counter)
        } else {
            commit.mutate(self.logical_deliveries.counter, next_counter)
        };
        let commit = commit
            .assert(
                self.logical_deliveries.current,
                CurrentLogicalDelivery {
                    delivery_snapshot: snapshot.clone(),
                    archived_cursor: crate::generated::memory::ArchivedCursor(None),
                    delivery_admission: admission,
                },
            )
            .assert(
                self.logical_deliveries.events,
                LogicalDeliveryEvent {
                    delivery_snapshot: snapshot.clone(),
                },
            )
            .assert(
                self.logical_deliveries.purposes,
                LogicalDeliveryPurpose {
                    delivery_id: id,
                    address: address.clone(),
                    delivery_purpose: purpose.clone(),
                },
            )
            .assert(
                self.logical_deliveries.request_ids,
                RequestIdBinding {
                    request_id: request_id.clone(),
                    request_binding: RequestBinding::Delivered(id),
                    request_closure: RequestClosure::Open,
                },
            );
        let commit = if let Some(call) = deliver_call {
            commit.assert(
                self.logical_deliveries.deliver_calls,
                DeliverCall {
                    deliver_key: call.key,
                    sender: crate::generated::memory::Sender(call.sender),
                    request_digest: meta_signal_flow::RequestDigest(call.digest),
                    send_acceptance: SendAcceptance {
                        delivery_id: id,
                        request_id: request_id.clone(),
                        delivery_state: DeliveryState::Queued,
                    },
                },
            )
        } else {
            commit
        };
        let commit = self.assert_logical_request(address, entry, commit);
        let commit = match &caller_only {
            Some(caller) => commit.assert(
                self.caller_only.returns,
                crate::generated::memory::PullOnlyReturn {
                    request_id: request_id.clone(),
                    flow_id: caller.flow_id.clone(),
                    address: caller.address.clone(),
                },
            ),
            None => commit,
        };
        let commit = if let Some(mut binding) = answered_binding {
            // A scheduled reminder has no delivery to answer.
            let Some(answered_logical_id) = binding.delivered().cloned() else {
                return Err(StoreError::StateInvariant);
            };
            let rows = self.engine.match_records(QueryPlan::key(
                self.logical_deliveries.current,
                RecordKey::new(answered_logical_id.record_key()),
            ))?;
            let [current] = rows.records() else {
                return Err(StoreError::StateInvariant);
            };
            if current.archived_cursor.0.is_some() {
                return Err(StoreError::StateInvariant);
            }
            binding.request_closure = RequestClosure::Answered(id);
            let commit = commit.mutate(self.logical_deliveries.request_ids, binding);
            if answered_uncertain {
                let mut read = current.clone();
                read.delivery_snapshot.delivery_cursor = signal_flow::DeliveryCursor(next + 1);
                read.delivery_snapshot.delivery_state = DeliveryState::Read;
                self.read_uncertain_delivery(&answered_logical_id, &id, &mut stored, commit)?
                    .mutate(self.logical_deliveries.current, read.clone())
                    .assert(
                        self.logical_deliveries.events,
                        LogicalDeliveryEvent {
                            delivery_snapshot: read.delivery_snapshot,
                        },
                    )
            } else {
                commit
            }
        } else {
            commit
        };
        let commit = commit.mutate(self.metaflows, stored);
        let commit = match &request {
            Request::Task(task) if caller_only.is_none() => {
                let (reminded, due) = match &task_sender {
                    SentBy::Sender(sender) => (sender.clone(), task_due),
                    _ => (address.clone(), None),
                };
                commit.assert(
                    self.reminders,
                    super::reminder::Reminder {
                        delivery_id: id,
                        address: reminded,
                        recipient: crate::generated::memory::Recipient(address.clone()),
                        minutes: task.minutes,
                        due_option: due.map(crate::generated::memory::Due),
                        sent: crate::generated::memory::Sent(0),
                    },
                )
            }
            Request::Done(flow_ethos::DonePayload::Answered(done)) => commit.retract(
                self.reminders,
                RecordKey::new(done.delivery_id.record_key()),
            ),
            Request::Done(flow_ethos::DonePayload::Historical(_)) => commit,
            _ => commit,
        };
        let commit = if let Some(lock) = lock {
            commit.retract(
                self.metaflow_locks,
                RecordKey::new(FlowStore::address_record_key(&lock.second_address)),
            )
        } else {
            commit
        };
        let commit = if purpose == crate::heartbeat::DeliveryPurpose::Heartbeat {
            let standing = self.engine.match_records(QueryPlan::key(
                self.heartbeat_standings,
                RecordKey::new(FlowStore::address_record_key(address)),
            ))?;
            if let [held] = standing.records() {
                let mut next = held.clone();
                next.baseline_awake = BaselineAwake(next.latest_awake.0);
                next.baseline_working = BaselineWorking(next.latest_working.0);
                next.baseline_working_complete =
                    BaselineWorkingComplete(next.latest_working_complete.0);
                next.baseline_sent = BaselineSent(next.latest_sent.0);
                next.baseline_queue = BaselineQueue(next.latest_queue.0);
                next.delivery_id_option = Some(id);
                commit.mutate(self.heartbeat_standings, next)
            } else {
                commit
            }
        } else {
            commit
        };
        let commit = if let Some(reminder) = handover_reminder {
            let key = reminder.record_key();
            let existing = self
                .engine
                .match_records(QueryPlan::key(self.handover_reminders, key.clone()))?;
            if existing.records().is_empty() {
                commit.assert(self.handover_reminders, reminder)
            } else {
                commit.mutate(self.handover_reminders, reminder)
            }
        } else {
            commit
        };
        let commit = if let Some(prepared) = warning {
            use super::context_warnings::PreparesContextWarningAdmission;
            self.commit_context_warning(prepared, id, commit)
        } else {
            commit
        };
        self.engine.commit_atomic(commit)?;
        self.launch_changes.announce();
        Ok(signal_flow::PrivateSendResponse::SendAccepted(
            SendAcceptance {
                delivery_id: id,
                request_id,
                delivery_state: DeliveryState::Queued,
            },
        ))
    }
    #[cfg(test)]
    fn transition_logical_delivery(
        &self,
        id: &DeliveryId,
        state: DeliveryState,
    ) -> Result<DeliverySnapshot, StoreError> {
        self.commit_logical_transition(
            id,
            state,
            crate::generated::transitions::ReceiptTurn::Running,
            self.engine.begin_atomic_commit(),
        )
    }
    fn commit_logical_transition_at(
        &self,
        id: &DeliveryId,
        state: DeliveryState,
        receipt_turn: crate::generated::transitions::ReceiptTurn,
        commit: AtomicCommit,
        recipient: DeliveryRecipient<'_>,
    ) -> Result<DeliverySnapshot, StoreError> {
        let _guard = self
            .logical_deliveries
            .write_gate
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        let key = RecordKey::new(id.record_key());
        let records = self
            .engine
            .match_records(QueryPlan::key(self.logical_deliveries.current, key))?;
        let [current] = records.records() else {
            return Err(StoreError::StateInvariant);
        };
        if current.archived_cursor.0.is_some() {
            return Err(StoreError::StateInvariant);
        }
        if current.delivery_snapshot.delivery_state == state {
            if commit.operation_count() == 0 {
                return Ok(current.delivery_snapshot.clone());
            }
            self.engine.commit_atomic(commit)?;
            self.launch_changes.announce();
            return Ok(current.delivery_snapshot.clone());
        }
        if matches!(
            current.delivery_snapshot.delivery_state,
            DeliveryState::Delivered(_)
                | DeliveryState::Read
                | DeliveryState::Failed(_)
                | DeliveryState::Withdrawn
                | DeliveryState::Archived
                | DeliveryState::Abandoned
        ) {
            return Err(StoreError::StateInvariant);
        }
        let allocation = self.allocate_logical_cursor()?;
        let next = allocation.cursor;
        let create = !allocation.existing;
        let mut snapshot = current.delivery_snapshot.clone();
        snapshot.delivery_cursor = signal_flow::DeliveryCursor(next);
        snapshot.delivery_state = state;
        let counter = LogicalDeliveryCounter {
            next_cursor: crate::generated::memory::NextCursor(
                next.checked_add(1).ok_or(StoreError::StateInvariant)?,
            ),
        };
        let commit = if create {
            commit.assert(self.logical_deliveries.counter, counter)
        } else {
            commit.mutate(self.logical_deliveries.counter, counter)
        };
        let commit = commit
            .mutate(
                self.logical_deliveries.current,
                CurrentLogicalDelivery {
                    delivery_snapshot: snapshot.clone(),
                    archived_cursor: crate::generated::memory::ArchivedCursor(None),
                    delivery_admission: current.delivery_admission.clone(),
                },
            )
            .assert(
                self.logical_deliveries.events,
                LogicalDeliveryEvent {
                    delivery_snapshot: snapshot.clone(),
                },
            );
        // A request delivered, or read without its receipt, has arrived at
        // the flow its metaflow is Awake as, in the same commit.
        let arriving = matches!(
            snapshot.delivery_state,
            DeliveryState::Delivered(_) | DeliveryState::Read
        );
        let _transitions = arriving.then(|| {
            self.transitions_gate
                .lock()
                .unwrap_or_else(|e| e.into_inner())
        });
        let commit = match self.metaflow(&snapshot.address)? {
            Some(metaflow) if arriving => match metaflow.state {
                flow_ethos::State::Awake(flow_id)
                    if matches!(recipient, DeliveryRecipient::Current)
                        || matches!(recipient, DeliveryRecipient::Exact(id) if *id == flow_id) =>
                {
                    use crate::generated::transitions::{
                        Arrival, Caused, RecordsTransitions, TransitionWrite,
                    };
                    let moment = crate::generated::memory::Moment(
                        crate::reminding::CountsUnixSeconds::seconds_since_epoch(
                            &std::time::SystemTime::now(),
                        ),
                    );
                    let seat = crate::generated::overriding::Seat {
                        flow_id,
                        address: snapshot.address.clone(),
                    };
                    let arrival = Arrival {
                        caused: Caused {
                            seat,
                            cause: crate::generated::memory::Cause::Arrived(
                                snapshot.request_id.clone(),
                            ),
                            moment,
                        },
                        receipt_turn,
                    };
                    let mut commit = commit;
                    for write in self.arrivals(vec![arrival])? {
                        commit = match write {
                            TransitionWrite::Appended(flow) => {
                                commit.mutate(self.flow_transitions, flow)
                            }
                            TransitionWrite::Opened(flow) => {
                                commit.assert(self.flow_transitions, flow)
                            }
                        };
                    }
                    commit
                }
                flow_ethos::State::Asleep | flow_ethos::State::Awake(_) => commit,
            },
            _ => commit,
        };
        self.engine.commit_atomic(commit)?;
        self.launch_changes.announce();
        Ok(snapshot)
    }
    fn logical_delivery_snapshot(
        &self,
        id: &DeliveryId,
    ) -> Result<Option<DeliverySnapshot>, StoreError> {
        let rows = self.engine.match_records(QueryPlan::key(
            self.logical_deliveries.current,
            RecordKey::new(id.record_key()),
        ))?;
        match rows.records() {
            [] => Ok(None),
            [current] => Ok(Some(current.delivery_snapshot.clone())),
            _ => Err(StoreError::StateInvariant),
        }
    }
    fn read_delivery_snapshots_of(
        &self,
        sender: Option<&SentBy>,
        after_cursor: Option<i64>,
    ) -> Result<SendObservation, StoreError> {
        let _guard = self
            .logical_deliveries
            .write_gate
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        let current = self
            .engine
            .match_records(QueryPlan::all(self.logical_deliveries.current))?;
        let events = self
            .engine
            .match_records(QueryPlan::all(self.logical_deliveries.events))?;
        let counters = self.engine.match_records(QueryPlan::key(
            self.logical_deliveries.counter,
            RecordKey::new(COUNTER_KEY),
        ))?;
        let highwater = counters
            .records()
            .first()
            .map(|counter| counter.next_cursor.0.saturating_sub(1))
            .unwrap_or(0);
        let mut snapshots: Vec<DeliverySnapshot> = if let Some(cursor) = after_cursor {
            events
                .records()
                .iter()
                .filter(|r| {
                    r.delivery_snapshot.delivery_cursor > signal_flow::DeliveryCursor(cursor)
                        && sender.is_none_or(|sender| &r.delivery_snapshot.sent_by == sender)
                })
                .map(|r| r.delivery_snapshot.clone())
                .collect()
        } else {
            current
                .records()
                .iter()
                .filter(|r| {
                    r.archived_cursor.0.is_none()
                        && sender.is_none_or(|sender| &r.delivery_snapshot.sent_by == sender)
                })
                .map(|r| r.delivery_snapshot.clone())
                .collect()
        };
        snapshots.sort_by_key(|snapshot| snapshot.delivery_cursor);
        Ok(SendObservation {
            store_identity: self.store_identity()?,
            delivery_cursor: signal_flow::DeliveryCursor(highwater),
            delivery_snapshot_vector: snapshots,
        })
    }
    fn read_message_delivery_snapshots(
        &self,
        after_cursor: Option<i64>,
    ) -> Result<SendObservation, StoreError> {
        let _guard = self
            .logical_deliveries
            .write_gate
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        let current = self
            .engine
            .match_records(QueryPlan::all(self.logical_deliveries.current))?;
        let events = self
            .engine
            .match_records(QueryPlan::all(self.logical_deliveries.events))?;
        let counters = self.engine.match_records(QueryPlan::key(
            self.logical_deliveries.counter,
            RecordKey::new(COUNTER_KEY),
        ))?;
        let highwater = counters
            .records()
            .first()
            .map(|counter| counter.next_cursor.0.saturating_sub(1))
            .unwrap_or(0);
        let admitted: std::collections::HashSet<_> = current
            .records()
            .iter()
            .filter(|row| row.delivery_admission == DeliveryAdmission::Message)
            .map(|row| row.delivery_snapshot.delivery_id)
            .collect();
        let mut snapshots: Vec<DeliverySnapshot> = if let Some(cursor) = after_cursor {
            events
                .records()
                .iter()
                .filter(|row| {
                    row.delivery_snapshot.delivery_cursor > signal_flow::DeliveryCursor(cursor)
                        && admitted.contains(&row.delivery_snapshot.delivery_id)
                })
                .map(|row| row.delivery_snapshot.clone())
                .collect()
        } else {
            current
                .records()
                .iter()
                .filter(|row| {
                    row.archived_cursor.0.is_none()
                        && row.delivery_admission == DeliveryAdmission::Message
                })
                .map(|row| row.delivery_snapshot.clone())
                .collect()
        };
        snapshots.sort_by_key(|snapshot| snapshot.delivery_cursor);
        Ok(SendObservation {
            store_identity: self.store_identity()?,
            delivery_cursor: signal_flow::DeliveryCursor(highwater),
            delivery_snapshot_vector: snapshots,
        })
    }
}

trait AllocatesLogicalCursor {
    fn allocate_logical_cursor(&self) -> Result<LogicalCursorAllocation, StoreError>;
}

impl AllocatesLogicalCursor for FlowStore {
    fn allocate_logical_cursor(&self) -> Result<LogicalCursorAllocation, StoreError> {
        let records = self.engine.match_records(QueryPlan::key(
            self.logical_deliveries.counter,
            RecordKey::new(COUNTER_KEY),
        ))?;
        match records.records() {
            [] => Ok(LogicalCursorAllocation {
                cursor: 1,
                existing: false,
            }),
            [counter] => Ok(LogicalCursorAllocation {
                cursor: counter.next_cursor.0,
                existing: true,
            }),
            _ => Err(StoreError::StateInvariant),
        }
    }
}

/// The logical delivery ids: a store that has allocated none begins at 1.
pub(crate) struct LogicalDeliveryIds<'store>(pub(crate) &'store FlowStore);

#[cfg(test)]
pub(crate) trait HoldsLogicalDeliveryGateForTest {
    fn with_logical_delivery_gate<T>(&self, body: impl FnOnce() -> T) -> T;
    fn logical_delivery_gate_would_block(&self) -> bool;
}

#[cfg(test)]
impl HoldsLogicalDeliveryGateForTest for FlowStore {
    fn with_logical_delivery_gate<T>(&self, body: impl FnOnce() -> T) -> T {
        let _guard = self
            .logical_deliveries
            .write_gate
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        body()
    }

    fn logical_delivery_gate_would_block(&self) -> bool {
        matches!(
            self.logical_deliveries.write_gate.try_lock(),
            Err(std::sync::TryLockError::WouldBlock)
        )
    }
}

impl super::counters::CountsIds for LogicalDeliveryIds<'_> {
    fn hold_writes(&self) -> Option<std::sync::MutexGuard<'_, ()>> {
        Some(
            self.0
                .logical_deliveries
                .write_gate
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner()),
        )
    }

    fn id_counter(&self) -> Result<super::counters::IdCounter, StoreError> {
        let allocation = self.0.allocate_logical_cursor()?;
        Ok(super::counters::IdCounter {
            next: allocation.cursor,
            written: allocation.existing,
        })
    }

    fn ids_recorded(&self) -> Result<bool, StoreError> {
        let deliveries = &self.0.logical_deliveries;
        Ok(!self
            .0
            .engine
            .match_records(QueryPlan::all(deliveries.events))?
            .records()
            .is_empty()
            || !self
                .0
                .engine
                .match_records(QueryPlan::all(deliveries.current))?
                .records()
                .is_empty())
    }

    fn declare_next_id(
        &self,
        commit: AtomicCommit,
        counter: &super::counters::IdCounter,
        next: i64,
    ) -> Result<AtomicCommit, StoreError> {
        let row = LogicalDeliveryCounter {
            next_cursor: crate::generated::memory::NextCursor(next),
        };
        Ok(if counter.written {
            commit.mutate(self.0.logical_deliveries.counter, row)
        } else {
            commit.assert(self.0.logical_deliveries.counter, row)
        })
    }
}
