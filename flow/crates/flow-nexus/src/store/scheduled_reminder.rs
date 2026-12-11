//! Reminders asked for by `Remind.{ Faculty Minutes String }`: a flow's own
//! timer. Each is named by a request id minted when it is asked, bound to
//! the reminder until it is sent, and kept in Flow's Memory until its
//! minutes lapse, so a restart of the Nexus keeps it. When they lapse the
//! Faculty it names is sent `Reminder.{ RequestId String }`, and the id is
//! drawn again.

use super::logical_delivery::{MintsRequestIds, RequestBinding, RequestIdBinding};
use super::writer_version::StampsWrites as _;
use super::{AnnouncesLaunchChanges, FlowStore, StoreError};
pub(crate) use crate::generated::memory::ScheduledReminder;
use sema_engine::{
    EngineRecord, FamilyName, MemoryDefinition, MemoryVersion, QueryPlan, RecordKey, SchemaHash,
    TableDescriptor, TableName,
};
use signal_flow::{Faculty, Refusal, RequestId, SentBy};

pub(super) const SCHEDULED_REMINDER_TABLE_NAME: TableName =
    TableName::new("flow_nexus_scheduled_reminders");
pub(super) const SCHEDULED_REMINDER_FAMILY: &str = "flow-nexus-scheduled-reminder";
pub(super) const SCHEDULED_REMINDER_SCHEMA: &str = "flow-nexus-scheduled-reminder-v3";

/// The Minutes rule a Remind meets: above zero, and its deadline, computed
/// from `now` with checked arithmetic, inside the clock. No policy maximum
/// exists.
pub trait RulesMinutes {
    /// The minutes in seconds, or why the Minutes is refused.
    fn ruled_interval(&self, now: i64) -> Result<i64, signal_flow::MinutesRefusal>;
}

impl RulesMinutes for i64 {
    fn ruled_interval(&self, now: i64) -> Result<i64, signal_flow::MinutesRefusal> {
        use signal_flow::MinutesRefusal;
        if *self == 0 {
            return Err(MinutesRefusal::Zero);
        }
        if *self < 0 {
            return Err(MinutesRefusal::Negative);
        }
        let interval = self.checked_mul(60).ok_or(MinutesRefusal::Unreachable)?;
        now.checked_add(interval)
            .ok_or(MinutesRefusal::Unreachable)?;
        Ok(interval)
    }
}

impl EngineRecord for ScheduledReminder {
    fn record_key(&self) -> RecordKey {
        RecordKey::new(self.request_id.0.clone())
    }
}

impl MemoryDefinition for ScheduledReminder {
    fn memory_version() -> MemoryVersion {
        MemoryVersion::new(3)
    }

    fn schema_hash() -> SchemaHash {
        SchemaHash::for_label(SCHEDULED_REMINDER_SCHEMA)
    }
}

pub(super) trait DescribesScheduledReminderTable {
    fn descriptor() -> TableDescriptor<ScheduledReminder>;
}

impl DescribesScheduledReminderTable for ScheduledReminder {
    fn descriptor() -> TableDescriptor<ScheduledReminder> {
        TableDescriptor::new(
            SCHEDULED_REMINDER_TABLE_NAME,
            FamilyName::new(SCHEDULED_REMINDER_FAMILY),
            SchemaHash::for_label(SCHEDULED_REMINDER_SCHEMA),
        )
    }
}

pub(crate) trait SchedulesReminders {
    /// Mints the reminder's request id and keeps it, due at `due`, its id
    /// bound to it, in one commit; the refusal when no id can be drawn.
    fn schedule_reminder(
        &self,
        faculty: Faculty,
        sent_by: SentBy,
        due: i64,
        text: String,
    ) -> Result<Result<RequestId, Refusal>, StoreError>;
    /// The reminder `request_id` names, while it is not yet sent.
    #[cfg(test)]
    fn scheduled_reminder(
        &self,
        request_id: &RequestId,
    ) -> Result<Option<ScheduledReminder>, StoreError>;
    /// Every reminder due at `now`.
    fn due_scheduled_reminders(&self, now: i64) -> Result<Vec<ScheduledReminder>, StoreError>;
    /// The earliest time after `now` a reminder falls due.
    fn next_scheduled_reminder_due(&self, now: i64) -> Result<Option<i64>, StoreError>;
    /// Takes the reminder away, sent or refused when due, and its id with
    /// it, in one commit: the id is drawn again.
    fn retire_scheduled_reminder(&self, reminder: &ScheduledReminder) -> Result<(), StoreError>;
    /// Moves a kept reminder's due time, as its minutes lapsing would.
    #[cfg(test)]
    fn rewind_scheduled_reminder(&self, request_id: &RequestId, due: i64)
    -> Result<(), StoreError>;
}

impl SchedulesReminders for FlowStore {
    fn schedule_reminder(
        &self,
        faculty: Faculty,
        sent_by: SentBy,
        due: i64,
        text: String,
    ) -> Result<Result<RequestId, Refusal>, StoreError> {
        let _guard = self
            .logical_deliveries
            .write_gate
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let request_id = match self.mint_request_id()? {
            Ok(request_id) => request_id,
            Err(refusal) => return Ok(Err(refusal)),
        };
        let commit = self
            .engine
            .begin_atomic_commit()
            .assert(
                self.logical_deliveries.request_ids,
                RequestIdBinding {
                    request_id: request_id.clone(),
                    request_binding: RequestBinding::Scheduled,
                },
            )
            .assert(
                self.scheduled_reminders,
                ScheduledReminder {
                    request_id: request_id.clone(),
                    faculty,
                    sent_by,
                    due: crate::generated::memory::Due(due),
                    text: crate::generated::memory::Text(text),
                },
            );
        self.engine.commit_atomic(commit)?;
        self.reminder_changes.announce();
        Ok(Ok(request_id))
    }

    #[cfg(test)]
    fn scheduled_reminder(
        &self,
        request_id: &RequestId,
    ) -> Result<Option<ScheduledReminder>, StoreError> {
        Ok(self
            .engine
            .match_records(QueryPlan::key(
                self.scheduled_reminders,
                RecordKey::new(request_id.0.clone()),
            ))?
            .records()
            .first()
            .cloned())
    }

    fn due_scheduled_reminders(&self, now: i64) -> Result<Vec<ScheduledReminder>, StoreError> {
        Ok(self
            .engine
            .match_records(QueryPlan::all(self.scheduled_reminders))?
            .records()
            .iter()
            .filter(|reminder| reminder.due.0 <= now)
            .cloned()
            .collect())
    }

    fn next_scheduled_reminder_due(&self, now: i64) -> Result<Option<i64>, StoreError> {
        Ok(self
            .engine
            .match_records(QueryPlan::all(self.scheduled_reminders))?
            .records()
            .iter()
            .map(|reminder| reminder.due.0)
            .filter(|due| *due > now)
            .min())
    }

    fn retire_scheduled_reminder(&self, reminder: &ScheduledReminder) -> Result<(), StoreError> {
        let _guard = self
            .logical_deliveries
            .write_gate
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let commit = self.engine.begin_atomic_commit().retract(
            self.scheduled_reminders,
            RecordKey::new(reminder.request_id.0.clone()),
        );
        let commit = match self.request_binding(&reminder.request_id)? {
            Some(binding) if binding.request_binding == RequestBinding::Scheduled => commit
                .retract(
                    self.logical_deliveries.request_ids,
                    RecordKey::new(reminder.request_id.0.clone()),
                ),
            _ => commit,
        };
        self.engine.commit_atomic(commit)?;
        self.reminder_changes.announce();
        Ok(())
    }

    #[cfg(test)]
    fn rewind_scheduled_reminder(
        &self,
        request_id: &RequestId,
        due: i64,
    ) -> Result<(), StoreError> {
        let Some(mut reminder) = self.scheduled_reminder(request_id)? else {
            return Err(StoreError::StateInvariant);
        };
        reminder.due = crate::generated::memory::Due(due);
        self.engine.commit_atomic(
            self.engine
                .begin_atomic_commit()
                .mutate(self.scheduled_reminders, reminder),
        )?;
        Ok(())
    }
}
