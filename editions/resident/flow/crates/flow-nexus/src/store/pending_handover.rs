//! The handover a fresh launch owes at its Address, kept as an obligation
//! once its flow is confirmed and receiving.
//!
//! A PendingHandover is keyed by the Address, one at most per Address, and
//! names the owner the handover row names, the flow it is owed to, that
//! flow's launch and why it was not handed over. It is written by C2
//! (`handover_owed`), its refusal rewritten by `handover_refused`, and it
//! is retracted by `handed_over` or by a later launch's supersession.
//! Every write announces `launch_changes` after its commit.

use super::handover::{
    HandoverClosing, HandoverMemory, HoldsHandovers, JudgesHandoverOwner, MovesCurrentHandover,
    SupersedesObligations, WritesHandoverClosing,
};
use super::metaflow::ReadsSuccession;
use super::writer_version::StampsWrites as _;
use super::{
    AnnouncesLaunchChanges, FlowStore, LaunchOutcome, ReadsFlowMemory, RecordsLaunchOutcome,
    StoreError, WritesLaunchOutcome,
};
use crate::generated::memory::PendingHandover;
use crate::generated::starter::LaunchedRecord;
use crate::store::force_assign::PlacesForcedSeats;
use meta_signal_flow::{MissingHandover, MissingHandoverRefusal};
use sema_engine::{
    AtomicCommit, EngineRecord, FamilyName, MemoryDefinition, MemoryVersion, QueryPlan, RecordKey,
    SchemaHash, TableDescriptor, TableName,
};
use signal_flow::{Address, HandoverCloseRefusal, HandoverOwnerRefusal};

pub(super) const PENDING_HANDOVER_TABLE_NAME: TableName =
    TableName::new("flow_nexus_pending_handovers");
pub(super) const PENDING_HANDOVER_FAMILY: &str = "flow-nexus-pending-handover";
pub(super) const PENDING_HANDOVER_SCHEMA: &str = "flow-nexus-pending-handover-v1";

impl EngineRecord for PendingHandover {
    fn record_key(&self) -> RecordKey {
        RecordKey::new(FlowStore::address_record_key(&self.address))
    }
}

impl MemoryDefinition for PendingHandover {
    fn memory_version() -> MemoryVersion {
        MemoryVersion::new(1)
    }

    fn schema_hash() -> SchemaHash {
        SchemaHash::for_label(PENDING_HANDOVER_SCHEMA)
    }
}

pub(crate) trait DescribesPendingHandoverTable {
    fn descriptor() -> TableDescriptor<PendingHandover>;
}

impl DescribesPendingHandoverTable for PendingHandover {
    fn descriptor() -> TableDescriptor<PendingHandover> {
        TableDescriptor::new(
            PENDING_HANDOVER_TABLE_NAME,
            FamilyName::new(PENDING_HANDOVER_FAMILY),
            PendingHandover::schema_hash(),
        )
    }
}

/// The Memory operations of pending handovers.
pub(crate) trait RecordsPendingHandovers {
    /// The PendingHandover at `address`.
    fn pending_handover(&self, address: &Address) -> Result<Option<PendingHandover>, StoreError>;
    /// Every PendingHandover.
    fn pending_handovers(&self) -> Result<Vec<PendingHandover>, StoreError>;
    /// C1, one commit: the generation closed when `closing` moves one, the
    /// outcome `Started`, and the supersession at the Address.
    fn started_handed_over(
        &self,
        launch_request_id: &str,
        address: &Address,
        launched: LaunchedRecord,
        closing: HandoverClosing<'_>,
    ) -> Result<(), StoreError>;
    /// C2, one commit: the outcome `HandoverPending`, the PendingHandover
    /// replacing any at its Address, and the supersession there.
    fn handover_owed(
        &self,
        pending: PendingHandover,
        launched: LaunchedRecord,
    ) -> Result<(), StoreError>;
    /// The PendingHandover's refusal rewritten; false when no row stands.
    fn handover_refused(
        &self,
        address: &Address,
        refusal: HandoverCloseRefusal,
    ) -> Result<bool, StoreError>;
    /// One commit: the generation closed, the outcome `Started`, the
    /// PendingHandover retracted.
    fn handed_over(
        &self,
        address: &Address,
        closing: HandoverClosing<'_>,
    ) -> Result<(), StoreError>;
}

impl RecordsPendingHandovers for FlowStore {
    fn pending_handover(&self, address: &Address) -> Result<Option<PendingHandover>, StoreError> {
        let rows = self
            .engine
            .match_records(QueryPlan::key(
                self.pending_handovers,
                RecordKey::new(FlowStore::address_record_key(address)),
            ))?
            .records()
            .to_vec();
        match rows.as_slice() {
            [] => Ok(None),
            [row] => Ok(Some(row.clone())),
            _ => Err(StoreError::StateInvariant),
        }
    }

    fn pending_handovers(&self) -> Result<Vec<PendingHandover>, StoreError> {
        let mut rows = self
            .engine
            .match_records(QueryPlan::all(self.pending_handovers))?
            .records()
            .to_vec();
        rows.sort_by_key(|row| FlowStore::address_record_key(&row.address));
        Ok(rows)
    }

    fn started_handed_over(
        &self,
        launch_request_id: &str,
        address: &Address,
        launched: LaunchedRecord,
        closing: HandoverClosing<'_>,
    ) -> Result<(), StoreError> {
        #[cfg(test)]
        {
            use crate::test_faults::{InjectsCrashes, RefusedWrite};
            self.faults.attempted("StartedHandedOver");
            if self.faults.refused_now(RefusedWrite::StartedSettle) {
                return Err(StoreError::StateInvariant);
            }
        }
        let by = launched.flow_id.clone();
        let commit = closing.written(self, self.engine.begin_atomic_commit());
        let commit =
            self.outcome_written(launch_request_id, LaunchOutcome::Started(launched), commit)?;
        let commit = self.superseding(address, &by, commit, false)?;
        self.engine.commit_atomic(commit)?;
        #[cfg(test)]
        crate::test_faults::InjectsCrashes::crash_if_armed(
            &self.faults,
            crate::test_faults::CrashPoint::AfterHandedOver,
        );
        closing.announce(self);
        self.launch_changes.announce();
        Ok(())
    }

    fn handover_owed(
        &self,
        pending: PendingHandover,
        launched: LaunchedRecord,
    ) -> Result<(), StoreError> {
        #[cfg(test)]
        {
            use crate::test_faults::{InjectsCrashes, RefusedWrite};
            self.faults.attempted("HandoverOwed");
            if self.faults.refused_now(RefusedWrite::HandoverOwing) {
                return Err(StoreError::StateInvariant);
            }
        }
        let address = pending.address.clone();
        let commit = self.outcome_written(
            &pending.launch_request_id.0,
            LaunchOutcome::HandoverPending(launched.clone()),
            self.engine.begin_atomic_commit(),
        )?;
        // The supersession rewrites an earlier launch's outcome; the row it
        // left is replaced here, in the same commit.
        let commit = self.superseding(&address, &launched.flow_id, commit, true)?;
        let commit = self.pending_handover_written(pending, commit)?;
        self.engine.commit_atomic(commit)?;
        #[cfg(test)]
        crate::test_faults::InjectsCrashes::crash_if_armed(
            &self.faults,
            crate::test_faults::CrashPoint::AfterHandoverOwed,
        );
        self.launch_changes.announce();
        Ok(())
    }

    fn handover_refused(
        &self,
        address: &Address,
        refusal: HandoverCloseRefusal,
    ) -> Result<bool, StoreError> {
        #[cfg(test)]
        {
            use crate::test_faults::{InjectsCrashes, RefusedWrite};
            self.faults.attempted("HandoverRefused");
            if self.faults.refused_now(RefusedWrite::HandoverRewrite) {
                return Err(StoreError::StateInvariant);
            }
        }
        let Some(mut row) = self.pending_handover(address)? else {
            return Ok(false);
        };
        if row.handover_close_refusal == refusal {
            return Ok(true);
        }
        row.handover_close_refusal = refusal;
        let commit = self
            .engine
            .begin_atomic_commit()
            .mutate(self.pending_handovers, row);
        self.engine.commit_atomic(commit)?;
        self.launch_changes.announce();
        Ok(true)
    }

    fn handed_over(
        &self,
        address: &Address,
        closing: HandoverClosing<'_>,
    ) -> Result<(), StoreError> {
        #[cfg(test)]
        {
            use crate::test_faults::{InjectsCrashes, RefusedWrite};
            self.faults.attempted("HandedOver");
            if self.faults.refused_now(RefusedWrite::HandedOver) {
                return Err(StoreError::StateInvariant);
            }
        }
        let row = self
            .pending_handover(address)?
            .ok_or(StoreError::StateInvariant)?;
        let launched = match self.launch_outcome(&row.launch_request_id.0)? {
            Some(LaunchOutcome::HandoverPending(launched) | LaunchOutcome::Started(launched)) => {
                launched
            }
            _ => return Err(StoreError::StateInvariant),
        };
        self.finish_handover(address, &row.launch_request_id.0, launched, closing)
    }
}

trait FinishesHandover {
    fn finish_handover(
        &self,
        address: &Address,
        launch_request_id: &str,
        launched: LaunchedRecord,
        closing: HandoverClosing<'_>,
    ) -> Result<(), StoreError>;
}

impl FinishesHandover for FlowStore {
    fn finish_handover(
        &self,
        address: &Address,
        launch_request_id: &str,
        launched: LaunchedRecord,
        closing: HandoverClosing<'_>,
    ) -> Result<(), StoreError> {
        let commit = closing.written(self, self.engine.begin_atomic_commit());
        let commit =
            self.outcome_written(launch_request_id, LaunchOutcome::Started(launched), commit)?;
        let commit = commit.retract(
            self.pending_handovers,
            RecordKey::new(FlowStore::address_record_key(address)),
        );
        self.engine.commit_atomic(commit)?;
        #[cfg(test)]
        crate::test_faults::InjectsCrashes::crash_if_armed(
            &self.faults,
            crate::test_faults::CrashPoint::AfterHandedOver,
        );
        closing.announce(self);
        self.launch_changes.announce();
        Ok(())
    }
}

pub(crate) trait RepairsMissingHandover {
    /// Both calls run under dispatch. The write gate also fences the
    /// generation against direct Memory writers and archive retirement.
    fn inspect_missing_handover(
        &self,
        address: &Address,
    ) -> Result<MissingHandover, MissingHandoverRefusal>;
    fn settle_missing_handover(
        &self,
        expected: &MissingHandover,
    ) -> Result<MissingHandover, MissingHandoverRefusal>;
}

impl RepairsMissingHandover for FlowStore {
    fn inspect_missing_handover(
        &self,
        address: &Address,
    ) -> Result<MissingHandover, MissingHandoverRefusal> {
        let _gate = self
            .handover_write_gate
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        self.missing_handover(address, None)
            .map(|(exact, _, _)| exact)
    }

    fn settle_missing_handover(
        &self,
        expected: &MissingHandover,
    ) -> Result<MissingHandover, MissingHandoverRefusal> {
        let gate = self
            .handover_write_gate
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let (exact, row, launched) = self.missing_handover(&expected.address, Some(expected))?;
        let closing = HandoverClosing::moves_current(
            gate,
            row,
            exact.handover_owner.0.0.clone(),
            exact.successor.0.clone(),
        )
        .map_err(|_| MissingHandoverRefusal::StoreRefused)?;
        self.finish_handover(
            &exact.address,
            &exact.launch_request_id.0,
            launched,
            closing,
        )
        .map_err(|_| MissingHandoverRefusal::StoreRefused)?;
        Ok(exact)
    }
}

trait ReadsMissingHandover {
    fn missing_handover(
        &self,
        address: &Address,
        expected: Option<&MissingHandover>,
    ) -> Result<(MissingHandover, HandoverMemory, LaunchedRecord), MissingHandoverRefusal>;
}

impl ReadsMissingHandover for FlowStore {
    fn missing_handover(
        &self,
        address: &Address,
        expected: Option<&MissingHandover>,
    ) -> Result<(MissingHandover, HandoverMemory, LaunchedRecord), MissingHandoverRefusal> {
        use MissingHandoverRefusal as Refusal;
        let unread = |_| Refusal::StoreRefused;
        let pending = self
            .pending_handover(address)
            .map_err(unread)?
            .ok_or(Refusal::NotMissing)?;
        if !matches!(
            pending.handover_close_refusal,
            HandoverCloseRefusal::Owner(HandoverOwnerRefusal::Missing(ref owner))
                if *owner == pending.handover_owner.0
        ) {
            return Err(Refusal::NotMissing);
        }
        let row = self
            .handover_memory(address)
            .map_err(unread)?
            .ok_or(Refusal::Stale)?;
        if pending.address != *address
            || row.address != *address
            || row.flow_id_option.as_ref() != Some(&pending.handover_owner.0)
            || pending.handover_owner.0 == pending.successor.0
        {
            return Err(Refusal::Stale);
        }
        let exact = MissingHandover {
            address: address.clone(),
            handover_generation: row.handover_generation,
            handover_owner: pending.handover_owner,
            successor: pending.successor,
            launch_request_id: pending.launch_request_id,
        };
        if expected.is_some_and(|expected| *expected != exact) {
            return Err(Refusal::Stale);
        }
        if self
            .judged_flow(&exact.handover_owner.0.0)
            .map_err(unread)?
            .is_some()
        {
            return Err(Refusal::OwnerPresent);
        }
        if self.receiving_flow(address).map_err(unread)?.as_ref() != Some(&exact.successor.0) {
            return Err(Refusal::SuccessorChanged);
        }
        let successor = self
            .judged_flow(&exact.successor.0.0)
            .map_err(unread)?
            .filter(|flow| flow.flow_lifecycle == signal_flow::FlowLifecycle::Active)
            .ok_or(Refusal::SuccessorChanged)?;
        if self
            .launch_revoked(&exact.launch_request_id.0)
            .map_err(unread)?
        {
            return Err(Refusal::OutcomeChanged);
        }
        match self
            .launch_outcome(&exact.launch_request_id.0)
            .map_err(unread)?
        {
            Some(LaunchOutcome::HandoverPending(launched))
                if launched.flow_id == exact.successor.0
                    && successor.session_id_option.as_ref() == Some(&launched.session_id) =>
            {
                Ok((exact, row, launched))
            }
            _ => Err(Refusal::OutcomeChanged),
        }
    }
}

/// The handover a receiving flow is owed and no row records.
pub(crate) trait DerivesOwedHandover {
    /// The row at `address` names an owner other than the Address's
    /// receiving flow, no PendingHandover names that flow, and no reap
    /// carries the handover (its launch is no replacement, or one already
    /// Replaced): the receiving flow, its launch and the owner the row
    /// names.
    fn derived_handover(
        &self,
        address: &Address,
    ) -> Result<Option<(signal_flow::FlowId, String, String)>, StoreError>;
}

impl DerivesOwedHandover for FlowStore {
    fn derived_handover(
        &self,
        address: &Address,
    ) -> Result<Option<(signal_flow::FlowId, String, String)>, StoreError> {
        use super::{ReadsLaunchAttempt, RecordsReplacement};
        let Some(receiving) = self.receiving_flow(address)? else {
            return Ok(None);
        };
        let Some(owner) = self
            .handover_memory(address)?
            .and_then(|row| row.flow_id_option)
        else {
            return Ok(None);
        };
        if owner == receiving {
            return Ok(None);
        }
        if self
            .pending_handover(address)?
            .is_some_and(|row| row.successor.0 == receiving)
        {
            return Ok(None);
        }
        let Some(launch_request_id) = self.launch_requests_bound_to(&receiving.0)?.pop() else {
            return Ok(None);
        };
        if self.launch_revoked(&launch_request_id)? {
            return Ok(None);
        }
        // A replacement's reap carries the handover until its step 3.
        if self.replacement(&launch_request_id)?.is_some()
            && !matches!(
                self.launch_outcome(&launch_request_id)?,
                Some(LaunchOutcome::Replaced(_))
            )
        {
            return Ok(None);
        }
        Ok(Some((receiving, launch_request_id, owner.0)))
    }
}

/// Adds a PendingHandover to a commit, as a new row or over the one its
/// Address keys.
pub(crate) trait WritesPendingHandover {
    fn pending_handover_written(
        &self,
        row: PendingHandover,
        commit: AtomicCommit,
    ) -> Result<AtomicCommit, StoreError>;
}

impl WritesPendingHandover for FlowStore {
    fn pending_handover_written(
        &self,
        row: PendingHandover,
        commit: AtomicCommit,
    ) -> Result<AtomicCommit, StoreError> {
        Ok(if self.pending_handover(&row.address)?.is_some() {
            commit.mutate(self.pending_handovers, row)
        } else {
            commit.assert(self.pending_handovers, row)
        })
    }
}
