//! The parked Address keeps its request ledger. Only the native binding
//! leaves the active tables; the marker owes no native effect.
use super::overriding::StagesOverrideTransition;
use super::{
    AnnouncesLaunchChanges, EngineRecord, FamilyName, FlowStore, Generation, ManagesMetaflowState,
    MemoryDefinition, MemoryVersion, MetaflowState, QueryPlan, ReadsFlowMemory, ReadsFlowRoles,
    ReadsFlowStore, RecordKey, SchemaHash, StoreError, TableDescriptor, TableName,
    address_hold::HoldsLaunchAddress, codex_bindings::PublishesCodexBindings,
};
use crate::generated::overriding::{EntersByOverride, Seat, Transitioned};
use meta_signal_flow::State;
use signal_flow::{Address, FlowId, FlowLifecycle, HerdrRoute, NativeSessionId};

pub(super) const TABLE: &str = "flow_nexus_unregistered_seats";
pub(super) const FAMILY: &str = "flow-nexus-unregistered-seat";
pub(super) const SCHEMA: &str = "flow-nexus-unregistered-seat-v1";

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Debug, Clone, PartialEq, Eq)]
pub(crate) struct UnregisteredSeat {
    pub(crate) address: Address,
    pub(crate) flow_id: FlowId,
    pub(crate) session: NativeSessionId,
    pub(crate) generation: Generation,
    pub(crate) route: Option<HerdrRoute>,
}

impl EngineRecord for UnregisteredSeat {
    fn record_key(&self) -> RecordKey {
        RecordKey::new(FlowStore::address_record_key(&self.address))
    }
}

impl MemoryDefinition for UnregisteredSeat {
    fn memory_version() -> MemoryVersion {
        MemoryVersion::new(1)
    }
    fn schema_hash() -> SchemaHash {
        SchemaHash::for_label(SCHEMA)
    }
}

pub(super) trait DescribesUnregisteredSeats {
    fn descriptor() -> TableDescriptor<UnregisteredSeat>;
}

impl DescribesUnregisteredSeats for UnregisteredSeat {
    fn descriptor() -> TableDescriptor<Self> {
        TableDescriptor::new(
            TableName::new(TABLE),
            FamilyName::new(FAMILY),
            Self::schema_hash(),
        )
    }
}

pub(crate) enum ParkResult {
    Parked,
    NotCurrent,
    Competing,
}

pub(crate) trait ParksUnregisteredSeats {
    fn parked_owner(&self, address: &Address) -> Result<Option<UnregisteredSeat>, StoreError>;
    fn parked_flow(&self, id: &FlowId) -> Result<Option<UnregisteredSeat>, StoreError>;
    fn parked_native(&self, session: &str) -> Result<Option<UnregisteredSeat>, StoreError>;
    fn parked_route(&self, route: &HerdrRoute) -> Result<bool, StoreError>;
    fn park_forget_binding(&self, address: &Address, id: &FlowId)
    -> Result<ParkResult, StoreError>;
}

impl ParksUnregisteredSeats for FlowStore {
    fn parked_owner(&self, address: &Address) -> Result<Option<UnregisteredSeat>, StoreError> {
        let key = RecordKey::new(Self::address_record_key(address));
        let rows = self
            .engine
            .match_records(QueryPlan::key(self.unregistered_seats, key))?;
        match rows.records() {
            [] => Ok(None),
            [row] if &row.address == address => Ok(Some(row.clone())),
            _ => Err(StoreError::StateInvariant),
        }
    }

    fn parked_flow(&self, id: &FlowId) -> Result<Option<UnregisteredSeat>, StoreError> {
        self.parked_match(|seat| &seat.flow_id == id)
    }

    fn parked_native(&self, session: &str) -> Result<Option<UnregisteredSeat>, StoreError> {
        self.parked_match(|seat| seat.session.0 == session)
    }

    fn parked_route(&self, route: &HerdrRoute) -> Result<bool, StoreError> {
        self.parked_match(|seat| {
            seat.route.as_ref().is_some_and(|old| {
                old.herdr_session_name == route.herdr_session_name
                    && old.herdr_pane_id == route.herdr_pane_id
                    && old.herdr_terminal_id == route.herdr_terminal_id
            })
        })
        .map(|row| row.is_some())
    }

    fn park_forget_binding(
        &self,
        address: &Address,
        id: &FlowId,
    ) -> Result<ParkResult, StoreError> {
        use super::{
            ReadsNativeOwnerProof, down::RecordsDown, fresh_launch::TracksFreshLaunches,
            harness_reset::RecordsHarnessResets, ordered_replacement::OrdersReplacements,
            pending_handover::RecordsPendingHandovers, pending_reap::WritesPendingReap,
            responder_authority::StagesResponderAuthority, successor::OwesSuccessors,
        };
        let _queue = self
            .logical_deliveries
            .write_gate
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        let _state = self
            .transitions_gate
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        let Some(mut row) = self.stored_metaflow(address)? else {
            return Ok(ParkResult::NotCurrent);
        };
        let MetaflowState::Awake(current) = &row.metaflow.state else {
            return Ok(ParkResult::NotCurrent);
        };
        if current != id {
            return Ok(ParkResult::NotCurrent);
        }
        let Some(flow) = self.flow(&id.0)? else {
            return Ok(ParkResult::NotCurrent);
        };
        if flow.flow_lifecycle != FlowLifecycle::Active
            || self.parked_owner(address)?.is_some()
            || self.parked_flow(id)?.is_some()
            || self.down(address)?.is_some()
            || self.address_hold(&id.0)?.is_some()
            || self.harness_reset_at(address)?.is_some()
            || self.fresh_cohort(address)?.is_some()
            || self.successor_intent(address)?.is_some()
            || self.ordered_replacement(address)?.is_some()
            || self.pending_handover(address)?.is_some()
            || !self.pending_reaps_at(address)?.is_empty()
            || self.down_has_competing_launch(address)?
        {
            return Ok(ParkResult::Competing);
        }
        use super::handover::ProtectsHandoverOwner;
        let _handover = self
            .handover_write_gate
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        self.ensure_not_handover_owner(&id.0)?;
        let Some(session) = flow
            .session_id_option
            .filter(|session| !session.0.is_empty())
        else {
            return Ok(ParkResult::NotCurrent);
        };
        if self.parked_native(&session.0)?.is_some()
            || self
                .engine
                .match_records(QueryPlan::all(self.metaflows))?
                .records()
                .iter()
                .any(|other| {
                    other.metaflow.address != *address
                        && other.metaflow.state == MetaflowState::Awake(id.clone())
                })
        {
            return Ok(ParkResult::Competing);
        }

        let route = self.herdr_route(&id.0)?;
        let key = RecordKey::new(id.0.clone());
        let mut commit = self
            .engine
            .begin_atomic_commit()
            .retract(self.flows, key.clone());
        if route.is_some() {
            commit = commit.retract(self.herdr_routes, key.clone());
        }
        if self.role(&id.0)?.is_some() {
            commit = commit.retract(self.roles, key.clone());
        }
        if self.native_owner_proof_record(&id.0)?.is_some() {
            commit = commit.retract(self.native_owner_proofs, key);
        }
        if let Some(binding) = self.stored_metaflow_process(address)? {
            commit = commit.retract(self.metaflow_processes, binding.record_key());
        }
        let commit = self.stage_authority_revocation(commit, &id.0)?;
        row.metaflow.state = MetaflowState::Asleep;
        row.metaflow.past.0.retain(|old| old != id);
        row.metaflow.past.0.push(id.clone());
        let commit = self.stage_override_transition(
            commit,
            Transitioned {
                seat: Seat {
                    address: address.clone(),
                    flow_id: id.clone(),
                },
                transition: State::Asleep.overridden(),
            },
        )?;
        self.commit_flow_bindings(commit.mutate(self.metaflows, row).assert(
            self.unregistered_seats,
            UnregisteredSeat {
                address: address.clone(),
                flow_id: id.clone(),
                session: NativeSessionId(session.0),
                generation: flow.generation,
                route: route.map(|record| record.herdr_route),
            },
        ))?;
        self.metaflow_changes.announce();
        self.launch_changes.announce();
        Ok(ParkResult::Parked)
    }
}

trait FindsParkedSeat {
    fn parked_match(
        &self,
        predicate: impl Fn(&UnregisteredSeat) -> bool,
    ) -> Result<Option<UnregisteredSeat>, StoreError>;
}

impl FindsParkedSeat for FlowStore {
    fn parked_match(
        &self,
        predicate: impl Fn(&UnregisteredSeat) -> bool,
    ) -> Result<Option<UnregisteredSeat>, StoreError> {
        let rows = self
            .engine
            .match_records(QueryPlan::all(self.unregistered_seats))?;
        let mut hits = rows.records().iter().filter(|row| predicate(row));
        match (hits.next(), hits.next()) {
            (None, None) => Ok(None),
            (Some(row), None) => Ok(Some(row.clone())),
            _ => Err(StoreError::StateInvariant),
        }
    }
}
