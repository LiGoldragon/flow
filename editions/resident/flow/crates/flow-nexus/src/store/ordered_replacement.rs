//! The replacements ordered from outside that wait for their flow's idle
//! event. A Refresh.Address, or a Launch or Replace naming a live flow,
//! never closes a working flow: when the flow does not rest, the order is
//! recorded here, keyed by its metaflow's Address, and carried out at the
//! flow's idle event, its Stop or its Codex thread's turn completed, once
//! the flow rests. A Launch's order holds its whole profile, its origin and
//! the digest of the first prompt it composed to, so a Nexus that starts
//! again carries it out as it was asked. The flow still receives what is
//! sent to it until it rests.

use super::writer_version::StampsWrites as _;
use super::{AnnouncesLaunchChanges, FlowStore, ReadsFlowMemory, StoreError};
pub(crate) use crate::generated::memory::{OrderedLaunch, OrderedReplacement, ReplacementOrder};
use flow_ethos::Metaflow;
use sema_engine::{
    AtomicCommit, EngineRecord, FamilyName, MemoryDefinition, MemoryVersion, QueryPlan, RecordKey,
    SchemaHash, TableDescriptor, TableName,
};
use signal_flow::{Address, LaunchAttempt, LaunchAttemptPhase};

pub(super) const ORDERED_REPLACEMENT_TABLE_NAME: TableName =
    TableName::new("flow_nexus_ordered_replacements");
pub(super) const ORDERED_REPLACEMENT_FAMILY: &str = "flow-nexus-ordered-replacement";
pub(super) const ORDERED_REPLACEMENT_SCHEMA: &str = "flow-nexus-ordered-replacement-v3";

impl EngineRecord for OrderedReplacement {
    fn record_key(&self) -> RecordKey {
        RecordKey::new(FlowStore::address_record_key(&self.address))
    }
}

impl MemoryDefinition for OrderedReplacement {
    fn memory_version() -> MemoryVersion {
        MemoryVersion::new(3)
    }

    fn schema_hash() -> SchemaHash {
        SchemaHash::for_label(ORDERED_REPLACEMENT_SCHEMA)
    }
}

pub(crate) trait DescribesOrderedReplacementTable {
    fn descriptor() -> TableDescriptor<OrderedReplacement>;
}

impl DescribesOrderedReplacementTable for OrderedReplacement {
    fn descriptor() -> TableDescriptor<OrderedReplacement> {
        TableDescriptor::new(
            ORDERED_REPLACEMENT_TABLE_NAME,
            FamilyName::new(ORDERED_REPLACEMENT_FAMILY),
            SchemaHash::for_label(ORDERED_REPLACEMENT_SCHEMA),
        )
        .with_predecessor::<super::feature_name_upgrade::frozen::OrderedReplacementBefore>()
    }
}

/// The launch request an ordered Launch answers by.
pub(crate) trait NamesOrderedLaunch {
    fn ordered_launch(&self) -> Option<&OrderedLaunch>;
}

impl NamesOrderedLaunch for OrderedReplacement {
    fn ordered_launch(&self) -> Option<&OrderedLaunch> {
        match &self.replacement_order {
            ReplacementOrder::Launch(launch) => Some(&**launch),
            ReplacementOrder::Refresh(_) | ReplacementOrder::HarnessReset => None,
        }
    }
}

/// The attempt a waiting Launch answers as: LaunchPending, and
/// Observe.Launch until its replacement is under way. Nothing of it is
/// launched yet; its launch request is held by the order alone.
pub(crate) trait ShowsWaitingAttempt {
    fn waiting_attempt(&self) -> LaunchAttempt;
}

impl ShowsWaitingAttempt for OrderedLaunch {
    fn waiting_attempt(&self) -> LaunchAttempt {
        LaunchAttempt {
            launch_request_id: self.launch_profile.launch_request_id.clone(),
            launch_profile: self.launch_profile.clone(),
            prompt_sha256: signal_flow::PromptSha256(self.prompt_sha256.clone().0),
            origin: self.origin.clone(),
            launch_attempt_phase: LaunchAttemptPhase::Reserved,
            native_launch_intent_option: None,
            native_launch_binding_option: None,
            registration_acknowledgement_option: None,
            prompt_delivery_intent_option: None,
            prompt_delivery_result_option: None,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum OrderRetirement {
    Ordinary,
    LostPredecessor,
    ReleaseStart,
    OwedPredecessorLost,
}

pub(crate) enum OwedOrderedDecision {
    NoMatchingOrder,
    Awake(Metaflow),
    Preserve,
    Lost,
}

/// Retires only the exact, current ordered launch which Memory still proves
/// has crossed no launch boundary. Its permit leaves in the same commit.
/// Retirement keeps its successor while the exact queue still needs disposition;
/// historical or already-begun launch custody is not inferred away.
trait RetiresUntouchedOrderedLaunch {
    fn stage_retire_untouched_ordered_launch(
        &self,
        commit: AtomicCommit,
        order: &OrderedReplacement,
        reason: OrderRetirement,
    ) -> Result<Option<AtomicCommit>, StoreError>;
}

impl RetiresUntouchedOrderedLaunch for FlowStore {
    fn stage_retire_untouched_ordered_launch(
        &self,
        mut commit: AtomicCommit,
        order: &OrderedReplacement,
        reason: OrderRetirement,
    ) -> Result<Option<AtomicCommit>, StoreError> {
        use super::fresh_launch::ChecksUnissuedLaunch;
        use super::overriding::DecidesParkedLaunches;
        use super::successor::OwesSuccessors;
        use super::unbegun_launch::{TracksUnbegunLaunches, UnbegunOrigin};
        use super::{ReadsLaunchAttempt, RecordsLaunchOutcome, RecordsReplacement};
        use crate::generated::overriding::ParksHeldLaunches;

        let untouched_only = matches!(
            reason,
            OrderRetirement::ReleaseStart | OrderRetirement::OwedPredecessorLost
        );
        let Some(launch) = order.ordered_launch() else {
            return Ok((!untouched_only).then_some(commit));
        };
        let request = &launch.launch_profile.launch_request_id;
        let proof = self.unbegun_launch(request)?;
        let attempt = self.launch_attempt(&request.0)?;
        let outcome = self.launch_outcome(&request.0)?;
        if self.marked_held_launch(request.clone())?
            || (untouched_only && proof.is_none())
            || (reason == OrderRetirement::ReleaseStart && attempt.is_none())
        {
            return Ok(None);
        }
        if let Some(proof) = proof {
            if proof.source != UnbegunOrigin::Ordered
                || proof.profile != launch.launch_profile
                || proof.origin != launch.origin
            {
                return Ok(None);
            }

            if let Some(attempt) = attempt.as_ref() {
                if attempt.launch_request_id != *request
                    || attempt.launch_profile != launch.launch_profile
                    || attempt.origin != launch.origin
                    || self.pre_intent_claim_pending(request)?
                {
                    return Ok(None);
                }
                // An Ordered record may still identify the original
                // authority after Begin. Later exact evidence owns the
                // effect; an untouched-only path cannot retire it.
                if outcome.is_some()
                    || self.has_external_claim(request)?
                    || !self.launch_was_unissued(attempt)?
                {
                    return Ok((!untouched_only).then_some(commit));
                }
                // A reservation alone is not a Held disposition. Once its
                // predecessor is gone, a plain unissued reservation needs
                // a durable result as well as the removal of its warrants.
                if reason == OrderRetirement::Ordinary {
                    return Ok(None);
                }
            }
            if outcome.is_some()
                || self.has_external_claim(request)?
                || !self.start_origin_proven(request)?
                || self.pre_intent_claim_pending(request)?
            {
                return Ok(None);
            }

            let successor = self.successor_intent(&order.address)?;
            if successor.as_ref().is_some_and(|intent| {
                intent.launch_request_id == *request && intent.predecessor != order.predecessor
            }) {
                // The same request points at a different predecessor.
                // This is neither our exact obligation nor a foreign ID.
                return Ok(None);
            }
            if (attempt.is_some() || reason == OrderRetirement::OwedPredecessorLost)
                && self
                    .replacement(&request.0)?
                    .is_some_and(|replacement| replacement.predecessor != order.predecessor)
            {
                return Ok(None);
            }
            if attempt.is_some() {
                commit = commit.assert(
                    self.launch_outcomes,
                    crate::generated::memory::StoredLaunchOutcome {
                        launch_request_id: request.clone(),
                        launch_outcome: super::LaunchOutcome::StartRejected(
                            signal_flow::StartRejection::StartRequired,
                        ),
                    },
                );
            }
            commit = self.stage_forget_unbegun_launch(commit, request)?;
            if self.start_permitted(request)? {
                commit =
                    commit.retract(self.launch_start_permits, RecordKey::new(request.0.clone()));
            }
            if reason != OrderRetirement::OwedPredecessorLost
                && successor.is_some_and(|intent| intent.launch_request_id == *request)
                && !self.has_successor_queue_work(&order.address)?
            {
                commit = commit.retract(
                    self.successor_intents,
                    RecordKey::new(FlowStore::address_record_key(&order.address)),
                );
            }
            return Ok(Some(commit));
        }

        // Once an independently recorded effect has begun, the order is no
        // longer its custody and may retire. Never retract the permit,
        // successor or effect records in that case. A proof-less Reserved
        // row (including an old permitted row) remains historical unknown.
        if self.pre_intent_claim_pending(request)? {
            return Ok(None);
        }
        let begun = match attempt.as_ref() {
            Some(attempt)
                if attempt.launch_request_id == *request
                    && attempt.launch_profile == launch.launch_profile
                    && attempt.origin == launch.origin =>
            {
                outcome.is_some()
                    || self.has_external_claim(request)?
                    || !self.launch_was_unissued(attempt)?
            }
            Some(_) | None => false,
        };
        Ok(begun.then_some(commit))
    }
}

pub(crate) trait OrdersReplacements {
    /// The replacement waiting at `address`, if any.
    fn ordered_replacement(
        &self,
        address: &Address,
    ) -> Result<Option<OrderedReplacement>, StoreError>;
    /// Every replacement waiting.
    fn ordered_replacements(&self) -> Result<Vec<OrderedReplacement>, StoreError>;
    /// The waiting Launch whose profile carries `launch_request_id`.
    fn ordered_launch_request(
        &self,
        launch_request_id: &str,
    ) -> Result<Option<OrderedReplacement>, StoreError>;
    /// Records the order, in its own write. A launch observer re-reads.
    fn order_replacement(&self, order: OrderedReplacement) -> Result<(), StoreError>;
    /// Retracts the order at `address`, if one is recorded, in its own
    /// write. A launch observer re-reads.
    fn forget_ordered_replacement(&self, order: &OrderedReplacement) -> Result<(), StoreError>;
    /// The caller owns both the address admission and exact launch effect.
    /// Only the loss of this predecessor can retire its plain reservation.
    fn retire_lost_ordered_replacement(&self, order: &OrderedReplacement)
    -> Result<(), StoreError>;
    /// Reconcile only this captured Release.Start order. True means the
    /// exact Awake seat was handled, including a decision to leave it Awake.
    fn reconcile_released_order(
        &self,
        order: &OrderedReplacement,
        normalize_seat: bool,
    ) -> Result<bool, StoreError>;
    /// The caller holds dispatch, the address admission and the exact
    /// launch effect lease. Keep the owed decision on this seat snapshot.
    fn reconcile_owed_order(
        &self,
        intent: &crate::generated::memory::SuccessorIntent,
    ) -> Result<OwedOrderedDecision, StoreError>;
    fn ordered_launch_matches(
        &self,
        order: &OrderedReplacement,
        profile: &signal_flow::LaunchProfile,
        origin: &signal_flow::Origin,
    ) -> Result<bool, StoreError>;
    fn ordered_reserve_authorized(
        &self,
        order: &OrderedReplacement,
        profile: &signal_flow::LaunchProfile,
        origin: &signal_flow::Origin,
    ) -> Result<bool, StoreError>;
}

trait ForgetsExactOrders {
    fn forget_exact_order(
        &self,
        order: &OrderedReplacement,
        reason: OrderRetirement,
    ) -> Result<(), StoreError>;
    fn stage_forget_exact_order(
        &self,
        order: &OrderedReplacement,
        reason: OrderRetirement,
    ) -> Result<Option<AtomicCommit>, StoreError>;
    fn ordered_seat_custody(&self, order: &OrderedReplacement) -> Result<bool, StoreError>;
    fn commit_order_and_sleep(
        &self,
        order: &OrderedReplacement,
        retirement: Option<AtomicCommit>,
    ) -> Result<(), StoreError>;
}

impl ForgetsExactOrders for FlowStore {
    fn forget_exact_order(
        &self,
        order: &OrderedReplacement,
        reason: OrderRetirement,
    ) -> Result<(), StoreError> {
        if let Some(commit) = self.stage_forget_exact_order(order, reason)? {
            self.engine.commit_atomic(commit)?;
            self.launch_changes.announce();
        }
        Ok(())
    }

    fn stage_forget_exact_order(
        &self,
        order: &OrderedReplacement,
        reason: OrderRetirement,
    ) -> Result<Option<AtomicCommit>, StoreError> {
        if self.ordered_replacement(&order.address)?.as_ref() != Some(order) {
            return Ok(None);
        }
        let commit = self.engine.begin_atomic_commit().retract(
            self.ordered_replacements,
            RecordKey::new(FlowStore::address_record_key(&order.address)),
        );
        self.stage_retire_untouched_ordered_launch(commit, order, reason)
    }

    fn ordered_seat_custody(&self, order: &OrderedReplacement) -> Result<bool, StoreError> {
        use super::address_hold::HoldsLaunchAddress;
        use super::down::RecordsDown;
        use super::harness_reset::RecordsHarnessResets;
        let predecessor = &order.predecessor.0;
        Ok(self.down(&order.address)?.is_some()
            || self.harness_reset_record(predecessor)?.is_some()
            || self.address_hold(predecessor)?.is_some())
    }

    fn commit_order_and_sleep(
        &self,
        order: &OrderedReplacement,
        retirement: Option<AtomicCommit>,
    ) -> Result<(), StoreError> {
        use super::metaflow::StagesMetaflowSleep;
        let retired = retirement.is_some();
        let commit = retirement.unwrap_or_else(|| self.engine.begin_atomic_commit());
        let Some(rested) =
            self.stage_metaflow_sleep(commit, &order.address, &order.predecessor.0)?
        else {
            return Err(StoreError::StateInvariant);
        };
        // A refusal cannot leave the exact Ended seat and its eligible
        // retirement in different states.
        self.engine.commit_atomic(rested.commit)?;
        if retired || rested.moved > 0 {
            self.launch_changes.announce();
        }
        Ok(())
    }
}

impl OrdersReplacements for FlowStore {
    fn ordered_replacement(
        &self,
        address: &Address,
    ) -> Result<Option<OrderedReplacement>, StoreError> {
        let records = self
            .engine
            .match_records(QueryPlan::key(
                self.ordered_replacements,
                RecordKey::new(FlowStore::address_record_key(address)),
            ))?
            .records()
            .to_vec();
        match records.as_slice() {
            [] => Ok(None),
            [order] => Ok(Some(order.clone())),
            _ => Err(StoreError::StateInvariant),
        }
    }

    fn ordered_replacements(&self) -> Result<Vec<OrderedReplacement>, StoreError> {
        Ok(self
            .engine
            .match_records(QueryPlan::all(self.ordered_replacements))?
            .records()
            .to_vec())
    }

    fn ordered_launch_request(
        &self,
        launch_request_id: &str,
    ) -> Result<Option<OrderedReplacement>, StoreError> {
        let mut orders = self.ordered_replacements()?.into_iter().filter(|order| {
            order.ordered_launch().is_some_and(|launch| {
                launch.launch_profile.launch_request_id.0 == launch_request_id
            })
        });
        let order = orders.next();
        if orders.next().is_some() {
            return Err(StoreError::StateInvariant);
        }
        Ok(order)
    }

    fn order_replacement(&self, order: OrderedReplacement) -> Result<(), StoreError> {
        use super::overriding::DecidesParkedLaunches;
        use super::unbegun_launch::{TracksUnbegunLaunches, UnbegunLaunch, UnbegunOrigin};
        use crate::generated::overriding::RemembersOverrides;
        let previous = self.ordered_replacement(&order.address)?;
        if previous.as_ref() == Some(&order) {
            return Ok(());
        }
        let mut commit = self.engine.begin_atomic_commit();
        if let Some(old) = previous
            .as_ref()
            .and_then(NamesOrderedLaunch::ordered_launch)
        {
            let request = &old.launch_profile.launch_request_id;
            if order
                .ordered_launch()
                .is_some_and(|launch| launch.launch_profile.launch_request_id == *request)
            {
                return Err(StoreError::StateInvariant);
            }
        }
        if let Some(old) = previous.as_ref() {
            let Some(retired) =
                self.stage_retire_untouched_ordered_launch(commit, old, OrderRetirement::Ordinary)?
            else {
                return Err(StoreError::StateInvariant);
            };
            commit = retired;
        }
        if let Some(launch) = order.ordered_launch() {
            let profile = &launch.launch_profile;
            if profile.address != order.address
                || profile.flow_id_option.as_ref().map(|id| id.0.as_str())
                    != Some(order.predecessor.0.as_str())
            {
                return Err(StoreError::StateInvariant);
            }
            commit = self.stage_new_unbegun_launch(
                commit,
                UnbegunLaunch {
                    profile: profile.clone(),
                    origin: launch.origin.clone(),
                    source: UnbegunOrigin::Ordered,
                },
            )?;
            if !self.permaflow_held(order.address.clone())? {
                commit = self.permit_start(commit, &profile.launch_request_id)?;
            }
        }
        let commit: AtomicCommit = match previous {
            Some(_) => commit.mutate(self.ordered_replacements, order),
            None => commit.assert(self.ordered_replacements, order),
        };
        self.engine.commit_atomic(commit)?;
        self.launch_changes.announce();
        Ok(())
    }

    fn forget_ordered_replacement(&self, order: &OrderedReplacement) -> Result<(), StoreError> {
        let _queue = self
            .logical_deliveries
            .write_gate
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        self.forget_exact_order(order, OrderRetirement::Ordinary)
    }

    fn retire_lost_ordered_replacement(
        &self,
        order: &OrderedReplacement,
    ) -> Result<(), StoreError> {
        use super::metaflow::SleepsMetaflows;
        let _queue = self
            .logical_deliveries
            .write_gate
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        let _seat = self
            .transitions_gate
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        if self.metaflow(&order.address)?.is_some_and(|metaflow| {
            matches!(metaflow.state, flow_ethos::State::Awake(id) if id.0 == order.predecessor.0)
        }) {
            return Ok(());
        }
        self.forget_exact_order(order, OrderRetirement::LostPredecessor)
    }

    fn reconcile_released_order(
        &self,
        order: &OrderedReplacement,
        normalize_seat: bool,
    ) -> Result<bool, StoreError> {
        use super::current_seat::{RecordsCurrentSeats, SeatDecision};
        use super::metaflow::SleepsMetaflows;
        use crate::generated::memory::SeatStanding;
        let _queue = self
            .logical_deliveries
            .write_gate
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        let _seat = self
            .transitions_gate
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        if self.ordered_replacement(&order.address)?.as_ref() != Some(order) {
            return Ok(false);
        }
        let address = &order.address;
        let predecessor = &order.predecessor.0;
        if !self.metaflow(address)?.is_some_and(|metaflow| {
            matches!(metaflow.state, flow_ethos::State::Awake(id) if &id.0 == predecessor)
        }) {
            self.forget_exact_order(order, OrderRetirement::ReleaseStart)?;
            return Ok(false);
        }
        // This is the exact seat's authoritative normalization decision.
        // In particular a live/unknown answer cannot fall through to a
        // second read that could sleep an ended seat without its order.
        if !matches!(
            self.seat_decision(predecessor)?,
            SeatDecision::Observed(SeatStanding::Ended)
        ) || self.ordered_seat_custody(order)?
        {
            return Ok(true);
        }
        if normalize_seat {
            let retirement = self.stage_forget_exact_order(order, OrderRetirement::ReleaseStart)?;
            self.commit_order_and_sleep(order, retirement)?;
        } else {
            self.forget_exact_order(order, OrderRetirement::ReleaseStart)?;
        }
        Ok(true)
    }

    fn reconcile_owed_order(
        &self,
        intent: &crate::generated::memory::SuccessorIntent,
    ) -> Result<OwedOrderedDecision, StoreError> {
        use super::current_seat::{RecordsCurrentSeats, SeatDecision};
        use super::metaflow::SleepsMetaflows;
        use super::successor::OwesSuccessors;
        use crate::generated::memory::{SeatStanding, SuccessionCause};
        use OwedOrderedDecision::*;
        let _seat = self
            .transitions_gate
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        let Some(order) = self.ordered_replacement(&intent.address)?.filter(|order| {
            intent.succession_cause == SuccessionCause::Replace
                && order.predecessor == intent.predecessor
                && order.ordered_launch().is_some_and(|launch| {
                    launch.launch_profile.launch_request_id == intent.launch_request_id
                        && launch.launch_profile.address == intent.address
                        && launch
                            .launch_profile
                            .flow_id_option
                            .as_ref()
                            .is_some_and(|id| id.0 == intent.predecessor.0)
                })
        }) else {
            return Ok(NoMatchingOrder);
        };
        if self.successor_intent(&intent.address)?.as_ref() != Some(intent)
            || self.ordered_seat_custody(&order)?
        {
            return Ok(Preserve);
        }
        let Some(metaflow) = self.metaflow(&intent.address)? else {
            return Ok(Preserve);
        };
        let normalize = match &metaflow.state {
            flow_ethos::State::Awake(id) if id.0 == intent.predecessor.0 => {
                if !matches!(
                    self.seat_decision(&id.0)?,
                    SeatDecision::Observed(SeatStanding::Ended)
                ) {
                    return Ok(Awake(metaflow));
                }
                true
            }
            flow_ethos::State::Asleep
                if metaflow
                    .past
                    .0
                    .last()
                    .is_some_and(|id| id.0 == intent.predecessor.0) =>
            {
                false
            }
            _ => return Ok(Preserve),
        };
        let Some(retirement) =
            self.stage_forget_exact_order(&order, OrderRetirement::OwedPredecessorLost)?
        else {
            // Preserve the order and let the existing custody checks handle
            // any independently settled effect or its retained Down queue.
            return Ok(Lost);
        };
        if normalize {
            self.commit_order_and_sleep(&order, Some(retirement))?;
        } else {
            self.engine.commit_atomic(retirement)?;
            self.launch_changes.announce();
        }
        Ok(Lost)
    }

    fn ordered_launch_matches(
        &self,
        order: &OrderedReplacement,
        profile: &signal_flow::LaunchProfile,
        origin: &signal_flow::Origin,
    ) -> Result<bool, StoreError> {
        Ok(order.address == profile.address
            && order.ordered_launch().is_some_and(|launch| {
                launch.launch_profile == *profile && launch.origin == *origin
            })
            && self.ordered_replacement(&order.address)?.as_ref() == Some(order))
    }

    fn ordered_reserve_authorized(
        &self,
        order: &OrderedReplacement,
        profile: &signal_flow::LaunchProfile,
        origin: &signal_flow::Origin,
    ) -> Result<bool, StoreError> {
        use super::overriding::DecidesParkedLaunches;
        use super::unbegun_launch::TracksUnbegunLaunches;
        let request = &profile.launch_request_id;
        Ok(self.ordered_launch_matches(order, profile, origin)?
            && self.start_permitted(request)?
            && self.start_origin_proven(request)?)
    }
}
