//! The replacements ordered from outside that wait for their flow's idle
//! event. A Refresh.Address, or a Launch or Replace naming a live flow,
//! never closes a working flow: when the flow does not rest, the order is
//! recorded here, keyed by its metaflow's Address, and carried out at the
//! flow's idle event, its Stop or its Codex thread's turn completed, once
//! the flow rests. A Launch's order holds its whole profile, its origin and
//! the digest of the first prompt it composed to, so a Nexus that starts
//! again carries it out as it was asked. The flow still receives what is
//! sent to it until it rests.

use super::{AnnouncesLaunchChanges, FlowStore, ReadsFlowMemory, StoreError};
pub(crate) use crate::generated::memory::{OrderedLaunch, OrderedReplacement, ReplacementOrder};
use sema_engine::{
    AtomicCommit, EngineRecord, FamilyName, MemoryDefinition, MemoryVersion, QueryPlan, RecordKey,
    SchemaHash, TableDescriptor, TableName,
};
use signal_flow::{Address, LaunchAttempt, LaunchAttemptPhase};

pub(super) const ORDERED_REPLACEMENT_TABLE_NAME: TableName =
    TableName::new("flow_nexus_ordered_replacements");
pub(super) const ORDERED_REPLACEMENT_FAMILY: &str = "flow-nexus-ordered-replacement";
pub(super) const ORDERED_REPLACEMENT_SCHEMA: &str = "flow-nexus-ordered-replacement-v2";

impl EngineRecord for OrderedReplacement {
    fn record_key(&self) -> RecordKey {
        RecordKey::new(FlowStore::address_record_key(&self.address))
    }
}

impl MemoryDefinition for OrderedReplacement {
    fn memory_version() -> MemoryVersion {
        MemoryVersion::new(2)
    }

    fn schema_hash() -> SchemaHash {
        SchemaHash::for_label(ORDERED_REPLACEMENT_SCHEMA)
    }
}

pub(super) trait DescribesOrderedReplacementTable {
    fn descriptor() -> TableDescriptor<OrderedReplacement>;
}

impl DescribesOrderedReplacementTable for OrderedReplacement {
    fn descriptor() -> TableDescriptor<OrderedReplacement> {
        TableDescriptor::new(
            ORDERED_REPLACEMENT_TABLE_NAME,
            FamilyName::new(ORDERED_REPLACEMENT_FAMILY),
            SchemaHash::for_label(ORDERED_REPLACEMENT_SCHEMA),
        )
        .with_predecessor::<super::refresh_caller_upgrade::OrderedReplacementV1>()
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
            ReplacementOrder::Refresh(_) | ReplacementOrder::Restart => None,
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
    fn forget_ordered_replacement(&self, address: &Address) -> Result<(), StoreError>;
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
        use super::fresh_launch::ChecksUnissuedLaunch;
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
            if self.legacy_parked_unresolved(request)?
                || self.pre_intent_claim_pending(request)?
                || order
                    .ordered_launch()
                    .is_some_and(|launch| launch.launch_profile.launch_request_id == *request)
            {
                return Err(StoreError::StateInvariant);
            }
            commit = self.stage_forget_unbegun_launch(commit, request)?;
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

    fn forget_ordered_replacement(&self, address: &Address) -> Result<(), StoreError> {
        use super::fresh_launch::ChecksUnissuedLaunch;
        use super::unbegun_launch::TracksUnbegunLaunches;
        use crate::generated::overriding::ParksHeldLaunches;
        let Some(order) = self.ordered_replacement(address)? else {
            return Ok(());
        };
        let mut commit = self.engine.begin_atomic_commit().retract(
            self.ordered_replacements,
            RecordKey::new(FlowStore::address_record_key(address)),
        );
        if let Some(launch) = order.ordered_launch() {
            let request = &launch.launch_profile.launch_request_id;
            if self.legacy_parked_unresolved(request)?
                || self.pre_intent_claim_pending(request)?
                // An authorized order can be parked again before its
                // first effect; the held row still needs this provenance.
                || (self.marked_held_launch(request.clone())?
                    && self.start_origin_proven(request)?)
            {
                return Ok(());
            }
            commit = self.stage_forget_unbegun_launch(commit, request)?;
        }
        self.engine.commit_atomic(commit)?;
        self.launch_changes.announce();
        Ok(())
    }
}
