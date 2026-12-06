//! Provenance for a current parked or ordered launch that has not begun.
//! Legacy holds, orders and permits cannot establish this fact.
use super::fresh_launch::ChecksUnissuedLaunch;
use super::ordered_replacement::{NamesOrderedLaunch, OrdersReplacements};
use super::overriding::DecidesParkedLaunches;
use super::writer_version::StampsWrites as _;
use super::*;
use crate::generated::overriding::ParksHeldLaunches;

pub(super) const TABLE: &str = "flow_nexus_unbegun_launches";
pub(super) const FAMILY: &str = "flow-nexus-unbegun-launch";
pub(super) const SCHEMA: &str = "flow-nexus-unbegun-launch-v2";

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq)]
pub(crate) enum UnbegunOrigin {
    Held,
    Ordered,
}

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq)]
pub(crate) struct UnbegunLaunch {
    pub profile: LaunchProfile,
    pub origin: Origin,
    pub source: UnbegunOrigin,
}

impl EngineRecord for UnbegunLaunch {
    fn record_key(&self) -> RecordKey {
        RecordKey::new(self.profile.launch_request_id.0.clone())
    }
}

impl MemoryDefinition for UnbegunLaunch {
    fn memory_version() -> MemoryVersion {
        MemoryVersion::new(2)
    }
    fn schema_hash() -> SchemaHash {
        SchemaHash::for_label(SCHEMA)
    }
}

pub(super) trait DescribesUnbegunLaunchTable {
    fn descriptor() -> TableDescriptor<UnbegunLaunch>;
}

impl DescribesUnbegunLaunchTable for UnbegunLaunch {
    fn descriptor() -> TableDescriptor<Self> {
        TableDescriptor::new(
            TableName::new(TABLE),
            FamilyName::new(FAMILY),
            Self::schema_hash(),
        )
        .with_predecessor::<super::feature_name_upgrade::frozen::UnbegunLaunchBefore>()
    }
}

pub(crate) trait TracksUnbegunLaunches {
    fn unbegun_launch(
        &self,
        request: &signal_flow::LaunchRequestId,
    ) -> Result<Option<UnbegunLaunch>, StoreError>;
    /// Proven to be current and unbegun, independent of the Start permit.
    fn start_origin_proven(
        &self,
        request: &signal_flow::LaunchRequestId,
    ) -> Result<bool, StoreError>;
    fn has_parked_origin(&self, request: &signal_flow::LaunchRequestId)
    -> Result<bool, StoreError>;
    fn legacy_parked_unresolved(
        &self,
        request: &signal_flow::LaunchRequestId,
    ) -> Result<bool, StoreError>;
    /// Used only by writers creating a genuine new held/order row.
    fn stage_new_unbegun_launch(
        &self,
        commit: sema_engine::AtomicCommit,
        proof: UnbegunLaunch,
    ) -> Result<sema_engine::AtomicCommit, StoreError>;
    fn stage_forget_unbegun_launch(
        &self,
        commit: sema_engine::AtomicCommit,
        request: &signal_flow::LaunchRequestId,
    ) -> Result<sema_engine::AtomicCommit, StoreError>;
    #[cfg(test)]
    fn forget_unbegun_launch_for_fixture(
        &self,
        request: &signal_flow::LaunchRequestId,
    ) -> Result<(), StoreError>;
    #[cfg(test)]
    fn restore_ordered_unbegun_for_fixture(
        &self,
        order: &super::ordered_replacement::OrderedReplacement,
    ) -> Result<(), StoreError>;
}

impl TracksUnbegunLaunches for FlowStore {
    fn unbegun_launch(
        &self,
        request: &signal_flow::LaunchRequestId,
    ) -> Result<Option<UnbegunLaunch>, StoreError> {
        let records = self.engine.match_records(QueryPlan::key(
            self.unbegun_launches,
            RecordKey::new(&request.0),
        ))?;
        match records.records() {
            [] => Ok(None),
            [row] if row.profile.launch_request_id == *request => Ok(Some(row.clone())),
            _ => Err(StoreError::StateInvariant),
        }
    }

    fn start_origin_proven(
        &self,
        request: &signal_flow::LaunchRequestId,
    ) -> Result<bool, StoreError> {
        let Some(proof) = self.unbegun_launch(request)? else {
            return Ok(false);
        };
        if self.launch_outcome(&request.0)?.is_some() || self.has_external_claim(request)? {
            return Ok(false);
        }
        let attempt = self.launch_attempt(&request.0)?;
        if let Some(attempt) = &attempt
            && (!self.launch_was_unissued(attempt)?
                || attempt.launch_profile != proof.profile
                || attempt.origin != proof.origin)
        {
            return Ok(false);
        }
        if attempt.is_none() {
            use super::created_pane::ReadsCreatedLaunchPane;
            use super::launch_cleanup::KeepsLaunchCleanups;
            use super::launch_no_pane::KeepsLaunchNoPane;
            use super::native_absence::KeepsNativeAbsence;
            use super::opened_thread::RecordsOpenedThreads;
            if self.recorded_launch_pane(&request.0)?.is_some()
                || self.opened_thread(&request.0)?.is_some()
                || self.launch_cleanup(&request.0)?.is_some()
                || self.native_absence(request)?.is_some()
                || self.launch_no_pane(request)?.is_some()
            {
                return Ok(false);
            }
        }
        match proof.source {
            UnbegunOrigin::Held => {
                Ok(attempt.is_some() && self.marked_held_launch(request.clone())?)
            }
            UnbegunOrigin::Ordered => Ok(self
                .ordered_replacement(&proof.profile.address)?
                .is_some_and(|order| {
                    Some(order.predecessor.0.as_str())
                        == proof
                            .profile
                            .flow_id_option
                            .as_ref()
                            .map(|id| id.0.as_str())
                        && order.ordered_launch().is_some_and(|ordered| {
                            ordered.launch_profile == proof.profile
                                && ordered.origin == proof.origin
                        })
                })),
        }
    }

    fn has_parked_origin(
        &self,
        request: &signal_flow::LaunchRequestId,
    ) -> Result<bool, StoreError> {
        Ok(self.start_permitted(request)?
            || self.unbegun_launch(request)?.is_some()
            || self.marked_held_launch(request.clone())?
            || self.ordered_launch_request(&request.0)?.is_some())
    }

    fn legacy_parked_unresolved(
        &self,
        request: &signal_flow::LaunchRequestId,
    ) -> Result<bool, StoreError> {
        if !self.start_permitted(request)?
            || self.launch_outcome(&request.0)?.is_some()
            || self.has_external_claim(request)?
        {
            return Ok(false);
        }
        let attempt = self.launch_attempt(&request.0)?;
        Ok(attempt
            .as_ref()
            .is_none_or(|attempt| attempt.launch_attempt_phase == LaunchAttemptPhase::Reserved)
            && !self.start_origin_proven(request)?)
    }

    fn stage_new_unbegun_launch(
        &self,
        commit: sema_engine::AtomicCommit,
        proof: UnbegunLaunch,
    ) -> Result<sema_engine::AtomicCommit, StoreError> {
        use super::created_pane::ReadsCreatedLaunchPane;
        use super::launch_cleanup::KeepsLaunchCleanups;
        use super::launch_no_pane::KeepsLaunchNoPane;
        use super::native_absence::KeepsNativeAbsence;
        use super::opened_thread::RecordsOpenedThreads;
        let request = &proof.profile.launch_request_id;
        if request.0.is_empty()
            || self.unbegun_launch(request)?.is_some()
            || self.start_permitted(request)?
            || self.marked_held_launch(request.clone())?
            || self.ordered_launch_request(&request.0)?.is_some()
            || self.launch_attempt(&request.0)?.is_some()
            || self.launch_outcome(&request.0)?.is_some()
            || self.has_external_claim(request)?
            || self.recorded_launch_pane(&request.0)?.is_some()
            || self.opened_thread(&request.0)?.is_some()
            || self.launch_cleanup(&request.0)?.is_some()
            || self.native_absence(request)?.is_some()
            || self.launch_no_pane(request)?.is_some()
        {
            return Err(StoreError::StateInvariant);
        }
        Ok(commit.assert(self.unbegun_launches, proof))
    }

    fn stage_forget_unbegun_launch(
        &self,
        commit: sema_engine::AtomicCommit,
        request: &signal_flow::LaunchRequestId,
    ) -> Result<sema_engine::AtomicCommit, StoreError> {
        Ok(if self.unbegun_launch(request)?.is_some() {
            commit.retract(self.unbegun_launches, RecordKey::new(&request.0))
        } else {
            commit
        })
    }

    #[cfg(test)]
    fn forget_unbegun_launch_for_fixture(
        &self,
        request: &signal_flow::LaunchRequestId,
    ) -> Result<(), StoreError> {
        let commit =
            self.stage_forget_unbegun_launch(self.engine.begin_atomic_commit(), request)?;
        self.engine.commit_atomic(commit)?;
        Ok(())
    }

    #[cfg(test)]
    fn restore_ordered_unbegun_for_fixture(
        &self,
        order: &super::ordered_replacement::OrderedReplacement,
    ) -> Result<(), StoreError> {
        use super::overriding::DecidesParkedLaunches;
        let launch = order.ordered_launch().ok_or(StoreError::StateInvariant)?;
        let proof = UnbegunLaunch {
            profile: launch.launch_profile.clone(),
            origin: launch.origin.clone(),
            source: UnbegunOrigin::Ordered,
        };
        if self
            .unbegun_launch(&proof.profile.launch_request_id)?
            .is_some()
        {
            return Err(StoreError::StateInvariant);
        }
        let commit = self
            .engine
            .begin_atomic_commit()
            .assert(self.unbegun_launches, proof);
        let commit = self.permit_start(commit, &launch.launch_profile.launch_request_id)?;
        self.engine.commit_atomic(commit)?;
        Ok(())
    }
}
