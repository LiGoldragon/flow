//! Explicit address lifecycle. A durable fence precedes any native close and
//! only the exact address Start may lift the fence at launch confirmation.

use crate::RunningNexus;
use crate::generated::operation::{Operation, Outcome};
use crate::generated::overriding::{AdmitsPermaflowControl, Subject};
use crate::herdr::{PanePresence, ReadsHerdrPanes};
use crate::launching::{KnowsRunningPredecessors, LaunchesFlows, NamesLaunchSession};
use crate::performing::Performs;
use crate::restarting::{ExitProof, FindsSeatProcesses, ProcFs, ProvesExit, ReadsRestartCustody};
use crate::sending::LaunchesDeclared;
use crate::store::address_hold::HoldsLaunchAddress;
use crate::store::down::{DownPhase, DownRecord, RecordsDown};
use crate::store::fresh_launch::TracksFreshLaunches;
use crate::store::metaflow::SleepsMetaflows;
use crate::store::metaflow_declaration::ReadsMetaflowDeclarations;
use crate::store::restart::RecordsRestarts;
use crate::store::{ManagesMetaflowState, ReadsFlowRows, ReadsLaunchAttempt};
use crate::waking::{HoldsWakingMetaflows, RestsEndedAwake};
use signal_flow::{
    Address, FlowNode, HerdrRouteSelection, LaunchProfile, LaunchRequest, Origin, Output, Process,
    StartRejection, TakeDownRejection,
};

pub(crate) trait ControlsDownAddresses {
    fn take_down_address(&self, address: &Address) -> Output;
    fn start_address(&self, address: &Address, origin: Origin) -> Output;
}

trait ResolvesDownControl {
    fn down_profile(&self, address: &Address) -> Result<LaunchProfile, Output>;
    fn no_competing_down_effect(&self, address: &Address) -> bool;
    fn previous_has_no_native_seat(&self, node: &FlowNode) -> bool;
    fn ended_address_process(
        &self,
        address: &Address,
        recorded: Option<&Process>,
    ) -> Result<Option<Process>, TakeDownRejection>;
    fn down_close_is_proven(&self, record: &DownRecord) -> Result<bool, TakeDownRejection>;
}

impl ResolvesDownControl for RunningNexus {
    fn down_profile(&self, address: &Address) -> Result<LaunchProfile, Output> {
        let (mut profile, predecessor) = self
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
        profile.prompt_modules.0.clear();
        profile.instruction_prompt.0.clear();
        Ok(profile)
    }

    fn no_competing_down_effect(&self, address: &Address) -> bool {
        !self.restarting.is_waking(address)
            && !self.refreshing.is_waking(address)
            && matches!(self.unresolved_restart_at(address), Ok(false))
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
        if self.herdr.holds_native_session(&configured.0, node) != Some(false) {
            return false;
        }
        match &node.herdr_route_selection {
            HerdrRouteSelection::Available(route) if route.herdr_session_name != configured => {
                self.herdr
                    .holds_native_session(&route.herdr_session_name.0, node)
                    == Some(false)
            }
            _ => true,
        }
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
        let mut exact = None;
        for process in [recorded.cloned(), bound, rebound].into_iter().flatten() {
            // Absence from Herdr is not a process observation. Never prefer
            // one conflicting birth to another or discard a birth on error.
            if exact.as_ref().is_some_and(|held| held != &process)
                || !matches!(process.exit_proof(&ProcFs), ExitProof::Exited(_))
            {
                return Err(TakeDownRejection::CustodyUnresolved);
            }
            exact = Some(process);
        }
        Ok(exact)
    }

    fn down_close_is_proven(&self, record: &DownRecord) -> Result<bool, TakeDownRejection> {
        use crate::delivery::lease::LeasesPanes;
        let Some(id) = &record.flow_id else {
            self.ended_address_process(&record.address, record.process.as_ref())?;
            return Ok(true);
        };
        if record.process.is_none() {
            // A persisted target without an exact birth has unresolved native
            // custody; pane absence is not proof that it never existed.
            return Err(TakeDownRejection::CustodyUnresolved);
        }
        let node = self
            .store
            .flow_node(&id.0)
            .map_err(|_| TakeDownRejection::PersistenceRefused)?
            .ok_or(TakeDownRejection::CustodyUnresolved)?;
        let HerdrRouteSelection::Available(route) = &node.herdr_route_selection else {
            return Err(TakeDownRejection::CustodyUnresolved);
        };
        if self
            .store
            .seat_birth(&id.0)
            .map_err(|_| TakeDownRejection::PersistenceRefused)?
            .is_some_and(|birth| record.process.as_ref() != Some(&birth.process))
        {
            return Err(TakeDownRejection::CustodyUnresolved);
        }
        match self.herdr.pane_presence(&node) {
            PanePresence::Present | PanePresence::Bare => {
                let Some(_lease) = self.pane_leases.try_hold(route) else {
                    return Err(TakeDownRejection::Locked);
                };
                if self.perform(Operation::Close(node.clone())) != Outcome::Closed {
                    return Err(TakeDownRejection::NativeCloseRefused);
                }
            }
            PanePresence::Unknown => return Err(TakeDownRejection::CustodyUnresolved),
            PanePresence::Absent => {}
        }
        Ok(self.herdr.pane_presence(&node) == PanePresence::Absent
            && self.previous_has_no_native_seat(&node)
            && record.process.as_ref().is_none_or(|birth| {
                matches!(
                    birth.exit_proof_within(&ProcFs, std::time::Duration::from_secs(2)),
                    ExitProof::Exited(_)
                )
            }))
    }
}

impl ControlsDownAddresses for RunningNexus {
    fn take_down_address(&self, address: &Address) -> Output {
        use crate::handover::RendersCrystals;
        use crate::store::handover::HoldsHandovers;
        let rejected = Output::TakeDownRejected;
        let _effect = match self.ordinary_control(Subject::Permaflow(address.clone())) {
            Ok(effect) => effect,
            Err(answer) => return answer,
        };
        let _turn = self
            .dispatch_gate
            .lock()
            .unwrap_or_else(|error| error.into_inner());
        let Some(_address) = self.waking.hold(address) else {
            return rejected(TakeDownRejection::Locked);
        };
        let record = match self.store.down(address) {
            Ok(Some(record)) => match record.phase {
                DownPhase::Down => {
                    return match self.ended_address_process(address, record.process.as_ref()) {
                        Ok(_) => Output::TakenDown(address.clone()),
                        Err(reason) => rejected(reason),
                    };
                }
                DownPhase::Starting(_) => return rejected(TakeDownRejection::CustodyUnresolved),
                DownPhase::TakingDown => record,
            },
            Err(_) => return rejected(TakeDownRejection::PersistenceRefused),
            Ok(None) => {
                if !self.no_competing_down_effect(address) {
                    return rejected(TakeDownRejection::CustodyUnresolved);
                }
                let target = match self.store.metaflow(address) {
                    Ok(Some(metaflow)) => match metaflow.state {
                        flow_ethos::State::Awake(id) => Some(id),
                        flow_ethos::State::Asleep => {
                            if let Some(previous) = metaflow.past.0.last() {
                                match self.store.flow_node(&previous.0) {
                                    Ok(Some(node)) if !self.previous_has_no_native_seat(&node) => {
                                        return rejected(TakeDownRejection::CustodyUnresolved);
                                    }
                                    Ok(_) => {}
                                    Err(_) => {
                                        return rejected(TakeDownRejection::PersistenceRefused);
                                    }
                                }
                            }
                            None
                        }
                    },
                    Ok(None) => match self.store.metaflow_declaration(address) {
                        Ok(Some(_)) => None,
                        Ok(None) => return rejected(TakeDownRejection::UnknownAddress),
                        Err(_) => return rejected(TakeDownRejection::PersistenceRefused),
                    },
                    Err(_) => return rejected(TakeDownRejection::PersistenceRefused),
                };
                let process = if let Some(id) = &target {
                    if !matches!(self.store.address_hold(&id.0), Ok(None)) {
                        return rejected(TakeDownRejection::CustodyUnresolved);
                    }
                    match self.store.flow_node(&id.0) {
                        Ok(Some(node)) => match &node.herdr_route_selection {
                            HerdrRouteSelection::Available(route) => {
                                let shown = self.herdr.harness_process(route, &node.session_id.0);
                                let stored = match self.store.seat_birth(&id.0) {
                                    Ok(Some(birth))
                                        if birth.herdr_route.herdr_session_name
                                            == route.herdr_session_name
                                            && birth.herdr_route.herdr_pane_id
                                                == route.herdr_pane_id
                                            && birth.herdr_route.herdr_terminal_id
                                                == route.herdr_terminal_id =>
                                    {
                                        Some(birth.process)
                                    }
                                    Ok(Some(_)) => {
                                        return rejected(TakeDownRejection::CustodyUnresolved);
                                    }
                                    Ok(None) => None,
                                    Err(_) => {
                                        return rejected(TakeDownRejection::PersistenceRefused);
                                    }
                                };
                                if matches!((&shown, &stored), (Some(shown), Some(stored)) if shown != stored)
                                {
                                    return rejected(TakeDownRejection::CustodyUnresolved);
                                }
                                // A live target must retain an exact birth;
                                // pane absence alone cannot prove custody.
                                match shown.or(stored) {
                                    Some(process) => Some(process),
                                    None => {
                                        return rejected(TakeDownRejection::CustodyUnresolved);
                                    }
                                }
                            }
                            HerdrRouteSelection::Unavailable => {
                                return rejected(TakeDownRejection::CustodyUnresolved);
                            }
                        },
                        Ok(None) => return rejected(TakeDownRejection::CustodyUnresolved),
                        Err(_) => return rejected(TakeDownRejection::PersistenceRefused),
                    }
                } else {
                    match self.ended_address_process(address, None) {
                        Ok(process) => process,
                        Err(reason) => return rejected(reason),
                    }
                };
                let Ok(sections) = self.store.handover(address) else {
                    return rejected(TakeDownRejection::PersistenceRefused);
                };
                if !matches!(
                    self.store.begin_take_down(
                        address,
                        target.as_ref().map(|id| id.0.as_str()),
                        process,
                        sections.rendered_crystals(),
                    ),
                    Ok(true)
                ) {
                    return rejected(TakeDownRejection::PersistenceRefused);
                }
                match self.store.down(address) {
                    Ok(Some(record)) => record,
                    _ => return rejected(TakeDownRejection::PersistenceRefused),
                }
            }
        };
        if !self.no_competing_down_effect(address) {
            return rejected(TakeDownRejection::CustodyUnresolved);
        }
        match self.down_close_is_proven(&record) {
            Ok(true) => {}
            Ok(false) => return rejected(TakeDownRejection::CustodyUnresolved),
            Err(reason) => return rejected(reason),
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

    fn start_address(&self, address: &Address, origin: Origin) -> Output {
        use crate::handover::RendersCrystals;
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
        let mut origin = origin;
        let dried = match self.store.down(address) {
            Ok(Some(record)) => {
                match record.phase {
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
                                self.store
                                    .authorize_down_start(address, &profile.launch_request_id),
                                Ok(true)
                            )
                        {
                            return rejected(StartRejection::LaunchPersistenceRefused);
                        }
                    }
                    DownPhase::Starting(id) => match self.store.launch_attempt(&id.0) {
                        Ok(Some(attempt)) => {
                            profile = attempt.launch_profile;
                            origin = attempt.origin;
                        }
                        Ok(None) => profile.launch_request_id = id,
                        Err(_) => return rejected(StartRejection::LaunchPersistenceRefused),
                    },
                }
                record.crystals.is_empty()
            }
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
                let Ok(sections) = self.store.handover(address) else {
                    return rejected(StartRejection::LaunchPersistenceRefused);
                };
                let crystals = sections.rendered_crystals();
                let dried = crystals.is_empty();
                if !matches!(
                    self.store.begin_take_down(address, None, process, crystals),
                    Ok(true)
                ) || !matches!(self.store.finish_take_down(address, None), Ok(true))
                    || !matches!(
                        self.store
                            .authorize_down_start(address, &profile.launch_request_id),
                        Ok(true)
                    )
                {
                    return rejected(StartRejection::LaunchPersistenceRefused);
                }
                dried
            }
            Err(_) => return rejected(StartRejection::LaunchPersistenceRefused),
        };
        let request = profile.launch_request_id.clone();
        drop(_turn);
        let answer = self.start(profile, origin);
        let _turn = self
            .dispatch_gate
            .lock()
            .unwrap_or_else(|error| error.into_inner());
        match self.settle(&request.0, answer) {
            Output::Started(launched) if dried => Output::StartedDry(launched),
            answer @ Output::StartRejected(_) => {
                // A recorded native effect stays owned until there is exact
                // cleanup proof; a new request cannot race the old launch.
                let _ = self.store.release_down_start(address, &request);
                answer
            }
            answer => answer,
        }
    }
}
