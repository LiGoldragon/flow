//! Takeover observes the native source before the Nexus serves. A later
//! source-availability announcement retries only a seat without a record.
use crate::RunningNexus;
use crate::claude::{ReadsClaudeSessions, ReadsClaudeTurns};
use crate::codex::ReadsThreadStanding;
use crate::codex_observation::SelectsPassiveCodexSeats;
use crate::generated::memory::SeatStanding;
use crate::store::current_seat::CurrentSeatRead;
use crate::store::current_seat::RecordsCurrentSeats;
use crate::store::{ManagesMetaflowState, ReadsFlowRoles, ReadsFlowRows};
use crate::waking::ReadsClaudeDelivery;
use signal_flow::{FlowNode, HarnessKind};

pub trait ObservesCurrentSeats {
    fn observe_takeover(&self) -> Result<(), crate::store::StoreError>;
    fn observe_returning_source(&self, node: &FlowNode);
    /// A flow whose row has ended, that no seat is Awake as and whose reap
    /// is owed no more, is closed though its seat still reads alive: an
    /// earlier Flow settled reaps without ending the seat. Its seat is
    /// ended and its Codex thread archived. A store error is reported and
    /// closes nothing more.
    fn close_ended_flows(&self);
}

impl ObservesCurrentSeats for RunningNexus {
    fn observe_takeover(&self) -> Result<(), crate::store::StoreError> {
        // Cut addresses cannot regain launch authority as a side effect
        // of takeover. Leave their queues and audit intact.
        use crate::generated::overriding::ParksHeldLaunches;
        use crate::send_tool::KeepsLaunchEffects;
        use crate::store::fresh_launch::{ChecksUnissuedLaunch, TracksFreshLaunches};
        use crate::store::metaflow_declaration::ReadsMetaflowDeclarations;
        use crate::store::ordered_replacement::{NamesOrderedLaunch, OrdersReplacements};
        use crate::store::successor::OwesSuccessors;
        use crate::store::unbegun_launch::TracksUnbegunLaunches;
        use crate::store::{ReadsLaunchAttempt, RecordsLaunchOutcome};
        use crate::waking::HoldsWakingMetaflows;
        let turn = self.dispatch_gate.lock().unwrap_or_else(|e| e.into_inner());
        for held in self.store.held_launches()? {
            if let Some(attempt) = self.store.launch_attempt(&held.launch_request_id.0)?
                && self
                    .store
                    .ordered_launch_request(&held.launch_request_id.0)?
                    .is_none()
                && !self.store.has_external_claim(&held.launch_request_id)?
                && !self
                    .store
                    .legacy_parked_unresolved(&held.launch_request_id)?
                && self
                    .store
                    .metaflow_declaration(&attempt.launch_profile.address)?
                    .is_none()
                && attempt.launch_attempt_phase == signal_flow::LaunchAttemptPhase::Reserved
            {
                self.store.record_launch_outcome(
                    &held.launch_request_id.0,
                    crate::store::LaunchOutcome::StartRejected(
                        signal_flow::StartRejection::Undeclared,
                    ),
                )?;
                // Reopen could not release this prefix while its parked
                // attempt still owned it. The terminal pre-input refusal
                // now proves that these exact requests remain retryable.
                if let Some(claim) = self.store.fresh_cohort(&attempt.launch_profile.address)?
                    && claim.launch_request_id == held.launch_request_id
                {
                    self.store.reconcile_fresh(&claim)?;
                }
            }
        }
        for intent in self.store.successor_intents()? {
            if self.store.metaflow_declaration(&intent.address)?.is_none()
                // Leave exact ordered custody to the same atomic retirement
                // that disposes of its order and proven plain reservation.
                && self.store.ordered_launch_request(&intent.launch_request_id.0)?.is_none()
                && !self
                    .store
                    .pre_intent_claim_pending(&intent.launch_request_id)?
                && !self
                    .store
                    .legacy_parked_unresolved(&intent.launch_request_id)?
            {
                self.store.forget_successor_without_work(&intent)?;
            }
        }
        for order in self.store.ordered_replacements()? {
            if let Some(launch) = order.ordered_launch()
                && (self
                    .store
                    .pre_intent_claim_pending(&launch.launch_profile.launch_request_id)?
                    || self
                        .store
                        .legacy_parked_unresolved(&launch.launch_profile.launch_request_id)?)
            {
                continue;
            }
            if self.store.metaflow_declaration(&order.address)?.is_none() {
                let Some(_admission) = self.waking.hold(&order.address) else {
                    continue;
                };
                if let Some(launch) = order.ordered_launch() {
                    let Some(_effect) = self
                        .launch_calls
                        .try_effect(&launch.launch_profile.launch_request_id.0)
                    else {
                        continue;
                    };
                    self.store.retire_lost_ordered_replacement(&order)?;
                } else {
                    self.store.forget_ordered_replacement(&order)?;
                }
            }
        }
        drop(turn);
        for seat in self.store.list_metaflows()? {
            if let flow_ethos::State::Awake(id) = seat.state
                && let Some(node) = self.store.flow_node(&id.0)?
            {
                // The passive endpoint worker owns the first read of a
                // received Codex seat. It verifies the witnessed endpoint and
                // listens before reading, so takeover cannot bypass that cut.
                if !self.observes_codex_passively(&node) {
                    self.store
                        .record_observation(&id.0, self.read_native_standing(&node))?;
                }
            }
        }
        self.close_ended_flows();
        Ok(())
    }

    fn close_ended_flows(&self) {
        use crate::reaping::ArchivesSupersededThread;
        use crate::store::NamesLiveFlow;
        use crate::store::current_seat::SeatDecision;
        use crate::store::metaflow::SleepsMetaflows;
        use crate::store::pending_reap::RecordsPendingReaps;
        let read = || -> Result<Vec<String>, crate::store::StoreError> {
            let derived = self
                .store
                .derived_reaps()?
                .into_iter()
                .map(|derived| derived.replacement.predecessor.0)
                .collect::<std::collections::BTreeSet<_>>();
            let mut ended = Vec::new();
            for node in self.store.flow_nodes()? {
                let id = node.flow_id.0;
                if !node.flow_lifecycle.is_live()
                    && self.store.metaflow_awake_as(&id)?.is_none()
                    && self.store.pending_reap(&id)?.is_none()
                    && !derived.contains(&id)
                    && matches!(
                        self.store.seat_decision(&id)?,
                        SeatDecision::Observed(SeatStanding::Alive(_))
                    )
                {
                    ended.push(id);
                }
            }
            Ok(ended)
        };
        let ended = match read() {
            Ok(ended) => ended,
            Err(error) => {
                eprintln!("flow-nexus: the ended flows could not be read to close: {error}");
                return;
            }
        };
        for id in ended {
            if let Err(error) = self
                .store
                .record_observation(&id, Some(SeatStanding::Ended))
            {
                eprintln!("flow-nexus: the seat of ended {id} is not ended: {error}");
                continue;
            }
            eprintln!("flow-nexus: the seat of ended {id} read alive; it is ended");
            self.archive_superseded_thread(&id);
        }
    }

    fn observe_returning_source(&self, node: &FlowNode) {
        if matches!(
            self.store.current_seat(&node.flow_id.0),
            Ok(CurrentSeatRead::NoRecord)
        ) {
            if node.flow_lifecycle != signal_flow::FlowLifecycle::Active {
                return;
            }
            if let Some(observed) = self.read_native_standing(node) {
                match self.store.establish_observation(&node.flow_id.0, observed) {
                    // A committed Alive row already names exactly one
                    // retry through the recipient dispatcher.
                    Ok(_) => {}
                    Err(error) => {
                        eprintln!("flow-nexus: failed to record returning source: {error}")
                    }
                }
            }
        }
    }
}

pub(crate) trait ReadsNativeStanding {
    fn read_native_standing(&self, node: &FlowNode) -> Option<SeatStanding>;
}
impl ReadsNativeStanding for RunningNexus {
    fn read_native_standing(&self, node: &FlowNode) -> Option<SeatStanding> {
        use SeatStanding::{Alive, Ended};
        match node.harness_kind {
            HarnessKind::Codex => {
                let role = self.store.role(&node.flow_id.0).ok()??;
                crate::codex::PlacesCodexThreads::flow_codex_adapter(
                    self,
                    &node.flow_id.0,
                    &role.model_name.0,
                )
                .ok()?
                .thread_standing(&node.session_id.0)
                .ok()
            }
            HarnessKind::Claude => match self
                .herdr
                .claude_sessions
                .session_is_live(&node.session_id.0)?
            {
                false => Some(Ended),
                true => self
                    .claude_transcript(node)?
                    .main_turn_activity(&node.session_id.0)
                    .map(Alive),
            },
        }
    }
}
