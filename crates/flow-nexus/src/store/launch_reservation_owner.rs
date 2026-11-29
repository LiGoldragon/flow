//! Durable ownership of a Claude launch reservation and its external lane.
use super::events::ReadsEventRow;
use super::*;
use crate::generated::memory::FlowEvents;
use signal_flow::{FlowId, LaunchRequestId, NativeSessionId};

pub(super) const TABLE: &str = "flow_nexus_launch_reservation_owners";
pub(super) const FAMILY: &str = "flow-nexus-launch-reservation-owner";
pub(super) const SCHEMA: &str = "flow-nexus-launch-reservation-owner-v1";

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq)]
pub(crate) struct LaunchReservationOwner {
    pub request: LaunchRequestId,
    pub flow_id: FlowId,
    pub native_session_id: NativeSessionId,
    pub flows_root: String,
    pub lane_released: bool,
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
    fn release_launch_reservation_lane(
        &self,
        owner: &LaunchReservationOwner,
    ) -> Result<(), StoreError>;
    fn finish_launch_reservation_release(
        &self,
        owner: &LaunchReservationOwner,
    ) -> Result<(), StoreError>;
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
        if let Some(existing) = self.launch_reservation_owner(flow_id)? {
            return if existing.request == *request
                && existing.native_session_id.0 == native_session_id
                && existing.flows_root == flows_root
                && !existing.lane_released
                && self.event_row(flow_id)?.is_some()
            {
                Ok(())
            } else {
                Err(StoreError::StateInvariant)
            };
        }
        if self.reservation_for_launch(request)?.is_some() || self.event_row(flow_id)?.is_some() {
            return Err(StoreError::StateInvariant);
        }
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
                .assert(self.launch_reservation_owners, row),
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
    fn release_launch_reservation_lane(
        &self,
        owner: &LaunchReservationOwner,
    ) -> Result<(), StoreError> {
        let _append = self
            .event_tables
            .append_gate
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        let Some(mut current) = self.launch_reservation_owner(&owner.flow_id.0)? else {
            return Err(StoreError::StateInvariant);
        };
        if current.request != owner.request
            || current.flow_id != owner.flow_id
            || current.native_session_id != owner.native_session_id
            || current.flows_root != owner.flows_root
            || self.flow(&owner.flow_id.0)?.is_some()
        {
            return Err(StoreError::StateInvariant);
        }
        let lane = self.event_row(&owner.flow_id.0)?;
        if current.lane_released {
            return if lane.is_none() {
                Ok(())
            } else {
                Err(StoreError::StateInvariant)
            };
        }
        if !lane.is_some_and(|row| row.recorded_harness_event_vector.is_empty()) {
            return Err(StoreError::StateInvariant);
        }
        current.lane_released = true;
        self.engine.commit_atomic(
            self.engine
                .begin_atomic_commit()
                .retract(
                    self.event_tables.events,
                    RecordKey::new(owner.flow_id.0.clone()),
                )
                .mutate(self.launch_reservation_owners, current),
        )?;
        Ok(())
    }
    fn finish_launch_reservation_release(
        &self,
        owner: &LaunchReservationOwner,
    ) -> Result<(), StoreError> {
        let _append = self
            .event_tables
            .append_gate
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        let Some(current) = self.launch_reservation_owner(&owner.flow_id.0)? else {
            return Ok(());
        };
        if current.request != owner.request
            || current.flow_id != owner.flow_id
            || current.native_session_id != owner.native_session_id
            || current.flows_root != owner.flows_root
            || !current.lane_released
        {
            return Err(StoreError::StateInvariant);
        }
        self.engine
            .commit_atomic(self.engine.begin_atomic_commit().retract(
                self.launch_reservation_owners,
                RecordKey::new(owner.flow_id.0.clone()),
            ))?;
        Ok(())
    }
}
