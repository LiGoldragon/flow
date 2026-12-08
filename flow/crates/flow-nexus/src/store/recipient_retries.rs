//! An already committed lock retraction names its exact recipient. An
//! authoritative Alive change names its exact seat. Neither the initial
//! snapshot nor a general store notification is a reason to retry an Address.
use super::current_seat::{RecordsCurrentSeats, SeatDecision};
use super::metaflow::SleepsMetaflows;
use super::{
    AnnouncesLaunchChanges, FlowStore, LaunchChanges, ManagesMetaflowState, ReadsFlowMemory,
    StoreError, StoredMetaflowLock,
};
use crate::event_wait::{AnnouncesOnce, AwaitsDescriptors};
use crate::generated::memory::{CurrentSeat, SeatStanding};
use crate::generated::overriding::{HeedsOverrides, SerializesPermaflowEffects};
use crate::waking::SleepsAndWakesSeats;
use crate::{HoldsStopRequest, RunningNexus};
use flow_ethos::{Address, State};
use sema_engine::{
    DeltaKind, QueryPlan, SinkError, SubscriptionDeliveryMode, SubscriptionEvent, SubscriptionSink,
};
use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::sync::{Arc, Mutex};
use std::thread::{self, ThreadId};

#[derive(Default)]
struct Targets {
    addresses: BTreeMap<String, Address>,
    seats: BTreeSet<String>,
    active: BTreeSet<String>,
    route_ready: BTreeMap<String, String>,
}
#[derive(Default)]
pub(crate) struct RecipientRetries {
    targets: Mutex<Targets>,
    changes: LaunchChanges,
    passive_commits: Mutex<HashSet<(ThreadId, String)>>,
    #[cfg(test)]
    completed: Mutex<Vec<Address>>,
    #[cfg(test)]
    completion: LaunchChanges,
}
/// An inline Memory sink runs in the committing thread. Suppress only the
/// registered observation's exact seat delta, not other commits for that seat.
struct PassiveCommit<'a> {
    retries: &'a RecipientRetries,
    key: Option<(ThreadId, String)>,
}

impl Drop for PassiveCommit<'_> {
    fn drop(&mut self) {
        if let Some(key) = self.key.take() {
            self.retries
                .passive_commits
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .remove(&key);
        }
    }
}

/// The seat a Codex status observation reads, and so whether its commit is a
/// seat change that retries the recipient's queue.
///
/// A visitor's rest never reaches this Nexus any other way: its hooks and
/// tools go to the other Nexus through the link, so the observation is the
/// seat change, and the retry it schedules only hands over what the visitor's
/// presence already admits (a pane hand-over, with no native receipt: that is
/// taken for a Local presence alone). A registered thread is the one this
/// Nexus must only read: its presence is Local, so the same retry could take
/// a native receipt on a thread it holds no authority over, and its commit
/// schedules nothing.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum ObservedCodexSeat {
    Registered,
    Visitor,
}

pub(crate) trait RecordsCodexObservations {
    fn record_codex_observation(
        &self,
        id: &str,
        standing: SeatStanding,
        seat: ObservedCodexSeat,
    ) -> Result<(), StoreError>;
}

impl RecordsCodexObservations for FlowStore {
    fn record_codex_observation(
        &self,
        id: &str,
        standing: SeatStanding,
        seat: ObservedCodexSeat,
    ) -> Result<(), StoreError> {
        match seat {
            ObservedCodexSeat::Visitor => self.record_observation(id, Some(standing)),
            ObservedCodexSeat::Registered => {
                let retries = &self.recipient_retries;
                let key = (thread::current().id(), id.to_owned());
                let armed = retries
                    .passive_commits
                    .lock()
                    .unwrap_or_else(|e| e.into_inner())
                    .insert(key.clone());
                let _passive = PassiveCommit {
                    retries,
                    key: armed.then_some(key),
                };
                self.record_observation(id, Some(standing))
            }
        }
    }
}

struct ReleasedRecipients {
    retries: Arc<RecipientRetries>,
    observers: LaunchChanges,
}
impl SubscriptionSink<StoredMetaflowLock> for ReleasedRecipients {
    fn delivery_mode(&self) -> SubscriptionDeliveryMode {
        SubscriptionDeliveryMode::Inline
    }
    fn deliver(&self, event: SubscriptionEvent<StoredMetaflowLock>) -> Result<(), SinkError> {
        if let SubscriptionEvent::Delta(delta) = event
            && delta.kind() == DeltaKind::Retract
        {
            let address = delta.record().lock.second_address.clone();
            let mut targets = self
                .retries
                .targets
                .lock()
                .unwrap_or_else(|e| e.into_inner());
            targets
                .addresses
                .insert(FlowStore::address_record_key(&address), address);
            drop(targets);
            self.retries.changes.announce();
            self.observers.announce();
        }
        Ok(())
    }
}
impl SubscriptionSink<CurrentSeat> for RecipientRetries {
    fn delivery_mode(&self) -> SubscriptionDeliveryMode {
        SubscriptionDeliveryMode::Inline
    }
    fn deliver(&self, event: SubscriptionEvent<CurrentSeat>) -> Result<(), SinkError> {
        if let SubscriptionEvent::Delta(delta) = event
            && matches!(delta.kind(), DeltaKind::Assert | DeltaKind::Mutate)
            && matches!(
                delta.record().seat_standing_option,
                Some(SeatStanding::Alive(_))
            )
            && !self
                .passive_commits
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .contains(&(thread::current().id(), delta.record().flow_id.0.clone()))
        {
            self.targets
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .seats
                .insert(delta.record().flow_id.0.clone());
            self.changes.announce();
        }
        Ok(())
    }
}
pub trait RetriesRecipients {
    fn route_ready(&self, address: &Address, flow_id: &str);
    fn watch_recipient_retries(&self) -> Result<(), StoreError>;
    fn serve_recipient_retries(&self);
}
trait DispatchesRecipientRetries {
    fn ready_recipients(&self) -> Vec<(String, Address)>;
    fn retry_recipient(&self, address: &Address);
}
impl DispatchesRecipientRetries for RunningNexus {
    fn ready_recipients(&self) -> Vec<(String, Address)> {
        let retries = &self.store.recipient_retries;
        let seats = std::mem::take(
            &mut retries
                .targets
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .seats,
        );
        let _turn = self.dispatch_gate.lock().unwrap_or_else(|e| e.into_inner());
        let resolved = seats
            .into_iter()
            .filter_map(|seat| {
                self.store
                    .metaflow_awake_as(&seat)
                    .ok()
                    .flatten()
                    .map(|r| r.address)
            })
            .collect::<Vec<_>>();
        let mut targets = retries.targets.lock().unwrap_or_else(|e| e.into_inner());
        for address in resolved {
            targets
                .addresses
                .insert(FlowStore::address_record_key(&address), address);
        }
        let mut ready = Vec::new();
        for (key, address) in std::mem::take(&mut targets.addresses) {
            if targets.active.insert(key.clone()) {
                ready.push((key, address));
            } else {
                targets.addresses.insert(key, address);
            }
        }
        ready
    }
    fn retry_recipient(&self, address: &Address) {
        let _effect = self.waking.effect(address.clone());
        {
            let _turn = self.dispatch_gate.lock().unwrap_or_else(|e| e.into_inner());
            if self.held()
                || self.permaflow_held(address.clone())
                || !matches!(self.store.stored_metaflow_lock(address), Ok(None))
            {
                return;
            }
            let Ok(Some(row)) = self.store.metaflow(address) else {
                return;
            };
            let route = self
                .store
                .recipient_retries
                .targets
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .route_ready
                .remove(&FlowStore::address_record_key(address));
            if let State::Awake(id) = &row.state
                && route.as_deref() == Some(id.0.as_str())
                && crate::waking::ReadsRestedRefresh::settlement_due_on_route(self, &id.0, address)
            {
                drop(_turn);
                self.settle_stopped(&id.0);
                return;
            }
            if row.queue.0.is_empty() {
                return;
            }

            if let State::Awake(id) = row.state
                && !matches!(
                    self.store.seat_decision(&id.0),
                    Ok(SeatDecision::Observed(SeatStanding::Alive(_)))
                )
            {
                return;
            }
        }
        self.wake_due(address.clone());
    }
}

impl RetriesRecipients for RunningNexus {
    fn route_ready(&self, address: &Address, flow_id: &str) {
        let retries = &self.store.recipient_retries;
        let key = FlowStore::address_record_key(address);
        let mut targets = retries.targets.lock().unwrap_or_else(|e| e.into_inner());
        targets.route_ready.insert(key.clone(), flow_id.to_string());
        targets.addresses.insert(key, address.clone());
        drop(targets);
        retries.changes.announce();
    }
    fn watch_recipient_retries(&self) -> Result<(), StoreError> {
        let sink = &self.store.recipient_retries;
        let locks = Arc::new(ReleasedRecipients {
            retries: sink.clone(),
            observers: self.store.launch_changes.clone(),
        });
        self.store
            .engine
            .subscribe(QueryPlan::all(self.store.metaflow_locks), locks)?;
        self.store
            .engine
            .subscribe(QueryPlan::all(self.store.current_seats), sink.clone())?;
        Ok(())
    }
    fn serve_recipient_retries(&self) {
        let retries = &self.store.recipient_retries;
        std::thread::scope(|scope| {
            while !self.stopping.requested() {
                let Ok(cue) = retries.changes.next_descriptor() else {
                    return;
                };
                for (key, address) in self.ready_recipients() {
                    scope.spawn(move || {
                        self.retry_recipient(&address);
                        #[cfg(test)]
                        {
                            retries.completed.lock().unwrap().push(address);
                            retries.completion.announce();
                        }
                        let mut targets = retries.targets.lock().unwrap_or_else(|e| e.into_inner());
                        targets.active.remove(&key);
                        if targets.addresses.contains_key(&key) {
                            retries.changes.announce();
                        }
                    });
                }
                if [self.stopping.descriptor(), cue.descriptor()]
                    .ready(None)
                    .is_err()
                {
                    return;
                }
            }
        });
    }
}

#[cfg(test)]
pub(crate) trait ObservesRetryCompletion {
    fn completed_recipients(&self) -> Vec<Address>;
    fn active_with_followup(&self, address: &Address) -> bool;
    fn completed_by(&self, addresses: &[Address], deadline: std::time::Instant) -> bool;
}
#[cfg(test)]
impl ObservesRetryCompletion for FlowStore {
    fn active_with_followup(&self, address: &Address) -> bool {
        let key = Self::address_record_key(address);
        let targets = self.recipient_retries.targets.lock().unwrap();
        targets.active.contains(&key) && targets.addresses.contains_key(&key)
    }
    fn completed_recipients(&self) -> Vec<Address> {
        self.recipient_retries.completed.lock().unwrap().clone()
    }
    fn completed_by(&self, addresses: &[Address], deadline: std::time::Instant) -> bool {
        self.recipient_retries
            .completion
            .until_holds(deadline, &mut || {
                let completed = self.recipient_retries.completed.lock().unwrap();
                addresses.iter().all(|address| completed.contains(address))
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{generated::memory::SeatActivity, store::OpensFlowStore};

    fn opened() -> (tempfile::TempDir, FlowStore) {
        let directory = tempfile::tempdir().unwrap();
        let store = FlowStore::open(&directory.path().join("flow.sema")).unwrap();
        store
            .engine
            .subscribe(
                QueryPlan::all(store.current_seats),
                store.recipient_retries.clone(),
            )
            .unwrap();
        (directory, store)
    }

    /// What the skip protects: a registered thread is only read. Its
    /// observed commit records the seat and schedules no retry, so no
    /// delivery, receipt or stop can follow from reading it.
    #[test]
    fn a_registered_codex_observation_does_not_schedule_a_recipient_retry() {
        let (_directory, store) = opened();
        let sink = &store.recipient_retries;
        let thread = "received";
        for activity in [SeatActivity::Working, SeatActivity::Resting] {
            let standing = SeatStanding::Alive(activity);
            store
                .record_codex_observation(thread, standing.clone(), ObservedCodexSeat::Registered)
                .unwrap();
            assert!(matches!(
                store.seat_decision(thread),
                Ok(SeatDecision::Observed(state)) if state == standing
            ));
            assert!(sink.targets.lock().unwrap().seats.is_empty());
        }
        store
            .record_observation(thread, Some(SeatStanding::Alive(SeatActivity::Working)))
            .unwrap();
        assert!(sink.targets.lock().unwrap().seats.contains(thread));
    }

    /// A visitor's observation is its seat change: the first row, with no row
    /// before it, and each later change schedule its recipient once; a
    /// repeated record of an unchanged standing commits nothing.
    #[test]
    fn a_visitor_codex_observation_schedules_one_recipient_retry_per_change() {
        let (_directory, store) = opened();
        let sink = &store.recipient_retries;
        let thread = "visitor";
        let visitor = |activity| {
            store
                .record_codex_observation(
                    thread,
                    SeatStanding::Alive(activity),
                    ObservedCodexSeat::Visitor,
                )
                .unwrap();
        };
        let drained = || std::mem::take(&mut sink.targets.lock().unwrap().seats);
        assert!(matches!(
            store.seat_decision(thread),
            Ok(SeatDecision::NoRecord)
        ));
        visitor(SeatActivity::Resting);
        assert_eq!(drained(), BTreeSet::from([thread.to_owned()]));
        visitor(SeatActivity::Resting);
        assert!(drained().is_empty());
        visitor(SeatActivity::Working);
        assert_eq!(drained(), BTreeSet::from([thread.to_owned()]));
        visitor(SeatActivity::Resting);
        assert_eq!(drained(), BTreeSet::from([thread.to_owned()]));
    }
}
