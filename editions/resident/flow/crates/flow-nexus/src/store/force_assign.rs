//! Atomic placement on the meta caller’s word, without fabricated native evidence.

use super::harness_reset::RecordsHarnessResets;
use super::metaflow::SleepsMetaflows;
use super::writer_version::StampsWrites as _;
use super::*;
use crate::generated::memory::{Flow, SeatActivity, SeatStanding};
use crate::generated::overriding::{EntersByOverride, Seat};
use meta_signal_flow::{ForceAssigned_Data, ResolverIdentity, State};
use sema_engine::AtomicCommit;
use signal_flow::{FlowId, HerdrRoute, LaunchRequestId, NativeSessionId, SessionId};
use std::collections::BTreeSet;

pub(super) const TABLE: &str = "flow_nexus_forced_seats";
pub(super) const FAMILY: &str = "flow-nexus-forced-seat";
pub(super) const SCHEMA: &str = "flow-nexus-forced-seat-v1";
pub(super) const REVOKED_TABLE: &str = "flow_nexus_revoked_launches";
pub(super) const REVOKED_FAMILY: &str = "flow-nexus-revoked-launch";
pub(super) const REVOKED_SCHEMA: &str = "flow-nexus-revoked-launch-v1";

pub(super) struct AssignmentRows {
    target: StoredMetaflow,
    target_exists: bool,
    vacating: Vec<StoredMetaflow>,
    conflicting_routes: BTreeSet<String>,
    pub(super) displaced: Option<FlowId>,
}

trait StagesAssignmentRows {
    fn stage(self, store: &FlowStore, commit: AtomicCommit) -> AtomicCommit;
    fn vacated(&self) -> impl Iterator<Item = &Address>;
}

impl StagesAssignmentRows for AssignmentRows {
    fn stage(self, store: &FlowStore, mut commit: AtomicCommit) -> AtomicCommit {
        commit = if self.target_exists {
            commit.mutate(store.metaflows, self.target)
        } else {
            commit.assert(store.metaflows, self.target)
        };
        for row in self.vacating {
            commit = commit.mutate(store.metaflows, row);
        }
        for flow in self.conflicting_routes {
            commit = commit.retract(store.herdr_routes, RecordKey::new(flow));
        }
        commit
    }

    fn vacated(&self) -> impl Iterator<Item = &Address> {
        self.vacating.iter().map(|row| &row.metaflow.address)
    }
}

trait FindsAssignmentRows {
    fn assignment_rows(
        &self,
        address: &Address,
        assigned: &FlowId,
        route: &HerdrRoute,
    ) -> Result<AssignmentRows, StoreError>;
}

impl FindsAssignmentRows for FlowStore {
    fn assignment_rows(
        &self,
        address: &Address,
        assigned: &FlowId,
        route: &HerdrRoute,
    ) -> Result<AssignmentRows, StoreError> {
        let stored = self.stored_metaflow(address)?;
        let target_exists = stored.is_some();
        let mut target = stored.unwrap_or_else(|| StoredMetaflow {
            metaflow: Metaflow {
                address: address.clone(),
                state: MetaflowState::Asleep,
                past: flow_ethos::Past(vec![]),
                queue: flow_ethos::Queue(vec![]),
            },
        });
        let displaced = match &target.metaflow.state {
            MetaflowState::Awake(current) if current != assigned => Some(current.clone()),
            _ => None,
        };
        target.metaflow.past.0.retain(|past| past != assigned);
        if let Some(previous) = &displaced {
            target.metaflow.remember_past(previous);
        }
        target.metaflow.state = MetaflowState::Awake(assigned.clone());

        let mut vacating = Vec::new();
        let mut conflicting_routes = BTreeSet::new();
        let records = self.engine.match_records(QueryPlan::all(self.metaflows))?;
        for old in records.records() {
            let MetaflowState::Awake(flow) = &old.metaflow.state else {
                continue;
            };
            // The operation names a pane, not a terminal incarnation. A
            // stale terminal in that pane is still a conflicting route.
            let holds_pane = self.herdr_route(&flow.0)?.is_some_and(|record| {
                let recorded = record.herdr_route;
                recorded.herdr_session_name == route.herdr_session_name
                    && recorded.herdr_pane_id == route.herdr_pane_id
            });
            if holds_pane && flow != assigned {
                conflicting_routes.insert(flow.0.clone());
            }
            if &old.metaflow.address != address && (holds_pane || flow == assigned) {
                let mut vacated = old.clone();
                vacated.metaflow.remember_past(flow);
                vacated.metaflow.state = MetaflowState::Asleep;
                vacating.push(vacated);
            }
        }
        vacating.sort_by_key(|row| Self::address_record_key(&row.metaflow.address));
        Ok(AssignmentRows {
            target,
            target_exists,
            vacating,
            conflicting_routes,
            displaced,
        })
    }
}

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone)]
pub(crate) struct ForcedSeat {
    flow_id: FlowId,
    assignments: Vec<AssignmentAudit>,
}

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone)]
struct AssignmentAudit {
    address: Address,
    route: HerdrRoute,
    transition_index: u64,
    caller: ResolverIdentity,
}

impl EngineRecord for ForcedSeat {
    fn record_key(&self) -> RecordKey {
        RecordKey::new(self.flow_id.0.clone())
    }
}

pub(super) trait DescribesAssignmentTable: EngineRecord + Sized {
    fn descriptor() -> TableDescriptor<Self>;
}

impl DescribesAssignmentTable for ForcedSeat {
    fn descriptor() -> TableDescriptor<Self> {
        TableDescriptor::new(
            TableName::new(TABLE),
            FamilyName::new(FAMILY),
            SchemaHash::for_label(SCHEMA),
        )
    }
}

/// The request's original proof stays intact. Nothing can resume its
/// native sequence or use its old binding to settle another owner's seat.
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone)]
pub(crate) struct RevokedLaunch(LaunchRequestId);

impl EngineRecord for RevokedLaunch {
    fn record_key(&self) -> RecordKey {
        RecordKey::new(&self.0.0)
    }
}

impl DescribesAssignmentTable for RevokedLaunch {
    fn descriptor() -> TableDescriptor<Self> {
        TableDescriptor::new(
            TableName::new(REVOKED_TABLE),
            FamilyName::new(REVOKED_FAMILY),
            SchemaHash::for_label(REVOKED_SCHEMA),
        )
    }
}

pub(crate) struct Assignment<'a> {
    pub(crate) address: &'a Address,
    pub(crate) flow_id: FlowId,
    pub(crate) native_session: &'a NativeSessionId,
    pub(crate) route: HerdrRoute,
    pub(crate) model: signal_flow::ModelName,
    pub(crate) harness_kind: HarnessKind,
    pub(crate) caller: ResolverIdentity,
}

pub(crate) struct CommittedAssignment {
    pub(crate) answer: ForceAssigned_Data,
    pub(crate) superseded_reset: Option<Address>,
}

pub(crate) trait PlacesForcedSeats {
    fn seat_generation(&self, flow_id: &str) -> Result<Option<Generation>, StoreError>;
    fn pane_is_unseated(&self, route: &HerdrRoute) -> Result<bool, StoreError>;
    fn pane_assigned_elsewhere(
        &self,
        address: &Address,
        route: &HerdrRoute,
    ) -> Result<bool, StoreError>;
    fn launch_revoked(&self, request: &str) -> Result<bool, StoreError>;
    fn retire_assignment_effects(
        &self,
        commit: AtomicCommit,
        address: &Address,
        vacated: &[Address],
        assigned: &FlowId,
    ) -> Result<AtomicCommit, StoreError>;
    fn forced_seat(&self, id: &FlowId) -> Result<Option<ForcedSeat>, StoreError>;
    fn last_assignment_transition(&self, id: &FlowId) -> Result<usize, StoreError>;
    fn set_forced_activity(&self, seat: &Seat, state: &State) -> Result<bool, StoreError>;
    fn stage_manual_transition(
        &self,
        commit: AtomicCommit,
        seat: &Seat,
        state: &State,
    ) -> Result<(AtomicCommit, u64), StoreError>;
    fn force_assign(&self, assignment: Assignment<'_>) -> Result<CommittedAssignment, StoreError>;
}

impl PlacesForcedSeats for FlowStore {
    fn seat_generation(&self, flow_id: &str) -> Result<Option<Generation>, StoreError> {
        Ok(self.flow(flow_id)?.map(|flow| flow.generation))
    }

    fn pane_is_unseated(&self, route: &HerdrRoute) -> Result<bool, StoreError> {
        use super::unregistration::ParksUnregisteredSeats;
        if self.parked_route(route)? {
            return Ok(false);
        }
        let rows = self.engine.match_records(QueryPlan::all(self.metaflows))?;
        for row in rows.records() {
            if let MetaflowState::Awake(flow) = &row.metaflow.state
                && self.herdr_route(&flow.0)?.is_some_and(|held| {
                    held.herdr_route.herdr_session_name == route.herdr_session_name
                        && held.herdr_route.herdr_pane_id == route.herdr_pane_id
                })
            {
                return Ok(false);
            }
        }
        Ok(true)
    }

    /// True only for a current forced placement, not historical reuse of
    /// the same pane name. An Open on another address gains no custody here.
    fn pane_assigned_elsewhere(
        &self,
        address: &Address,
        route: &HerdrRoute,
    ) -> Result<bool, StoreError> {
        let rows = self.engine.match_records(QueryPlan::all(self.metaflows))?;
        for row in rows.records() {
            let own_address = &row.metaflow.address;
            if own_address == address {
                continue;
            }
            let MetaflowState::Awake(flow) = &row.metaflow.state else {
                continue;
            };
            let Some(active) = self.herdr_route(&flow.0)?.map(|row| row.herdr_route) else {
                continue;
            };
            if active.herdr_session_name == route.herdr_session_name
                && active.herdr_pane_id == route.herdr_pane_id
                && active.herdr_terminal_id == route.herdr_terminal_id
                && self.forced_seat(flow)?.is_some_and(|history| {
                    history.assignments.last().is_some_and(|assignment| {
                        &assignment.address == own_address && assignment.route == active
                    })
                })
            {
                return Ok(true);
            }
        }
        Ok(false)
    }

    fn launch_revoked(&self, request: &str) -> Result<bool, StoreError> {
        Ok(!self
            .engine
            .match_records(QueryPlan::key(
                self.revoked_launches,
                RecordKey::new(request),
            ))?
            .records()
            .is_empty())
    }

    fn retire_assignment_effects(
        &self,
        mut commit: AtomicCommit,
        address: &Address,
        vacated: &[Address],
        assigned: &FlowId,
    ) -> Result<AtomicCommit, StoreError> {
        use super::down::{DownPhase, RecordsDown};
        use super::fresh_launch::TracksFreshLaunches;
        use super::launch_cleanup::{CompletesCleanup, KeepsLaunchCleanups};
        use super::opened_thread::RecordsOpenedThreads;
        use super::ordered_replacement::{NamesOrderedLaunch, OrdersReplacements};
        use super::pending_handover::RecordsPendingHandovers;
        use super::pending_reap::RecordsPendingReaps;
        use super::successor::OwesSuccessors;
        use super::unbegun_launch::TracksUnbegunLaunches;
        use std::collections::HashSet;

        let affected = |candidate: &Address| candidate == address || vacated.contains(candidate);
        let mut retired = HashSet::new();
        for addr in std::iter::once(address).chain(vacated) {
            if let Some(cohort) = self.fresh_cohort(addr)? {
                retired.insert(cohort.launch_request_id);
                commit = commit.retract(
                    self.fresh_launch_cohorts,
                    RecordKey::new(Self::address_record_key(addr)),
                );
            }
            if let Some(successor) = self.successor_intent(addr)? {
                retired.insert(successor.launch_request_id.clone());
                commit = commit.retract(self.successor_intents, successor.record_key());
            }
            if let Some(order) = self.ordered_replacement(addr)? {
                if let Some(launch) = order.ordered_launch() {
                    retired.insert(launch.launch_profile.launch_request_id.clone());
                }
                commit = commit.retract(self.ordered_replacements, order.record_key());
            }
            if let Some(handover) = self.pending_handover(addr)? {
                retired.insert(handover.launch_request_id.clone());
                commit = commit.retract(self.pending_handovers, handover.record_key());
            }
            if let Some(DownPhase::Starting(request)) = self.down(addr)?.map(|row| row.phase) {
                retired.insert(request);
            }
        }
        for reset in self.harness_reset_records()? {
            if affected(&reset.address) || &reset.flow_id == assigned {
                commit = self.harness_reset_retracted(&reset.flow_id.0, commit)?;
            }
        }
        for reap in self.pending_reaps()? {
            if affected(&reap.address) {
                retired.insert(reap.launch_request_id.clone());
                commit = commit.retract(self.pending_reaps, reap.record_key());
            }
        }
        let holds = self
            .engine
            .match_records(QueryPlan::all(self.address_holds))?;
        for hold in holds.records() {
            if affected(&hold.address) {
                commit = commit.retract(self.address_holds, hold.record_key());
            }
        }
        let attempts = self
            .engine
            .match_records(QueryPlan::all(self.launch_attempts))?;
        for row in attempts.records() {
            let attempt = &row.launch_attempt;
            if !affected(&attempt.launch_profile.address) {
                continue;
            }
            let request = &attempt.launch_request_id;
            let outcome = self.launch_outcome(&request.0)?;
            let unfinished_cleanup = self
                .launch_cleanup(&request.0)?
                .is_some_and(|row| !row.is_complete())
                || (matches!(
                    outcome,
                    Some(
                        LaunchOutcome::StartRejected(_)
                            | LaunchOutcome::ReplaceRejected(
                                signal_flow::ReplaceRejection::LaunchRefused(_)
                            )
                    )
                ) && self.opened_thread(&request.0)?.is_some()
                    && !self.completed_opened_cleanup(&request.0)?);
            if outcome.is_none() || unfinished_cleanup {
                retired.insert(request.clone());
            }
        }
        for request in retired {
            if request.0.is_empty() || self.launch_revoked(&request.0)? {
                continue;
            }
            let key = || RecordKey::new(&request.0);
            if !self
                .engine
                .match_records(QueryPlan::key(self.held_launches, key()))?
                .records()
                .is_empty()
            {
                commit = commit.retract(self.held_launches, key());
            }
            if !self
                .engine
                .match_records(QueryPlan::key(self.launch_start_permits, key()))?
                .records()
                .is_empty()
            {
                commit = commit.retract(self.launch_start_permits, key());
            }
            commit = self.stage_forget_unbegun_launch(commit, &request)?;
            commit = commit.assert(self.revoked_launches, RevokedLaunch(request));
        }
        Ok(commit)
    }

    fn forced_seat(&self, id: &FlowId) -> Result<Option<ForcedSeat>, StoreError> {
        let rows = self
            .engine
            .match_records(QueryPlan::key(self.forced_seats, RecordKey::new(&id.0)))?;
        match rows.records() {
            [] => Ok(None),
            [row] => Ok(Some(row.clone())),
            _ => Err(StoreError::StateInvariant),
        }
    }

    fn last_assignment_transition(&self, id: &FlowId) -> Result<usize, StoreError> {
        self.forced_seat(id)?
            .and_then(|row| row.assignments.last().map(|audit| audit.transition_index))
            .map_or(Ok(0), |index| {
                usize::try_from(index).map_err(|_| StoreError::StateInvariant)
            })
    }

    /// Manual SetState for this exact forced route, never for an ordinary
    /// Adopt or a later native incarnation. The audit remains Overridden.
    fn set_forced_activity(&self, seat: &Seat, state: &State) -> Result<bool, StoreError> {
        use super::current_seat::{RecordsCurrentSeats, SeatEvent};
        let activity = match state {
            State::Acting => SeatActivity::Working,
            State::Resting => SeatActivity::Resting,
            _ => return Ok(false),
        };
        let _state = self
            .transitions_gate
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        let Some(row) = self.forced_seat(&seat.flow_id)? else {
            return Ok(false);
        };
        let Some(audit) = row.assignments.last() else {
            return Err(StoreError::StateInvariant);
        };
        if audit.address != seat.address
            || !matches!(self.metaflow(&seat.address)?, Some(m) if m.state == MetaflowState::Awake(seat.flow_id.clone()))
            || !matches!(self.herdr_route(&seat.flow_id.0)?, Some(r) if r.herdr_route == audit.route)
            || self.seat_birth(&seat.flow_id.0)?.is_some()
        {
            return Ok(false);
        }
        let (commit, _) =
            self.stage_manual_transition(self.engine.begin_atomic_commit(), seat, state)?;
        let commit =
            self.stage_current_event(commit, &seat.flow_id.0, SeatEvent::ManualActivity(activity))?;
        self.engine.commit_atomic(commit)?;
        self.launch_changes.announce();
        Ok(true)
    }

    fn stage_manual_transition(
        &self,
        commit: AtomicCommit,
        seat: &Seat,
        state: &State,
    ) -> Result<(AtomicCommit, u64), StoreError> {
        let rows = self.engine.match_records(QueryPlan::key(
            self.flow_transitions,
            RecordKey::new(&seat.flow_id.0),
        ))?;
        let (mut history, exists) = match rows.records() {
            [] => (
                Flow {
                    flow_id: seat.flow_id.clone(),
                    address: seat.address.clone(),
                    transition_vector: Vec::new(),
                },
                false,
            ),
            [row] => (row.clone(), true),
            _ => return Err(StoreError::StateInvariant),
        };
        let index = u64::try_from(history.transition_vector.len())
            .map_err(|_| StoreError::StateInvariant)?;
        history.address = seat.address.clone();
        history.transition_vector.push(state.overridden());
        Ok((
            if exists {
                commit.mutate(self.flow_transitions, history)
            } else {
                commit.assert(self.flow_transitions, history)
            },
            index,
        ))
    }

    fn force_assign(
        &self,
        Assignment {
            address,
            flow_id: id,
            native_session,
            route,
            model,
            harness_kind,
            caller,
        }: Assignment<'_>,
    ) -> Result<CommittedAssignment, StoreError> {
        use super::codex_bindings::PublishesCodexBindings;
        use super::current_seat::{RecordsCurrentSeats, SeatEvent};
        use super::down::RecordsDown;
        use super::handover::{ClosesHandovers, WritesHandoverClosing};
        let _queue = self
            .logical_deliveries
            .write_gate
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        let _state = self
            .transitions_gate
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        use super::unregistration::ParksUnregisteredSeats;
        if self.parked_owner(address)?.is_some()
            || self.parked_flow(&id)?.is_some()
            || self.parked_native(&native_session.0)?.is_some()
            || self.parked_route(&route)?
        {
            return Err(StoreError::StateInvariant);
        }
        let rows = self.assignment_rows(address, &id, &route)?;
        let displaced = rows.displaced.clone();
        let vacated: Vec<_> = rows.vacated().cloned().collect();
        // The planned lineage includes the seat this commit displaces, or
        // already includes it when settling a previous manual assignment.
        // Keep and the assignment cannot cross the handover write gate.
        let closing = self.assigned_handover_closing(address, &rows.target.metaflow.past.0, &id)?;
        // A reset can be reopening an Asleep owner, which is not an Awake
        // row for this assignment to vacate.
        let superseded_reset = self
            .harness_reset_record(&id.0)?
            .map(|record| record.address);
        let commit = self.retire_assignment_effects(
            self.engine.begin_atomic_commit(),
            address,
            &vacated,
            &id,
        )?;
        use super::responder_authority::StagesResponderAuthority;
        let mut commit = self.stage_authority_revocation(commit, &id.0)?;
        if let Some(previous) = &displaced {
            commit = self.stage_authority_revocation(commit, &previous.0)?;
        }
        for flow in &rows.conflicting_routes {
            if flow != &id.0
                && displaced
                    .as_ref()
                    .is_none_or(|previous| &previous.0 != flow)
            {
                commit = self.stage_authority_revocation(commit, flow)?;
            }
        }
        let mut commit = rows.stage(self, commit);
        for affected in std::iter::once(address).chain(&vacated) {
            let key = || RecordKey::new(Self::address_record_key(affected));
            // This is an active Down/Starting fence, not the retained audit
            // transition. A later TakeDown can establish its own fence anew.
            if self.down(affected)?.is_some() {
                commit = commit.retract(self.down_permaflows, key());
            }
            if !self
                .engine
                .match_records(QueryPlan::key(self.implicit_down_starts, key()))?
                .records()
                .is_empty()
            {
                commit = commit.retract(self.implicit_down_starts, key());
            }
            // An ordinary-process alias identifies the displaced seat, not
            // the caller who requested ForceAssign.
            if self.stored_metaflow_process(affected)?.is_some() {
                commit = commit.retract(self.metaflow_processes, key());
            }
        }
        let previous = self.flow(&id.0)?;
        let generation = match &previous {
            None => Generation(1),
            Some(record) => Generation(
                record
                    .generation
                    .0
                    .checked_add(1)
                    .ok_or(StoreError::StateInvariant)?,
            ),
        };
        let record = FlowRecord {
            flow_id: id.clone(),
            flow_type: signal_flow::FlowType(format!("{:?}:{}", address.aspect, model.0)),
            origin: Origin::Unbound,
            session_id_option: Some(SessionId(native_session.0.clone())),
            harness_kind,
            endpoint_selection: EndpointSelection::Unavailable,
            flow_lifecycle: FlowLifecycle::Active,
            generation,
        };
        let bound_route = FlowHerdrRouteRecord {
            flow_id: id.clone(),
            herdr_route: route.clone(),
        };
        let role = StoredRole {
            caller_identity: CallerIdentity {
                flow_id: id.clone(),
                aspect: address.aspect.clone(),
                model_name: model,
            },
            visitor_registration_option: None,
        };
        commit = if previous.is_some() {
            commit.mutate(self.flows, record)
        } else {
            commit.assert(self.flows, record)
        };
        commit = if self.herdr_route(&id.0)?.is_some() {
            commit.mutate(self.herdr_routes, bound_route)
        } else {
            commit.assert(self.herdr_routes, bound_route)
        };
        commit = if self.role(&id.0)?.is_some() {
            commit.mutate(self.roles, role)
        } else {
            commit.assert(self.roles, role)
        };
        if self.seat_birth(&id.0)?.is_some() {
            commit = commit.retract(self.seat_births, RecordKey::new(&id.0));
        }
        if self.native_owner_proof(&id.0)?.is_some() {
            commit = commit.retract(self.native_owner_proofs, RecordKey::new(&id.0));
        }
        // Establish a manual initial activity with no observation and no
        // assertion that any old process was ended.
        commit = self.stage_current_event(
            commit,
            &id.0,
            SeatEvent::NewIncarnation(SeatStanding::Alive(SeatActivity::Working)),
        )?;
        let (next, transition_index) = self.stage_manual_transition(
            commit,
            &Seat {
                flow_id: id.clone(),
                address: address.clone(),
            },
            &State::Acting,
        )?;
        commit = next;
        let audit = AssignmentAudit {
            address: address.clone(),
            route,
            transition_index,
            caller,
        };
        commit = match self.forced_seat(&id)? {
            Some(mut history) => {
                history.assignments.push(audit);
                commit.mutate(self.forced_seats, history)
            }
            None => commit.assert(
                self.forced_seats,
                ForcedSeat {
                    flow_id: id.clone(),
                    assignments: vec![audit],
                },
            ),
        };
        self.commit_flow_bindings(closing.written(self, commit))?;
        closing.announce(self);
        self.launch_changes.announce();
        self.metaflow_changes.announce();
        Ok(CommittedAssignment {
            answer: ForceAssigned_Data {
                flow_id: id,
                displaced: meta_signal_flow::Displaced(displaced),
                vacated: meta_signal_flow::Vacated(vacated),
            },
            superseded_reset,
        })
    }
}

trait RemembersDisplacedFlow {
    fn remember_past(&mut self, previous: &FlowId);
}

impl RemembersDisplacedFlow for Metaflow {
    fn remember_past(&mut self, previous: &FlowId) {
        self.past.0.retain(|id| id != previous);
        self.past.0.push(previous.clone());
    }
}
