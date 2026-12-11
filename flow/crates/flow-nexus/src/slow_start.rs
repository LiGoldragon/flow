//! A Codex launch waits for its first prompt's receipt only as long as its
//! configured wait; a first answer slower than that leaves the launch
//! pending, its flow unconfirmed and its seat unreachable. The end of a turn
//! of its thread is the event that can bring the receipt: the receipt is read
//! again then, and the launch is confirmed and settled as its own wait would
//! have done. No clock and no longer wait.
//!
//! The turn end is noted at the event, whatever the launch's phase, and
//! taken up at once. A note the launch's owner keeps from it, its own call
//! or another effect on the faculty, stays, and is taken up when that owner
//! gives it back: by the launch call itself once its exact lease has
//! dropped, which reads the thread's ledger as well, and by the sweep after
//! any reply.

use crate::assignment_authority::OrdersAssignmentEffects;
use crate::codex_turns::TracksCodexTurns;
use crate::generated::memory::SeatStanding;
use crate::generated::operation::{Operation, Outcome, Record_Data};
use crate::generated::overriding::{
    AdmitsPermaflowControl, HeedsOverrides, SerializesPermaflowEffects, Subject,
};
use crate::generated::starter::StartupProgress;
use crate::herdr::launch::ObservesNativeTargetReceipt;
use crate::launching::{LaunchesFlows, ResumesReplacement};
use crate::performing::Performs;
use crate::send_tool::KeepsLaunchEffects;
use crate::store::current_seat::{RecordsCurrentSeats, SeatDecision};
use crate::store::{ReadsFlowRows, ReadsLaunchAttempt};
use crate::waking::{HoldsWakingMetaflows, NotesStopsAtConfirmation, SleepsAndWakesSeats};
use crate::{HoldsStopRequest, RunningNexus};
use signal_flow::{Faculty, FlowLifecycle, HarnessKind, LaunchAttempt, LaunchAttemptPhase, Output};

/// A launch whose receipt outlasted its wait, confirmed at its thread's turn end.
pub(crate) trait ConfirmsAtTurnEnd {
    /// Off the dispatch gate, at the end of a turn of the Pending Codex
    /// flow `flow_id`'s thread: notes it, whatever its launch's phase, and
    /// takes the note up at once.
    fn turn_end_of_pending(&self, flow_id: &str);
    /// Off the dispatch gate: every noted turn end, taken up oldest first.
    fn confirm_owed_receipts(&self);
    /// On the launch path, once the launch call has dropped its exact
    /// lease: a response that leaves a Codex launch pending, for a flow a
    /// turn end was noted for or whose thread's ledger holds one, reads the
    /// receipt once. A receipt that is
    /// there is recorded and the launch confirmed, and the confirmation is
    /// the answer, which the caller settles as it settles its own wait's.
    fn hand_off_turn_end(&self, response: Output) -> Output;
}

/// What reading a lapsed launch's receipt again came to.
enum Reading {
    /// The receipt was recorded and the launch confirmed: the confirmation,
    /// settled when the reading settles, else as `confirmed` answered it.
    Confirmed(Box<Output>),
    /// Another call holds the launch's exact lease: the note stays.
    Owned,
    /// Nothing to confirm, or not now: the note is dropped.
    Nothing,
}

/// Who settles a confirmation the reading makes.
#[derive(Clone, Copy)]
enum Settling {
    /// The reading, under the gate it confirmed under.
    Here,
    /// The launch call it was handed to.
    ByCaller,
}

trait ReadsReceiptAgain {
    /// Takes up one noted turn end under the faculty's admission, as a
    /// Start takes it; settles what it confirms, drains the faculty's
    /// queue, and settles this flow's own Stop.
    fn take_up(&self, flow_id: &str);
    /// Under the exact lease of the flow's launch: reads its receipt once,
    /// then, under the dispatch gate, validates everything again and
    /// records and confirms.
    fn read_receipt(&self, flow_id: &str, settling: Settling) -> Reading;
    /// The faculty of the Pending Codex flow's launch, whatever its phase.
    fn pending_faculty(&self, flow_id: &str) -> Option<Faculty>;
    /// The launch of the Pending Codex flow `flow_id`, on the thread it is
    /// bound to, that has submitted its prompt and has no outcome and no
    /// revocation, its thread not ended.
    fn lapsed_launch(&self, flow_id: &str) -> Option<LaunchAttempt>;
}

impl ConfirmsAtTurnEnd for RunningNexus {
    fn turn_end_of_pending(&self, flow_id: &str) {
        self.receipts_owed.note(flow_id);
        if self.receipts_owed.take_for(flow_id) {
            self.take_up(flow_id);
        }
    }

    fn confirm_owed_receipts(&self) {
        for flow_id in self.receipts_owed.take() {
            self.take_up(&flow_id.0);
        }
    }

    fn hand_off_turn_end(&self, response: Output) -> Output {
        let Output::LaunchPending(attempt) = &response else {
            return response;
        };
        let Some(intent) = &attempt.prompt_delivery_intent_option else {
            return response;
        };
        if intent.harness_kind != HarnessKind::Codex {
            return response;
        }
        // The note, or the thread's own ledger, which keeps every turn end
        // whoever applied it: a note given back while this call held the
        // launch is not needed here.
        let flow_id = intent.flow_id.0.clone();
        let noted = self.receipts_owed.take_for(&flow_id);
        if !noted && !self.codex_turns.saw_turn_end(&intent.native_session_id.0) {
            return response;
        }
        match self.read_receipt(&flow_id, Settling::ByCaller) {
            Reading::Confirmed(answer) => {
                eprintln!(
                    "flow-nexus: launch {request} of flow {flow_id} confirmed by a turn end its own call saw: {answer:?}",
                    request = attempt.launch_request_id.0
                );
                *answer
            }
            Reading::Owned => {
                if noted {
                    self.receipts_owed.note(&flow_id);
                }
                response
            }
            Reading::Nothing => response,
        }
    }
}

impl ReadsReceiptAgain for RunningNexus {
    fn take_up(&self, flow_id: &str) {
        let Some(faculty) = self.pending_faculty(flow_id) else {
            return;
        };
        let Ok(_control) = self.ordinary_control(Subject::Permaflow(faculty.clone())) else {
            return;
        };
        // The faculty's admission, as a Start takes it: none while another
        // effect or wake holds the faculty, which gives the note back.
        let admission = {
            let _turn = self
                .dispatch_gate
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            let Some(admission) = self.waking.hold(&faculty) else {
                self.receipts_owed.note(flow_id);
                return;
            };
            admission
        };
        let answer = match self.read_receipt(flow_id, Settling::Here) {
            Reading::Confirmed(answer) => *answer,
            Reading::Owned => {
                self.receipts_owed.note(flow_id);
                return;
            }
            Reading::Nothing => return,
        };
        drop(admission);
        eprintln!(
            "flow-nexus: the launch of flow {flow_id} confirmed at a turn end of its thread: {answer:?}"
        );
        // A confirmed fresh launch, or a successor whose predecessor's reap
        // is owed, drains its faculty's queue, as a Refresh at rest does.
        if matches!(answer, Output::Started(_) | Output::ReapPending(_)) {
            self.wake_due(faculty);
        }
        // This flow's Stop alone; any other noted flow is the sweep's.
        if self.stopped_at_confirmation.take_for(flow_id) {
            self.settle_stopped(flow_id);
        }
    }

    fn read_receipt(&self, flow_id: &str, settling: Settling) -> Reading {
        let Some(attempt) = self.lapsed_launch(flow_id) else {
            return Reading::Nothing;
        };
        let request = attempt.launch_request_id.0.clone();
        let faculty = attempt.launch_profile.faculty.clone();
        let _authority = self.store.effect_epochs.enter(&faculty);
        let _effect = self.waking.effect(faculty.clone());
        let stopped =
            || self.stopping.requested() || self.held() || self.permaflow_held(faculty.clone());
        if stopped() {
            return Reading::Nothing;
        }
        let Some(_launch) = self.launch_calls.try_effect(&request) else {
            return Reading::Owned;
        };
        // Read again under the lease: the launch may have settled since.
        let Some(attempt) = self.lapsed_launch(flow_id) else {
            return Reading::Nothing;
        };
        let Some(prompt) = &attempt.prompt_delivery_intent_option else {
            return Reading::Nothing;
        };
        #[cfg(test)]
        {
            use crate::test_faults::{PausesReceiptObservation, ReceiptObservationPoint};
            self.store
                .faults
                .await_receipt_observation(ReceiptObservationPoint::DuringRead);
        }
        let receipt = match self.herdr.observe_native_target_receipt(prompt) {
            Ok(StartupProgress::Received(receipt)) => receipt,
            Ok(_) => return Reading::Nothing,
            Err(error) => {
                eprintln!(
                    "flow-nexus: launch {request} of flow {flow_id}: its receipt unreadable at a turn end: {error}"
                );
                return Reading::Nothing;
            }
        };
        // The read took time: a stop asked for, a hold, the thread closed,
        // or the launch settled or moved on since admits no write.
        let turn = self
            .dispatch_gate
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        if stopped() || self.lapsed_launch(flow_id).as_ref() != Some(&attempt) {
            return Reading::Nothing;
        }
        if self.perform(Operation::Record(Record_Data::Delivered(
            signal_flow::PromptDeliveryResult::Observed(receipt),
        ))) != Outcome::Recorded
        {
            eprintln!(
                "flow-nexus: launch {request} of flow {flow_id}: its receipt read at a turn end was not recorded"
            );
            return Reading::Nothing;
        }
        let confirmed = self.confirmed(flow_id);
        Reading::Confirmed(Box::new(match settling {
            Settling::Here => self.settle_guarded(&request, confirmed, &turn),
            Settling::ByCaller => confirmed,
        }))
    }

    fn pending_faculty(&self, flow_id: &str) -> Option<Faculty> {
        let node = self.store.flow_node(flow_id).ok()??;
        if node.harness_kind != HarnessKind::Codex || node.flow_lifecycle != FlowLifecycle::Pending
        {
            return None;
        }
        let request = self.store.launch_requests_bound_to(flow_id).ok()?.pop()?;
        Some(
            self.store
                .launch_attempt(&request)
                .ok()??
                .launch_profile
                .faculty,
        )
    }

    fn lapsed_launch(&self, flow_id: &str) -> Option<LaunchAttempt> {
        let node = self.store.flow_node(flow_id).ok()??;
        let thread = &node.session_id.0;
        if node.harness_kind != HarnessKind::Codex
            || node.flow_lifecycle != FlowLifecycle::Pending
            || thread.is_empty()
        {
            return None;
        }
        // A thread that closed ends its seat; nothing it saw before or
        // after confirms the launch.
        if !matches!(
            self.store.seat_decision(flow_id),
            Ok(SeatDecision::NoRecord | SeatDecision::Observed(SeatStanding::Alive(_)))
        ) {
            return None;
        }
        let request = self.store.launch_requests_bound_to(flow_id).ok()?.pop()?;
        let attempt = self.store.launch_attempt(&request).ok()??;
        let bound = attempt
            .native_launch_binding_option
            .as_ref()
            .is_some_and(|binding| {
                binding.flow_id.0 == flow_id
                    && binding.native_session_id.0 == *thread
                    && binding.harness_kind == HarnessKind::Codex
            });
        let prompted = attempt
            .prompt_delivery_intent_option
            .as_ref()
            .is_some_and(|intent| {
                intent.flow_id.0 == flow_id
                    && intent.native_session_id.0 == *thread
                    && intent.launch_request_id.0 == request
                    && intent.harness_kind == HarnessKind::Codex
            });
        (bound
            && prompted
            && matches!(
                attempt.launch_attempt_phase,
                LaunchAttemptPhase::PromptIntentRecorded | LaunchAttemptPhase::PromptAmbiguous
            )
            && matches!(self.store.launch_attempt_unsettled(&attempt), Ok(true)))
        .then_some(attempt)
    }
}
