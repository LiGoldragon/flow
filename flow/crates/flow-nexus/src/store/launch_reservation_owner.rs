//! Durable ownership of a Claude launch reservation and its external lane.
use super::events::ReadsEventRow;
use super::fresh_launch::ChecksUnissuedLaunch;
use super::writer_version::StampsWrites as _;
use super::*;
use crate::generated::memory::FlowEvents;
use signal_flow::{FlowId, LaunchRequestId, NativeSessionId};

pub(super) const TABLE: &str = "flow_nexus_launch_reservation_owners";
pub(super) const FAMILY: &str = "flow-nexus-launch-reservation-owner";
pub(super) const SCHEMA: &str = "flow-nexus-launch-reservation-owner-v1";
pub(super) const CLAIM_TABLE: &str = "flow_nexus_launch_claim_attempts";
pub(super) const CLAIM_FAMILY: &str = "flow-nexus-launch-claim-attempt";
pub(super) const CLAIM_SCHEMA: &str = "flow-nexus-launch-claim-attempt-v3";

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq)]
pub(crate) struct LaunchReservationOwner {
    pub request: LaunchRequestId,
    pub flow_id: FlowId,
    pub native_session_id: NativeSessionId,
    pub flows_root: String,
    pub lane_released: bool,
}

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq)]
pub(crate) enum ClaimAttemptPhase {
    Begun,
    Held(FlowId),
    Returning(FlowId),
    Returned(FlowId),
    NotClaimed,
}
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq)]
pub(crate) struct LaunchClaimAttempt {
    pub request: LaunchRequestId,
    pub native_session_id: NativeSessionId,
    pub flows_root: String,
    pub phase: ClaimAttemptPhase,
    pub refusal: Option<StartRejection>,
}
impl EngineRecord for LaunchClaimAttempt {
    fn record_key(&self) -> RecordKey {
        RecordKey::new(self.request.0.clone())
    }
}
impl MemoryDefinition for LaunchClaimAttempt {
    fn memory_version() -> MemoryVersion {
        MemoryVersion::new(3)
    }
    fn schema_hash() -> SchemaHash {
        SchemaHash::for_label(CLAIM_SCHEMA)
    }
}
pub(crate) trait DescribesLaunchClaimAttemptTable {
    fn descriptor() -> TableDescriptor<LaunchClaimAttempt>;
}
impl DescribesLaunchClaimAttemptTable for LaunchClaimAttempt {
    fn descriptor() -> TableDescriptor<Self> {
        TableDescriptor::new(
            TableName::new(CLAIM_TABLE),
            FamilyName::new(CLAIM_FAMILY),
            Self::schema_hash(),
        )
        .with_predecessor::<super::feature_name_upgrade::frozen::LaunchClaimAttemptBefore>()
        .with_predecessor::<super::refusal_shape_upgrade::frozen::LaunchClaimAttempt092>()
    }
}

impl EngineRecord for LaunchReservationOwner {
    fn record_key(&self) -> RecordKey {
        RecordKey::new(self.flow_id.0.clone())
    }
}
impl MemoryDefinition for LaunchReservationOwner {
    fn memory_version() -> MemoryVersion {
        MemoryVersion::new(1)
    }
    fn schema_hash() -> SchemaHash {
        SchemaHash::for_label(SCHEMA)
    }
}
pub(super) trait DescribesLaunchReservationOwnerTable {
    fn descriptor() -> TableDescriptor<LaunchReservationOwner>;
}
impl DescribesLaunchReservationOwnerTable for LaunchReservationOwner {
    fn descriptor() -> TableDescriptor<Self> {
        TableDescriptor::new(
            TableName::new(TABLE),
            FamilyName::new(FAMILY),
            Self::schema_hash(),
        )
    }
}

pub(crate) trait TracksLaunchClaims {
    fn begin_launch_claim(
        &self,
        request: &LaunchRequestId,
        session: &NativeSessionId,
        root: &str,
    ) -> Result<LaunchClaimAttempt, StoreError>;
    fn mark_launch_claim_unstarted(&self, request: &LaunchRequestId) -> Result<(), StoreError>;
    fn launch_claim(
        &self,
        request: &LaunchRequestId,
    ) -> Result<Option<LaunchClaimAttempt>, StoreError>;
    fn launch_claim_requests(&self) -> Result<Vec<LaunchRequestId>, StoreError>;
    fn adopt_launch_claim(
        &self,
        owner: &LaunchReservationOwner,
    ) -> Result<LaunchClaimAttempt, StoreError>;
    fn note_pre_intent_refusal(
        &self,
        request: &LaunchRequestId,
        refusal: StartRejection,
    ) -> Result<LaunchClaimAttempt, StoreError>;
    fn stage_launch_claim_return(
        &self,
        claim: &LaunchClaimAttempt,
        alias: &str,
    ) -> Result<(), StoreError>;
    /// The caller holds the exact alias lock and established marker absence
    /// or rebound. Only a legacy staged lane allows transferring that proof.
    fn stage_legacy_return_after_marker_absence(
        &self,
        claim: &LaunchClaimAttempt,
        alias: &str,
    ) -> Result<(), StoreError>;
    fn finish_launch_claim_return(
        &self,
        claim: &LaunchClaimAttempt,
        alias: &str,
    ) -> Result<(), StoreError>;
    fn reservation_clear(&self, request: &LaunchRequestId) -> Result<bool, StoreError>;
}

pub(crate) trait KeepsLaunchReservationOwners {
    fn hold_launch_reservation(
        &self,
        request: &LaunchRequestId,
        flow_id: &str,
        native_session_id: &str,
        flows_root: &str,
    ) -> Result<(), StoreError>;
    fn launch_reservation_owner(
        &self,
        flow_id: &str,
    ) -> Result<Option<LaunchReservationOwner>, StoreError>;
    fn reservation_for_launch(
        &self,
        request: &LaunchRequestId,
    ) -> Result<Option<LaunchReservationOwner>, StoreError>;
}

impl TracksLaunchClaims for FlowStore {
    fn begin_launch_claim(
        &self,
        request: &LaunchRequestId,
        session: &NativeSessionId,
        root: &str,
    ) -> Result<LaunchClaimAttempt, StoreError> {
        use super::overriding::DecidesParkedLaunches;
        use super::unbegun_launch::TracksUnbegunLaunches;
        // Only a newly recorded Begun grants authority to invoke the helper.
        let attempt = self
            .launch_attempt(&request.0)?
            .ok_or(StoreError::StateInvariant)?;
        if session.0.is_empty()
            || !std::path::Path::new(root).is_absolute()
            || self.launch_claim(request)?.is_some()
            || self.reservation_for_launch(request)?.is_some()
            || self.launch_outcome(&request.0)?.is_some()
            || attempt.launch_request_id != *request
            || !self.launch_was_unissued(&attempt)?
            || (self.has_parked_origin(request)?
                && (!self.start_permitted(request)? || !self.start_origin_proven(request)?))
        {
            return Err(StoreError::StateInvariant);
        }
        let c = LaunchClaimAttempt {
            request: request.clone(),
            native_session_id: session.clone(),
            flows_root: root.into(),
            phase: ClaimAttemptPhase::Begun,
            refusal: None,
        };
        // Begin ends proof that the request is untouched but leaves its
        // origin available until Intent or settlement. In particular, a
        // permitted Held replacement and a permitted Ordered replacement
        // must not become indistinguishable before authorizing Intent.
        let commit = self
            .engine
            .begin_atomic_commit()
            .assert(self.launch_claim_attempts, c.clone());
        self.engine.commit_atomic(commit)?;
        Ok(c)
    }
    fn mark_launch_claim_unstarted(&self, request: &LaunchRequestId) -> Result<(), StoreError> {
        let mut claim = self
            .launch_claim(request)?
            .ok_or(StoreError::StateInvariant)?;
        let attempt = self
            .launch_attempt(&request.0)?
            .ok_or(StoreError::StateInvariant)?;
        if claim.phase != ClaimAttemptPhase::Begun
            || claim.refusal.is_some()
            || attempt.launch_request_id != *request
            || !self.launch_was_unissued(&attempt)?
            || self.launch_outcome(&request.0)?.is_some()
            || self.reservation_for_launch(request)?.is_some()
        {
            return Err(StoreError::StateInvariant);
        }
        claim.phase = ClaimAttemptPhase::NotClaimed;
        claim.refusal = Some(StartRejection::BindingRefused(
            signal_flow::BindingRefusal::ClaimUnavailable,
        ));
        self.engine.commit_atomic(
            self.engine
                .begin_atomic_commit()
                .mutate(self.launch_claim_attempts, claim),
        )?;
        Ok(())
    }
    fn launch_claim(
        &self,
        request: &LaunchRequestId,
    ) -> Result<Option<LaunchClaimAttempt>, StoreError> {
        let rows = self
            .engine
            .match_records(QueryPlan::key(
                self.launch_claim_attempts,
                RecordKey::new(request.0.clone()),
            ))?
            .records()
            .to_vec();
        match rows.as_slice() {
            [] => Ok(None),
            [r] => Ok(Some(r.clone())),
            _ => Err(StoreError::StateInvariant),
        }
    }
    fn launch_claim_requests(&self) -> Result<Vec<LaunchRequestId>, StoreError> {
        let claims = self
            .engine
            .match_records(QueryPlan::all(self.launch_claim_attempts))?;
        let owners = self
            .engine
            .match_records(QueryPlan::all(self.launch_reservation_owners))?;
        let mut ids = claims
            .records()
            .iter()
            .map(|claim| claim.request.0.clone())
            .chain(owners.records().iter().map(|owner| owner.request.0.clone()))
            .collect::<Vec<_>>();
        ids.sort_unstable();
        ids.dedup();
        Ok(ids.into_iter().map(LaunchRequestId).collect())
    }
    fn adopt_launch_claim(
        &self,
        owner: &LaunchReservationOwner,
    ) -> Result<LaunchClaimAttempt, StoreError> {
        let _append = self
            .event_tables
            .append_gate
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        if self.launch_claim(&owner.request)?.is_some()
            || self.reservation_for_launch(&owner.request)?.as_ref() != Some(owner)
            || self.launch_reservation_owner(&owner.flow_id.0)?.as_ref() != Some(owner)
            || !std::path::Path::new(&owner.flows_root).is_absolute()
        {
            return Err(StoreError::StateInvariant);
        }
        // Legacy reserved launches already recorded the exact alias. Only
        // the alias lock and exact marker can authorize the next transition.
        let c = LaunchClaimAttempt {
            request: owner.request.clone(),
            native_session_id: owner.native_session_id.clone(),
            flows_root: owner.flows_root.clone(),
            phase: ClaimAttemptPhase::Held(owner.flow_id.clone()),
            refusal: None,
        };
        self.engine
            .assert(Assertion::new(self.launch_claim_attempts, c.clone()))?;
        Ok(c)
    }
    fn note_pre_intent_refusal(
        &self,
        request: &LaunchRequestId,
        refusal: StartRejection,
    ) -> Result<LaunchClaimAttempt, StoreError> {
        let mut c = self
            .launch_claim(request)?
            .ok_or(StoreError::StateInvariant)?;
        if let Some(existing) = &c.refusal {
            return if existing == &refusal {
                Ok(c)
            } else {
                Err(StoreError::StateInvariant)
            };
        }
        c.refusal = Some(refusal);
        self.engine.commit_atomic(
            self.engine
                .begin_atomic_commit()
                .mutate(self.launch_claim_attempts, c.clone()),
        )?;
        Ok(c)
    }
    fn stage_launch_claim_return(
        &self,
        claim: &LaunchClaimAttempt,
        alias: &str,
    ) -> Result<(), StoreError> {
        // The adapter is holding the exact alias lock. Serialize lane
        // checks and removal with Memory event writers, keeping the durable
        // per-request Returning proof after the old alias row is retracted.
        let _append = self
            .event_tables
            .append_gate
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        let mut c = self
            .launch_claim(&claim.request)?
            .ok_or(StoreError::StateInvariant)?;
        if c != *claim || self.flow(alias)?.is_some() {
            return Err(StoreError::StateInvariant);
        }
        let owner = self.launch_reservation_owner(alias)?;
        let lane = self.event_row(alias)?;
        let exact_owner = self.reservation_for_launch(&claim.request)?;
        let mut commit = self.engine.begin_atomic_commit();
        match &c.phase {
            ClaimAttemptPhase::Begun => {
                if owner.is_some() || lane.is_some() || exact_owner.is_some() {
                    return Err(StoreError::StateInvariant);
                }
            }
            ClaimAttemptPhase::Held(id) if id.0 == alias => {
                let owner = owner
                    .filter(|row| {
                        exact_owner.as_ref() == Some(row)
                            && row.request == claim.request
                            && row.native_session_id == claim.native_session_id
                            && row.flows_root == claim.flows_root
                    })
                    .ok_or(StoreError::StateInvariant)?;
                if owner.lane_released {
                    if lane.is_some() {
                        return Err(StoreError::StateInvariant);
                    }
                } else if lane.is_some_and(|row| row.recorded_harness_event_vector.is_empty()) {
                    commit = commit.retract(self.event_tables.events, RecordKey::new(alias));
                } else {
                    return Err(StoreError::StateInvariant);
                }
                commit = commit.retract(self.launch_reservation_owners, RecordKey::new(alias));
            }
            ClaimAttemptPhase::Returning(id)
                if id.0 == alias && exact_owner.is_none() && owner.is_none() && lane.is_none() =>
            {
                return Ok(());
            }
            _ => return Err(StoreError::StateInvariant),
        }
        c.phase = ClaimAttemptPhase::Returning(FlowId(alias.into()));
        self.engine
            .commit_atomic(commit.mutate(self.launch_claim_attempts, c))?;
        Ok(())
    }
    fn stage_legacy_return_after_marker_absence(
        &self,
        claim: &LaunchClaimAttempt,
        alias: &str,
    ) -> Result<(), StoreError> {
        let _append = self
            .event_tables
            .append_gate
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        let mut current = self
            .launch_claim(&claim.request)?
            .ok_or(StoreError::StateInvariant)?;
        if current != *claim
            || !matches!(&current.phase, ClaimAttemptPhase::Held(id) if id.0 == alias)
        {
            return Err(StoreError::StateInvariant);
        }
        let owner = self
            .launch_reservation_owner(alias)?
            .filter(|owner| {
                owner.request == claim.request
                    && owner.native_session_id == claim.native_session_id
                    && owner.flows_root == claim.flows_root
                    && owner.lane_released
            })
            .ok_or(StoreError::StateInvariant)?;
        if self.reservation_for_launch(&claim.request)?.as_ref() != Some(&owner) {
            return Err(StoreError::StateInvariant);
        }
        // Under the prior protocol the exact owner row remained after its
        // lane was retracted. A rebound may now own the lane; removing this
        // exact old owner row must neither inspect nor touch that lane.
        current.phase = ClaimAttemptPhase::Returning(owner.flow_id);
        self.engine.commit_atomic(
            self.engine
                .begin_atomic_commit()
                .retract(self.launch_reservation_owners, RecordKey::new(alias))
                .mutate(self.launch_claim_attempts, current),
        )?;
        Ok(())
    }
    fn finish_launch_claim_return(
        &self,
        claim: &LaunchClaimAttempt,
        alias: &str,
    ) -> Result<(), StoreError> {
        let mut c = self
            .launch_claim(&claim.request)?
            .ok_or(StoreError::StateInvariant)?;
        // No access to the alias row/lane here: an old staged return may
        // finish even after a new claimant reuses the alias.
        if c.phase != ClaimAttemptPhase::Returning(FlowId(alias.into()))
            || c.native_session_id != claim.native_session_id
            || c.flows_root != claim.flows_root
            || c.refusal != claim.refusal
        {
            return Err(StoreError::StateInvariant);
        }
        c.phase = ClaimAttemptPhase::Returned(FlowId(alias.into()));
        self.engine.commit_atomic(
            self.engine
                .begin_atomic_commit()
                .mutate(self.launch_claim_attempts, c),
        )?;
        Ok(())
    }
    fn reservation_clear(&self, request: &LaunchRequestId) -> Result<bool, StoreError> {
        // Consult the per-request record first: the old alias row is gone
        // while Returning and no longer proves the external release.
        Ok(self.launch_claim(request)?.is_none_or(|claim| {
            matches!(
                claim.phase,
                ClaimAttemptPhase::Returned(_) | ClaimAttemptPhase::NotClaimed
            )
        }) && self.reservation_for_launch(request)?.is_none())
    }
}

impl KeepsLaunchReservationOwners for FlowStore {
    fn hold_launch_reservation(
        &self,
        request: &LaunchRequestId,
        flow_id: &str,
        native_session_id: &str,
        flows_root: &str,
    ) -> Result<(), StoreError> {
        if flow_id.is_empty()
            || native_session_id.is_empty()
            || !std::path::Path::new(flows_root).is_absolute()
        {
            return Err(StoreError::StateInvariant);
        }
        let _append = self
            .event_tables
            .append_gate
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        if self.flow(flow_id)?.is_some()
            || !matches!(self.launch_attempt(&request.0)?, Some(attempt)
                if attempt.launch_request_id == *request
                    && attempt.launch_attempt_phase == LaunchAttemptPhase::Reserved)
            || self.launch_outcome(&request.0)?.is_some()
        {
            return Err(StoreError::StateInvariant);
        }
        let mut claim = self
            .launch_claim(request)?
            .filter(|claim| {
                claim.phase == ClaimAttemptPhase::Begun
                    && claim.native_session_id.0 == native_session_id
                    && claim.flows_root == flows_root
                    && claim.refusal.is_none()
            })
            .ok_or(StoreError::StateInvariant)?;
        if self.launch_reservation_owner(flow_id)?.is_some()
            || self.reservation_for_launch(request)?.is_some()
            || self.event_row(flow_id)?.is_some()
        {
            return Err(StoreError::StateInvariant);
        }
        claim.phase = ClaimAttemptPhase::Held(FlowId(flow_id.into()));
        let row = LaunchReservationOwner {
            request: request.clone(),
            flow_id: FlowId(flow_id.into()),
            native_session_id: NativeSessionId(native_session_id.into()),
            flows_root: flows_root.into(),
            lane_released: false,
        };
        self.engine.commit_atomic(
            self.engine
                .begin_atomic_commit()
                .assert(
                    self.event_tables.events,
                    FlowEvents {
                        flow_id: row.flow_id.clone(),
                        recorded_harness_event_vector: Vec::new(),
                    },
                )
                .assert(self.launch_reservation_owners, row)
                .mutate(self.launch_claim_attempts, claim),
        )?;
        Ok(())
    }
    fn launch_reservation_owner(
        &self,
        flow_id: &str,
    ) -> Result<Option<LaunchReservationOwner>, StoreError> {
        let rows = self
            .engine
            .match_records(QueryPlan::key(
                self.launch_reservation_owners,
                RecordKey::new(flow_id),
            ))?
            .records()
            .to_vec();
        match rows.as_slice() {
            [] => Ok(None),
            [row] if row.flow_id.0 == flow_id => Ok(Some(row.clone())),
            _ => Err(StoreError::StateInvariant),
        }
    }
    fn reservation_for_launch(
        &self,
        request: &LaunchRequestId,
    ) -> Result<Option<LaunchReservationOwner>, StoreError> {
        let rows = self
            .engine
            .match_records(QueryPlan::all(self.launch_reservation_owners))?
            .records()
            .iter()
            .filter(|row| row.request == *request)
            .cloned()
            .collect::<Vec<_>>();
        match rows.as_slice() {
            [] => Ok(None),
            [row] => Ok(Some(row.clone())),
            _ => Err(StoreError::StateInvariant),
        }
    }
}
