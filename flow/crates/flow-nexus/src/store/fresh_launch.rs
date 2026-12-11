//! A historical automatic wake has one durable launch identity and an
//! exact queue prefix. Reconcile recorded effects; never authorize another
//! launch from that prefix.
use super::launch_cleanup::KeepsLaunchCleanups;
use super::launch_no_pane::KeepsLaunchNoPane;
use super::launch_reservation_owner::{KeepsLaunchReservationOwners, TracksLaunchClaims};
#[cfg(test)]
use super::logical_delivery::RecordsQueueWrites;
use super::logical_delivery::StagesQueueStates;
use super::queue_delivery::RequestState;
use super::writer_version::StampsWrites as _;
use super::*;
use crate::generated::memory::{
    Completed, FreshLaunchCohort, InputDeliveryId, Recipient, SimplifiedReplyBinding, Source,
};
use flow_ethos::QueueEntry;
use sema_engine::AtomicCommit;
use signal_flow::{DeliveryState, NativeReceipt, PromptDeliveryResult};
pub(super) const TABLE: &str = "flow_nexus_fresh_launch_cohorts";
pub(super) const FAMILY: &str = "flow-nexus-fresh-launch-cohort";
pub(super) const SCHEMA: &str = "flow-nexus-fresh-launch-cohort-v2";

/// Reserved alone does not prove that no native effect was possible if a
/// malformed old row nevertheless contains evidence of a later phase.
pub(crate) trait ProvesPreNative {
    fn proves_pre_native(&self) -> bool;
}

impl ProvesPreNative for signal_flow::LaunchAttempt {
    fn proves_pre_native(&self) -> bool {
        self.launch_attempt_phase == signal_flow::LaunchAttemptPhase::Reserved
            && self.native_launch_intent_option.is_none()
            && self.native_launch_binding_option.is_none()
            && self.registration_acknowledgement_option.is_none()
            && self.prompt_delivery_intent_option.is_none()
            && self.prompt_delivery_result_option.is_none()
    }
}

/// Reserved is only positive no-effect evidence when the separate native
/// evidence tables agree. Reservation return is an independent predicate.
pub(crate) trait ChecksUnissuedLaunch {
    fn launch_was_unissued(&self, attempt: &signal_flow::LaunchAttempt)
    -> Result<bool, StoreError>;
    fn has_external_claim(
        &self,
        request: &signal_flow::LaunchRequestId,
    ) -> Result<bool, StoreError>;
    fn pre_intent_claim_accounted(
        &self,
        attempt: &signal_flow::LaunchAttempt,
        outcome: Option<&LaunchOutcome>,
    ) -> Result<bool, StoreError>;
    fn pre_intent_claim_pending(
        &self,
        request: &signal_flow::LaunchRequestId,
    ) -> Result<bool, StoreError>;
}

impl ChecksUnissuedLaunch for FlowStore {
    fn launch_was_unissued(
        &self,
        attempt: &signal_flow::LaunchAttempt,
    ) -> Result<bool, StoreError> {
        use super::created_pane::ReadsCreatedLaunchPane;
        use super::native_absence::KeepsNativeAbsence;
        use super::opened_thread::RecordsOpenedThreads;
        let request = &attempt.launch_request_id;
        Ok(attempt.proves_pre_native()
            && attempt.launch_profile.launch_request_id == *request
            && self.recorded_launch_pane(&request.0)?.is_none()
            && self.opened_thread(&request.0)?.is_none()
            && self.launch_cleanup(&request.0)?.is_none()
            && self.native_absence(request)?.is_none()
            && self.launch_no_pane(request)?.is_none())
    }

    fn has_external_claim(
        &self,
        request: &signal_flow::LaunchRequestId,
    ) -> Result<bool, StoreError> {
        Ok(
            self.launch_claim(request)?.is_some()
                || self.reservation_for_launch(request)?.is_some(),
        )
    }

    fn pre_intent_claim_accounted(
        &self,
        attempt: &signal_flow::LaunchAttempt,
        outcome: Option<&LaunchOutcome>,
    ) -> Result<bool, StoreError> {
        let request = &attempt.launch_request_id;
        if !self.reservation_clear(request)? {
            return Ok(false);
        }
        let Some(claim) = self.launch_claim(request)? else {
            return Ok(true);
        };
        let matches = match (attempt.launch_profile.flow_id_option.as_ref(), outcome) {
            (None, Some(LaunchOutcome::StartRejected(refusal)))
            | (
                Some(_),
                Some(LaunchOutcome::ReplaceRejected(signal_flow::ReplaceRejection::LaunchRefused(
                    refusal,
                ))),
            ) => claim.refusal.as_ref() == Some(refusal),
            _ => false,
        };
        Ok(matches)
    }

    fn pre_intent_claim_pending(
        &self,
        request: &signal_flow::LaunchRequestId,
    ) -> Result<bool, StoreError> {
        if !self.has_external_claim(request)? {
            return Ok(false);
        }
        let Some(attempt) = self.launch_attempt(&request.0)? else {
            return Ok(true);
        };
        Ok(
            attempt.launch_attempt_phase == signal_flow::LaunchAttemptPhase::Reserved
                && (!self.launch_was_unissued(&attempt)?
                    || !self.pre_intent_claim_accounted(
                        &attempt,
                        self.launch_outcome(&request.0)?.as_ref(),
                    )?),
        )
    }
}
pub(super) trait DescribesFreshCohorts {
    fn descriptor() -> TableDescriptor<FreshLaunchCohort>;
}
impl DescribesFreshCohorts for FreshLaunchCohort {
    fn descriptor() -> TableDescriptor<Self> {
        TableDescriptor::new(
            TableName::new(TABLE),
            FamilyName::new(FAMILY),
            SchemaHash::for_label(SCHEMA),
        )
    }
}
impl MemoryDefinition for FreshLaunchCohort {
    fn memory_version() -> MemoryVersion {
        MemoryVersion::new(2)
    }

    fn schema_hash() -> SchemaHash {
        SchemaHash::for_label(SCHEMA)
    }
}
impl EngineRecord for FreshLaunchCohort {
    fn record_key(&self) -> RecordKey {
        RecordKey::new(FlowStore::faculty_record_key(&self.faculty))
    }
}
pub(crate) trait TracksFreshLaunches {
    fn fresh_cohort(&self, faculty: &Faculty) -> Result<Option<FreshLaunchCohort>, StoreError>;
    #[cfg(test)]
    fn claim_fresh(
        &self,
        faculty: &Faculty,
        request: &signal_flow::LaunchRequestId,
        prefix: &[QueueEntry],
    ) -> Result<bool, StoreError>;
    fn reconcile_fresh(&self, claim: &FreshLaunchCohort) -> Result<(), StoreError>;
    fn recover_fresh_launches(&self) -> Result<(), StoreError>;
    fn stage_fresh_confirmation(
        &self,
        commit: AtomicCommit,
        attempt: &signal_flow::LaunchAttempt,
        taking: &mut metaflow::TakenFaculty,
    ) -> Result<AtomicCommit, StoreError>;
}
trait SelectsClaimedPrefix {
    fn take_prefix(&self, stored: &mut StoredMetaflow) -> Result<Vec<QueueEntry>, StoreError>;
}
impl SelectsClaimedPrefix for FreshLaunchCohort {
    fn take_prefix(&self, stored: &mut StoredMetaflow) -> Result<Vec<QueueEntry>, StoreError> {
        let queue = &mut stored.metaflow.queue.0;
        if stored.metaflow.faculty != self.faculty
            || !queue
                .iter()
                .take(self.delivery_id_vector.len())
                .map(|q| &q.delivery_id)
                .eq(self.delivery_id_vector.iter())
        {
            return Err(StoreError::StateInvariant);
        }
        Ok(queue.drain(..self.delivery_id_vector.len()).collect())
    }
}
impl TracksFreshLaunches for FlowStore {
    fn fresh_cohort(&self, faculty: &Faculty) -> Result<Option<FreshLaunchCohort>, StoreError> {
        let found = self.engine.match_records(QueryPlan::key(
            self.fresh_launch_cohorts,
            RecordKey::new(Self::faculty_record_key(faculty)),
        ))?;
        Ok(match found.records() {
            [] => None,
            [claim] => Some(claim.clone()),
            _ => return Err(StoreError::StateInvariant),
        })
    }
    #[cfg(test)]
    fn claim_fresh(
        &self,
        faculty: &Faculty,
        request: &signal_flow::LaunchRequestId,
        prefix: &[QueueEntry],
    ) -> Result<bool, StoreError> {
        let _guard = self
            .logical_deliveries
            .write_gate
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        let Some(stored) = self.stored_metaflow(faculty)? else {
            return Ok(false);
        };
        if stored.metaflow.state != flow_ethos::State::Asleep
            || !stored.metaflow.queue.0.starts_with(prefix)
            || self.fresh_cohort(faculty)?.is_some()
        {
            return Ok(false);
        }
        for entry in prefix {
            if !self.queue_entry_is_writable(entry)? {
                return Ok(false);
            }
        }
        let claim = FreshLaunchCohort {
            faculty: faculty.clone(),
            launch_request_id: request.clone(),
            delivery_id_vector: prefix.iter().map(|q| q.delivery_id).collect(),
        };
        self.engine.commit_atomic(
            self.engine
                .begin_atomic_commit()
                .assert(self.fresh_launch_cohorts, claim),
        )?;
        #[cfg(test)]
        crate::test_faults::InjectsCrashes::crash_if_armed(
            &self.faults,
            crate::test_faults::CrashPoint::AfterFreshClaim,
        );
        Ok(true)
    }
    fn recover_fresh_launches(&self) -> Result<(), StoreError> {
        for claim in self
            .engine
            .match_records(QueryPlan::all(self.fresh_launch_cohorts))?
            .records()
        {
            self.reconcile_fresh(claim)?;
        }
        Ok(())
    }
    fn reconcile_fresh(&self, claim: &FreshLaunchCohort) -> Result<(), StoreError> {
        let Some(current) = self.fresh_cohort(&claim.faculty)? else {
            return Ok(());
        };
        if current != *claim {
            return Ok(());
        }
        use super::successor::OwesSuccessors;
        if self
            .successor_intent(&claim.faculty)?
            .is_some_and(|intent| {
                !intent.launch_request_id.0.is_empty()
                    && intent.launch_request_id != claim.launch_request_id
            })
        {
            // Conflicting durable identities cannot settle each other.
            // Keep both; a confirmed fresh cohort must not unlink a
            // differently named successor with possible native effects.
            return Ok(());
        }
        let id = &claim.launch_request_id.0;
        let attempt = self.launch_attempt(id)?;
        if let Some(attempt) = &attempt
            && (attempt.launch_profile.faculty != claim.faculty
                || attempt.launch_request_id != claim.launch_request_id)
        {
            return Err(StoreError::StateInvariant);
        }
        let pre_native = match &attempt {
            Some(attempt) => self.launch_was_unissued(attempt)?,
            None => false,
        };
        let outcome = self.launch_outcome(id)?;
        if outcome.is_none()
            && attempt.as_ref().is_none_or(|attempt| {
                attempt.launch_attempt_phase == signal_flow::LaunchAttemptPhase::Reserved
            })
        {
            use super::metaflow_declaration::ReadsMetaflowDeclarations;
            use super::ordered_replacement::OrdersReplacements;
            use super::overriding::DecidesParkedLaunches;
            use crate::generated::overriding::ParksHeldLaunches;
            if self.has_external_claim(&claim.launch_request_id)?
                || self.start_permitted(&claim.launch_request_id)?
                || ((self.marked_held_launch(claim.launch_request_id.clone())?
                    || self.ordered_launch_request(id)?.is_some())
                    && self.metaflow_declaration(&claim.faculty)?.is_some())
            {
                // A genuinely parked request is still governed by its
                // disposition. A begun claim has a separate exact recovery.
                return Ok(());
            }
        }
        let reservation_clear = self.reservation_clear(&claim.launch_request_id)?;
        if pre_native && reservation_clear && outcome.is_none() {
            // This historical automatic attempt neither began a claim nor
            // gained authority to open a seat.
            self.record_launch_outcome(
                id,
                LaunchOutcome::StartRejected(signal_flow::StartRejection::StartRequired),
            )?;
        }
        if let Some(attempt) = &attempt
            && let Some(PromptDeliveryResult::Observed(receipt)) =
                &attempt.prompt_delivery_result_option
        {
            if !matches!(self.confirm_start(&receipt.flow_id.0)?, Output::Started(_)) {
                return Err(StoreError::StateInvariant);
            }
            return Ok(());
        }
        let _guard = self
            .logical_deliveries
            .write_gate
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        let possible = attempt
            .as_ref()
            .is_some_and(|a| a.prompt_delivery_intent_option.is_some());
        if !possible {
            // No prompt intent means no queued input was issued. The
            // native seat may still exist even if launch was refused;
            // release its identity only on pre-native or cleanup proof.
            let safe = match &attempt {
                Some(attempt) if pre_native => {
                    self.pre_intent_claim_accounted(attempt, outcome.as_ref())?
                }
                Some(_) => self.completed_opened_cleanup(id)?,
                None => !self.has_external_claim(&claim.launch_request_id)?,
            };
            if !reservation_clear || !safe {
                return Ok(());
            }
            self.engine.commit_atomic(
                self.engine
                    .begin_atomic_commit()
                    .retract(self.fresh_launch_cohorts, claim.record_key()),
            )?;
            return Ok(());
        }
        // The old native session may still own the Faculty, even after all
        // possibly submitted requests have become final Uncertain. Keep its
        // launch identity until that same attempt confirms; later arrivals
        // must not launch a duplicate session.
        if claim.delivery_id_vector.is_empty() {
            return Ok(());
        }
        let mut stored = self
            .stored_metaflow(&claim.faculty)?
            .ok_or(StoreError::StateInvariant)?;
        let prefix = claim.take_prefix(&mut stored)?;
        let (commit, _) = self.stage_queue_states(
            self.engine.begin_atomic_commit(),
            &claim.faculty,
            &prefix,
            &DeliveryState::Uncertain,
            Some(&RequestState::Settled),
        )?;
        let mut guarded = claim.clone();
        guarded.delivery_id_vector.clear();
        self.engine.commit_atomic(
            commit
                .mutate(self.metaflows, stored)
                .mutate(self.fresh_launch_cohorts, guarded),
        )?;
        self.launch_changes.announce();
        Ok(())
    }
    fn stage_fresh_confirmation(
        &self,
        mut commit: AtomicCommit,
        attempt: &signal_flow::LaunchAttempt,
        taking: &mut metaflow::TakenFaculty,
    ) -> Result<AtomicCommit, StoreError> {
        let Some(claim) = self.fresh_cohort(&attempt.launch_profile.faculty)? else {
            return Ok(commit);
        };
        if claim.launch_request_id != attempt.launch_request_id {
            return Err(StoreError::StateInvariant);
        }
        use super::successor::OwesSuccessors;
        if self
            .successor_intent(&claim.faculty)?
            .is_some_and(|intent| {
                !intent.launch_request_id.0.is_empty()
                    && intent.launch_request_id != claim.launch_request_id
            })
        {
            return Err(StoreError::StateInvariant);
        }
        let entries = claim.take_prefix(&mut taking.metaflow)?;
        let key = claim.record_key();
        if entries.is_empty() {
            return Ok(commit.retract(self.fresh_launch_cohorts, key));
        }
        let binding = attempt
            .native_launch_binding_option
            .as_ref()
            .ok_or(StoreError::StateInvariant)?;
        let state = match &attempt.prompt_delivery_result_option {
            Some(PromptDeliveryResult::Observed(receipt))
                if receipt.launch_request_id == claim.launch_request_id
                    && binding.flow_id == receipt.flow_id
                    && binding.native_session_id == receipt.native_session_id =>
            {
                DeliveryState::Delivered(NativeReceipt {
                    harness_kind: binding.harness_kind.clone(),
                    native_session_id: receipt.native_session_id.clone(),
                    native_prompt_id: signal_flow::NativePromptId(receipt.native_turn_id.0.clone()),
                })
            }
            Some(PromptDeliveryResult::Ambiguous(_)) => DeliveryState::Uncertain,
            _ => return Err(StoreError::StateInvariant),
        };
        let (staged, arrivals) = self.stage_queue_states(
            commit,
            &claim.faculty,
            &entries,
            &state,
            Some(&RequestState::Settled),
        )?;
        commit = self.stage_queue_arrivals(
            staged,
            &claim.faculty,
            Some(&binding.flow_id.0),
            true,
            arrivals,
        )?;
        if matches!(state, DeliveryState::Delivered(_))
            && attempt.launch_profile.flow_kind == signal_flow::FlowKind::Simplified
            && let Some(entry) = entries.first()
            && let signal_flow::SentBy::Sender(to) = &entry.sent_by
        {
            let reply = SimplifiedReplyBinding {
                flow_id: binding.flow_id.clone(),
                input_delivery_id: InputDeliveryId(entry.delivery_id),
                source: Source(claim.faculty),
                recipient: Recipient(to.clone()),
                completed: Completed(false),
            };
            commit = commit.assert(self.logical_deliveries.simplified_replies, reply);
        }
        Ok(commit.retract(self.fresh_launch_cohorts, key))
    }
}
