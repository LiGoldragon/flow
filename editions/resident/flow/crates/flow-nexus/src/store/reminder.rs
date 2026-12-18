//! Reminders Flow keeps in its Memory, so a refresh of the reminded
//! metaflow or a restart of the Nexus keeps them.
//!
//! A Task is an order with its minutes, kept under the id Flow answered its
//! send with. When its minutes lapse with no Done naming it, its sender is
//! reminded, `TASK_REMINDERS` reminders in all, each a
//! `Reminder.{ RequestId String }` naming the task by its id with one short
//! line. A Done naming the task closes it.

use super::AnnouncesLaunchChanges;
use super::delivery_record_key::KeysDeliveryRecord;
use super::writer_version::StampsWrites as _;
use super::{FlowStore, StoreError};
use crate::flow_text::WritesFlowDatom as _;
pub(crate) use crate::generated::memory::{Due, Reminder, Sent};
use sema_engine::{
    Assertion, EngineRecord, FamilyName, KeyedMutation, MemoryDefinition, MemoryVersion, QueryPlan,
    RecordKey, Retraction, SchemaHash, TableDescriptor, TableName,
};
use signal_flow::Address;

pub(super) const REMINDER_TABLE_NAME: TableName = TableName::new("flow_nexus_reminders");
pub(super) const REMINDER_FAMILY: &str = "flow-nexus-reminder";
pub(super) const REMINDER_SCHEMA: &str = "flow-nexus-reminder-v3";

/// How many reminders an unanswered task gets: one, at its deadline, as
/// vision:flow-nexus:0 says the sender is reminded when the minutes pass.
pub const TASK_REMINDERS: i64 = 1;

/// The Minutes rule a Task meets at admission, and a default Minutes at
/// its Configure: above zero, and the deadline of its last reminder,
/// computed from `now` with checked arithmetic, inside the clock. No
/// policy maximum exists.
pub trait RulesMinutes {
    /// The interval between reminders in seconds, or why the Minutes is
    /// refused.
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
        interval
            .checked_mul(TASK_REMINDERS)
            .and_then(|seconds| now.checked_add(seconds))
            .ok_or(MinutesRefusal::Unreachable)?;
        Ok(interval)
    }
}

impl EngineRecord for Reminder {
    fn record_key(&self) -> RecordKey {
        RecordKey::new(self.delivery_id.record_key())
    }
}

impl MemoryDefinition for Reminder {
    fn memory_version() -> MemoryVersion {
        MemoryVersion::new(3)
    }

    fn schema_hash() -> SchemaHash {
        SchemaHash::for_label(REMINDER_SCHEMA)
    }
}

pub(super) trait DescribesReminderTable {
    fn descriptor() -> TableDescriptor<Reminder>;
}

impl DescribesReminderTable for Reminder {
    fn descriptor() -> TableDescriptor<Reminder> {
        TableDescriptor::new(
            REMINDER_TABLE_NAME,
            FamilyName::new(REMINDER_FAMILY),
            SchemaHash::for_label(REMINDER_SCHEMA),
        )
    }
}

/// One reminder due now: what to queue, and for whom.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DueReminder {
    /// The task's sender, as Flow recorded it when it admitted the task.
    pub address: Address,
    /// The task's own RequestId and one short line, never the task's text.
    pub reminder: flow_ethos::Reminder_Data,
}

/// The text a Task's sender is reminded with, as Flow seeds a Memory with it:
/// `{faculty}` stands for the recipient's faculty name and `{minutes}` for the
/// minutes since the Task was sent.
pub trait SeedsTaskReminderText {
    fn initial() -> Self;
}

impl SeedsTaskReminderText for meta_signal_flow::TaskReminderText {
    fn initial() -> Self {
        Self("The task to {faculty} has no Done after {minutes} minutes.".into())
    }
}

/// A configured text written for one reminder. Each placeholder is replaced
/// where the text holds it; a text with neither is written as it stands, and
/// what a placeholder is replaced with is never read for a placeholder.
pub trait WritesTaskReminder {
    fn written(&self, faculty: &str, minutes: i64) -> String;
}

impl WritesTaskReminder for meta_signal_flow::TaskReminderText {
    fn written(&self, faculty: &str, minutes: i64) -> String {
        const FACULTY: &str = "{faculty}";
        const MINUTES: &str = "{minutes}";
        let mut line = String::new();
        let mut rest = self.0.as_str();
        while let Some((at, placeholder)) = [FACULTY, MINUTES]
            .into_iter()
            .filter_map(|placeholder| rest.find(placeholder).map(|at| (at, placeholder)))
            .min_by_key(|(at, _)| *at)
        {
            line.push_str(&rest[..at]);
            line.push_str(&match placeholder {
                FACULTY => faculty.to_owned(),
                _ => minutes.to_string(),
            });
            rest = &rest[at + placeholder.len()..];
        }
        line.push_str(rest);
        line
    }
}

/// How a reminder names its task's recipient: the name of the faculty held at
/// its Address, as the one generated codec writes it, `{ Operation Commit }`;
/// an Address no faculty holds is written by the codec as the Address,
/// `{ Psyche committer Luna }`.
pub trait NamesReminderRecipient {
    fn recipient_name(&self, recipient: &Address) -> String;
}

impl NamesReminderRecipient for FlowStore {
    fn recipient_name(&self, recipient: &Address) -> String {
        use super::faculties::ReadsFaculties as _;
        match self.faculty_name(recipient) {
            Ok(Some(faculty)) => faculty.flow_datom(),
            Ok(None) => recipient.flow_datom(),
            Err(error) => {
                eprintln!(
                    "flow-nexus: the faculty at {recipient:?} is not read for a reminder: {error}"
                );
                recipient.flow_datom()
            }
        }
    }
}

/// The configured text of a Task's reminder, from the one row of its family.
pub trait ReadsTaskReminderText {
    fn task_reminder_text(&self) -> Result<meta_signal_flow::TaskReminderText, StoreError>;
}

impl ReadsTaskReminderText for FlowStore {
    fn task_reminder_text(&self) -> Result<meta_signal_flow::TaskReminderText, StoreError> {
        let rows = self
            .engine
            .match_records(QueryPlan::all(self.meta_configuration_tables.task_reminder))?;
        match rows.records() {
            [row] => Ok(row.task_reminder_text.clone()),
            _ => Err(StoreError::StateInvariant),
        }
    }
}

/// The reminder due at `now`, and its next state. A reminder that has
/// already sent `TASK_REMINDERS`, as one held from a release that sent more
/// may have, is spent: it sends nothing and falls due no more.
pub trait AdvancesReminder {
    /// `task` is the RequestId the task was answered with; `text` is the
    /// configured text and `recipient` the name the task's recipient is
    /// written by.
    fn advanced(
        &self,
        task: &flow_ethos::RequestId,
        now: i64,
        text: &meta_signal_flow::TaskReminderText,
        recipient: &str,
    ) -> (Option<DueReminder>, Option<Reminder>);
}

impl AdvancesReminder for Reminder {
    fn advanced(
        &self,
        task: &flow_ethos::RequestId,
        now: i64,
        text: &meta_signal_flow::TaskReminderText,
        recipient: &str,
    ) -> (Option<DueReminder>, Option<Reminder>) {
        if self.sent.0 >= TASK_REMINDERS {
            let spent = Reminder {
                due_option: None,
                ..self.clone()
            };
            return (None, Some(spent));
        }
        let sent = self.sent.0 + 1;
        let last = sent >= TASK_REMINDERS;
        let line = text.written(recipient, self.minutes.0 * sent);
        let next = Reminder {
            due_option: (!last).then(|| Due(now + self.minutes.0 * 60)),
            sent: Sent(sent),
            ..self.clone()
        };
        (
            Some(DueReminder {
                address: self.address.clone(),
                reminder: flow_ethos::Reminder_Data {
                    request_id: task.clone(),
                    string: line,
                },
            }),
            Some(next),
        )
    }
}

pub trait RecordsReminders {
    /// Holds a reminder; one already held under its key is replaced.
    fn hold_reminder(&self, reminder: Reminder) -> Result<(), StoreError>;
    /// The reminder held under `key`.
    fn reminder(&self, key: &str) -> Result<Option<Reminder>, StoreError>;
    /// Closes the reminder held under `key`; false when none is held.
    fn close_reminder(&self, key: &str) -> Result<bool, StoreError>;
    /// Every reminder due at or before `now`.
    fn due_reminders(&self, now: i64) -> Result<Vec<Reminder>, StoreError>;
    /// The earliest time after `now` a held reminder falls due, in Unix
    /// seconds.
    fn next_reminder_due(&self, now: i64) -> Result<Option<i64>, StoreError>;
}

impl RecordsReminders for FlowStore {
    fn hold_reminder(&self, reminder: Reminder) -> Result<(), StoreError> {
        if self.reminder(&reminder.delivery_id.record_key())?.is_some() {
            let key = RecordKey::new(reminder.delivery_id.record_key());
            self.engine
                .mutate_keyed(KeyedMutation::new(self.reminders, key, reminder))?;
        } else {
            self.engine
                .assert(Assertion::new(self.reminders, reminder))?;
        }
        self.reminder_changes.announce();
        Ok(())
    }

    fn reminder(&self, key: &str) -> Result<Option<Reminder>, StoreError> {
        Ok(self
            .engine
            .match_records(QueryPlan::key(
                self.reminders,
                RecordKey::new(key.to_owned()),
            ))?
            .records()
            .first()
            .cloned())
    }

    fn close_reminder(&self, key: &str) -> Result<bool, StoreError> {
        if self.reminder(key)?.is_none() {
            return Ok(false);
        }
        self.engine.retract(Retraction::new(
            self.reminders,
            RecordKey::new(key.to_owned()),
        ))?;
        self.reminder_changes.announce();
        Ok(true)
    }

    fn due_reminders(&self, now: i64) -> Result<Vec<Reminder>, StoreError> {
        Ok(self
            .engine
            .match_records(QueryPlan::all(self.reminders))?
            .records()
            .iter()
            .filter(|reminder| reminder.due_option.is_some_and(|due| due.0 <= now))
            .cloned()
            .collect())
    }

    fn next_reminder_due(&self, now: i64) -> Result<Option<i64>, StoreError> {
        Ok(self
            .engine
            .match_records(QueryPlan::all(self.reminders))?
            .records()
            .iter()
            .filter_map(|reminder| reminder.due_option.map(|due| due.0))
            .filter(|due| *due > now)
            .min())
    }
}

#[cfg(test)]
mod tests {
    use super::{
        AdvancesReminder, RecordsReminders, Reminder, SeedsTaskReminderText, TASK_REMINDERS,
        WritesTaskReminder,
    };
    use crate::store::delivery_record_key::KeysDeliveryRecord;
    use crate::store::{FlowStore, OpensFlowStore};
    use signal_flow::{Address, Aspect, Model};

    fn address(model: Model) -> Address {
        Address {
            aspect: Aspect::Psyche,
            topic: flow_ethos::Topic("flow".into()),
            model,
        }
    }

    #[test]
    fn a_task_is_reminded_once_and_told_no_failure() {
        let reminder = Reminder {
            delivery_id: flow_ethos::DeliveryId(1),
            address: address(Model::Sonnet),
            recipient: crate::generated::memory::Recipient(Address {
                aspect: Aspect::Field,
                topic: flow_ethos::Topic("core".into()),
                model: Model::Sol,
            }),
            minutes: flow_ethos::Minutes(10),
            due_option: Some(crate::generated::memory::Due(600)),
            sent: crate::generated::memory::Sent(0),
        };
        let task = flow_ethos::RequestId("k7ph".into());
        let text = <meta_signal_flow::TaskReminderText as SeedsTaskReminderText>::initial();
        let (due, next) = reminder.advanced(&task, 600, &text, "{ Field core Sol }");
        let due = due.expect("the first reminder is sent");
        assert_eq!(due.address, address(Model::Sonnet));
        let spent = next.expect("a task stays open for its Done");
        assert_eq!(spent.sent, crate::generated::memory::Sent(TASK_REMINDERS));
        assert_eq!(spent.due_option, None, "no second reminder falls due");
        assert_eq!(
            due.reminder,
            flow_ethos::Reminder_Data {
                request_id: task,
                string: "The task to { Field core Sol } has no Done after 10 minutes.".into(),
            },
            "the reminder names the task by its id, not by its text"
        );
        assert!(
            !due.reminder
                .string
                .contains(&flow_ethos::DeliveryId(1).record_key())
        );
    }

    /// A reminder held from a release that sent more, already past its
    /// count and still due, sends nothing and falls due no more.
    #[test]
    fn a_reminder_past_its_count_is_spent_without_a_notice() {
        let reminder = Reminder {
            delivery_id: flow_ethos::DeliveryId(1),
            address: address(Model::Sonnet),
            recipient: crate::generated::memory::Recipient(address(Model::Sol)),
            minutes: flow_ethos::Minutes(10),
            due_option: Some(crate::generated::memory::Due(1200)),
            sent: crate::generated::memory::Sent(2),
        };
        let text = <meta_signal_flow::TaskReminderText as SeedsTaskReminderText>::initial();
        let (due, next) = reminder.advanced(
            &flow_ethos::RequestId("k7ph".into()),
            1200,
            &text,
            "{ Mind flow Sol }",
        );
        assert_eq!(due, None);
        assert_eq!(
            next,
            Some(Reminder {
                due_option: None,
                ..reminder
            })
        );
    }

    #[test]
    fn a_reminder_is_kept_across_a_reopen_until_closed() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("flow.sema");
        let reminder = Reminder {
            delivery_id: flow_ethos::DeliveryId(1),
            address: address(Model::Opus),
            recipient: crate::generated::memory::Recipient(address(Model::Sonnet)),
            minutes: flow_ethos::Minutes(10),
            due_option: Some(crate::generated::memory::Due(5)),
            sent: crate::generated::memory::Sent(0),
        };
        {
            let store = FlowStore::open(&path).unwrap();
            store.hold_reminder(reminder.clone()).unwrap();
            assert!(store.due_reminders(4).unwrap().is_empty());
        }
        let store = FlowStore::open(&path).unwrap();
        assert_eq!(store.due_reminders(5).unwrap(), vec![reminder]);
        assert!(
            store
                .close_reminder(&flow_ethos::DeliveryId(1).record_key())
                .unwrap()
        );
        assert!(
            !store
                .close_reminder(&flow_ethos::DeliveryId(1).record_key())
                .unwrap()
        );
        assert!(store.due_reminders(9).unwrap().is_empty());
    }

    /// Each placeholder is replaced where the text holds it, once and in
    /// one pass; what replaces one is never read for another; a text with
    /// neither is written as it stands.
    #[test]
    fn a_text_is_written_by_its_placeholders_alone() {
        let text = |text: &str| meta_signal_flow::TaskReminderText(text.into());
        assert_eq!(
            text("{faculty}, {minutes}, {faculty}").written("{ Operation Commit }", 20),
            "{ Operation Commit }, 20, { Operation Commit }"
        );
        assert_eq!(
            text("Nothing here.").written("{ Code A }", 1),
            "Nothing here."
        );
        assert_eq!(text("").written("{ Code A }", 1), "");
        assert_eq!(
            text("{faculty} {minutes}").written("{minutes}", 5),
            "{minutes} 5",
            "a name that reads as a placeholder is written as a name"
        );
        assert_eq!(
            text("{unknown} {faculty").written("x", 1),
            "{unknown} {faculty"
        );
    }
}
