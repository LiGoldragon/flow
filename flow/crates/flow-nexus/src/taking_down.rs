//! Explicit address lifecycle. A durable fence precedes any native close and
//! only the exact address Start may lift the fence at launch confirmation.

use crate::RunningNexus;
use crate::generated::memory::SeatBirth;
use crate::generated::operation::{Operation, Outcome};
use crate::generated::overriding::{AdmitsPermaflowControl, Subject};
use crate::harness_reset::{
    ExitProof, FindsSeatProcesses, ProcFs, ProvesExit, ProvesPreviousSeatExit,
    ReadsHarnessResetCustody,
};
use crate::herdr::{PanePresence, ReadsHerdrPanes};
use crate::launching::{
    KnowsRunningPredecessors, LaunchesFlows, LaunchesImplicitDownStarts, NamesLaunchSession,
};
use crate::performing::Performs;
use crate::sending::LaunchesDeclared;
use crate::store::address_hold::HoldsLaunchAddress;
use crate::store::down::{
    DownPhase, DownRecord, ExactOwnerRecovery, ImplicitStartAdmission, KeepsExactOwnerRecovery,
    RecordsDown,
};
use crate::store::fresh_launch::TracksFreshLaunches;
use crate::store::harness_reset::RecordsHarnessResets;
use crate::store::metaflow::SleepsMetaflows;
use crate::store::metaflow_declaration::ReadsMetaflowDeclarations;
use crate::store::ordered_replacement::{OrdersReplacements, ReplacementOrder};
use crate::store::{ManagesMetaflowState, ReadsFlowRows, ReadsLaunchAttempt};
use crate::waking::{HoldsWakingMetaflows, RestsEndedAwake, SleepsAndWakesSeats};
use signal_flow::{
    Address, FlowId, FlowLifecycle, FlowNode, HerdrRouteSelection, LaunchProfile, LaunchRequest,
    LaunchRequestId, NativeSessionId, Origin, Output, Process, StartRejection, TakeDownRejection,
};

/// One private operational authorization. The stock wire request does not
/// select or supply the owner: the placed daemon's manifest names it.
#[derive(datom_codec::Datomizable, datom_codec::Composing)]
pub(crate) struct ExactRecoveryGrant {
    address: Address,
    flow_id: FlowId,
    native_session_id: NativeSessionId,
}

pub(crate) trait ReadsExactRecoveryGrant: Sized {
    fn recovery_grant() -> Result<Option<Self>, crate::store::StoreError>;
}

impl ReadsExactRecoveryGrant for ExactRecoveryGrant {
    fn recovery_grant() -> Result<Option<Self>, crate::store::StoreError> {
        use crate::store::StoreError;
        use datom_codec::{Actualizing, Budget, Potential};
        use protos::ReaderBudget;
        use std::io::Read;

        let Some(path) = std::env::var_os("FLOW_EXACT_OWNER_RECOVERY_FILE") else {
            return Ok(None);
        };
        let path = std::path::Path::new(&path);
        let invalid = || StoreError::StartupValidation("invalid exact-owner recovery grant".into());
        if !path.is_absolute() || !std::fs::symlink_metadata(path).is_ok_and(|m| m.is_file()) {
            return Err(invalid());
        }
        let budget = 65_536_usize;
        let mut text = String::new();
        std::fs::File::open(path)
            .map_err(|_| invalid())?
            .take(u64::try_from(budget).map_err(|_| invalid())? + 1)
            .read_to_string(&mut text)
            .map_err(|_| invalid())?;
        if text.len() > budget {
            return Err(invalid());
        }
        let grant = Potential::<Self>::from(text)
            .actualize(&mut Budget {
                remaining: i64::try_from(budget).map_err(|_| invalid())?,
                reader: ReaderBudget::try_from(budget).map_err(|_| invalid())?,
                depth: 0,
                maximum_depth: 32,
            })
            .map_err(|_| invalid())?;
        if grant.flow_id.0.is_empty() || grant.native_session_id.0.is_empty() {
            return Err(invalid());
        }
        Ok(Some(grant))
    }
}

pub(crate) trait CorrelatesRecoveryGrant {
    fn names(&self, fence: &ExactOwnerRecovery) -> bool;
}

impl CorrelatesRecoveryGrant for ExactRecoveryGrant {
    fn names(&self, fence: &ExactOwnerRecovery) -> bool {
        self.address == fence.order.address
            && self.flow_id.0 == fence.order.predecessor.0
            && self.native_session_id.0 == fence.session.0
    }
}

pub(crate) trait ControlsDownAddresses {
    fn take_down_address(&self, address: &Address) -> Output;
    /// `handover` is the text a StartWithHandover's file held; it replaces
    /// the address's crystals for this one start.
    fn start_address(&self, address: &Address, origin: Origin, handover: Option<String>) -> Output;
    fn recover_implicit_down_starts(&self);
}

/// A short dispatch read of the lineage and birth used by the native proof.
/// In particular this does not snapshot the queue: admissions before the
/// fence are accounted for from the store's current queue when it finishes.
#[derive(PartialEq)]
struct DownBasis {
    state: Option<flow_ethos::State>,
    past: Vec<FlowId>,
    seat_id: Option<FlowId>,
    node: Option<FlowNode>,
    birth: Option<SeatBirth>,
    bound: Option<Process>,
}

trait ExaminesDownBasis {
    fn awake_target(&self) -> Option<&FlowId>;
    /// Whether the exact Awake seat advanced only through its observed exit.
    fn advanced_through_exit(&self, current: &DownBasis, id: &FlowId) -> bool;
    fn exited_process(
        &self,
        recorded: Option<&Process>,
    ) -> Result<Option<Process>, TakeDownRejection>;
    fn exact_live_route(
        &self,
        expected: &FlowId,
    ) -> Result<(&FlowNode, &signal_flow::HerdrRoute), TakeDownRejection>;
    fn exact_exited_process(
        processes: [Option<&Process>; 3],
    ) -> Result<Option<Process>, TakeDownRejection>;
}

impl ExaminesDownBasis for DownBasis {
    fn awake_target(&self) -> Option<&FlowId> {
        match &self.state {
            Some(flow_ethos::State::Awake(id)) => Some(id),
            _ => None,
        }
    }

    fn advanced_through_exit(&self, current: &DownBasis, id: &FlowId) -> bool {
        if self.awake_target() != Some(id)
            || current.state != Some(flow_ethos::State::Asleep)
            || current.seat_id.as_ref() != Some(id)
            || self.birth != current.birth
            || self.bound != current.bound
            || !current.past.iter().eq(self
                .past
                .iter()
                .filter(|previous| *previous != id)
                .chain(std::iter::once(id)))
        {
            return false;
        }
        let Some(mut exited) = self
            .node
            .clone()
            .filter(|node| &node.flow_id == id && node.flow_lifecycle == FlowLifecycle::Active)
        else {
            return false;
        };
        // The end may move the lineage and lifecycle, never the bound
        // session, route, process birth, or any other part of the seat.
        exited.flow_lifecycle = FlowLifecycle::Exited;
        current.node.as_ref() == Some(&exited)
    }

    fn exited_process(
        &self,
        recorded: Option<&Process>,
    ) -> Result<Option<Process>, TakeDownRejection> {
        Self::exact_exited_process([
            recorded,
            self.bound.as_ref(),
            self.birth.as_ref().map(|birth| &birth.process),
        ])
    }

    fn exact_live_route(
        &self,
        expected: &FlowId,
    ) -> Result<(&FlowNode, &signal_flow::HerdrRoute), TakeDownRejection> {
        let node = self
            .node
            .as_ref()
            .filter(|node| &node.flow_id == expected)
            .ok_or(TakeDownRejection::CustodyUnresolved)?;
        let HerdrRouteSelection::Available(route) = &node.herdr_route_selection else {
            return Err(TakeDownRejection::CustodyUnresolved);
        };
        if self.birth.as_ref().is_some_and(|birth| {
            birth.herdr_route.herdr_session_name != route.herdr_session_name
                || birth.herdr_route.herdr_pane_id != route.herdr_pane_id
                || birth.herdr_route.herdr_terminal_id != route.herdr_terminal_id
        }) {
            return Err(TakeDownRejection::CustodyUnresolved);
        }
        Ok((node, route))
    }

    fn exact_exited_process(
        processes: [Option<&Process>; 3],
    ) -> Result<Option<Process>, TakeDownRejection> {
        let mut exact = None;
        for process in processes.into_iter().flatten() {
            // Absence from Herdr is not a process observation. Never prefer
            // one conflicting birth to another or discard a birth on error.
            if exact.is_some_and(|held| held != process)
                || !matches!(process.exit_proof(&ProcFs), ExitProof::Exited(_))
            {
                return Err(TakeDownRejection::CustodyUnresolved);
            }
            exact = Some(process);
        }
        Ok(exact.cloned())
    }
}

trait ResolvesDownControl {
    fn down_profile(&self, address: &Address) -> Result<LaunchProfile, Output>;
    fn no_competing_down_effect(&self, address: &Address) -> bool;
    fn previous_has_no_native_seat(&self, node: &FlowNode) -> bool;
    fn recovery_native_exit(&self, node: &FlowNode) -> bool;
    fn ended_address_process(
        &self,
        address: &Address,
        recorded: Option<&Process>,
    ) -> Result<Option<Process>, TakeDownRejection>;
    fn down_basis(&self, address: &Address) -> Result<DownBasis, TakeDownRejection>;
    fn initial_down_process(&self, basis: &DownBasis)
    -> Result<Option<Process>, TakeDownRejection>;
    fn down_close_is_proven(
        &self,
        record: &DownRecord,
        basis: &DownBasis,
        recovery: Option<&ExactRecoveryGrant>,
    ) -> Result<bool, TakeDownRejection>;
}

impl ResolvesDownControl for RunningNexus {
    fn down_profile(&self, address: &Address) -> Result<LaunchProfile, Output> {
        let (profile, predecessor) = self
            .declared_profile(
                LaunchRequest {
                    address: address.clone(),
                    remembering: signal_flow::Remembering::Predecessors(
                        signal_flow::RememberingDepth(0),
                    ),
                    instruction_prompt: signal_flow::InstructionPrompt(String::new()),
                },
                false,
            )
            .map_err(|answer| *answer)?;
        if predecessor.is_some() {
            return Err(Output::StartRejected(StartRejection::AddressAwake));
        }
        Ok(profile)
    }

    fn no_competing_down_effect(&self, address: &Address) -> bool {
        !self.harness_reset.is_waking(address)
            && !self.refreshing.is_waking(address)
            && matches!(self.unresolved_harness_reset_at(address), Ok(false))
            && matches!(self.store.fresh_cohort(address), Ok(None))
            && matches!(self.store.down_has_competing_launch(address), Ok(false))
    }

    fn previous_has_no_native_seat(&self, node: &FlowNode) -> bool {
        if node.session_id.0.is_empty() {
            return true;
        }
        let Ok(configured) = self.launch_session() else {
            return false;
        };
        self.herdr.holds_native_session(&configured.0, node) == Some(false)
            && matches!(self.previous_seat_exit_proven(node, &configured), Ok(true))
    }

    fn recovery_native_exit(&self, node: &FlowNode) -> bool {
        if node.harness_kind != signal_flow::HarnessKind::Codex {
            // Configured Herdr absence and the applicable exact process
            // exit check are proof for the local process-native harness.
            return true;
        }
        use crate::seat_observation::ReadsNativeStanding;
        // Codex's persistent history is not ownership. Require the exact
        // placed app-server's loaded inventory to affirm native exit too;
        // an unreadable server or systemError is not that observation.
        matches!(
            self.read_native_standing(node),
            Some(crate::generated::memory::SeatStanding::Ended)
        )
    }

    fn ended_address_process(
        &self,
        address: &Address,
        recorded: Option<&Process>,
    ) -> Result<Option<Process>, TakeDownRejection> {
        let store = |_| TakeDownRejection::PersistenceRefused;
        let last = self
            .store
            .metaflow(address)
            .map_err(store)?
            .and_then(|seat| match seat.state {
                flow_ethos::State::Awake(id) => Some(id),
                flow_ethos::State::Asleep => seat.past.0.last().cloned(),
            });
        let rebound = match last {
            Some(id) => self
                .store
                .seat_birth(&id.0)
                .map_err(store)?
                .map(|birth| birth.process),
            None => None,
        };
        let bound = self.store.bound_process(address).map_err(store)?;
        DownBasis::exact_exited_process([recorded, bound.as_ref(), rebound.as_ref()])
    }

    fn down_basis(&self, address: &Address) -> Result<DownBasis, TakeDownRejection> {
        let store = |_| TakeDownRejection::PersistenceRefused;
        let metaflow = self.store.metaflow(address).map_err(store)?;
        let seat_id = metaflow.as_ref().and_then(|seat| match &seat.state {
            flow_ethos::State::Awake(id) => Some(id.clone()),
            flow_ethos::State::Asleep => seat.past.0.last().cloned(),
        });
        let (node, birth) = match &seat_id {
            Some(id) => (
                self.store.flow_node(&id.0).map_err(store)?,
                self.store.seat_birth(&id.0).map_err(store)?,
            ),
            None => (None, None),
        };
        let (state, past) = match metaflow {
            Some(metaflow) => (Some(metaflow.state), metaflow.past.0),
            None => (None, Vec::new()),
        };
        Ok(DownBasis {
            state,
            past,
            seat_id,
            node,
            birth,
            bound: self.store.bound_process(address).map_err(store)?,
        })
    }

    fn initial_down_process(
        &self,
        basis: &DownBasis,
    ) -> Result<Option<Process>, TakeDownRejection> {
        if let Some(id) = basis.awake_target() {
            let (node, route) = basis.exact_live_route(id)?;
            let shown = self.herdr.harness_process(route, &node.session_id.0);
            let stored = basis.birth.as_ref().map(|birth| birth.process.clone());
            if matches!((&shown, &stored), (Some(shown), Some(stored)) if shown != stored) {
                return Err(TakeDownRejection::CustodyUnresolved);
            }
            // A live seat needs an exact birth, independent of Herdr's pane roster.
            shown
                .or(stored)
                .map(Some)
                .ok_or(TakeDownRejection::CustodyUnresolved)
        } else {
            if basis
                .node
                .as_ref()
                .is_some_and(|node| !self.previous_has_no_native_seat(node))
            {
                return Err(TakeDownRejection::CustodyUnresolved);
            }
            basis.exited_process(None)
        }
    }

    fn down_close_is_proven(
        &self,
        record: &DownRecord,
        basis: &DownBasis,
        recovery: Option<&ExactRecoveryGrant>,
    ) -> Result<bool, TakeDownRejection> {
        let Some(id) = &record.flow_id else {
            // This fence had no live target. Still insist on the
            // same exhausted lineage and process evidence.
            if basis.awake_target().is_some() {
                return Err(TakeDownRejection::CustodyUnresolved);
            }
            basis.exited_process(record.process.as_ref())?;
            return Ok(true);
        };
        let (node, route) = basis.exact_live_route(id)?;
        let Some(process) = record.process.as_ref() else {
            return Err(TakeDownRejection::CustodyUnresolved);
        };
        if basis
            .birth
            .as_ref()
            .is_some_and(|birth| process != &birth.process)
        {
            return Err(TakeDownRejection::CustodyUnresolved);
        }
        if recovery.is_some() && basis.bound.as_ref().is_some_and(|bound| bound != process) {
            return Err(TakeDownRejection::CustodyUnresolved);
        }
        match self.herdr.pane_presence(node) {
            PanePresence::Present | PanePresence::Bare => {
                if recovery.is_some() {
                    let shown = self.herdr.harness_process(route, &node.session_id.0);
                    let exact = match shown.as_ref() {
                        Some(shown) => shown == process,
                        // A dead harness may leave its recorded terminal.
                        // Herdr's Close still requires owned or bare, never
                        // another session; an unknown birth is not an exit.
                        None => matches!(process.exit_proof(&ProcFs), ExitProof::Exited(_)),
                    };
                    if !exact {
                        return Err(TakeDownRejection::CustodyUnresolved);
                    }
                }
                if self.perform(Operation::Close(node.clone())) != Outcome::Closed {
                    return Err(TakeDownRejection::NativeCloseRefused);
                }
            }
            PanePresence::Unknown => return Err(TakeDownRejection::CustodyUnresolved),
            PanePresence::Absent => {}
        }
        Ok(self.herdr.pane_presence(node) == PanePresence::Absent
            && self.previous_has_no_native_seat(node)
            && matches!(
                process.exit_proof_within(&ProcFs, std::time::Duration::from_secs(2)),
                ExitProof::Exited(_)
            ))
    }
}

impl ControlsDownAddresses for RunningNexus {
    fn take_down_address(&self, address: &Address) -> Output {
        use crate::delivery::lease::LeasesPanes;
        use crate::store::handover::HoldsHandovers;
        let rejected = Output::TakeDownRejected;
        let _effect = match self.ordinary_control(Subject::Permaflow(address.clone())) {
            Ok(effect) => effect,
            Err(answer) => return answer,
        };
        let mut turn = self
            .dispatch_gate
            .lock()
            .unwrap_or_else(|error| error.into_inner());
        let Some(_address) = self.waking.hold(address) else {
            return rejected(TakeDownRejection::Locked);
        };
        let previous = match self.store.down(address) {
            Ok(previous) => previous,
            Err(_) => return rejected(TakeDownRejection::PersistenceRefused),
        };
        if matches!(
            previous.as_ref().map(|record| &record.phase),
            Some(DownPhase::Starting(_))
        ) {
            return rejected(TakeDownRejection::CustodyUnresolved);
        }
        let basis = match self.down_basis(address) {
            Ok(basis) => basis,
            Err(reason) => return rejected(reason),
        };
        let grant = self
            .exact_recovery_grant
            .as_ref()
            .filter(|grant| grant.address == *address);
        let captured = match (grant, self.store.exact_owner_recovery(address)) {
            (_, Err(_)) => return rejected(TakeDownRejection::PersistenceRefused),
            (None, Ok(None)) => None,
            (Some(grant), Ok(Some(fence)))
                if grant.names(&fence)
                    && previous.as_ref().and_then(|row| row.flow_id.as_ref())
                        == Some(&grant.flow_id)
                    && basis
                        .node
                        .as_ref()
                        .is_some_and(|node| node.session_id == fence.session) =>
            {
                None
            }
            (Some(grant), Ok(None))
                if previous.is_none() && basis.awake_target() == Some(&grant.flow_id) =>
            {
                let (node, _) = match basis.exact_live_route(&grant.flow_id) {
                    Ok(route) => route,
                    Err(reason) => return rejected(reason),
                };
                if node.session_id.0 != grant.native_session_id.0
                    || node.flow_lifecycle != FlowLifecycle::Active
                {
                    return rejected(TakeDownRejection::CustodyUnresolved);
                }
                match self.store.ordered_replacement(address) {
                    Ok(Some(order))
                        if order.predecessor.0 == grant.flow_id.0
                            && matches!(order.replacement_order, ReplacementOrder::Refresh(_)) =>
                    {
                        Some(ExactOwnerRecovery {
                            order,
                            session: node.session_id.clone(),
                        })
                    }
                    Err(_) => return rejected(TakeDownRejection::PersistenceRefused),
                    _ => return rejected(TakeDownRejection::CustodyUnresolved),
                }
            }
            _ => return rejected(TakeDownRejection::CustodyUnresolved),
        };
        let record = if let Some(record) = previous {
            if record.phase == DownPhase::Down {
                drop(turn);
                let exited = basis.exited_process(record.process.as_ref());
                if grant.is_some()
                    && !basis
                        .node
                        .as_ref()
                        .is_some_and(|node| self.recovery_native_exit(node))
                {
                    return rejected(TakeDownRejection::CustodyUnresolved);
                }
                let _turn = self
                    .dispatch_gate
                    .lock()
                    .unwrap_or_else(|error| error.into_inner());
                if let Err(reason) = exited {
                    return rejected(reason);
                }
                return match (self.store.down(address), self.down_basis(address)) {
                    (Ok(Some(current)), Ok(current_basis))
                        if current == record && current_basis == basis =>
                    {
                        Output::TakenDown(address.clone())
                    }
                    (Err(_), _) | (_, Err(TakeDownRejection::PersistenceRefused)) => {
                        rejected(TakeDownRejection::PersistenceRefused)
                    }
                    _ => rejected(TakeDownRejection::CustodyUnresolved),
                };
            }
            record
        } else {
            if !self.no_competing_down_effect(address) {
                return rejected(TakeDownRejection::CustodyUnresolved);
            }
            if basis.state.is_none() {
                match self.store.metaflow_declaration(address) {
                    Ok(Some(_)) => {}
                    Ok(None) => return rejected(TakeDownRejection::UnknownAddress),
                    Err(_) => return rejected(TakeDownRejection::PersistenceRefused),
                }
            }
            let target = basis.awake_target();
            if target.is_some_and(|id| !matches!(self.store.address_hold(&id.0), Ok(None))) {
                return rejected(TakeDownRejection::CustodyUnresolved);
            }
            drop(turn);
            // The address's waking lease excludes another transition while
            // Herdr and /proc are consulted, without stopping other addresses.
            let process = match self.initial_down_process(&basis) {
                Ok(process) => process,
                Err(reason) => return rejected(reason),
            };
            let carry = if let Some(recovery) = &captured {
                use crate::startup_carry::ObservesRecoveryCarry;
                match self.store.recovery_needs_carry(address) {
                    Ok(true) => self.recovery_carry(recovery),
                    Ok(false) => None,
                    Err(_) => return rejected(TakeDownRejection::PersistenceRefused),
                }
            } else {
                None
            };
            turn = self
                .dispatch_gate
                .lock()
                .unwrap_or_else(|error| error.into_inner());
            match (self.store.down(address), self.down_basis(address)) {
                (Ok(None), Ok(current_basis)) if current_basis == basis => {}
                (Err(_), _) | (_, Err(TakeDownRejection::PersistenceRefused)) => {
                    return rejected(TakeDownRejection::PersistenceRefused);
                }
                _ => return rejected(TakeDownRejection::CustodyUnresolved),
            }
            if !self.no_competing_down_effect(address)
                || target.is_some_and(|id| !matches!(self.store.address_hold(&id.0), Ok(None)))
            {
                return rejected(TakeDownRejection::CustodyUnresolved);
            }
            let crystals = match basis.seat_id.as_ref() {
                Some(owner) => match self.store.kept_handover_body(address, &owner.0) {
                    Ok(body) => body.unwrap_or_default(),
                    Err(_) => return rejected(TakeDownRejection::PersistenceRefused),
                },
                None => String::new(),
            };
            let began = match (captured, process) {
                (Some(recovery), Some(process)) => self.store.begin_exact_owner_recovery(
                    recovery,
                    process,
                    crystals,
                    carry.as_ref(),
                ),
                (Some(_), None) => return rejected(TakeDownRejection::CustodyUnresolved),
                (None, process) => self.store.begin_take_down(
                    address,
                    target.map(|id| id.0.as_str()),
                    process,
                    crystals,
                ),
            };
            match began {
                Ok(true) => {}
                Ok(false) => return rejected(TakeDownRejection::CustodyUnresolved),
                Err(_) => return rejected(TakeDownRejection::PersistenceRefused),
            }
            match self.store.down(address) {
                Ok(Some(record)) => record,
                _ => return rejected(TakeDownRejection::PersistenceRefused),
            }
        };
        if !self.no_competing_down_effect(address) {
            return rejected(TakeDownRejection::CustodyUnresolved);
        }
        let pane = if let Some(id) = &record.flow_id {
            let (_, route) = match basis.exact_live_route(id) {
                Ok(exact) => exact,
                Err(reason) => return rejected(reason),
            };
            let Some(lease) = self.pane_leases.try_hold(route) else {
                return rejected(TakeDownRejection::Locked);
            };
            Some(lease)
        } else {
            None
        };
        // The exact durable fence protects this address. Keep the address
        // and pane leases, but let unrelated sends and controls take dispatch.
        drop(turn);
        match self.down_close_is_proven(&record, &basis, grant) {
            Ok(true) => {}
            Ok(false) => return rejected(TakeDownRejection::CustodyUnresolved),
            Err(reason) => return rejected(reason),
        }
        if grant.is_some()
            && !basis
                .node
                .as_ref()
                .is_some_and(|node| self.recovery_native_exit(node))
        {
            return rejected(TakeDownRejection::CustodyUnresolved);
        }
        // Do not invert dispatch/pane lock ordering. The durable fence and
        // address custody remain until the exact proof is revalidated.
        drop(pane);
        let _turn = self
            .dispatch_gate
            .lock()
            .unwrap_or_else(|error| error.into_inner());
        let current_basis = match (self.store.down(address), self.down_basis(address)) {
            (Ok(Some(current)), Ok(current_basis)) if current == record => current_basis,
            (Err(_), _) | (_, Err(TakeDownRejection::PersistenceRefused)) => {
                return rejected(TakeDownRejection::PersistenceRefused);
            }
            _ => return rejected(TakeDownRejection::CustodyUnresolved),
        };
        if current_basis != basis {
            let Some(id) = record
                .flow_id
                .as_ref()
                .filter(|id| basis.advanced_through_exit(&current_basis, id))
            else {
                return rejected(TakeDownRejection::CustodyUnresolved);
            };
            use crate::generated::memory::SeatStanding;
            use crate::store::current_seat::{RecordsCurrentSeats, SeatDecision};
            match self.store.seat_decision(&id.0) {
                Ok(SeatDecision::Observed(SeatStanding::Ended)) => {}
                Err(_) => return rejected(TakeDownRejection::PersistenceRefused),
                _ => return rejected(TakeDownRejection::CustodyUnresolved),
            }
        }
        if !self.no_competing_down_effect(address) {
            return rejected(TakeDownRejection::CustodyUnresolved);
        }
        match self
            .store
            .finish_take_down(address, record.flow_id.as_ref().map(|id| id.0.as_str()))
        {
            Ok(true) => Output::TakenDown(address.clone()),
            Ok(false) => rejected(TakeDownRejection::CustodyUnresolved),
            Err(_) => rejected(TakeDownRejection::PersistenceRefused),
        }
    }

    fn start_address(&self, address: &Address, origin: Origin, handover: Option<String>) -> Output {
        use crate::store::handover::HoldsHandovers;
        let rejected = Output::StartRejected;
        let _effect = match self.ordinary_control(Subject::Permaflow(address.clone())) {
            Ok(effect) => effect,
            Err(answer) => return answer,
        };
        let _turn = self
            .dispatch_gate
            .lock()
            .unwrap_or_else(|error| error.into_inner());
        let Some(_address) = self.waking.hold(address) else {
            return rejected(StartRejection::AddressAwake);
        };
        let mut profile = match self.down_profile(address) {
            Ok(profile) => profile,
            Err(answer) => return answer,
        };
        let custody_refusal = |reason| {
            rejected(match reason {
                TakeDownRejection::PersistenceRefused => StartRejection::LaunchPersistenceRefused,
                _ => StartRejection::AddressAwake,
            })
        };
        let recovery = match self.store.exact_owner_recovery(address) {
            Ok(Some(fence))
                if handover.is_none()
                    && self
                        .exact_recovery_grant
                        .as_ref()
                        .is_some_and(|grant| grant.names(&fence)) =>
            {
                let row = match self.store.down(address) {
                    Ok(Some(row))
                        if row
                            .flow_id
                            .as_ref()
                            .is_some_and(|id| id.0 == fence.order.predecessor.0)
                            && row.process.is_some() =>
                    {
                        row
                    }
                    _ => return rejected(StartRejection::LaunchPersistenceRefused),
                };
                if row.phase == DownPhase::TakingDown {
                    return rejected(StartRejection::AddressAwake);
                }
                let old = match self.store.flow_node(&fence.order.predecessor.0) {
                    Ok(Some(node))
                        if node.session_id == fence.session
                            && matches!(
                                node.flow_lifecycle,
                                FlowLifecycle::Stopped | FlowLifecycle::Exited
                            ) =>
                    {
                        node
                    }
                    _ => return rejected(StartRejection::LaunchPersistenceRefused),
                };
                if !self.previous_has_no_native_seat(&old) || !self.recovery_native_exit(&old) {
                    return rejected(StartRejection::AddressAwake);
                }
                if let Err(reason) = self.ended_address_process(address, row.process.as_ref()) {
                    return custody_refusal(reason);
                }
                Some(fence)
            }
            Ok(None)
                if !self
                    .exact_recovery_grant
                    .as_ref()
                    .is_some_and(|grant| grant.address == *address) =>
            {
                None
            }
            Ok(_) => return rejected(StartRejection::StartRequired),
            Err(_) => return rejected(StartRejection::LaunchPersistenceRefused),
        };
        let mut origin = origin;
        let mut fresh_implicit = false;
        let mut replay_implicit = false;
        match self.store.down(address) {
            Ok(Some(record)) => match record.phase {
                DownPhase::TakingDown => return rejected(StartRejection::AddressAwake),
                DownPhase::Down => {
                    if let Err(reason) = self.check_fresh_start(&profile) {
                        return rejected(reason);
                    }
                    if let Err(reason) =
                        self.ended_address_process(address, record.process.as_ref())
                    {
                        return custody_refusal(reason);
                    }
                    if !self.no_competing_down_effect(address)
                        || !matches!(
                            self.store.authorize_down_start(
                                address,
                                &profile.launch_request_id,
                                handover,
                            ),
                            Ok(true)
                        )
                    {
                        return rejected(StartRejection::LaunchPersistenceRefused);
                    }
                }
                DownPhase::Starting(id) => match self.store.implicit_down_start(address, &id) {
                    Ok(true) => {
                        replay_implicit = true;
                        profile.launch_request_id = id;
                    }
                    Ok(false) => match self.store.launch_attempt(&id.0) {
                        Ok(Some(attempt)) => {
                            profile = attempt.launch_profile;
                            origin = attempt.origin;
                        }
                        Ok(None) => profile.launch_request_id = id,
                        Err(_) => {
                            return rejected(StartRejection::LaunchPersistenceRefused);
                        }
                    },
                    Err(_) => return rejected(StartRejection::LaunchPersistenceRefused),
                },
            },
            Ok(None) => {
                if let Err(reason) = self.check_fresh_start(&profile) {
                    return rejected(reason);
                }
                if !self.no_competing_down_effect(address) {
                    return rejected(StartRejection::AddressAwake);
                }
                let process = match self.ended_address_process(address, None) {
                    Ok(process) => process,
                    Err(reason) => return custody_refusal(reason),
                };
                self.rest_ended_awake(address);
                let crystals = match handover {
                    Some(text) => text,
                    None => {
                        let Ok(basis) = self.down_basis(address) else {
                            return rejected(StartRejection::LaunchPersistenceRefused);
                        };
                        match basis.seat_id {
                            Some(owner) => match self.store.kept_handover_body(address, &owner.0) {
                                Ok(body) => body.unwrap_or_default(),
                                Err(_) => {
                                    return rejected(StartRejection::LaunchPersistenceRefused);
                                }
                            },
                            None => String::new(),
                        }
                    }
                };
                match self.store.begin_implicit_down_start(
                    address,
                    &profile.launch_request_id,
                    process,
                    crystals,
                ) {
                    Ok(ImplicitStartAdmission::Started) => fresh_implicit = true,
                    Ok(ImplicitStartAdmission::QueueFenced) => {
                        return rejected(StartRejection::AddressAwake);
                    }
                    Ok(ImplicitStartAdmission::Refused) | Err(_) => {
                        return rejected(StartRejection::LaunchPersistenceRefused);
                    }
                }
            }
            Err(_) => return rejected(StartRejection::LaunchPersistenceRefused),
        };
        let request = profile.launch_request_id.clone();
        drop(_turn);
        if fresh_implicit || replay_implicit {
            let answer = if fresh_implicit {
                self.start_fresh_implicit(profile, origin)
            } else {
                self.recover_implicit_down_start(address, &request)
            };
            let answer = self.finish_implicit_start(address, &request, answer, fresh_implicit);
            drop(_address);
            if matches!(answer, Output::Started(_) | Output::StartedDry(_)) {
                self.wake_due(address.clone());
            }
            return answer;
        }
        let answer = self.start(profile, origin);
        let _turn = self
            .dispatch_gate
            .lock()
            .unwrap_or_else(|error| error.into_inner());
        let answer = match self.settle_guarded(&request.0, answer, &_turn) {
            Output::Started(launched) if self.start_had_no_prompt(&request) => {
                Output::StartedDry(launched)
            }
            answer @ Output::StartRejected(_) => {
                // A recorded native effect stays owned until there is exact
                // cleanup proof; a new request cannot race the old launch.
                let _ = self.store.release_down_start(address, &request);
                answer
            }
            answer => answer,
        };
        drop(_turn);
        drop(_address);
        if recovery.is_some() && matches!(answer, Output::Started(_) | Output::StartedDry(_)) {
            self.wake_due(address.clone());
        }
        answer
    }

    fn recover_implicit_down_starts(&self) {
        let markers = match self.store.implicit_down_starts() {
            Ok(markers) => markers,
            Err(error) => {
                eprintln!("flow-nexus: implicit Start custody unreadable: {error}");
                return;
            }
        };
        for marker in markers {
            let address = marker.address;
            let request = marker.request;
            let Ok(_effect) = self.ordinary_control(Subject::Permaflow(address.clone())) else {
                continue;
            };
            let turn = self.dispatch_gate.lock().unwrap_or_else(|e| e.into_inner());
            let Some(admission) = self.waking.hold(&address) else {
                continue;
            };
            if !matches!(self.store.implicit_down_start(&address, &request), Ok(true)) {
                continue;
            }
            let Ok(Some(_)) = self.store.down_start_crystals(&address, &request) else {
                continue;
            };
            drop(turn);
            let answer = self.recover_implicit_down_start(&address, &request);
            let answer = self.finish_implicit_start(&address, &request, answer, false);
            drop(admission);
            if matches!(answer, Output::Started(_) | Output::StartedDry(_)) {
                self.wake_due(address);
            }
        }
    }
}

trait ReadsStartPromptShape {
    fn start_had_no_prompt(&self, request: &LaunchRequestId) -> bool;
}

impl ReadsStartPromptShape for RunningNexus {
    fn start_had_no_prompt(&self, request: &LaunchRequestId) -> bool {
        matches!(self.store.launch_attempt(&request.0), Ok(Some(attempt))
            if attempt.prompt_delivery_intent_option.as_ref().is_some_and(|intent|
                intent.prompt_sha256_vector.is_empty()
                    && intent.parts_submitted == signal_flow::PartsSubmitted(0)))
    }
}

trait FinishesImplicitStart {
    fn finish_implicit_start(
        &self,
        address: &Address,
        request: &LaunchRequestId,
        answer: Output,
        fresh: bool,
    ) -> Output;
}

impl FinishesImplicitStart for RunningNexus {
    fn finish_implicit_start(
        &self,
        address: &Address,
        request: &LaunchRequestId,
        answer: Output,
        fresh: bool,
    ) -> Output {
        let turn = self.dispatch_gate.lock().unwrap_or_else(|e| e.into_inner());
        // A recovery observation is not a launch refusal. Do not synthesize
        // an outcome or return the queue on the strength of Unknown.
        let answer = if fresh || matches!(answer, Output::Started(_)) {
            self.settle_guarded(&request.0, answer, &turn)
        } else {
            answer
        };
        match answer {
            Output::Started(launched) if self.start_had_no_prompt(request) => {
                Output::StartedDry(launched)
            }
            Output::StartRejected(refusal) => {
                if fresh {
                    let _ = self.store.fail_unreserved_implicit_down_start(
                        address,
                        request,
                        refusal.clone(),
                    );
                } else {
                    let _ = self.store.release_down_start(address, request);
                }
                Output::StartRejected(refusal)
            }
            answer => answer,
        }
    }
}
