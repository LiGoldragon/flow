//! A queue is emptied, forced or read by an operation of its own, asked by
//! anyone on the ordinary socket: Clear, ClearAll, Push, Queues and Hot; a
//! reminder is asked for with Remind.
//!
//! Each operation's name lives in the contract and in its one dispatch arm;
//! the methods here are named for what they do.

use crate::RunningNexus;
use crate::store::metaflow::{SleepsMetaflows, TakesLaunchFaculty};
use crate::store::queue_delivery::AccountsQueueDelivery;
use crate::store::turn_end::RecordsTurnEnds;
use crate::store::{ManagesMetaflowState, StoreError};
use crate::waking::{
    DrainsHeldSeats, HoldsWakingMetaflows, PushesAtPriority, RestsEndedAwake, SleepsAndWakesSeats,
};
use signal_flow::{
    Faculty, FacultyQueue, Output, Priority, Refusal, Remind_Data, RequestId, SentBy, Unknown_Data,
    Warmth,
};

pub trait OperatesOnRequestsAndQueues {
    /// Everything queued for `faculty` leaves its queue.
    fn clear(&self, faculty: &Faculty) -> Output;
    /// Every queue is emptied.
    fn clear_all(&self) -> Output;
    /// The whole queue of `faculty` is delivered now, as one message at
    /// `priority`; an Asleep metaflow is woken with it when it holds a
    /// request whose kind wakes it.
    fn push(&self, faculty: &Faculty, priority: &Priority) -> Output;
    /// Every queue that holds something, oldest first.
    fn queues(&self) -> Output;
    /// Every live flow's Faculty, by the minutes since its last turn ended.
    fn hot(&self) -> Output;
    /// Keeps a reminder for the Faculty `remind` names, sent from
    /// `sent_by` when its minutes lapse; answers the request id it is
    /// named by.
    fn remind(&self, remind: Remind_Data, sent_by: SentBy) -> Output;
}

/// The steps the operations share.
trait EmptiesQueues {
    /// Takes every request queued for `faculty` out of its queue, answering
    /// the ids that left. Called under the dispatch gate.
    fn withdraw_all(&self, faculty: &Faculty) -> Result<Vec<RequestId>, StoreError>;
    /// The request ids queued for `faculty` now.
    fn queued_ids(&self, faculty: &Faculty) -> Result<Vec<RequestId>, StoreError>;
}

impl EmptiesQueues for RunningNexus {
    fn withdraw_all(&self, faculty: &Faculty) -> Result<Vec<RequestId>, StoreError> {
        let Some(metaflow) = self.store.metaflow(faculty)? else {
            return Ok(Vec::new());
        };
        let mut withdrawn = Vec::new();
        for entry in metaflow.queue.0 {
            if let Ok(()) = self.store.withdraw_queued(faculty, &entry.delivery_id)? {
                withdrawn.push(entry.request_id);
            }
        }
        Ok(withdrawn)
    }

    fn queued_ids(&self, faculty: &Faculty) -> Result<Vec<RequestId>, StoreError> {
        Ok(self
            .store
            .metaflow(faculty)?
            .map(|metaflow| {
                metaflow
                    .queue
                    .0
                    .into_iter()
                    .map(|entry| entry.request_id)
                    .collect()
            })
            .unwrap_or_default())
    }
}

impl OperatesOnRequestsAndQueues for RunningNexus {
    fn clear(&self, faculty: &Faculty) -> Output {
        let _turn = self
            .dispatch_gate
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        match self.store.metaflow(faculty) {
            Ok(Some(_)) => {}
            Ok(None) => {
                return Output::Refused(Refusal::Unknown(Unknown_Data::Faculty(faculty.clone())));
            }
            Err(error) => return Output::Refused(Refusal::Store(error.to_string())),
        }
        match self.withdraw_all(faculty) {
            Ok(withdrawn) => Output::Cleared(withdrawn),
            Err(error) => Output::Refused(Refusal::Store(error.to_string())),
        }
    }

    fn clear_all(&self) -> Output {
        let _turn = self
            .dispatch_gate
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let metaflows = match self.store.list_metaflows() {
            Ok(metaflows) => metaflows,
            Err(error) => return Output::Refused(Refusal::Store(error.to_string())),
        };
        let mut withdrawn = Vec::new();
        for metaflow in metaflows {
            match self.withdraw_all(&metaflow.faculty) {
                Ok(mut ids) => withdrawn.append(&mut ids),
                Err(error) => return Output::Refused(Refusal::Store(error.to_string())),
            }
        }
        Output::AllCleared(withdrawn)
    }

    fn push(&self, faculty: &Faculty, priority: &Priority) -> Output {
        let (before, asleep, lease) = {
            let _turn = self
                .dispatch_gate
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            self.rest_ended_awake(faculty);
            let metaflow = match self.store.metaflow(faculty) {
                Ok(Some(metaflow)) => metaflow,
                Ok(None) => {
                    return Output::Refused(Refusal::Unknown(Unknown_Data::Faculty(
                        faculty.clone(),
                    )));
                }
                Err(error) => return Output::Refused(Refusal::Store(error.to_string())),
            };
            if metaflow.queue.0.is_empty() {
                return Output::Pushed(Vec::new());
            }
            let before = metaflow
                .queue
                .0
                .iter()
                .map(|entry| entry.request_id.clone())
                .collect::<Vec<_>>();
            // Each entry wakes an Asleep metaflow by its own kind and the
            // mark its admission recorded (`request_waking`); a Push adds no
            // mark, so a queue of Notices leaves the metaflow asleep.
            let asleep = metaflow.state == flow_ethos::State::Asleep;
            let lease = if asleep {
                None
            } else {
                self.waking.hold(faculty)
            };
            (before, asleep, lease)
        };
        if let Some(lease) = lease {
            let _ = self.drain_all_held(faculty.clone(), &lease.pushed_at(priority.clone()));
        }
        if asleep {
            self.wake_due(faculty.clone());
        }
        match self.queued_ids(faculty) {
            Ok(after) => Output::Pushed(
                before
                    .into_iter()
                    .filter(|request_id| !after.contains(request_id))
                    .collect(),
            ),
            Err(error) => Output::Refused(Refusal::Store(error.to_string())),
        }
    }

    fn queues(&self) -> Output {
        use crate::message_projection::ProjectsReading;
        let metaflows = match self.store.list_metaflows() {
            Ok(metaflows) => metaflows,
            Err(error) => return Output::Refused(Refusal::Store(error.to_string())),
        };
        Output::Queues(
            metaflows
                .into_iter()
                .filter(|metaflow| !metaflow.queue.0.is_empty())
                .map(|metaflow| FacultyQueue {
                    // Each as it would land in the prompt: its sender, id
                    // and body.
                    reading_vector: metaflow
                        .queue
                        .0
                        .iter()
                        .map(ProjectsReading::reading)
                        .collect(),
                    faculty: metaflow.faculty,
                })
                .collect(),
        )
    }

    fn hot(&self) -> Output {
        use crate::reminding::CountsUnixSeconds;
        let metaflows = match self.store.list_metaflows() {
            Ok(metaflows) => metaflows,
            Err(error) => return Output::Refused(Refusal::Store(error.to_string())),
        };
        let now = std::time::SystemTime::now().seconds_since_epoch();
        let mut warm = Vec::new();
        for metaflow in metaflows {
            let flow_ethos::State::Awake(flow_id) = &metaflow.state else {
                continue;
            };
            match self.store.flow_is_live(&flow_id.0) {
                Ok(true) => {}
                Ok(false) => continue,
                Err(error) => return Output::Refused(Refusal::Store(error.to_string())),
            }
            let minutes = match self.store.last_turn_end_of(&metaflow.faculty) {
                // The last turn end held is this flow's own, not a
                // predecessor's.
                Ok(Some(turn_end)) if &turn_end.flow_id == flow_id => Some(flow_ethos::Minutes(
                    now.saturating_sub(turn_end.observed_at.0).max(0) / 60,
                )),
                Ok(_) => None,
                Err(error) => return Output::Refused(Refusal::Store(error.to_string())),
            };
            warm.push(Warmth {
                faculty: metaflow.faculty,
                minutes_option: minutes,
            });
        }
        // A flow none of whose turns has ended yet is the warmest.
        warm.sort_by_key(|warmth| warmth.minutes_option.as_ref().map(|minutes| minutes.0));
        Output::Hot(warm)
    }

    fn remind(&self, remind: Remind_Data, sent_by: SentBy) -> Output {
        use crate::reminding::CountsUnixSeconds;
        use crate::store::scheduled_reminder::{RulesMinutes, SchedulesReminders};
        let faculty = remind.faculty;
        let now = std::time::SystemTime::now().seconds_since_epoch();
        // A reminder's Minutes is above zero, and its deadline inside the
        // clock.
        let interval = match remind.minutes.0.ruled_interval(now) {
            Ok(interval) => interval,
            Err(refusal) => return Output::Refused(Refusal::MinutesRefused(refusal)),
        };
        let due = now.saturating_add(interval);
        let _turn = self
            .dispatch_gate
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        match self.store.metaflow(&faculty) {
            Ok(Some(_)) => {}
            Ok(None) => {
                return Output::Refused(Refusal::Unknown(Unknown_Data::Faculty(faculty)));
            }
            Err(error) => return Output::Refused(Refusal::Store(error.to_string())),
        }
        match self
            .store
            .schedule_reminder(faculty, sent_by, due, remind.string)
        {
            Ok(Ok(request_id)) => Output::Reminded(request_id),
            Ok(Err(refusal)) => Output::Refused(refusal),
            Err(error) => Output::Refused(Refusal::Store(error.to_string())),
        }
    }
}
