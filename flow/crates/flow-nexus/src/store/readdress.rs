//! Readdress: a held permaflow, at rest, moves to another Address in one
//! commit. The faculty keeps its identity, its native session, its live
//! bindings and link, its queue, its open requests in both directions, its
//! reminders and its handovers: every record keyed by the Address or holding
//! it is re-keyed or rewritten, and what is history is left as it was.
//!
//! The commit writes each (table, key) once: a record keyed by the Address
//! is retracted under it and asserted under the new one, and a record that
//! only holds it is mutated. The queue of every other Address that holds a
//! request the moving faculty sent is one such mutation.

use super::attempt_membership::KeepsAttemptMemberships;
use super::delivery_retirement::MovesReceivingSeats;
use super::down::RecordsDown;
use super::faculties::{ReadsFaculties, ResolvesInDirectory};
use super::fresh_launch::TracksFreshLaunches;
use super::harness_reset::RecordsHarnessResets;
use super::metaflow::SleepsMetaflows;
use super::ordered_replacement::OrdersReplacements;
use super::pending_handover::RecordsPendingHandovers;
use super::successor::OwesSuccessors;
use super::turn_end::KeysAddressTurnEnd;
use super::unregistration::ParksUnregisteredSeats;
use super::*;
use crate::assignment_authority::{OrdersAssignmentEffects, RevokesAddressEpoch};
use crate::generated::memory::{
    CurrentLogicalDelivery, LogicalDeliveryCounter, LogicalDeliveryEvent, NextCursor, Recipient,
    TurnEndKey,
};
use crate::generated::overriding::RemembersOverrides;
use crate::generated::transitions::{AskedFlow, RecordsTransitions};
use crate::handover_observation::ObservesHandoverRetirement;
use flow_ethos::{FacultyDirectoryEntry, QueueEntry, SentBy, Target};
use meta_signal_flow::{
    QueueEvidence, ReaddressPending, ReaddressRefusal, Readdressed_Data, StoreFailure,
};
use sema_engine::AtomicCommit;
use signal_flow::{DeliveryCursor, FlowId, RetirementObservationFailure};

/// The Address a faculty leaves and the one it is moved to.
struct Move {
    from: Address,
    to: Address,
}

trait MovesAddresses {
    fn address(&self, address: &mut Address) -> bool;
    fn sent_by(&self, sent_by: &mut SentBy) -> bool;
    fn entry(&self, entry: &mut QueueEntry) -> bool;
    fn evidence(&self, evidence: &mut QueueEvidence) -> bool;
    fn mentions(&self, address: &Address, sent_by: &SentBy) -> bool;
}

impl MovesAddresses for Move {
    fn address(&self, address: &mut Address) -> bool {
        if *address == self.from {
            *address = self.to.clone();
            true
        } else {
            false
        }
    }

    fn sent_by(&self, sent_by: &mut SentBy) -> bool {
        match sent_by {
            SentBy::Sender(sender) => self.address(sender),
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

    fn mentions(&self, address: &Address, sent_by: &SentBy) -> bool {
        *address == self.from || matches!(sent_by, SentBy::Sender(sender) if *sender == self.from)
    }
}

/// A record as it stands at the new Address, if the old one is in it.
trait Readdressed: Clone {
    fn readdressed(&self, step: &Move) -> Option<Self>;

    /// A copy of the record moved by `change`, or none when `change` found
    /// nothing of the Address in it.
    fn moved(&self, change: impl FnOnce(&mut Self) -> bool) -> Option<Self> {
        let mut copy = self.clone();
        change(&mut copy).then_some(copy)
    }
}

impl Readdressed for StoredMetaflow {
    fn readdressed(&self, step: &Move) -> Option<Self> {
        self.moved(|row| {
            let mut changed = step.address(&mut row.metaflow.address);
            for entry in &mut row.metaflow.queue.0 {
                changed |= step.entry(entry);
            }
            changed
        })
    }
}

impl Readdressed for metaflow_declaration::StoredMetaMetaflowConfiguration {
    fn readdressed(&self, step: &Move) -> Option<Self> {
        self.moved(|row| step.address(&mut row.configure_metaflow.address))
    }
}

impl Readdressed for StoredMetaflowLock {
    fn readdressed(&self, step: &Move) -> Option<Self> {
        self.moved(|row| {
            let first = step.address(&mut row.lock.first_address);
            let second = step.address(&mut row.lock.second_address);
            first || second
        })
    }
}

impl Readdressed for StoredMetaflowProcess {
    fn readdressed(&self, step: &Move) -> Option<Self> {
        self.moved(|row| step.address(&mut row.address))
    }
}

impl Readdressed for crate::generated::memory::StoredPermaflowHold {
    fn readdressed(&self, step: &Move) -> Option<Self> {
        self.moved(|row| step.address(&mut row.address))
    }
}

impl Readdressed for crate::generated::memory::HandoverMemory {
    fn readdressed(&self, step: &Move) -> Option<Self> {
        self.moved(|row| step.address(&mut row.address))
    }
}

impl Readdressed for crate::generated::memory::HandoverReminder {
    fn readdressed(&self, step: &Move) -> Option<Self> {
        self.moved(|row| step.address(&mut row.address))
    }
}

impl Readdressed for StoredHeartbeatStanding {
    fn readdressed(&self, step: &Move) -> Option<Self> {
        self.moved(|row| step.address(&mut row.address))
    }
}

/// Only the row of the Address is moved; the row of each harness is the
/// last turn end of its harness, which is history.
impl Readdressed for crate::generated::memory::TurnEndRecord {
    fn readdressed(&self, step: &Move) -> Option<Self> {
        if self.turn_end_key.0 != step.from.turn_end_key() {
            return None;
        }
        self.moved(|row| {
            row.turn_end_key = TurnEndKey(step.to.turn_end_key());
            step.address(&mut row.turn_end.address);
            true
        })
    }
}

impl Readdressed for StoredMetaHarnessFlagsConfiguration {
    fn readdressed(&self, step: &Move) -> Option<Self> {
        self.moved(|row| step.address(&mut row.configure_harness_flags.address))
    }
}

impl Readdressed for StoredMetaProtectedAddressConfiguration {
    fn readdressed(&self, step: &Move) -> Option<Self> {
        self.moved(|row| step.address(&mut row.address))
    }
}

impl Readdressed for faculties::StoredFaculty {
    fn readdressed(&self, step: &Move) -> Option<Self> {
        self.moved(|row| step.address(&mut row.entry.address))
    }
}

impl Readdressed for crate::generated::memory::StoredDeliveryRequest {
    fn readdressed(&self, step: &Move) -> Option<Self> {
        self.moved(|row| {
            let recipient = step.address(&mut row.address);
            let sender = step.evidence(&mut row.queue_evidence);
            recipient || sender
        })
    }
}

impl Readdressed for crate::generated::memory::QueueDeliveryAttempt {
    fn readdressed(&self, step: &Move) -> Option<Self> {
        self.moved(|row| {
            let recipient = step.address(&mut row.address);
            let sender = step.evidence(&mut row.queue_evidence);
            recipient || sender
        })
    }
}

impl Readdressed for crate::generated::memory::LogicalDeliveryPurpose {
    fn readdressed(&self, step: &Move) -> Option<Self> {
        self.moved(|row| step.address(&mut row.address))
    }
}

impl Readdressed for crate::generated::memory::SimplifiedReplyBinding {
    fn readdressed(&self, step: &Move) -> Option<Self> {
        self.moved(|row| {
            let source = step.address(&mut row.source.0);
            let recipient = step.address(&mut row.recipient.0);
            source || recipient
        })
    }
}

impl Readdressed for crate::generated::memory::DeliverCall {
    fn readdressed(&self, step: &Move) -> Option<Self> {
        self.moved(|row| step.address(&mut row.sender.0))
    }
}

impl Readdressed for crate::generated::memory::Reminder {
    fn readdressed(&self, step: &Move) -> Option<Self> {
        self.moved(|row| {
            let reminded = step.address(&mut row.address);
            let Recipient(recipient) = &mut row.recipient;
            let recipient = step.address(recipient);
            reminded || recipient
        })
    }
}

impl Readdressed for crate::generated::memory::ScheduledReminder {
    fn readdressed(&self, step: &Move) -> Option<Self> {
        self.moved(|row| {
            let reminded = step.address(&mut row.address);
            let asked = step.sent_by(&mut row.sent_by);
            reminded || asked
        })
    }
}

impl Readdressed for crate::generated::memory::PendingReap {
    fn readdressed(&self, step: &Move) -> Option<Self> {
        self.moved(|row| step.address(&mut row.address))
    }
}

impl Readdressed for ResponderAuthority {
    fn readdressed(&self, step: &Move) -> Option<Self> {
        self.moved(|row| {
            let relocated = step.address(&mut row.address);
            if relocated {
                row.role.aspect = step.to.aspect.clone();
            }
            relocated
        })
    }
}

impl Readdressed for crate::generated::memory::Flow {
    fn readdressed(&self, step: &Move) -> Option<Self> {
        self.moved(|row| step.address(&mut row.address))
    }
}

impl Readdressed for StoredLaunchAttempt {
    fn readdressed(&self, step: &Move) -> Option<Self> {
        self.moved(|row| step.address(&mut row.launch_attempt.launch_profile.address))
    }
}

impl Readdressed for StoredMetaHeartbeatConfiguration {
    fn readdressed(&self, step: &Move) -> Option<Self> {
        self.moved(|row| {
            let mut changed = false;
            for recipient in &mut row.heartbeat_config.heartbeat_recipients.0 {
                changed |= step.address(recipient);
            }
            changed
        })
    }
}

impl Readdressed for StoredMetaInvestigationConfiguration {
    fn readdressed(&self, step: &Move) -> Option<Self> {
        self.moved(|row| step.address(&mut row.address))
    }
}

/// Stages the rewrite of every row of `table` that holds the old Address:
/// a row whose key changes is retracted and asserted, the others mutated.
macro_rules! rewrite_table {
    ($store:expr, $commit:ident, $table:expr, $step:expr) => {
        for old in $store
            .engine
            .match_records(QueryPlan::all($table))?
            .records()
        {
            if let Some(new) = old.readdressed($step) {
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

pub(crate) trait ReaddressesFaculties {
    /// Moves the faculty `target` names to `to`, in one commit, when its
    /// permaflow is held and at rest: no effect of its own under way at
    /// either Address (`at_rest`, which reads what the Nexus keeps in
    /// memory), no launch, no pending handover, successor, replacement,
    /// restart or address hold, and nothing held at `to`.
    fn readdress(
        &self,
        target: &Target,
        to: &Address,
        at_rest: &dyn Fn(&Address, &Address) -> bool,
    ) -> Result<Result<Readdressed_Data, ReaddressRefusal>, StoreError>;
}

trait ChecksReaddress {
    fn readdress_refusal(
        &self,
        entry: &FacultyDirectoryEntry,
        to: &Address,
        at_rest: &dyn Fn(&Address, &Address) -> bool,
    ) -> Result<Option<ReaddressRefusal>, StoreError>;
    fn pending_at(&self, address: &Address) -> Result<Option<ReaddressPending>, StoreError>;
    fn is_working(&self, address: &Address) -> Result<bool, StoreError>;
    fn is_launching(&self, address: &Address) -> Result<bool, StoreError>;
}

pub(super) trait ReadsAddressFootprint {
    /// Runtime and address-scoped configuration, apart from the faculty
    /// directory and permaflow definition.
    fn has_address_footprint(&self, address: &Address) -> Result<bool, StoreError>;
}

trait StagesReaddress {
    fn stage_readdress(
        &self,
        step: &Move,
        commit: AtomicCommit,
        faculty_flows: &[FlowId],
    ) -> Result<AtomicCommit, StoreError>;
    fn stage_readdressed_deliveries(
        &self,
        step: &Move,
        commit: AtomicCommit,
    ) -> Result<AtomicCommit, StoreError>;
    fn stage_readdressed_attempts(
        &self,
        step: &Move,
        commit: AtomicCommit,
    ) -> Result<AtomicCommit, StoreError>;
    fn stage_readdressed_aspect(
        &self,
        step: &Move,
        commit: AtomicCommit,
        faculty_flows: &[FlowId],
    ) -> Result<AtomicCommit, StoreError>;
}

impl ChecksReaddress for FlowStore {
    fn readdress_refusal(
        &self,
        entry: &FacultyDirectoryEntry,
        to: &Address,
        at_rest: &dyn Fn(&Address, &Address) -> bool,
    ) -> Result<Option<ReaddressRefusal>, StoreError> {
        let from = &entry.address;
        if self.down(from)?.is_some()
            || holds_key!(self, self.implicit_down_starts, from.readdress_record_key())
        {
            return Ok(Some(ReaddressRefusal::Down));
        }
        if self.parked_owner(from)?.is_some() {
            return Ok(Some(ReaddressRefusal::Parked));
        }
        if !self.permaflow_held(from.clone())? {
            return Ok(Some(ReaddressRefusal::NotHeld));
        }
        if !at_rest(from, to) || self.is_working(from)? || self.is_launching(from)? {
            return Ok(Some(ReaddressRefusal::NotAtRest));
        }
        if let Some(pending) = self.pending_at(from)? {
            return Ok(Some(ReaddressRefusal::Pending(pending)));
        }
        if self.faculty_directory()?.stored_under(to).is_some()
            || holds_key!(
                self,
                self.meta_configuration_tables.metaflows,
                to.readdress_record_key()
            )
            || self.has_address_footprint(to)?
        {
            return Ok(Some(ReaddressRefusal::Taken(to.clone())));
        }
        Ok(None)
    }

    fn pending_at(&self, address: &Address) -> Result<Option<ReaddressPending>, StoreError> {
        if self.pending_handover(address)?.is_some() {
            return Ok(Some(ReaddressPending::Handover));
        }
        if self.successor_intent(address)?.is_some() {
            return Ok(Some(ReaddressPending::SuccessorIntent));
        }
        if self.ordered_replacement(address)?.is_some() {
            return Ok(Some(ReaddressPending::OrderedReplacement));
        }
        if self.fresh_cohort(address)?.is_some() {
            return Ok(Some(ReaddressPending::FreshLaunch));
        }
        if self
            .engine
            .match_records(QueryPlan::all(self.unbegun_launches))?
            .records()
            .iter()
            .any(|launch| launch.profile.address == *address)
        {
            return Ok(Some(ReaddressPending::UnbegunLaunch));
        }
        if self
            .harness_reset_records()?
            .iter()
            .any(|record| record.address == *address)
        {
            return Ok(Some(ReaddressPending::HarnessReset));
        }
        if self
            .engine
            .match_records(QueryPlan::all(self.address_holds))?
            .records()
            .iter()
            .any(|hold| hold.address == *address)
        {
            return Ok(Some(ReaddressPending::AddressHold));
        }
        Ok(None)
    }

    /// Whether the flow the metaflow is Awake as is acting its turn.
    fn is_working(&self, address: &Address) -> Result<bool, StoreError> {
        let Some(MetaflowState::Awake(flow)) = self.metaflow(address)?.map(|row| row.state) else {
            return Ok(false);
        };
        Ok(self.state_of(AskedFlow(flow))? == Some(meta_signal_flow::State::Acting))
    }

    /// Whether a launch of the Address has begun and has no outcome yet.
    fn is_launching(&self, address: &Address) -> Result<bool, StoreError> {
        for row in self
            .engine
            .match_records(QueryPlan::all(self.launch_attempts))?
            .records()
        {
            let attempt = &row.launch_attempt;
            if attempt.launch_profile.address != *address {
                continue;
            }
            let request = &attempt.launch_request_id.0;
            if self.launch_outcome(request)?.is_none() && !self.launch_revoked(request)? {
                return Ok(true);
            }
        }
        Ok(false)
    }
}

impl ReadsAddressFootprint for FlowStore {
    fn has_address_footprint(&self, address: &Address) -> Result<bool, StoreError> {
        let key = || address.readdress_record_key();
        Ok(holds_key!(self, self.metaflows, key())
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
                self.meta_configuration_tables.protected_addresses,
                key()
            )
            || holds_key!(self, self.turn_ends, RecordKey::new(address.turn_end_key()))
            || self.pending_at(address)?.is_some()
            || self
                .engine
                .match_records(QueryPlan::all(self.handover_reminders))?
                .records()
                .iter()
                .any(|reminder| reminder.address == *address)
            || self
                .engine
                .match_records(QueryPlan::all(self.caller_only.registrations))?
                .records()
                .iter()
                .any(|registration| registration.address == *address))
    }
}

trait KeysReaddressedRecords {
    fn readdress_record_key(&self) -> RecordKey;
}

impl KeysReaddressedRecords for Address {
    fn readdress_record_key(&self) -> RecordKey {
        RecordKey::new(FlowStore::address_record_key(self))
    }
}

impl StagesReaddress for FlowStore {
    fn stage_readdress(
        &self,
        step: &Move,
        mut commit: AtomicCommit,
        faculty_flows: &[FlowId],
    ) -> Result<AtomicCommit, StoreError> {
        // The records keyed by the Address, and the queues and locks of the
        // other Addresses that hold it.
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
            self.meta_configuration_tables.protected_addresses,
            step
        );
        // The records that hold the Address in a field.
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
        rewrite_table!(self, commit, self.reminders, step);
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
        commit = self.stage_readdressed_attempts(step, commit)?;
        commit = self.stage_readdressed_deliveries(step, commit)?;
        self.stage_readdressed_aspect(step, commit, faculty_flows)
    }

    /// Each attempt with its memberships, which are keyed by the Address.
    fn stage_readdressed_attempts(
        &self,
        step: &Move,
        mut commit: AtomicCommit,
    ) -> Result<AtomicCommit, StoreError> {
        for old in self
            .engine
            .match_records(QueryPlan::all(self.queue_delivery.attempts))?
            .records()
        {
            if let Some(new) = old.readdressed(step) {
                commit = self.commit_attempt(commit, new)?;
            }
        }
        Ok(commit)
    }

    /// The current snapshot of each delivery that names the Address as
    /// its recipient or its sender, and the event that tells an observer
    /// of it. Refusal payloads and archived rows are history.
    fn stage_readdressed_deliveries(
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
                        &row.delivery_snapshot.address,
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
            step.address(&mut snapshot.address);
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

    /// An Address of another Aspect is another role and another flow type.
    fn stage_readdressed_aspect(
        &self,
        step: &Move,
        mut commit: AtomicCommit,
        faculty_flows: &[FlowId],
    ) -> Result<AtomicCommit, StoreError> {
        if step.from.aspect == step.to.aspect {
            return Ok(commit);
        }
        for role in self
            .engine
            .match_records(QueryPlan::all(self.roles))?
            .records()
        {
            if faculty_flows.contains(&role.caller_identity.flow_id) {
                let mut changed = role.clone();
                changed.caller_identity.aspect = step.to.aspect.clone();
                commit = commit.mutate(self.roles, changed);
            }
        }
        for flow in self
            .engine
            .match_records(QueryPlan::all(self.flows))?
            .records()
        {
            if !faculty_flows.contains(&flow.flow_id) {
                continue;
            }
            // Only a type written from the Address's Aspect follows it.
            let Some(model) = flow
                .flow_type
                .0
                .strip_prefix(&format!("{:?}:", step.from.aspect))
            else {
                continue;
            };
            let mut changed = flow.clone();
            changed.flow_type = signal_flow::FlowType(format!("{:?}:{model}", step.to.aspect));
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

impl ReaddressesFaculties for FlowStore {
    fn readdress(
        &self,
        target: &Target,
        to: &Address,
        at_rest: &dyn Fn(&Address, &Address) -> bool,
    ) -> Result<Result<Readdressed_Data, ReaddressRefusal>, StoreError> {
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
            let Some(entry) = self.faculty_directory()?.resolve(target).cloned() else {
                return Ok(Err(ReaddressRefusal::Unknown(target.clone())));
            };
            if let Some(refusal) = self.readdress_refusal(&entry, to, at_rest)? {
                return Ok(Err(refusal));
            }
            let step = Move {
                from: entry.address.clone(),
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
                self.stage_readdress(&step, self.engine.begin_atomic_commit(), &faculty_flows)?;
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
                RetirementObservationFailure::MissingEvidence(
                    "the permaflow moved to another Address".into(),
                ),
            );
            self.launch_changes.announce();
            self.metaflow_changes.announce();
            self.reminder_changes.announce();
            Ok(Ok(Readdressed_Data {
                faculty: entry.faculty,
                first_address: step.from,
                second_address: step.to,
            }))
        })
    }
}

/// How a store failure reads as a refusal.
pub(crate) trait RefusesReaddress {
    fn refused(self) -> ReaddressRefusal;
}

impl RefusesReaddress for StoreError {
    fn refused(self) -> ReaddressRefusal {
        ReaddressRefusal::StoreRefused(StoreFailure(self.to_string()))
    }
}
