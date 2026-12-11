//! Rename rekeys: a faculty is given another name in one commit. It keeps its
//! identity, its native session, its live bindings and link, its queue, the
//! requests it sent and was sent, its reminders and its handovers: every
//! record keyed by its name or holding it is re-keyed or rewritten, and what
//! is history is left as it was. The name it leaves stays its own, in the
//! directory's Former.
//!
//! The commit writes each (table, key) once: a record keyed by the name is
//! retracted under it and asserted under the new one, and a record that
//! only holds it is mutated. The queue of every other faculty that holds a
//! request the renamed faculty sent is one such mutation.

use super::attempt_membership::KeepsAttemptMemberships;
use super::delivery_retirement::MovesReceivingSeats;
use super::faculties::{ChecksRename, TakesName};
use super::fresh_launch::TracksFreshLaunches;
use super::metaflow::SleepsMetaflows;
use super::ordered_replacement::OrdersReplacements;
use super::pending_handover::RecordsPendingHandovers;
use super::restart::RecordsRestarts;
use super::successor::OwesSuccessors;
use super::turn_end::KeysFacultyTurnEnd;
use super::*;
use crate::assignment_authority::OrdersAssignmentEffects;
use crate::generated::memory::{
    CurrentLogicalDelivery, LogicalDeliveryCounter, LogicalDeliveryEvent, NextCursor, TurnEndKey,
};
use crate::handover_observation::ObservesHandoverRetirement;
use flow_ethos::{QueueEntry, SentBy};
use meta_signal_flow::{ConfigurationChange, QueueEvidence};
use sema_engine::AtomicCommit;
use signal_flow::{DeliveryCursor, FlowId, RetirementObservationFailure};

/// The Faculty a faculty leaves and the one it is moved to.
struct Move {
    from: Faculty,
    to: Faculty,
}

impl Move {
    fn faculty(&self, faculty: &mut Faculty) -> bool {
        if *faculty == self.from {
            *faculty = self.to.clone();
            true
        } else {
            false
        }
    }

    fn sent_by(&self, sent_by: &mut SentBy) -> bool {
        match sent_by {
            SentBy::Sender(sender) => self.faculty(sender),
            _ => false,
        }
    }

    fn entry(&self, entry: &mut QueueEntry) -> bool {
        self.sent_by(&mut entry.sent_by)
    }

    fn evidence(&self, evidence: &mut QueueEvidence) -> bool {
        match evidence {
            QueueEvidence::Logical(entry) => self.entry(entry),
            QueueEvidence::Legacy(legacy) => self.sent_by(&mut legacy.sent_by),
        }
    }

    fn mentions(&self, faculty: &Faculty, sent_by: &SentBy) -> bool {
        *faculty == self.from || matches!(sent_by, SentBy::Sender(sender) if *sender == self.from)
    }
}

/// A copy of `row` moved by `change`, or none when `change` found nothing
/// of the Faculty in it.
fn moved<R: Clone>(row: &R, change: impl FnOnce(&mut R) -> bool) -> Option<R> {
    let mut copy = row.clone();
    change(&mut copy).then_some(copy)
}

/// A record as it stands at the new Faculty, if the old one is in it.
trait Rekeyed: Sized {
    fn rekeyed(&self, step: &Move) -> Option<Self>;
}

impl Rekeyed for StoredMetaflow {
    fn rekeyed(&self, step: &Move) -> Option<Self> {
        moved(self, |row| {
            let mut changed = step.faculty(&mut row.metaflow.faculty);
            for entry in &mut row.metaflow.queue.0 {
                changed |= step.entry(entry);
            }
            changed
        })
    }
}

impl Rekeyed for metaflow_declaration::StoredMetaMetaflowConfiguration {
    fn rekeyed(&self, step: &Move) -> Option<Self> {
        moved(self, |row| {
            step.faculty(&mut row.configure_metaflow.faculty)
        })
    }
}

impl Rekeyed for StoredMetaflowLock {
    fn rekeyed(&self, step: &Move) -> Option<Self> {
        moved(self, |row| {
            let first = step.faculty(&mut row.lock.first_faculty);
            let second = step.faculty(&mut row.lock.second_faculty);
            first || second
        })
    }
}

impl Rekeyed for StoredMetaflowProcess {
    fn rekeyed(&self, step: &Move) -> Option<Self> {
        moved(self, |row| step.faculty(&mut row.faculty))
    }
}

impl Rekeyed for crate::generated::memory::StoredPermaflowHold {
    fn rekeyed(&self, step: &Move) -> Option<Self> {
        moved(self, |row| step.faculty(&mut row.faculty))
    }
}

impl Rekeyed for crate::generated::memory::HandoverMemory {
    fn rekeyed(&self, step: &Move) -> Option<Self> {
        moved(self, |row| step.faculty(&mut row.faculty))
    }
}

impl Rekeyed for crate::generated::memory::HandoverReminder {
    fn rekeyed(&self, step: &Move) -> Option<Self> {
        moved(self, |row| step.faculty(&mut row.faculty))
    }
}

impl Rekeyed for StoredHeartbeatStanding {
    fn rekeyed(&self, step: &Move) -> Option<Self> {
        moved(self, |row| step.faculty(&mut row.faculty))
    }
}

/// Only the row of the Faculty is moved; the row of each harness is the
/// last turn end of its harness, which is history.
impl Rekeyed for crate::generated::memory::TurnEndRecord {
    fn rekeyed(&self, step: &Move) -> Option<Self> {
        if self.turn_end_key.0 != step.from.turn_end_key() {
            return None;
        }
        moved(self, |row| {
            row.turn_end_key = TurnEndKey(step.to.turn_end_key());
            step.faculty(&mut row.turn_end.faculty);
            true
        })
    }
}

impl Rekeyed for StoredMetaHarnessFlagsConfiguration {
    fn rekeyed(&self, step: &Move) -> Option<Self> {
        moved(self, |row| {
            step.faculty(&mut row.configure_harness_flags.faculty)
        })
    }
}

impl Rekeyed for StoredMetaProtectedFacultyConfiguration {
    fn rekeyed(&self, step: &Move) -> Option<Self> {
        moved(self, |row| step.faculty(&mut row.faculty))
    }
}

impl Rekeyed for StoredMetaPresentationFacultyConfiguration {
    fn rekeyed(&self, step: &Move) -> Option<Self> {
        moved(self, |row| step.faculty(&mut row.faculty))
    }
}

/// The renamed faculty's entry takes its new name and keeps the one it
/// leaves in Former; its id, its model and its server are as they were.
impl Rekeyed for faculties::StoredFaculty {
    fn rekeyed(&self, step: &Move) -> Option<Self> {
        (self.entry.faculty == step.from).then(|| faculties::StoredFaculty {
            entry: self.entry.renamed(step.to.clone()),
        })
    }
}

impl Rekeyed for crate::generated::memory::StoredDeliveryRequest {
    fn rekeyed(&self, step: &Move) -> Option<Self> {
        moved(self, |row| {
            let recipient = step.faculty(&mut row.faculty);
            let sender = step.evidence(&mut row.queue_evidence);
            recipient || sender
        })
    }
}

impl Rekeyed for crate::generated::memory::QueueDeliveryAttempt {
    fn rekeyed(&self, step: &Move) -> Option<Self> {
        moved(self, |row| {
            let recipient = step.faculty(&mut row.faculty);
            let sender = step.evidence(&mut row.queue_evidence);
            recipient || sender
        })
    }
}

impl Rekeyed for crate::generated::memory::LogicalDeliveryPurpose {
    fn rekeyed(&self, step: &Move) -> Option<Self> {
        moved(self, |row| step.faculty(&mut row.faculty))
    }
}

impl Rekeyed for crate::generated::memory::SimplifiedReplyBinding {
    fn rekeyed(&self, step: &Move) -> Option<Self> {
        moved(self, |row| {
            let source = step.faculty(&mut row.source.0);
            let recipient = step.faculty(&mut row.recipient.0);
            source || recipient
        })
    }
}

impl Rekeyed for crate::generated::memory::DeliverCall {
    fn rekeyed(&self, step: &Move) -> Option<Self> {
        moved(self, |row| step.faculty(&mut row.sender.0))
    }
}

impl Rekeyed for crate::generated::memory::ScheduledReminder {
    fn rekeyed(&self, step: &Move) -> Option<Self> {
        moved(self, |row| {
            let reminded = step.faculty(&mut row.faculty);
            let asked = step.sent_by(&mut row.sent_by);
            reminded || asked
        })
    }
}

impl Rekeyed for crate::generated::memory::PendingReap {
    fn rekeyed(&self, step: &Move) -> Option<Self> {
        moved(self, |row| step.faculty(&mut row.faculty))
    }
}

impl Rekeyed for ResponderAuthority {
    fn rekeyed(&self, step: &Move) -> Option<Self> {
        moved(self, |row| {
            let relocated = step.faculty(&mut row.faculty);
            let role = step.faculty(&mut row.role.faculty);
            relocated || role
        })
    }
}

impl Rekeyed for crate::generated::memory::Flow {
    fn rekeyed(&self, step: &Move) -> Option<Self> {
        moved(self, |row| step.faculty(&mut row.faculty))
    }
}

impl Rekeyed for StoredLaunchAttempt {
    fn rekeyed(&self, step: &Move) -> Option<Self> {
        moved(self, |row| {
            step.faculty(&mut row.launch_attempt.launch_profile.faculty)
        })
    }
}

impl Rekeyed for StoredMetaHeartbeatConfiguration {
    fn rekeyed(&self, step: &Move) -> Option<Self> {
        moved(self, |row| {
            let mut changed = false;
            for recipient in &mut row.heartbeat_config.heartbeat_recipients.0 {
                changed |= step.faculty(recipient);
            }
            changed
        })
    }
}

impl Rekeyed for StoredMetaInvestigationConfiguration {
    fn rekeyed(&self, step: &Move) -> Option<Self> {
        moved(self, |row| step.faculty(&mut row.faculty))
    }
}

/// A meta faculty stays meta under its new name.
impl Rekeyed for StoredMetaNexusConfiguration {
    fn rekeyed(&self, step: &Move) -> Option<Self> {
        moved(self, |row| {
            let mut changed = false;
            for faculty in &mut row.configure_nexus.meta_faculties.0 {
                changed |= step.faculty(faculty);
            }
            changed
        })
    }
}

/// The delivery configuration a store with no configuration snapshot reads
/// its meta faculties from.
impl Rekeyed for DeliveryConfiguration {
    fn rekeyed(&self, step: &Move) -> Option<Self> {
        moved(self, |row| {
            let mut changed = false;
            for faculty in &mut row.meta_faculties.0 {
                changed |= step.faculty(faculty);
            }
            changed
        })
    }
}

impl Rekeyed for down::DownRecord {
    fn rekeyed(&self, step: &Move) -> Option<Self> {
        moved(self, |row| step.faculty(&mut row.faculty))
    }
}

impl Rekeyed for down::ImplicitDownStart {
    fn rekeyed(&self, step: &Move) -> Option<Self> {
        moved(self, |row| step.faculty(&mut row.faculty))
    }
}

impl Rekeyed for unregistration::UnregisteredSeat {
    fn rekeyed(&self, step: &Move) -> Option<Self> {
        moved(self, |row| step.faculty(&mut row.faculty))
    }
}

impl Rekeyed for crate::generated::memory::PendingHandover {
    fn rekeyed(&self, step: &Move) -> Option<Self> {
        moved(self, |row| step.faculty(&mut row.faculty))
    }
}

impl Rekeyed for successor::SuccessorIntent {
    fn rekeyed(&self, step: &Move) -> Option<Self> {
        moved(self, |row| step.faculty(&mut row.faculty))
    }
}

impl Rekeyed for ordered_replacement::OrderedReplacement {
    fn rekeyed(&self, step: &Move) -> Option<Self> {
        use crate::generated::memory::ReplacementOrder;
        moved(self, |row| {
            let ordered = step.faculty(&mut row.faculty);
            let launch = match &mut row.replacement_order {
                ReplacementOrder::Launch(launch) => {
                    step.faculty(&mut launch.launch_profile.faculty)
                }
                _ => false,
            };
            ordered || launch
        })
    }
}

impl Rekeyed for crate::generated::memory::FreshLaunchCohort {
    fn rekeyed(&self, step: &Move) -> Option<Self> {
        moved(self, |row| step.faculty(&mut row.faculty))
    }
}

impl Rekeyed for faculty_hold::FacultyHold {
    fn rekeyed(&self, step: &Move) -> Option<Self> {
        moved(self, |row| {
            let held = step.faculty(&mut row.faculty);
            let metaflow = match &mut row.metaflow_option {
                Some(metaflow) => {
                    let mut changed = step.faculty(&mut metaflow.faculty);
                    for entry in &mut metaflow.queue.0 {
                        changed |= step.entry(entry);
                    }
                    changed
                }
                None => false,
            };
            held || metaflow
        })
    }
}

impl Rekeyed for unbegun_launch::UnbegunLaunch {
    fn rekeyed(&self, step: &Move) -> Option<Self> {
        moved(self, |row| step.faculty(&mut row.profile.faculty))
    }
}

impl Rekeyed for restart::StoredRestart {
    fn rekeyed(&self, step: &Move) -> Option<Self> {
        moved(self, |row| step.faculty(&mut row.restart_record.faculty))
    }
}

impl Rekeyed for crate::generated::memory::CallerOnlyRegistration {
    fn rekeyed(&self, step: &Move) -> Option<Self> {
        moved(self, |row| step.faculty(&mut row.faculty))
    }
}

impl Rekeyed for compaction::Compaction {
    fn rekeyed(&self, step: &Move) -> Option<Self> {
        moved(self, |row| match &mut row.faculty_option {
            Some(faculty) => step.faculty(faculty),
            None => false,
        })
    }
}

/// Stages the rewrite of every row of `table` that holds the old Faculty:
/// a row whose key changes is retracted and asserted, the others mutated.
macro_rules! rewrite_table {
    ($store:expr, $commit:ident, $table:expr, $step:expr) => {
        for old in $store
            .engine
            .match_records(QueryPlan::all($table))?
            .records()
        {
            if let Some(new) = old.rekeyed($step) {
                $commit = if new.record_key() == old.record_key() {
                    $commit.mutate($table, new)
                } else {
                    $commit
                        .retract($table, old.record_key())
                        .assert($table, new)
                };
            }
        }
    };
}

/// Whether a record is held under `key`.
macro_rules! holds_key {
    ($store:expr, $table:expr, $key:expr) => {
        !$store
            .engine
            .match_records(QueryPlan::key($table, $key))?
            .records()
            .is_empty()
    };
}

/// A Rename of one faculty, in one commit.
pub(crate) trait RenamesFaculties {
    /// Gives the faculty `name` names, by its name or one it has had, the
    /// name `to`: the directory keeps the name it leaves in Former, and
    /// every record keyed by the old name or holding it is rewritten under
    /// the new one. Refused when no faculty answers to `name`, when `to` is
    /// not admitted as a name, when another faculty holds it, or when any
    /// record is held under it already. The name a faculty already bears is
    /// written nowhere.
    fn rename_faculty(
        &self,
        name: &Faculty,
        to: &Faculty,
    ) -> Result<ConfigurationCommit, StoreError>;
}

/// The Configure that renames a faculty: a Rename, or an Amend of a
/// permaflow's name.
pub(crate) trait NamesRename {
    /// The name given and the name it is given, when the change renames.
    fn renaming(&self) -> Option<(&Faculty, &Faculty)>;
}

impl NamesRename for ConfigurationChange {
    fn renaming(&self) -> Option<(&Faculty, &Faculty)> {
        use meta_signal_flow::Change;
        match self {
            ConfigurationChange::Rename(rename) => {
                Some((&rename.first_faculty, &rename.second_faculty))
            }
            ConfigurationChange::Amend(amendment) => match &amendment.change {
                Change::Name(name) => Some((&amendment.faculty, name)),
                _ => None,
            },
            _ => None,
        }
    }
}

trait ChecksRekey {
    /// Whether any record is held under `faculty`, as its key or as the
    /// faculty a pending effect is owed to: no merge is made.
    fn holds_anything_at(&self, faculty: &Faculty) -> Result<bool, StoreError>;
    fn has_pending_at(&self, faculty: &Faculty) -> Result<bool, StoreError>;
}

trait StagesRekey {
    fn stage_rekey(
        &self,
        step: &Move,
        commit: AtomicCommit,
        faculty_flows: &[FlowId],
    ) -> Result<AtomicCommit, StoreError>;
    fn stage_rekeyed_deliveries(
        &self,
        step: &Move,
        commit: AtomicCommit,
    ) -> Result<AtomicCommit, StoreError>;
    fn stage_rekeyed_attempts(
        &self,
        step: &Move,
        commit: AtomicCommit,
    ) -> Result<AtomicCommit, StoreError>;
    fn stage_rekeyed_roles(
        &self,
        step: &Move,
        commit: AtomicCommit,
        faculty_flows: &[FlowId],
    ) -> Result<AtomicCommit, StoreError>;
}

impl ChecksRekey for FlowStore {
    fn has_pending_at(&self, faculty: &Faculty) -> Result<bool, StoreError> {
        Ok(self.pending_handover(faculty)?.is_some()
            || self.successor_intent(faculty)?.is_some()
            || self.ordered_replacement(faculty)?.is_some()
            || self.fresh_cohort(faculty)?.is_some()
            || self
                .engine
                .match_records(QueryPlan::all(self.unbegun_launches))?
                .records()
                .iter()
                .any(|launch| launch.profile.faculty == *faculty)
            || self
                .restart_records()?
                .iter()
                .any(|record| record.faculty == *faculty)
            || self
                .engine
                .match_records(QueryPlan::all(self.faculty_holds))?
                .records()
                .iter()
                .any(|hold| hold.faculty == *faculty))
    }

    fn holds_anything_at(&self, faculty: &Faculty) -> Result<bool, StoreError> {
        let key = || key_of(faculty);
        Ok(holds_key!(self, self.metaflows, key())
            || holds_key!(self, self.meta_configuration_tables.metaflows, key())
            || holds_key!(self, self.metaflow_processes, key())
            || holds_key!(self, self.metaflow_locks, key())
            || holds_key!(self, self.permaflow_holds, key())
            || holds_key!(self, self.handovers, key())
            || holds_key!(self, self.heartbeat_standings, key())
            || holds_key!(self, self.down_permaflows, key())
            || holds_key!(self, self.implicit_down_starts, key())
            || holds_key!(self, self.unregistered_seats, key())
            || holds_key!(self, self.meta_configuration_tables.harness_flags, key())
            || holds_key!(
                self,
                self.meta_configuration_tables.protected_faculties,
                key()
            )
            || holds_key!(
                self,
                self.meta_configuration_tables.presentation_faculties,
                key()
            )
            || holds_key!(self, self.turn_ends, RecordKey::new(faculty.turn_end_key()))
            || self.has_pending_at(faculty)?
            || self
                .engine
                .match_records(QueryPlan::all(self.handover_reminders))?
                .records()
                .iter()
                .any(|reminder| reminder.faculty == *faculty)
            || self
                .engine
                .match_records(QueryPlan::all(self.caller_only.registrations))?
                .records()
                .iter()
                .any(|registration| registration.faculty == *faculty))
    }
}

fn key_of(faculty: &Faculty) -> RecordKey {
    RecordKey::new(FlowStore::faculty_record_key(faculty))
}

impl StagesRekey for FlowStore {
    fn stage_rekey(
        &self,
        step: &Move,
        mut commit: AtomicCommit,
        faculty_flows: &[FlowId],
    ) -> Result<AtomicCommit, StoreError> {
        // The records keyed by the faculty, and the queues and locks of the
        // other faculties that hold it.
        rewrite_table!(self, commit, self.metaflows, step);
        rewrite_table!(self, commit, self.meta_configuration_tables.metaflows, step);
        rewrite_table!(self, commit, self.metaflow_locks, step);
        rewrite_table!(self, commit, self.metaflow_processes, step);
        rewrite_table!(self, commit, self.permaflow_holds, step);
        rewrite_table!(self, commit, self.handovers, step);
        rewrite_table!(self, commit, self.handover_reminders, step);
        rewrite_table!(self, commit, self.heartbeat_standings, step);
        rewrite_table!(self, commit, self.turn_ends, step);
        rewrite_table!(
            self,
            commit,
            self.meta_configuration_tables.harness_flags,
            step
        );
        rewrite_table!(
            self,
            commit,
            self.meta_configuration_tables.protected_faculties,
            step
        );
        rewrite_table!(
            self,
            commit,
            self.meta_configuration_tables.presentation_faculties,
            step
        );
        // The records that hold the Faculty in a field.
        rewrite_table!(self, commit, self.down_permaflows, step);
        rewrite_table!(self, commit, self.implicit_down_starts, step);
        rewrite_table!(self, commit, self.unregistered_seats, step);
        rewrite_table!(self, commit, self.pending_handovers, step);
        rewrite_table!(self, commit, self.successor_intents, step);
        rewrite_table!(self, commit, self.ordered_replacements, step);
        rewrite_table!(self, commit, self.fresh_launch_cohorts, step);
        rewrite_table!(self, commit, self.faculty_holds, step);
        rewrite_table!(self, commit, self.unbegun_launches, step);
        rewrite_table!(self, commit, self.restarts, step);
        rewrite_table!(self, commit, self.caller_only.registrations, step);
        rewrite_table!(self, commit, self.compactions, step);
        rewrite_table!(self, commit, self.meta_configuration_tables.faculties, step);
        rewrite_table!(self, commit, self.queue_delivery.requests, step);
        rewrite_table!(self, commit, self.logical_deliveries.purposes, step);
        rewrite_table!(
            self,
            commit,
            self.logical_deliveries.simplified_replies,
            step
        );
        rewrite_table!(self, commit, self.logical_deliveries.deliver_calls, step);
        rewrite_table!(self, commit, self.scheduled_reminders, step);
        rewrite_table!(self, commit, self.pending_reaps, step);
        rewrite_table!(self, commit, self.codex_responder_authority, step);
        rewrite_table!(self, commit, self.flow_transitions, step);
        rewrite_table!(self, commit, self.launch_attempts, step);
        rewrite_table!(self, commit, self.meta_configuration_tables.heartbeat, step);
        rewrite_table!(
            self,
            commit,
            self.meta_configuration_tables.investigation,
            step
        );
        rewrite_table!(self, commit, self.meta_configuration_tables.nexus, step);
        rewrite_table!(self, commit, self.delivery_tables.configuration, step);
        commit = self.stage_rekeyed_attempts(step, commit)?;
        commit = self.stage_rekeyed_deliveries(step, commit)?;
        self.stage_rekeyed_roles(step, commit, faculty_flows)
    }

    /// Each attempt with its memberships, which are keyed by the Faculty.
    fn stage_rekeyed_attempts(
        &self,
        step: &Move,
        mut commit: AtomicCommit,
    ) -> Result<AtomicCommit, StoreError> {
        for old in self
            .engine
            .match_records(QueryPlan::all(self.queue_delivery.attempts))?
            .records()
        {
            if let Some(new) = old.rekeyed(step) {
                commit = self.commit_attempt(commit, new)?;
            }
        }
        Ok(commit)
    }

    /// The current snapshot of each delivery that names the Faculty as
    /// its recipient or its sender, and the event that tells an observer
    /// of it. Refusal payloads and archived rows are history.
    fn stage_rekeyed_deliveries(
        &self,
        step: &Move,
        mut commit: AtomicCommit,
    ) -> Result<AtomicCommit, StoreError> {
        let counter = self
            .engine
            .match_records(QueryPlan::all(self.logical_deliveries.counter))?
            .records()
            .first()
            .cloned();
        let mut next_cursor = counter.as_ref().map_or(1, |counter| counter.next_cursor.0);
        let mut rows: Vec<CurrentLogicalDelivery> = self
            .engine
            .match_records(QueryPlan::all(self.logical_deliveries.current))?
            .records()
            .iter()
            .filter(|row| {
                row.archived_cursor.0.is_none()
                    && step.mentions(
                        &row.delivery_snapshot.faculty,
                        &row.delivery_snapshot.sent_by,
                    )
            })
            .cloned()
            .collect();
        rows.sort_by_key(|row| row.delivery_snapshot.delivery_cursor.0);
        if rows.is_empty() {
            return Ok(commit);
        }
        for mut row in rows {
            let snapshot = &mut row.delivery_snapshot;
            step.faculty(&mut snapshot.faculty);
            step.sent_by(&mut snapshot.sent_by);
            snapshot.delivery_cursor = DeliveryCursor(next_cursor);
            next_cursor = next_cursor
                .checked_add(1)
                .ok_or(StoreError::StateInvariant)?;
            let event = LogicalDeliveryEvent {
                delivery_snapshot: snapshot.clone(),
            };
            commit = commit
                .mutate(self.logical_deliveries.current, row)
                .assert(self.logical_deliveries.events, event);
        }
        let counter = LogicalDeliveryCounter {
            next_cursor: NextCursor(next_cursor),
        };
        Ok(if self.has_cursor_counter()? {
            commit.mutate(self.logical_deliveries.counter, counter)
        } else {
            commit.assert(self.logical_deliveries.counter, counter)
        })
    }

    /// The faculty's flows are of its new name: their roles carry it, and
    /// a flow type written from the old name follows.
    fn stage_rekeyed_roles(
        &self,
        step: &Move,
        mut commit: AtomicCommit,
        faculty_flows: &[FlowId],
    ) -> Result<AtomicCommit, StoreError> {
        for role in self
            .engine
            .match_records(QueryPlan::all(self.roles))?
            .records()
        {
            if faculty_flows.contains(&role.caller_identity.flow_id) {
                let mut changed = role.clone();
                if step.faculty(&mut changed.caller_identity.faculty) {
                    commit = commit.mutate(self.roles, changed);
                }
            }
        }
        let from_key = FlowStore::faculty_record_key(&step.from);
        let to_key = FlowStore::faculty_record_key(&step.to);
        for flow in self
            .engine
            .match_records(QueryPlan::all(self.flows))?
            .records()
        {
            if !faculty_flows.contains(&flow.flow_id) {
                continue;
            }
            // Only a type written from the faculty's name follows it.
            let Some(model) = flow.flow_type.0.strip_prefix(&format!("{from_key}:")) else {
                continue;
            };
            let mut changed = flow.clone();
            changed.flow_type = signal_flow::FlowType(format!("{to_key}:{model}"));
            commit = commit.mutate(self.flows, changed);
        }
        Ok(commit)
    }
}

trait ReadsCursorCounter {
    fn has_cursor_counter(&self) -> Result<bool, StoreError>;
}

impl ReadsCursorCounter for FlowStore {
    fn has_cursor_counter(&self) -> Result<bool, StoreError> {
        Ok(!self
            .engine
            .match_records(QueryPlan::all(self.logical_deliveries.counter))?
            .records()
            .is_empty())
    }
}

impl RenamesFaculties for FlowStore {
    fn rename_faculty(
        &self,
        name: &Faculty,
        to: &Faculty,
    ) -> Result<ConfigurationCommit, StoreError> {
        self.effect_epochs.fencing(|fence| {
            // The order of the logical delivery gate first, then the seat
            // transitions, then the handovers, as every writer takes them.
            let _queue = self
                .logical_deliveries
                .write_gate
                .lock()
                .unwrap_or_else(|e| e.into_inner());
            let _state = self
                .transitions_gate
                .lock()
                .unwrap_or_else(|e| e.into_inner());
            let _handover = self
                .handover_write_gate
                .lock()
                .unwrap_or_else(|e| e.into_inner());
            let Some(entry) = self.checked_rename(name, to)? else {
                return Ok(ConfigurationCommit::Unchanged);
            };
            if self.holds_anything_at(to)? {
                return Err(StoreError::ConfigureRefused(
                    meta_signal_flow::ConfigureRefusal::NameTaken(to.clone()),
                ));
            }
            let step = Move {
                from: entry.faculty.clone(),
                to: to.clone(),
            };
            let metaflow = self.metaflow(&step.from)?;
            let awake = match metaflow.as_ref().map(|row| &row.state) {
                Some(MetaflowState::Awake(flow)) => Some(flow.clone()),
                _ => None,
            };
            let faculty_flows: Vec<FlowId> = metaflow
                .iter()
                .flat_map(|row| row.past.0.iter().cloned())
                .chain(awake.clone())
                .collect();
            let commit =
                self.stage_rekey(&step, self.engine.begin_atomic_commit(), &faculty_flows)?;
            // The row moves, so the seat it holds is retired from nothing.
            if let Some(flow) = &awake {
                self.delivery_retirements.moves(&step.from, &step.to, flow);
            }
            if let Err(error) = self.commit_flow_bindings(commit) {
                if let Some(flow) = &awake {
                    self.delivery_retirements.moves(&step.to, &step.from, flow);
                }
                return Err(error);
            }
            fence.revoke(&step.from);
            self.handover_observations.fail(
                &step.from,
                RetirementObservationFailure::MissingEvidence("the faculty was renamed".into()),
            );
            self.launch_changes.announce();
            self.metaflow_changes.announce();
            self.reminder_changes.announce();
            Ok(ConfigurationCommit::Written)
        })
    }
}
