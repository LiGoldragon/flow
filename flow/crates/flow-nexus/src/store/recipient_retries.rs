//! An already committed lock retraction names its exact recipient. An
//! authoritative Alive change names its exact seat. Neither the initial
//! snapshot nor a general store notification is a reason to retry a Faculty.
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
use flow_ethos::{Faculty, State};
use sema_engine::{
    DeltaKind, QueryPlan, SinkError, SubscriptionDeliveryMode, SubscriptionEvent, SubscriptionSink,
};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, Mutex};

#[derive(Default)]
struct Targets {
    faculties: BTreeMap<String, Faculty>,
    seats: BTreeSet<String>,
    active: BTreeSet<String>,
    route_ready: BTreeMap<String, String>,
}
#[derive(Default)]
pub(crate) struct RecipientRetries {
    targets: Mutex<Targets>,
    changes: LaunchChanges,
    #[cfg(test)]
    completed: Mutex<Vec<Faculty>>,
    #[cfg(test)]
    completion: LaunchChanges,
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
            let faculty = delta.record().lock.second_faculty.clone();
            let mut targets = self
                .retries
                .targets
                .lock()
                .unwrap_or_else(|e| e.into_inner());
            targets
                .faculties
                .insert(FlowStore::faculty_record_key(&faculty), faculty);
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
/// A retry kept for a faculty follows it to its new name.
pub(crate) trait MovesRecipientRetries {
    /// Keeps every retry kept at `from`, and the route ready there, at
    /// `to`. A retry already taken at `from` finds no metaflow there, so
    /// `to` is kept for another.
    fn moves(&self, from: &Faculty, to: &Faculty);
}
impl MovesRecipientRetries for RecipientRetries {
    fn moves(&self, from: &Faculty, to: &Faculty) {
        let from_key = FlowStore::faculty_record_key(from);
        let to_key = FlowStore::faculty_record_key(to);
        if from_key == to_key {
            return;
        }
        let mut targets = self.targets.lock().unwrap_or_else(|e| e.into_inner());
        let mut moved = false;
        if let Some(flow_id) = targets.route_ready.remove(&from_key) {
            targets.route_ready.insert(to_key.clone(), flow_id);
            moved = true;
        }
        if targets.faculties.remove(&from_key).is_some() || targets.active.contains(&from_key) {
            targets.faculties.insert(to_key, to.clone());
            moved = true;
        }
        drop(targets);
        if moved {
            self.changes.announce();
        }
    }
}
pub trait RetriesRecipients {
    fn route_ready(&self, faculty: &Faculty, flow_id: &str);
    fn watch_recipient_retries(&self) -> Result<(), StoreError>;
    fn serve_recipient_retries(&self);
}
trait DispatchesRecipientRetries {
    fn ready_recipients(&self) -> Vec<(String, Faculty)>;
    fn retry_recipient(&self, faculty: &Faculty);
}
impl DispatchesRecipientRetries for RunningNexus {
    fn ready_recipients(&self) -> Vec<(String, Faculty)> {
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
                    .map(|r| r.faculty)
            })
            .collect::<Vec<_>>();
        let mut targets = retries.targets.lock().unwrap_or_else(|e| e.into_inner());
        for faculty in resolved {
            targets
                .faculties
                .insert(FlowStore::faculty_record_key(&faculty), faculty);
        }
        let mut ready = Vec::new();
        for (key, faculty) in std::mem::take(&mut targets.faculties) {
            if targets.active.insert(key.clone()) {
                ready.push((key, faculty));
            } else {
                targets.faculties.insert(key, faculty);
            }
        }
        ready
    }
    fn retry_recipient(&self, faculty: &Faculty) {
        let _effect = self.waking.effect(faculty.clone());
        {
            let _turn = self.dispatch_gate.lock().unwrap_or_else(|e| e.into_inner());
            if self.held()
                || self.permaflow_held(faculty.clone())
                || !matches!(self.store.stored_metaflow_lock(faculty), Ok(None))
            {
                return;
            }
            let Ok(Some(row)) = self.store.metaflow(faculty) else {
                return;
            };
            let route = self
                .store
                .recipient_retries
                .targets
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .route_ready
                .remove(&FlowStore::faculty_record_key(faculty));
            if let State::Awake(id) = &row.state
                && route.as_deref() == Some(id.0.as_str())
                && crate::waking::ReadsRestedRefresh::settlement_due_on_route(self, &id.0, faculty)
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
        self.wake_due(faculty.clone());
    }
}

impl RetriesRecipients for RunningNexus {
    fn route_ready(&self, faculty: &Faculty, flow_id: &str) {
        let retries = &self.store.recipient_retries;
        let key = FlowStore::faculty_record_key(faculty);
        let mut targets = retries.targets.lock().unwrap_or_else(|e| e.into_inner());
        targets.route_ready.insert(key.clone(), flow_id.to_string());
        targets.faculties.insert(key, faculty.clone());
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
                for (key, faculty) in self.ready_recipients() {
                    scope.spawn(move || {
                        self.retry_recipient(&faculty);
                        #[cfg(test)]
                        {
                            retries.completed.lock().unwrap().push(faculty);
                            retries.completion.announce();
                        }
                        let mut targets = retries.targets.lock().unwrap_or_else(|e| e.into_inner());
                        targets.active.remove(&key);
                        if targets.faculties.contains_key(&key) {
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
    fn completed_recipients(&self) -> Vec<Faculty>;
    fn active_with_followup(&self, faculty: &Faculty) -> bool;
    fn completed_by(&self, faculties: &[Faculty], deadline: std::time::Instant) -> bool;
}
#[cfg(test)]
impl ObservesRetryCompletion for FlowStore {
    fn active_with_followup(&self, faculty: &Faculty) -> bool {
        let key = Self::faculty_record_key(faculty);
        let targets = self.recipient_retries.targets.lock().unwrap();
        targets.active.contains(&key) && targets.faculties.contains_key(&key)
    }
    fn completed_recipients(&self) -> Vec<Faculty> {
        self.recipient_retries.completed.lock().unwrap().clone()
    }
    fn completed_by(&self, faculties: &[Faculty], deadline: std::time::Instant) -> bool {
        self.recipient_retries
            .completion
            .until_holds(deadline, &mut || {
                let completed = self.recipient_retries.completed.lock().unwrap();
                faculties.iter().all(|faculty| completed.contains(faculty))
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

    /// A registered thread's observation is its seat change like any other:
    /// the first row and each later change schedule its recipient once, so a
    /// Send queued to it drains when it comes to rest.
    #[test]
    fn a_registered_codex_observation_schedules_a_recipient_retry() {
        let (_directory, store) = opened();
        let sink = &store.recipient_retries;
        let thread = "received";
        let drained = || std::mem::take(&mut sink.targets.lock().unwrap().seats);
        for activity in [SeatActivity::Working, SeatActivity::Resting] {
            let standing = SeatStanding::Alive(activity);
            store
                .record_observation(thread, Some(standing.clone()))
                .unwrap();
            assert!(matches!(
                store.seat_decision(thread),
                Ok(SeatDecision::Observed(state)) if state == standing
            ));
            assert_eq!(drained(), BTreeSet::from([thread.to_owned()]));
        }
    }

    /// An observation is a seat change: the first row, with no row before it,
    /// and each later change schedule its recipient once; a repeated record
    /// of an unchanged standing commits nothing.
    #[test]
    fn a_codex_observation_schedules_one_recipient_retry_per_change() {
        let (_directory, store) = opened();
        let sink = &store.recipient_retries;
        let thread = "visitor";
        let visitor = |activity| {
            store
                .record_observation(thread, Some(SeatStanding::Alive(activity)))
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
