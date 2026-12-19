//! Flow is the only pane writer. Deliver types a typed Message into a
//! flow's pane; Command sends a harness command; Vet answers what Deliver
//! would refuse. Each write runs under the pane lease, from the first key to
//! the last, and a delivery's progress is kept in its lease row so a crash
//! mid-sequence settles `Uncertain` instead of being retried.
//!
//! Every tier requires the route to match Herdr's snapshot, the agent not to
//! be Blocked (typing into a permission dialog could answer it) and the
//! composer to be blank (a person's draft is never appended to). The screen
//! read is not atomic with the typing; that is stated, not solved.
//!
//! Deliver types what it is handed when it is handed it. When a Soft request
//! is handed over is the queue's: it waits for its recipient's idle event,
//! the seat's Stop or its thread's turn completed (`waking`), never for a
//! screen read here.
//!
//! A text typed into a resting seat is seen submitted by the seat's own
//! word (`submission`): Claude Code's UserPromptSubmit of its exact digest,
//! or a Codex turn started on its thread, waited for from a mark taken
//! before the first key. A working seat announces nothing until it takes
//! its input, and a take-back or a retract submits nothing; Herdr announces
//! no composer change, so those are read off the composer once, after one
//! bounded wait.

use crate::delivery::body::ShowsPaneText;
use crate::store::current_seat::RecordsCurrentSeats;
pub mod body;
pub mod lease;

use crate::RunningNexus;
use crate::codex::{CodexUserItemSubscription, SubscribesCodexUserItems, WaitsForCodexUserItem};
use crate::codex_authority::ReadsCodexAuthority;
use crate::compacting::WatchesCompactions;
use crate::generated::operation::{Operation, Record_Data};
use crate::herdr::pane::{Interruption, NamesKeys, PaneAgent, Placement, Submission, WritesPane};
use crate::performing::Performs;
use crate::store::context::JudgesCompaction;
use crate::store::delivery::{LeaseStep, PaneLease, RecordsDeliveries, SelectsHarnessProfile};
use crate::store::logical_delivery::RecordsLogicalDeliveries;
use crate::store::metaflow::{ReadsSuccession, Succession};
use crate::store::{ReadsFlowRoles, ReadsFlowRows};
use crate::submission::{SeatSubmission, WitnessesSubmissions};
use crate::waking::{HoldsWakingMetaflows, IdentifiesWakingLease, WakingLease};
use body::{RecognizesLetter, RendersPaneText, VetsBody};
use flow_native::DigestsPrompt;
use lease::LeasesPanes;
use meta_signal_flow::{
    CommandGrade, CommandOutcome, CommandRejection, CommandRequest, Content, Delivery,
    DeliveryGrade, DeliveryRejection, DeliveryRequest, HarnessCommandKind, HarnessProfile,
    InterruptWitness, Message, Output,
};
use signal_flow::{
    AgentState, FlowLifecycle, FlowNode, HarnessKind, HerdrRoute, HerdrRouteSelection,
};

/// Why a flow cannot be written to, before its pane is looked at.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TargetRefusal {
    UnknownFlow,
    FlowStopped,
    FlowRetired,
    FlowExited,
    RouteUnavailable,
    PersistenceRefused,
    /// The flow's Address receives as this later flow.
    Superseded(signal_flow::FlowId),
    /// The flow's launch holds its Address unconfirmed.
    Unconfirmed,
}

impl From<TargetRefusal> for DeliveryRejection {
    fn from(refusal: TargetRefusal) -> Self {
        match refusal {
            TargetRefusal::UnknownFlow => Self::UnknownFlow,
            TargetRefusal::FlowStopped => Self::FlowStopped,
            TargetRefusal::FlowRetired => Self::FlowRetired,
            TargetRefusal::FlowExited => Self::FlowExited,
            TargetRefusal::RouteUnavailable => Self::RouteUnavailable,
            TargetRefusal::PersistenceRefused => Self::PersistenceRefused,
            TargetRefusal::Superseded(by) => Self::Superseded(by),
            TargetRefusal::Unconfirmed => Self::Unconfirmed,
        }
    }
}

impl From<TargetRefusal> for CommandRejection {
    fn from(refusal: TargetRefusal) -> Self {
        match refusal {
            TargetRefusal::UnknownFlow => Self::UnknownFlow,
            TargetRefusal::FlowStopped => Self::FlowStopped,
            TargetRefusal::FlowRetired => Self::FlowRetired,
            TargetRefusal::FlowExited => Self::FlowExited,
            TargetRefusal::RouteUnavailable => Self::RouteUnavailable,
            // Nothing was typed; Command has no store to refuse.
            TargetRefusal::PersistenceRefused => Self::NotDelivered,
            TargetRefusal::Superseded(by) => Self::Superseded(by),
            TargetRefusal::Unconfirmed => Self::Unconfirmed,
        }
    }
}

/// The flow a write is addressed to, as Flow holds it, with the harness
/// profile it is typed with.
pub struct DeliveryTarget {
    pub node: FlowNode,
    pub route: HerdrRoute,
    pub profile: HarnessProfile,
    /// The only TypingIdempotencyKey allowed to write a Dry seat with no current-seat row.
    pub dry_typing_idempotency_key_option: Option<meta_signal_flow::TypingIdempotencyKey>,
}

/// A store failure under a delivery is answered PersistenceRefused, which
/// carries no cause: the failure itself is written to the journal.
trait JournalsStoreFailure {
    fn journaled(&self, step: &str);
}

impl JournalsStoreFailure for crate::store::StoreError {
    fn journaled(&self, step: &str) {
        eprintln!("flow-nexus: a delivery's {step} was refused by the store: {self}");
    }
}

/// Finds the live, routable flow a write is for.
pub trait FindsDeliveryTarget {
    fn delivery_target(
        &self,
        flow_id: &str,
        typing_idempotency_key: Option<&str>,
    ) -> Result<DeliveryTarget, TargetRefusal>;
}

impl FindsDeliveryTarget for RunningNexus {
    fn delivery_target(
        &self,
        flow_id: &str,
        typing_idempotency_key: Option<&str>,
    ) -> Result<DeliveryTarget, TargetRefusal> {
        let node = match self.store.flow_node(flow_id) {
            Ok(Some(node)) => node,
            Ok(None) => return Err(TargetRefusal::UnknownFlow),
            Err(error) => {
                error.journaled("reading its flow row");
                return Err(TargetRefusal::PersistenceRefused);
            }
        };
        use crate::generated::memory::SeatStanding;
        use crate::store::current_seat::SeatDecision;
        match self.store.seat_decision(flow_id) {
            Ok(SeatDecision::Observed(SeatStanding::Alive(_))) => {}
            Ok(SeatDecision::Observed(SeatStanding::Ended)) => {
                // Preserve the wire reason after (never instead of) the current decision.
                return Err(match node.flow_lifecycle {
                    FlowLifecycle::Stopped => TargetRefusal::FlowStopped,
                    FlowLifecycle::Retired => TargetRefusal::FlowRetired,
                    _ => TargetRefusal::FlowExited,
                });
            }
            Ok(SeatDecision::NoRecord)
                if typing_idempotency_key
                    .is_some_and(|key| matches!(self.store.dry_claims(flow_id, key), Ok(true))) => {
            }
            Ok(SeatDecision::NoRecord) => return Err(TargetRefusal::Unconfirmed),
            Err(error) => {
                error.journaled("reading its seat");
                return Err(TargetRefusal::PersistenceRefused);
            }
        }
        // Which flow an Address receives as is read from the record its
        // launch writes at confirmation, never from a pending reap or
        // handover.
        match self.store.succession(flow_id) {
            Ok(Succession::Receiving | Succession::Unseated) => {}
            Ok(Succession::Superseded { by, .. }) => return Err(TargetRefusal::Superseded(by)),
            Ok(Succession::Unconfirmed) => return Err(TargetRefusal::Unconfirmed),
            Err(error) => {
                error.journaled("reading its succession");
                return Err(TargetRefusal::PersistenceRefused);
            }
        }
        let profile = self
            .store
            .delivery_configuration()
            .map_err(|error| {
                error.journaled("reading the delivery configuration");
                TargetRefusal::PersistenceRefused
            })?
            .profile(&node.harness_kind);
        let HerdrRouteSelection::Available(route) = node.herdr_route_selection.clone() else {
            return Err(TargetRefusal::RouteUnavailable);
        };
        let dry_typing_idempotency_key_option = typing_idempotency_key
            .filter(|key| matches!(self.store.dry_claims(flow_id, key), Ok(true)))
            .map(|key| meta_signal_flow::TypingIdempotencyKey(key.to_owned()));
        Ok(DeliveryTarget {
            node,
            route,
            profile,
            dry_typing_idempotency_key_option,
        })
    }
}

/// What the pane shows before anything is typed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PaneRefusal {
    RouteUnavailable,
    RecipientBlocked,
    ComposerOccupied,
    NotDelivered,
}

impl From<PaneRefusal> for DeliveryRejection {
    fn from(refusal: PaneRefusal) -> Self {
        match refusal {
            PaneRefusal::RouteUnavailable => Self::RouteUnavailable,
            PaneRefusal::RecipientBlocked => Self::RecipientBlocked,
            PaneRefusal::ComposerOccupied => Self::ComposerOccupied,
            PaneRefusal::NotDelivered => Self::NotDelivered,
        }
    }
}

impl From<PaneRefusal> for CommandRejection {
    fn from(refusal: PaneRefusal) -> Self {
        match refusal {
            PaneRefusal::RouteUnavailable => Self::RouteUnavailable,
            PaneRefusal::RecipientBlocked => Self::RecipientBlocked,
            // Command has no word for a draft in the composer; nothing typed.
            PaneRefusal::ComposerOccupied | PaneRefusal::NotDelivered => Self::NotDelivered,
        }
    }
}

/// Reads the pane a leased write is about to type into.
pub trait ReadsLeasedPane {
    /// The agent's state when the pane may be written: bound, ready, not
    /// Blocked, and its composer blank. A pane Herdr shows gone records the
    /// flow Exited, where that observation is made.
    fn harness_input_state(&self, target: &DeliveryTarget) -> Result<AgentState, PaneRefusal>;
    fn writable_state(&self, target: &DeliveryTarget) -> Result<AgentState, PaneRefusal>;
}

impl ReadsLeasedPane for RunningNexus {
    fn harness_input_state(&self, target: &DeliveryTarget) -> Result<AgentState, PaneRefusal> {
        use crate::generated::memory::{SeatActivity, SeatStanding};
        use crate::store::current_seat::SeatDecision;
        match self.herdr.pane_agent(&target.node) {
            PaneAgent::Present {
                ready: true,
                agent_state: AgentState::Blocked,
            } => return Ok(AgentState::Blocked),
            PaneAgent::Present { ready: true, .. } => {}
            _ => return Err(PaneRefusal::RouteUnavailable),
        }
        match self.store.seat_decision(&target.node.flow_id.0) {
            Ok(SeatDecision::Observed(SeatStanding::Alive(SeatActivity::Working))) => {
                Ok(AgentState::Working)
            }
            Ok(SeatDecision::Observed(SeatStanding::Alive(SeatActivity::Resting))) => {
                Ok(AgentState::Idle)
            }
            Ok(SeatDecision::NoRecord) if target.dry_typing_idempotency_key_option.is_some() => {
                Ok(AgentState::Unknown)
            }
            _ => Err(PaneRefusal::RouteUnavailable),
        }
    }
    fn writable_state(&self, target: &DeliveryTarget) -> Result<AgentState, PaneRefusal> {
        let agent_state = self.harness_input_state(target)?;
        if agent_state == AgentState::Blocked {
            return Err(PaneRefusal::RecipientBlocked);
        }
        match self
            .herdr
            .composer_is_blank(&target.route, &target.node.harness_kind)
        {
            Some(true) => Ok(agent_state),
            Some(false) => Err(PaneRefusal::ComposerOccupied),
            None => Err(PaneRefusal::NotDelivered),
        }
    }
}

/// The privileged pane writes.
pub trait DeliversMessages {
    fn deliver(&self, request: DeliveryRequest) -> Output;
    fn deliver_while_waking(&self, request: DeliveryRequest, lease: &WakingLease) -> Output;
    fn vet(&self, request: &DeliveryRequest) -> Output;
    fn command(&self, request: CommandRequest) -> Output;
}

impl DeliversMessages for RunningNexus {
    fn deliver(&self, request: DeliveryRequest) -> Output {
        if let Some(answer) = self.recorded_delivery(&request.typing_idempotency_key.0) {
            return answer;
        }
        let lease = match crate::store::metaflow::SleepsMetaflows::metaflow_awake_as(
            &*self.store,
            &request.flow_id.0,
        ) {
            Ok(Some(metaflow)) => match self.waking.hold(&metaflow.address) {
                Some(lease) => Some(lease),
                None => return Output::DeliveryRejected(DeliveryRejection::RouteUnavailable),
            },
            Ok(None) => None,
            Err(error) => {
                error.journaled("reading its address");
                return Output::DeliveryRejected(DeliveryRejection::PersistenceRefused);
            }
        };
        self.deliver_inner(request, lease.as_ref())
    }

    fn deliver_while_waking(&self, request: DeliveryRequest, lease: &WakingLease) -> Output {
        self.deliver_inner(request, Some(lease))
    }

    fn vet(&self, request: &DeliveryRequest) -> Output {
        let target = match self
            .delivery_target(&request.flow_id.0, Some(&request.typing_idempotency_key.0))
        {
            Ok(target) => target,
            Err(refusal) => return Output::DeliveryRejected(refusal.into()),
        };
        match request.message.refusal(&target.profile) {
            Some(refusal) => Output::DeliveryRejected(DeliveryRejection::BodyRefused(refusal)),
            None => Output::Vetted,
        }
    }

    fn command(&self, request: CommandRequest) -> Output {
        let target = match self.delivery_target(&request.flow_id.0, None) {
            Ok(target) => target,
            Err(refusal) => return Output::CommandRejected(refusal.into()),
        };
        let Some(lease) = self.pane_leases.try_hold(&target.route) else {
            return Output::CommandRejected(CommandRejection::RouteUnavailable);
        };
        self.command_under_lease(request, target, lease)
    }
}

pub(crate) trait DeliversOwnerCommands {
    /// Waits on the named pane without owing the Nexus dispatch gate.
    fn owner_command(&self, request: CommandRequest) -> Output;
    fn command_under_lease(
        &self,
        request: CommandRequest,
        target: DeliveryTarget,
        lease: crate::delivery::lease::PaneLease<'_>,
    ) -> Output;
}

impl DeliversOwnerCommands for RunningNexus {
    fn owner_command(&self, request: CommandRequest) -> Output {
        let original = match self.delivery_target(&request.flow_id.0, None) {
            Ok(target) => target,
            Err(refusal) => return Output::CommandRejected(refusal.into()),
        };
        let lease = self.pane_leases.hold(&original.route);
        let target = match self.delivery_target(&request.flow_id.0, None) {
            Ok(target)
                if target.route == original.route
                    && target.node.session_id == original.node.session_id =>
            {
                target
            }
            Ok(_) => return Output::CommandRejected(CommandRejection::RouteUnavailable),
            Err(refusal) => return Output::CommandRejected(refusal.into()),
        };
        self.command_under_lease(request, target, lease)
    }

    fn command_under_lease(
        &self,
        request: CommandRequest,
        target: DeliveryTarget,
        _lease: crate::delivery::lease::PaneLease<'_>,
    ) -> Output {
        // Compaction is an emergency measure: below its model's refresh
        // threshold it is refused before anything reaches the pane.
        if request.harness_command_kind == HarnessCommandKind::Compact {
            match self.store.compaction_refusal(&target.node.flow_id.0) {
                Ok(None) => {}
                Ok(Some(refusal)) => {
                    return Output::CommandRejected(CommandRejection::CompactionRefused(refusal));
                }
                Err(_) => return Output::CommandRejected(CommandRejection::NotDelivered),
            }
        }
        let agent_state = match self.writable_state(&target) {
            Ok(agent_state) => agent_state,
            Err(refusal) => return Output::CommandRejected(refusal.into()),
        };
        let command_grade = match request.harness_command_kind {
            HarnessCommandKind::Interrupt => {
                // Nothing to interrupt: no key is sent, since Escape into a
                // resting Claude opens its rewind menu.
                if agent_state != AgentState::Working {
                    return Output::CommandRejected(CommandRejection::NotDelivered);
                }
                match self
                    .herdr
                    .interrupt(&target.route, &target.profile.interrupt_keys.texts())
                {
                    Interruption::Refused => {
                        return Output::CommandRejected(CommandRejection::NotDelivered);
                    }
                    Interruption::Observed => CommandGrade::Observed,
                    Interruption::Unobserved => CommandGrade::Transported,
                }
            }
            HarnessCommandKind::Compact => {
                // The compaction this asks for is not continuous work.
                self.compaction_requested(&target.node.flow_id.0);
                let observe = matches!(agent_state, AgentState::Idle | AgentState::Done);
                match self.herdr.place(&target.route, "/compact", observe) {
                    Placement::Refused => {
                        return Output::CommandRejected(CommandRejection::NotDelivered);
                    }
                    Placement::Uncertain => CommandGrade::Uncertain,
                    Placement::Placed { observed: true } => CommandGrade::Observed,
                    Placement::Placed { observed: false } => CommandGrade::Transported,
                }
            }
        };
        Output::Commanded(CommandOutcome {
            flow_id: target.node.flow_id,
            harness_command_kind: request.harness_command_kind,
            command_grade,
        })
    }
}

/// The answer already recorded for a typing key: the delivery an earlier
/// writer of that key settled, or a refusal when the record cannot be read;
/// None while no write of the key is recorded.
trait AnswersRecordedDelivery {
    fn recorded_delivery(&self, typing_idempotency_key: &str) -> Option<Output>;
}

impl AnswersRecordedDelivery for RunningNexus {
    fn recorded_delivery(&self, typing_idempotency_key: &str) -> Option<Output> {
        match self.store.delivery(typing_idempotency_key) {
            Ok(Some(delivery)) => Some(Output::MessageTyped(
                crate::message_projection::ProjectsDelivery::visible_delivery(&delivery),
            )),
            Ok(None) => None,
            Err(error) => {
                error.journaled("reading its delivery record");
                Some(Output::DeliveryRejected(
                    DeliveryRejection::PersistenceRefused,
                ))
            }
        }
    }
}

/// The one pane write every delivery goes through, under the pane's lease.
pub(crate) trait DeliversUnderLease {
    fn deliver_inner(&self, request: DeliveryRequest, lease: Option<&WakingLease>) -> Output;
}

impl DeliversUnderLease for RunningNexus {
    fn deliver_inner(&self, request: DeliveryRequest, lease: Option<&WakingLease>) -> Output {
        if let Some(answer) = self.recorded_delivery(&request.typing_idempotency_key.0) {
            return answer;
        }
        // A restart holds the flow: nothing is typed into a pane it is
        // closing or opening.
        match crate::store::harness_reset::RecordsHarnessResets::harness_reset_record(
            &*self.store,
            &request.flow_id.0,
        ) {
            Ok(None) => {}
            Ok(Some(_)) => return Output::DeliveryRejected(DeliveryRejection::RouteUnavailable),
            Err(error) => {
                error.journaled("reading its restart record");
                return Output::DeliveryRejected(DeliveryRejection::PersistenceRefused);
            }
        }
        let target = match self
            .delivery_target(&request.flow_id.0, Some(&request.typing_idempotency_key.0))
        {
            Ok(target) => target,
            Err(refusal) => return Output::DeliveryRejected(refusal.into()),
        };
        let metaflow = match crate::store::metaflow::SleepsMetaflows::metaflow_awake_as(
            &*self.store,
            &request.flow_id.0,
        ) {
            Ok(metaflow) => metaflow,
            Err(error) => {
                error.journaled("reading its address");
                return Output::DeliveryRejected(DeliveryRejection::PersistenceRefused);
            }
        };
        match (lease, metaflow) {
            (Some(_), None) => {
                // A binding disappearing after custody was acquired is a
                // failed revalidation, never an unbound delivery.
                return Output::DeliveryRejected(DeliveryRejection::RouteUnavailable);
            }
            (None, None) => {}
            (Some(lease), Some(metaflow)) => {
                if !lease.owned_by(&self.waking)
                    || lease.address() != &metaflow.address
                    || !matches!(metaflow.state, flow_ethos::State::Awake(ref id) if id == &request.flow_id)
                {
                    return Output::DeliveryRejected(DeliveryRejection::RouteUnavailable);
                }
            }
            (None, Some(_)) => {
                // A binding appearing after the unbound read is also a
                // failed revalidation: custody must precede the target.
                return Output::DeliveryRejected(DeliveryRejection::RouteUnavailable);
            }
        }
        if let Some(refusal) = request.message.refusal(&target.profile) {
            return Output::DeliveryRejected(DeliveryRejection::BodyRefused(refusal));
        }
        let _lease = self.pane_leases.hold(&target.route);
        // Another writer of the same key may have held the pane while this
        // one waited for it: what that writer recorded is the answer, and
        // the letter is never typed a second time.
        if let Some(answer) = self.recorded_delivery(&request.typing_idempotency_key.0) {
            return answer;
        }
        match LeasedDelivery::new(self, &request, &target).run() {
            Ok(delivery) => Output::MessageTyped(
                crate::message_projection::ProjectsDelivery::visible_delivery(&delivery),
            ),
            Err(rejection) => Output::DeliveryRejected(rejection),
        }
    }
}

/// What became of a placed letter in the composer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Submitted {
    /// The seat reported taking it on Herdr's own submit: Claude Code's
    /// UserPromptSubmit with its exact digest, or a Codex turn started.
    Witnessed,
    /// It left the composer on Herdr's own submit, and no word of the seat
    /// marks it: a seat that was working, or one whose word did not come.
    Cleared,
    /// It left only after Flow pressed the submit key once more.
    AfterPress,
    /// The composer could not be read after placing.
    Unreadable,
    /// It would not submit, and was taken back out of the composer.
    TakenBack,
    /// It would neither submit nor be taken back.
    Stuck,
}

/// The seat's word a writer waits for after typing: a submission of its
/// session after the mark taken before the keys, of the kind `wanted`
/// accepts.
struct AwaitedSubmission {
    mark: crate::submission::SubmissionMark,
    wanted: Box<dyn Fn(&SeatSubmission) -> bool>,
}

/// One delivery's key sequence, run while its pane lease is held.
struct LeasedDelivery<'run> {
    nexus: &'run RunningNexus,
    request: &'run DeliveryRequest,
    target: &'run DeliveryTarget,
}

trait RunsLeasedDelivery<'run> {
    fn new(
        nexus: &'run RunningNexus,
        request: &'run DeliveryRequest,
        target: &'run DeliveryTarget,
    ) -> Self;
    fn step(&self, lease_step: LeaseStep) -> Result<(), DeliveryRejection>;
    /// Nothing reached the pane's composer: the lease row goes, and nothing
    /// is kept, so the same TypingIdempotencyKey may be delivered again.
    fn refuse(&self, rejection: DeliveryRejection) -> Result<Delivery, DeliveryRejection>;
    fn settle(
        &self,
        interrupt_witness: InterruptWitness,
        delivery_grade: DeliveryGrade,
    ) -> Result<Delivery, DeliveryRejection>;
    /// The submission of the seat's own session a writer about to press
    /// keys waits for: a prompt of exactly `text`'s digest from a Claude
    /// seat, any when `text` is not known, or a turn started on a Codex
    /// seat's thread. None when the seat has no session to report under.
    fn awaited_submission(&self, text: Option<&str>) -> Option<AwaitedSubmission>;
    /// Whether the seat reported the submission `awaited` waits for within
    /// the pane writer's submission wait.
    fn seat_took(&self, awaited: Option<&AwaitedSubmission>) -> bool;
    /// Sees the placed text submitted: the seat's own word of it when the
    /// seat was resting (`awaited`), else the composer read once. When the
    /// text stays in the composer, the submit key is pressed once; when it
    /// stays after that too, the text is taken back, so the pane is never
    /// left holding a letter.
    fn submitted(&self, lines: usize, awaited: Option<&AwaitedSubmission>) -> Submitted;
    /// Empties the composer of a letter an interrupt put back into it; a
    /// text that is not a letter is a person's and is never touched.
    fn retracted_restored_letter(&self) -> bool;
    /// Submits again the prompt an interrupt put back into a composer that
    /// was blank when the interrupt was pressed: the prompt of the turn the
    /// interrupt cancelled, which its writer had already submitted. It is
    /// never deleted; the letter follows it.
    fn resubmitted_cancelled_prompt(&self) -> bool;
    /// Binds the native reader once, before pane placement. Configuration
    /// may change while a delivery is in flight; its receipt must still be
    /// read from the same endpoint and exact native thread it began with.
    fn codex_receipt_subscription(&self) -> Option<CodexUserItemSubscription>;
    fn run(&self) -> Result<Delivery, DeliveryRejection>;
}

impl<'run> RunsLeasedDelivery<'run> for LeasedDelivery<'run> {
    fn new(
        nexus: &'run RunningNexus,
        request: &'run DeliveryRequest,
        target: &'run DeliveryTarget,
    ) -> Self {
        Self {
            nexus,
            request,
            target,
        }
    }

    fn step(&self, lease_step: LeaseStep) -> Result<(), DeliveryRejection> {
        self.nexus
            .store
            .record_lease_step(PaneLease {
                typing_idempotency_key: self.request.typing_idempotency_key.clone(),
                flow_id: self.target.node.flow_id.clone(),
                herdr_pane_id: self.target.route.herdr_pane_id.clone(),
                lease_step,
            })
            .map_err(|error| {
                error.journaled("recording its lease step");
                DeliveryRejection::PersistenceRefused
            })
    }

    fn codex_receipt_subscription(&self) -> Option<CodexUserItemSubscription> {
        if self.target.node.harness_kind != HarnessKind::Codex
            || self.target.node.session_id.0.is_empty()
        {
            return None;
        }
        use crate::registering::{ObservesForeignRegistration, RegistrationPresence};
        if self
            .nexus
            .registration_presence(&self.target.node.flow_id)
            .ok()?
            != RegistrationPresence::Local
        {
            return None;
        }
        // A receipt subscribes by `thread/resume`, which this Nexus never
        // does to a thread it holds only by registration: that write settles
        // without a receipt, as a visitor's does.
        if !self.nexus.may_resume_codex(&self.target.node).ok()? {
            return None;
        }
        // The seat's own model and server, whatever its next thread is to
        // run on.
        let model = self
            .nexus
            .store
            .role(&self.target.node.flow_id.0)
            .ok()??
            .model_name;
        let adapter = crate::codex::PlacesCodexThreads::flow_codex_adapter(
            self.nexus,
            &self.target.node.flow_id.0,
            &model.0,
        )
        .ok()?;
        use crate::codex::ReadsCodexThreadConfiguration;
        let thread = &self.target.node.session_id.0;
        adapter
            .subscribe_user_items(thread, &self.nexus.store.configuration_of(thread))
            .ok()
    }

    fn refuse(&self, rejection: DeliveryRejection) -> Result<Delivery, DeliveryRejection> {
        let _ = self
            .nexus
            .store
            .release_lease(&self.request.typing_idempotency_key.0);
        Err(rejection)
    }

    fn settle(
        &self,
        interrupt_witness: InterruptWitness,
        delivery_grade: DeliveryGrade,
    ) -> Result<Delivery, DeliveryRejection> {
        let delivery = Delivery {
            typing_idempotency_key: self.request.typing_idempotency_key.clone(),
            flow_id: self.target.node.flow_id.clone(),
            interrupt_witness,
            delivery_grade,
        };
        // The text is typed: a store that refuses the outcome does not turn
        // it into a rejection, and the lease row left behind settles it
        // Uncertain on the next open.
        if let Err(error) = self.nexus.store.settle_delivery(delivery.clone()) {
            eprintln!("flow-nexus: a delivery was typed but not recorded: {error}");
        }
        Ok(delivery)
    }

    fn awaited_submission(&self, text: Option<&str>) -> Option<AwaitedSubmission> {
        let session = self.target.node.session_id.0.as_str();
        if session.is_empty() {
            return None;
        }
        let wanted: Box<dyn Fn(&SeatSubmission) -> bool> = match &self.target.node.harness_kind {
            HarnessKind::Claude => {
                let digest = text.map(|text| text.prompt_sha256());
                Box::new(
                    move |submission: &SeatSubmission| match (submission, &digest) {
                        (SeatSubmission::Prompt(reported), Some(digest)) => reported == digest,
                        (SeatSubmission::Prompt(_), None) => true,
                        (SeatSubmission::TurnStarted, _) => false,
                    },
                )
            }
            HarnessKind::Codex => {
                Box::new(|submission: &SeatSubmission| *submission == SeatSubmission::TurnStarted)
            }
        };
        Some(AwaitedSubmission {
            mark: self.nexus.seat_submissions.mark(session),
            wanted,
        })
    }

    fn seat_took(&self, awaited: Option<&AwaitedSubmission>) -> bool {
        let Some(awaited) = awaited else {
            return false;
        };
        self.nexus.seat_submissions.witnessed_by(
            &awaited.mark,
            &*awaited.wanted,
            std::time::Instant::now() + self.nexus.herdr.submission_wait(),
        )
    }

    fn submitted(&self, lines: usize, awaited: Option<&AwaitedSubmission>) -> Submitted {
        let herdr = &self.nexus.herdr;
        let route = &self.target.route;
        let harness_kind = &self.target.node.harness_kind;
        // The seat's word, else the composer: read at once after a word
        // that did not come in its wait, or once after a render wait when
        // no word was awaited.
        let composer = |awaited: Option<&AwaitedSubmission>| match awaited {
            Some(_) => herdr.composer_now(route, harness_kind),
            None => herdr.composer_after_keys(route, harness_kind),
        };
        if self.seat_took(awaited) {
            return Submitted::Witnessed;
        }
        match composer(awaited) {
            Submission::Seen => return Submitted::Cleared,
            Submission::Unreadable => return Submitted::Unreadable,
            Submission::Unseen => {}
        }
        if herdr.submit(route, harness_kind) {
            let _ = self.step(LeaseStep::Submitted);
            if self.seat_took(awaited) {
                return Submitted::AfterPress;
            }
            match composer(awaited) {
                Submission::Seen => return Submitted::AfterPress,
                Submission::Unreadable => return Submitted::Unreadable,
                Submission::Unseen => {}
            }
        }
        // A take-back submits nothing, and nothing marks it but the
        // composer emptying.
        if herdr.take_back(route, harness_kind, lines)
            && herdr.composer_after_keys(route, harness_kind) == Submission::Seen
        {
            return Submitted::TakenBack;
        }
        Submitted::Stuck
    }

    fn retracted_restored_letter(&self) -> bool {
        // A Waking is rendered as bare user content. It has no stable text
        // marker, so matching it could retract an identical human draft.
        if matches!(&self.request.message.letter().content, Content::Waking(_)) {
            return false;
        }
        let herdr = &self.nexus.herdr;
        let route = &self.target.route;
        let harness_kind = &self.target.node.harness_kind;
        // A retract submits nothing: the composer emptying is all that
        // shows it.
        herdr
            .composer_text(route, harness_kind)
            .is_some_and(|text| text.opens_a_letter())
            && herdr.retract(route, harness_kind)
            && herdr.composer_after_keys(route, harness_kind) == Submission::Seen
    }

    fn resubmitted_cancelled_prompt(&self) -> bool {
        let herdr = &self.nexus.herdr;
        let route = &self.target.route;
        let harness_kind = &self.target.node.harness_kind;
        // The cancelled prompt's text is not known here: any submission of
        // the seat's session after the press is its word.
        let awaited = self.awaited_submission(None);
        herdr.submit(route, harness_kind)
            && (self.seat_took(awaited.as_ref())
                || herdr.composer_now(route, harness_kind) == Submission::Seen)
    }

    fn run(&self) -> Result<Delivery, DeliveryRejection> {
        if let Some(dry_id) = &self.target.dry_typing_idempotency_key_option
            && dry_id != &self.request.typing_idempotency_key
        {
            return Err(DeliveryRejection::NotDelivered);
        }
        let hard = matches!(self.request.message, Message::HardAbrupt(_));
        // A hard delivery reads the composer before it presses any key. A
        // text there that is not Flow's own letter refuses it untouched: an
        // interrupt would cancel the recipient's turn and still leave the
        // letter nowhere to go, so every later hard letter would cancel the
        // next turn too. A blank composer, or one holding Flow's letter, is
        // interrupted; what the interrupt puts back is settled below.
        let mut composer_was_blank = false;
        let mut agent_state = if hard {
            let agent_state = self.nexus.harness_input_state(self.target)?;
            match self
                .nexus
                .herdr
                .composer_text(&self.target.route, &self.target.node.harness_kind)
            {
                Some(text) if text.is_empty() => composer_was_blank = true,
                Some(text) if text.opens_a_letter() => {}
                Some(_) => return Err(DeliveryRejection::ComposerOccupied),
                None => return Err(DeliveryRejection::NotDelivered),
            }
            agent_state
        } else {
            self.nexus.writable_state(self.target)?
        };
        let acquired = PaneLease {
            typing_idempotency_key: self.request.typing_idempotency_key.clone(),
            flow_id: self.target.node.flow_id.clone(),
            herdr_pane_id: self.target.route.herdr_pane_id.clone(),
            lease_step: LeaseStep::Acquired,
        };
        if self.target.dry_typing_idempotency_key_option.is_some() {
            match self
                .nexus
                .store
                .acquire_dry_lease(acquired, &self.target.route)
            {
                Ok(true) => {}
                Ok(false) => return Err(DeliveryRejection::RouteUnavailable),
                Err(error) => {
                    error.journaled("acquiring its dry lease");
                    return Err(DeliveryRejection::PersistenceRefused);
                }
            }
        } else {
            self.nexus
                .store
                .record_lease_step(acquired)
                .map_err(|error| {
                    error.journaled("recording its lease");
                    DeliveryRejection::PersistenceRefused
                })?;
        }
        let mut interrupt_witness = InterruptWitness::NotRequested;
        if hard && agent_state == AgentState::Working {
            let interruption = self.nexus.herdr.interrupt(
                &self.target.route,
                &self.target.profile.interrupt_keys.texts(),
            );
            if interruption == Interruption::Refused {
                eprintln!(
                    "flow-nexus: Herdr emission pane={} operation=interrupt result=refused",
                    self.target.route.herdr_pane_id.0
                );
                return self.refuse(DeliveryRejection::NotDelivered);
            }
            if self.step(LeaseStep::Interrupted).is_err() {
                return self.refuse(DeliveryRejection::PersistenceRefused);
            }
            interrupt_witness = if interruption == Interruption::Observed {
                InterruptWitness::Observed
            } else {
                InterruptWitness::Unobserved
            };
            // The interrupt may have raised a dialog or put a queued prompt
            // back into the composer: the pane is read again. A letter it
            // put back is Flow's own and is taken out; left there, it
            // refused this letter and every later one to the pane. Any
            // other text it put back into a blank composer is the prompt of
            // the turn it cancelled: that prompt is submitted again, never
            // left behind to hold the pane and never deleted.
            agent_state = match self.nexus.writable_state(self.target) {
                Ok(agent_state) => agent_state,
                Err(PaneRefusal::ComposerOccupied)
                    if self.retracted_restored_letter()
                        || (composer_was_blank && self.resubmitted_cancelled_prompt()) =>
                {
                    match self.nexus.writable_state(self.target) {
                        Ok(agent_state) => agent_state,
                        Err(refusal) => return self.refuse(refusal.into()),
                    }
                }
                Err(refusal) => return self.refuse(refusal.into()),
            };
        } else if hard {
            // The lease row is written: a refusal here gives it back, as
            // every other refusal after it does, so nothing records a write
            // that never began.
            agent_state = match self.nexus.writable_state(self.target) {
                Ok(agent_state) => agent_state,
                Err(refusal) => return self.refuse(refusal.into()),
            };
        }
        let observe = matches!(agent_state, AgentState::Idle | AgentState::Done);
        let text = self.request.message.pane_text();
        // Subscribe to this exact working Codex thread before the one Herdr
        // placement.  The resume answer is the native cut: a matching item
        // notification after it is fresh without any polling or retry.
        let codex_receipt = (self.target.node.harness_kind == HarnessKind::Codex
            && agent_state == AgentState::Working
            && !hard)
            .then(|| self.codex_receipt_subscription())
            .flatten();
        // A resting seat reports taking the text; a working one announces
        // nothing until it takes its input, so only its composer shows the
        // submission. The mark is taken before any key.
        let awaited = observe
            .then(|| self.awaited_submission(Some(text.as_str())))
            .flatten();
        // Whether Herdr saw the recipient react; None when what followed
        // the text is not known.
        let reacted = match self
            .nexus
            .herdr
            .place(&self.target.route, text.as_str(), observe)
        {
            Placement::Refused => return self.refuse(DeliveryRejection::NotDelivered),
            Placement::Uncertain => None,
            Placement::Placed { observed } => Some(observed),
        };
        let _ = self.step(LeaseStep::Placed);

        // A working Codex steer does not create a new turn and therefore
        // cannot be witnessed by the ordinary turn-start hook.  Its
        // subscribed `userMessage` notification is the native receipt.  An
        // absent or unreadable receipt remains Uncertain. The PaneLease
        // serializes Flow's placements; Codex does not expose the TUI's
        // generated client-message id before placement, so another actor
        // typing byte-identical text after the cut is outside this receipt's
        // distinguishable scope.
        if let Some(subscription) = codex_receipt {
            let receipt = subscription.wait_for(text.as_str()).unwrap_or(false);
            return self.settle(
                interrupt_witness,
                if receipt {
                    DeliveryGrade::Presented
                } else {
                    DeliveryGrade::Uncertain
                },
            );
        }

        if hard {
            let _ = self
                .nexus
                .herdr
                .press(&self.target.route, &self.target.profile.submit_keys.texts());
            let _ = self.step(LeaseStep::Submitted);
        }
        // Whatever Herdr answered, the letter must not be left typed and
        // unsubmitted: a composer holding it refuses every later letter.
        let submitted = self.submitted(text.as_str().lines().count(), awaited.as_ref());
        let observed = match (reacted, submitted) {
            (_, Submitted::TakenBack) => {
                return self.refuse(DeliveryRejection::ComposerOccupied);
            }
            (_, Submitted::Stuck)
            | (None, Submitted::Witnessed | Submitted::Cleared | Submitted::Unreadable) => {
                return self.settle(interrupt_witness, DeliveryGrade::Uncertain);
            }
            (Some(observed), Submitted::Witnessed) => observed,
            // The text left the composer with no word of the seat, Flow's
            // own press submitted it, or the composer could not be read:
            // Herdr took the text, and the seat taking it is not witnessed.
            (_, Submitted::Cleared | Submitted::AfterPress | Submitted::Unreadable) => false,
        };
        if !observed {
            return self.settle(interrupt_witness, DeliveryGrade::Transported);
        }
        // Presented is two observations: Herdr waited for the recipient's
        // reaction and answered `agent_prompted` for the exact pane and
        // terminal this route names, and the seat itself reported taking
        // the letter (its UserPromptSubmit of the letter's exact digest, or
        // a turn started on its thread). Herdr's answer alone is not a
        // submission: it matches a working or blocked state after the text
        // (any lifecycle change in Herdr 0.8.2), and
        // in the e167d8 sandbox (fms-9a3e2b) it answered for a letter
        // Claude Code left typed and unsubmitted. The agent's *name* is never re-read: it is a label
        // an imported pane may not carry at all.
        //
        // A Pending flow seen reacting to a real Deliver is witnessed live.
        if self.target.node.flow_lifecycle == FlowLifecycle::Pending {
            let _ = self.nexus.perform(Operation::Record(Record_Data::Active(
                self.target.node.flow_id.clone(),
            )));
        }
        self.settle(interrupt_witness, DeliveryGrade::Presented)
    }
}
