//! Delivery and replacement of running seats.
//!
//! An faculty with no running seat is down. Queue processing and recovery
//! never start a seat there; a fresh start requires an explicit Start.
//! Already admitted work is drained only onto a running seat. A resting
//! Maintained seat continues to run; its replacement is confirmed before
//! its predecessor is reaped. A OneShot seat closes when its work is done
//! and neither a threshold nor a stale replacement starts another.
//!
//! Native rest and background-work evidence control when delivery and
//! closure are safe. A durable launch, replacement or restart can reconcile
//! its own effects after interruption; this is not permission to create a
//! new seat from a queued request or an ended predecessor.

use crate::RunningNexus;
use crate::assignment_authority::{
    EffectAuthority, OrdersAssignmentEffects, StewardsFacultyAuthority,
};
use crate::claude::{LocatesClaudeTranscript, ReadsClaudeTurns};
use crate::composition::{FreshSeat, JoinsPurpose};
use crate::delivery::DeliversMessages;
use crate::delivery::lease::LeasesPanes;
use crate::generated::memory::RefreshCaller;
use crate::generated::operation::{
    Failed_Data, Operation, Outcome, Record_Data, Record_Data_Asleep_Data,
};
use crate::generated::overriding::HeedsOverrides;
use crate::generated::starter::ProfilesFreshSeat;
use crate::herdr::pane::PaneAgent;
use crate::herdr::{LocatesNativeTranscripts, ReadsHerdrPanes};
use crate::launching::LaunchesFlows;
use crate::performing::Performs;
use crate::request_waking::WakesSleepingPermaflow;
use crate::restarting::ReadsRestartCustody;
use crate::send_tool::{KeepsLaunchEffects, ServesLaunchCalls};
use crate::store::NamesConfiguredModel;
use crate::store::context::JudgesThreshold;
use crate::store::current_seat::RecordsCurrentSeats;
use crate::store::delivery_record_key::KeysDeliveryRecord;
use crate::store::effort_configuration::ReadsEffort;
use crate::store::events::RecordedHarnessEvent;
use crate::store::events::RecordsHarnessEvents;
use crate::store::events::{IdentifiesNativeStop, RecordedStop};
use crate::store::faculty_hold::HoldsLaunchFaculty;
use crate::store::force_assign::PlacesForcedSeats;
use crate::store::fresh_launch::{ChecksUnissuedLaunch, TracksFreshLaunches};
use crate::store::handover::HoldsHandovers;
use crate::store::launch_reservation_owner::TracksLaunchClaims;
use crate::store::logical_delivery::{
    HoldsAdmissionAnswers, RecordsLogicalDeliveries, RecordsQueueWrites, SimplifiedReplyBinding,
    SimplifiedReplyStanding,
};
use crate::store::metaflow::{PreparesDeclaredMetaflow, SleepsMetaflows};
use crate::store::metaflow_declaration::ReadsMetaflowDeclarations;
use crate::store::ordered_replacement::{
    NamesOrderedLaunch, OrderedLaunch, OrderedReplacement, OrdersReplacements, ReplacementOrder,
    ShowsWaitingAttempt,
};
use crate::store::pending_reap::RecordsPendingReaps;
use crate::store::queue_delivery::{AccountsQueueDelivery, RequestState};
use crate::store::successor::{OwesSuccessors, ReadsContinuity, SuccessionCause, SuccessorIntent};
use crate::store::{ManagesMetaflowState, ReadsFlowRows, ReadsLaunchAttempt};
use flow_ethos::Metaflow;
use meta_signal_flow::Continuity;
use signal_flow::{
    DeliveryId, Faculty, FlowId, FlowNode, HarnessKind, HerdrRouteSelection, LaunchProfile,
    NativePrompt, Origin, Output, QueueEntry,
};
use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Condvar, Mutex};

/// A request's priority, read for its hand-over.
pub trait ReadsPriority {
    /// Whether it is HardAbrupt or MiddleAbrupt.
    fn abrupt(&self) -> bool;
}

impl ReadsPriority for signal_flow::Message {
    fn abrupt(&self) -> bool {
        !matches!(self, signal_flow::Message::Soft(_))
    }
}

impl ReadsPriority for signal_flow::SendableMessage {
    fn abrupt(&self) -> bool {
        !matches!(self, signal_flow::SendableMessage::Soft(_))
    }
}

impl ReadsPriority for QueueEntry {
    fn abrupt(&self) -> bool {
        self.message.abrupt()
    }
}

/// When queued work is handed to an Awake seat. HardAbrupt and MiddleAbrupt
/// are handed over when they arrive, a Notice among them. Soft work waits
/// for the seat's idle event, its Stop or its thread's turn completed, and
/// only a waking request starts the seat's next turn: an Order, Question,
/// Task, Living, Result or Done, or a Reminder marked Wake
/// ([`crate::request_waking`]). A queue of Soft Notices alone is not handed
/// over; they ride with the next hand-over, which carries the whole queue,
/// oldest first. A seat whose last turn event already is its rest has had
/// that event, and is handed a waking Soft request when it arrives.
pub trait HoldsSoftForIdle {
    /// Whether the seat's last turn event is its rest: its last transition
    /// leads to Resting, an Idle its harness reported or an owner's
    /// SetState among them.
    fn rests_now(&self, flow_id: &str) -> bool;
    /// Whether `requests` start a turn of a resting seat: one of them is
    /// abrupt or wakes.
    fn due_at_rest<Queued: ReadsPriority + WakesSleepingPermaflow>(
        &self,
        requests: &[Queued],
    ) -> bool {
        requests
            .iter()
            .any(|request| request.abrupt() || request.wakes_sleeping_permaflow())
    }
    fn waits_for_first_input(&self, flow_id: &str) -> bool;
    /// Whether `requests` are handed now to the seat Awake as `flow_id`:
    /// one of them is abrupt, or they are due at rest and the seat rests.
    fn due_now<Queued: ReadsPriority + WakesSleepingPermaflow>(
        &self,
        requests: &[Queued],
        flow_id: &str,
    ) -> bool;
}

impl HoldsSoftForIdle for RunningNexus {
    fn waits_for_first_input(&self, flow_id: &str) -> bool {
        use crate::store::current_seat::SeatDecision;
        matches!(self.store.dry_available(flow_id), Ok(true))
            && matches!(
                self.store.seat_decision(flow_id),
                Ok(SeatDecision::NoRecord)
            )
    }
    fn due_now<Queued: ReadsPriority + WakesSleepingPermaflow>(
        &self,
        requests: &[Queued],
        flow_id: &str,
    ) -> bool {
        use crate::generated::transitions::{AskedFlow, RecordsTransitions};
        if self.waits_for_first_input(flow_id) {
            return self.due_at_rest(requests);
        }
        match self.store.state_of(AskedFlow(FlowId(flow_id.to_owned()))) {
            Ok(Some(meta_signal_flow::State::Acting)) => requests.iter().any(ReadsPriority::abrupt),
            Ok(Some(meta_signal_flow::State::Resting)) => {
                requests.iter().any(ReadsPriority::abrupt) || self.due_at_rest(requests)
            }
            _ => false,
        }
    }
    // Only the authoritative current row establishes a rest.
    fn rests_now(&self, flow_id: &str) -> bool {
        use crate::generated::transitions::{AskedFlow, RecordsTransitions};
        matches!(
            self.store.state_of(AskedFlow(FlowId(flow_id.to_owned()))),
            Ok(Some(meta_signal_flow::State::Resting))
        )
    }
}

/// The metaflows under an exclusive seat effect. Held for the whole effect and its
/// drain; released under the dispatch gate once the queue is seen empty.
#[derive(Clone, Debug, Default)]
pub struct WakingMetaflows {
    waking: Arc<Mutex<HashMap<Faculty, Arc<WakeOwner>>>>,
    effects: Arc<Mutex<HashMap<Faculty, usize>>>,
    released: Arc<Condvar>,
    manual_control: Arc<Mutex<()>>,
}

#[derive(Debug)]
struct WakeOwner {
    authority: Option<EffectAuthority>,
}

trait ShowsWakeRevocation {
    fn revoked(&self) -> bool;
}

impl ShowsWakeRevocation for WakeOwner {
    fn revoked(&self) -> bool {
        self.authority
            .as_ref()
            .is_some_and(EffectAuthority::is_revoked)
    }
}

/// The exclusive hold of one running-seat effect.
pub struct WakingLease {
    held: WakingMetaflows,
    wake_owner: Option<Arc<WakeOwner>>,
    faculty: Faculty,
    /// The priority a Push delivers the queue at, in place of the
    /// priority its own requests carry.
    pushed: Option<signal_flow::Priority>,
}

/// A hold whose drain a Push sets the priority of.
pub(crate) trait PushesAtPriority: Sized {
    /// This hold, delivering at `priority`.
    fn pushed_at(self, priority: signal_flow::Priority) -> Self;
    /// The priority a Push set, if one did.
    fn pushed(&self) -> Option<&signal_flow::Priority>;
}

impl PushesAtPriority for WakingLease {
    fn pushed_at(mut self, priority: signal_flow::Priority) -> Self {
        self.pushed = Some(priority);
        self
    }

    fn pushed(&self) -> Option<&signal_flow::Priority> {
        self.pushed.as_ref()
    }
}

pub(crate) trait IdentifiesWakingLease {
    fn faculty(&self) -> &Faculty;
    fn owned_by(&self, holder: &WakingMetaflows) -> bool;
}

impl IdentifiesWakingLease for WakingLease {
    fn faculty(&self) -> &Faculty {
        &self.faculty
    }

    fn owned_by(&self, holder: &WakingMetaflows) -> bool {
        Arc::ptr_eq(&self.held.effects, &holder.effects)
    }
}

pub trait HoldsWakingMetaflows {
    /// Holds the metaflow for one effect; None when an effect already holds it.
    fn hold(&self, faculty: &Faculty) -> Option<WakingLease>;
    fn is_waking(&self, faculty: &Faculty) -> bool;
}

impl HoldsWakingMetaflows for WakingMetaflows {
    fn hold(&self, faculty: &Faculty) -> Option<WakingLease> {
        let mut waking = self
            .waking
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        if waking.get(faculty).is_some_and(|owner| !owner.revoked()) {
            return None;
        }
        use crate::generated::overriding::SerializesPermaflowEffects;
        let owner = Arc::new(WakeOwner {
            authority: EffectAuthority::current(),
        });
        waking.insert(faculty.clone(), Arc::clone(&owner));
        let mut lease = self.effect(faculty.clone());
        lease.wake_owner = Some(owner);
        Some(lease)
    }

    fn is_waking(&self, faculty: &Faculty) -> bool {
        self.waking
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .get(faculty)
            .is_some_and(|owner| !owner.revoked())
    }
}

/// The manual control of permaflow holds and releases, held while a
/// faculty takes another name.
pub(crate) struct ManualControl<'a> {
    _guard: std::sync::MutexGuard<'a, ()>,
}

/// The effects of every Faculty, held so that none begins or ends.
pub(crate) struct HeldEffects<'a>(std::sync::MutexGuard<'a, HashMap<Faculty, usize>>);

impl HeldEffects<'_> {
    /// Whether an effect is under way at `faculty`.
    pub(crate) fn at(&self, faculty: &Faculty) -> bool {
        self.0.contains_key(faculty)
    }
}

/// What a Rename asks of the effects (`renaming`): no hold or release
/// meanwhile, and none under way at either name.
pub(crate) trait FencesEffects {
    fn control_manually(&self) -> ManualControl<'_>;
    fn hold_effects(&self) -> HeldEffects<'_>;
    /// Whether an effect is under way at `faculty`, read now.
    fn effect_at(&self, faculty: &Faculty) -> bool;
}

impl FencesEffects for WakingMetaflows {
    fn control_manually(&self) -> ManualControl<'_> {
        ManualControl {
            _guard: self
                .manual_control
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner()),
        }
    }

    fn hold_effects(&self) -> HeldEffects<'_> {
        HeldEffects(
            self.effects
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner()),
        )
    }

    fn effect_at(&self, faculty: &Faculty) -> bool {
        self.effects
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .contains_key(faculty)
    }
}

impl Drop for WakingLease {
    fn drop(&mut self) {
        if let Some(owner) = &self.wake_owner {
            let mut waking = self
                .held
                .waking
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            if waking
                .get(&self.faculty)
                .is_some_and(|current| Arc::ptr_eq(current, owner))
            {
                waking.remove(&self.faculty);
            }
        }
        let mut effects = self
            .held
            .effects
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        if let Some(count) = effects.get_mut(&self.faculty) {
            *count -= 1;
            if *count == 0 {
                effects.remove(&self.faculty);
            }
        }
        self.held.released.notify_all();
    }
}

impl crate::generated::overriding::SerializesPermaflowEffects for WakingMetaflows {
    fn effect<N: crate::generated::overriding::NamesFaculty>(&self, input: N) -> WakingLease {
        let faculty = input.faculty();
        let mut effects = self
            .effects
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        *effects.entry(faculty.clone()).or_default() += 1;
        WakingLease {
            held: self.clone(),
            faculty,
            wake_owner: None,
            pushed: None,
        }
    }
}

impl crate::generated::overriding::SerializesPermaflowHolds for RunningNexus {
    fn establish_permaflow_hold<N: crate::generated::overriding::NamesFaculty>(
        &self,
        input: N,
    ) -> Result<bool, crate::store::StoreError> {
        use crate::generated::overriding::RemembersOverrides;
        let faculty = input.faculty();
        let _control = self
            .waking
            .manual_control
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let turn = self
            .dispatch_gate
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let mut effects = self
            .waking
            .effects
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        // Materialize a declared, never-started permaflow for Inspect without
        // creating a harness or an owed successor.
        self.store.prepare_declared_metaflow(&faculty)?;
        let moved = !self.store.permaflow_held(faculty.clone())?;
        if self.perform(Operation::Record(Record_Data::PermaflowHeld(
            faculty.clone(),
        ))) != Outcome::Recorded
        {
            return Err(crate::store::StoreError::StateInvariant);
        }
        drop(turn);
        // New leases observe the durable hold before their first effect.
        // Existing leases finish before the acknowledgment leaves.
        while effects.contains_key(&faculty) {
            effects = self
                .waking
                .released
                .wait(effects)
                .unwrap_or_else(|poisoned| poisoned.into_inner());
        }
        Ok(moved)
    }
}
pub(crate) trait ReleasesParkedLaunches {
    fn release_parked_launches(
        &self,
        faculty: &Faculty,
        choice: Option<&meta_signal_flow::ParkedLaunchRelease>,
    ) -> Result<(), meta_signal_flow::Output>;
}

impl ReleasesParkedLaunches for RunningNexus {
    fn release_parked_launches(
        &self,
        faculty: &Faculty,
        choice: Option<&meta_signal_flow::ParkedLaunchRelease>,
    ) -> Result<(), meta_signal_flow::Output> {
        use crate::store::overriding::DecidesParkedLaunches;
        let store_refused = |error: crate::store::StoreError| {
            meta_signal_flow::Output::Refused(meta_signal_flow::Refused_Data::StoreRefused(
                meta_signal_flow::StoreFailure(error.to_string()),
            ))
        };
        let captured = {
            let _control = self
                .waking
                .manual_control
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            let _turn = self
                .dispatch_gate
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            let _effects = self
                .waking
                .effects
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            // Capture the exact order in the admission that authorizes the
            // disposition. A later, unrelated order must not be retired.
            let captured = if let Some(choice) = choice.filter(|choice| {
                choice.parked_launch_disposition == meta_signal_flow::ParkedLaunchDisposition::Start
            }) {
                self.store
                    .ordered_replacement(faculty)
                    .map_err(store_refused)?
                    .filter(|order| {
                        order.ordered_launch().is_some_and(|launch| {
                            choice
                                .launch_request_id_vector
                                .contains(&launch.launch_profile.launch_request_id)
                        })
                    })
            } else {
                None
            };
            self.store
                .decide_launch_release(faculty, choice)
                .map_err(store_refused)?
                .map_err(|ids| {
                    meta_signal_flow::Output::ParkedLaunchReleaseRejected(
                        meta_signal_flow::ParkedLaunchReleaseRejected_Data {
                            faculty: faculty.clone(),
                            launch_request_id_vector: ids,
                        },
                    )
                })?;
            captured
        };
        self.resume_released_permaflow(faculty.clone(), captured.as_ref());
        Ok(())
    }
}

/// A metaflow left Awake as a flow that has ended. A flow's end records its
/// metaflow Asleep in the same write; an older Nexus did not, so wherever
/// Awake is read for a decision, such a metaflow is recorded Asleep first
/// and read as it.
pub trait RestsEndedAwake {
    /// Records the metaflow at `faculty` Asleep (`Record.Asleep`), its flow
    /// joining Past, when it is Awake as a flow whose row is Stopped,
    /// Retired or Exited, or as a process binding whose process no longer
    /// runs, unless it holds a Faculty hold or a durable Restart record.
    /// A Faculty held only through
    /// ended bindings, with nothing queued, is forgotten instead. True when
    /// either was done.
    fn rest_ended_awake(&self, faculty: &Faculty) -> bool;
    /// The same for every metaflow, at the Nexus's start.
    fn rest_every_ended_awake(&self);
}

impl RestsEndedAwake for RunningNexus {
    fn rest_ended_awake(&self, faculty: &Faculty) -> bool {
        use crate::store::down::RecordsDown;
        if !matches!(self.store.down(faculty), Ok(None)) {
            return false;
        }
        use crate::store::restart::RecordsRestarts;

        let Ok(Some(metaflow)) = self.store.metaflow(faculty) else {
            return false;
        };
        if self.refreshing.is_waking(faculty) {
            return false;
        }
        let (flow_id, asleep) = match metaflow.state {
            flow_ethos::State::Awake(id) => (id, false),
            flow_ethos::State::Asleep => {
                let Some(id) = metaflow.past.0.last() else {
                    return false;
                };
                (id.clone(), true)
            }
        };
        let ended = matches!(
            self.store.current_seat(&flow_id.0),
            Ok(crate::store::current_seat::CurrentSeatRead::Known(
                crate::store::current_seat::KnownSeat {
                    seat_standing: crate::generated::memory::SeatStanding::Ended,
                    ..
                }
            ))
        );
        // A historical Restart with a possible native effect still owns
        // this binding and its queue until exact reconciliation.
        let restart_down = match self.store.restart_record(&flow_id.0) {
            Ok(None) => false,
            Ok(Some(record))
                if !self.restarting.is_waking(faculty) && self.restart_custody_clear(&record) =>
            {
                true
            }
            _ => return false,
        };
        if !(ended || restart_down) || !matches!(self.store.faculty_hold(&flow_id.0), Ok(None)) {
            return false;
        }
        if restart_down {
            use crate::store::logical_delivery::RecordsQueueWrites;
            if !matches!(self.store.reject_down_queue(faculty, &flow_id.0), Ok(true)) {
                return false;
            }
        }
        if asleep {
            return false;
        }
        match self.perform(Operation::Record(Record_Data::Asleep(
            Record_Data_Asleep_Data {
                faculty: faculty.clone(),
                flow_id: flow_id.clone(),
            },
        ))) {
            Outcome::Recorded => {
                eprintln!(
                    "flow-nexus: metaflow Awake as ended flow {flow_id} was recorded Asleep",
                    flow_id = flow_id.0
                );
                true
            }
            _ => false,
        }
    }

    fn rest_every_ended_awake(&self) {
        let Ok(metaflows) = self.store.list_metaflows() else {
            return;
        };
        for metaflow in metaflows {
            self.rest_ended_awake(&metaflow.faculty);
        }
    }
}

/// The flows whose launch was confirmed after their harness had already
/// reported `Stopped`. Confirmation runs under the dispatch gate, which
/// `settle_stopped` takes, so such a flow is noted here and settled once the
/// gate is released and the confirming answer is written.
#[derive(Debug, Default)]
pub struct StoppedAtConfirmation {
    flows: Mutex<Vec<FlowId>>,
}

pub trait NotesStopsAtConfirmation {
    fn note(&self, flow_id: &str);
    /// Takes this flow's note alone: whether it was noted.
    fn take_for(&self, flow_id: &str) -> bool;
    /// Takes every flow noted so far, oldest first.
    fn take(&self) -> Vec<FlowId>;
}

impl NotesStopsAtConfirmation for StoppedAtConfirmation {
    fn note(&self, flow_id: &str) {
        let mut flows = self
            .flows
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        if !flows.iter().any(|noted| noted.0 == flow_id) {
            flows.push(signal_flow::FlowId(flow_id.to_owned()));
        }
    }

    fn take_for(&self, flow_id: &str) -> bool {
        let mut flows = self
            .flows
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let noted = flows.iter().position(|noted| noted.0 == flow_id);
        noted.map(|at| flows.remove(at)).is_some()
    }

    fn take(&self) -> Vec<FlowId> {
        std::mem::take(
            &mut *self
                .flows
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner()),
        )
    }
}

/// A Stop that landed before its flow's launch was confirmed is settled
/// once confirmation commits.
pub trait SettlesStopsAtConfirmation {
    /// Under the dispatch gate, as confirmation commits: notes the flow when
    /// the last event its harness reported is `Stopped`, or, for a Codex
    /// flow, when its thread is resting.
    fn note_stop_at_confirmation(&self, flow_id: &str);
    /// Off the dispatch gate: settles every noted flow's Stop, then takes
    /// up every turn end noted for a Pending Codex flow.
    fn settle_stops_at_confirmation(&self);
}

impl SettlesStopsAtConfirmation for RunningNexus {
    fn note_stop_at_confirmation(&self, flow_id: &str) {
        if self.rests_now(flow_id) {
            self.stopped_at_confirmation.note(flow_id);
        }
    }

    fn settle_stops_at_confirmation(&self) {
        for flow_id in self.stopped_at_confirmation.take() {
            self.settle_stopped(&flow_id.0);
        }
        // A turn end whose launch was owned is taken up here, once that
        // owner has given it back.
        use crate::slow_start::ConfirmsAtTurnEnd;
        self.confirm_owed_receipts();
    }
}

/// What a flow's Stop did to its seat.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AtStop {
    /// A Maintained seat rested with nothing queued: it stays Awake in its
    /// pane.
    Idle,
    /// A OneShot seat finished its due work: its harness was closed
    /// and its flow recorded Stopped, its metaflow Asleep with its Faculty
    /// and the flow's transcript kept.
    Slept(Faculty),
    /// The seat rested with work queued: the oldest request was typed in.
    Drained(QueueEntry),
    /// A confirmed replacement has begun receiving and reaped its predecessor.
    Refreshed(Faculty),
    /// A restart ordered while the seat worked was carried out at this
    /// idle event: its harness closed, its own session resumed and bound.
    Restarted(Faculty),
    /// The seat was due a refresh and its successor started and is
    /// confirmed: the Faculty receives as the successor now, and the
    /// predecessor's reap is owed, settled on the events that follow.
    ReapPending(Box<signal_flow::ReapPending>),
    /// The seat stays as it is, for the reason named.
    Kept(KeptAtStop),
}

/// Why a Stop left its seat as it was. Every early exit of `settle_stopped`
/// names one, and the Nexus logs it, so a seat left as it was says why.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum KeptAtStop {
    /// The store could not be read.
    StoreUnreadable,
    /// No metaflow is Awake as this flow.
    NotAwake,
    /// The flow's launch is not confirmed: it only holds its Faculty.
    Unconfirmed,
    /// A previously parked launch has no explicit Start decision.
    AwaitingLaunchDisposition,
    /// Another running-seat effect holds the metaflow.
    Waking,
    /// Flow holds no row for the flow.
    UnknownFlow,
    /// The native rest belongs to a session the flow no longer holds.
    OtherSession,
    /// After the bounded wait, Herdr does not show the seat resting.
    NotResting(PaneAgent),
    /// A replacement ordered from outside was carried out at the seat's
    /// rest and refused, with the refusal; the order is spent.
    OrderedRefused(Box<Output>),
    /// The Codex seat's app-server shows its thread in a turn, or holding
    /// work Flow typed whose turn has not begun.
    InTurn,
    /// The Codex seat's app-server has not shown its thread resting.
    ThreadNotResting,
    /// Work is queued and the Drain did not type it.
    DrainRefused(Box<Outcome>),
    /// The seat is owed a successor and no declared or launched context
    /// names one; it stays Awake.
    RefreshUnplaceable,
    /// The successor's launch or its replacement was refused; the
    /// predecessor stays Awake, and its next rest tries again.
    RefreshLaunchRefused(Box<Output>),
    /// The successor's earlier launch, named, was refused, and its custody
    /// is not proven clear: its pane or its harness may still stand.
    /// Nothing is launched until it is; its stored refusal answered its own
    /// request and is not this one's. The predecessor stays Awake, and its
    /// next rest tries again.
    RefreshLaunchUnsettled(signal_flow::LaunchRequestId),
    /// A OneShot seat with nothing queued could not be closed: the close
    /// or its Stopped record was refused; it stays Awake.
    SleepRefused(Box<Outcome>),
    /// A restart holds the flow: nothing is settled at a Stop of it.
    Restarting,
}

/// Whether the seat was kept because its successor could not be placed,
/// composed or launched: it stays Awake, is handed its queue though past
/// its threshold, and the refusal is told.
pub trait JudgesSuccessorRefusal {
    fn successor_refused(&self) -> bool;
}

impl JudgesSuccessorRefusal for KeptAtStop {
    fn successor_refused(&self) -> bool {
        matches!(
            self,
            Self::RefreshUnplaceable
                | Self::RefreshLaunchRefused(_)
                | Self::RefreshLaunchUnsettled(_)
        )
    }
}

/// The flows owed a successor whose successor was refused. Each is handed
/// its queue meanwhile, though past its threshold, until a successor
/// stands.
#[derive(Debug, Default)]
pub struct RefreshRefusals {
    flows: Mutex<HashSet<String>>,
}

pub trait NotesRefreshRefusals {
    /// Notes the refusal and returns whether it is newly standing.
    fn note(&self, flow_id: &str) -> bool;
    /// Whether the flow's successor stands refused.
    fn holds(&self, flow_id: &str) -> bool;
    /// Forgets the flow: its successor stands, or it has ended.
    fn clear(&self, flow_id: &str);
}

impl NotesRefreshRefusals for RefreshRefusals {
    fn note(&self, flow_id: &str) -> bool {
        self.flows
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .insert(flow_id.to_owned())
    }

    fn holds(&self, flow_id: &str) -> bool {
        self.flows
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .contains(flow_id)
    }

    fn clear(&self, flow_id: &str) {
        self.flows
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .remove(flow_id);
    }
}

/// The triggers: what a turn's end, a queued request and a Nexus start set
/// going.
pub trait SleepsAndWakesSeats {
    /// After a flow's turn ended, settles its next running-seat effect.
    /// A Maintained seat can stay running; a finished OneShot closes.
    fn settle_stopped(&self, flow_id: &str) -> AtStop;
    /// A native rest retries the attached session's pending queue. A kept
    /// seat leaves that queue to its next native rest, with no retry clock.
    fn settle_native_rest(&self, flow_id: &str, session: &str) -> AtStop;
    fn settle_rest(&self, flow_id: &str, session: &str, live_idle_edge: bool) -> AtStop;
    /// After an admission reply or a delivery resolution, drains already
    /// admitted work if the faculty has a running seat. Never starts one.
    fn wake_due(&self, faculty: Faculty);
    /// Hands queued work to a running seat once its native rest is known.
    /// Takes the dispatch gate, so the caller holds none.
    fn drain_awake(&self, faculty: &Faculty);
    /// Hands over newly due work and releases the Faculty lease under the
    /// gate when no more work is due.
    fn drain_due_held(&self, faculty: &Faculty, lease: WakingLease);
    /// On Nexus startup, reconciles recorded effects and resumes work on
    /// running seats. No down seat is started.
    fn recover_wakes(&self);
}

/// Running-seat queue effects. The historical internal Wake opcode has
/// no launch effect.
pub trait PerformsWakeAndDrain {
    /// Refuses the retired internal Wake opcode without any effect.
    fn wake(&self, faculty: Faculty) -> Outcome;
    /// Performed under the dispatch gate.
    fn drain(&self, faculty: Faculty) -> Outcome;
    /// Hands over as many queued requests as can be handed now, oldest
    /// first. It stops at any refusal; the work it did not hand over stays
    /// queued. The caller holds the dispatch gate.
    fn drain_all(&self, faculty: Faculty) -> Outcome;
}

/// Delivery and replacement steps for an existing seat.
pub(crate) trait WakesInParts {
    fn last_launch_profile(&self, flow_id: &str) -> Option<LaunchProfile>;
    /// The body of `settle_stopped`: waits, boundedly and off the dispatch
    /// gate, for Herdr to show the seat resting, then drains it.
    fn settle_rested(&self, flow_id: &str, session: &str, live_idle_edge: bool) -> AtStop;
    /// Closes a resting seat's harness under the pane's lease and records
    /// its flow Stopped (its metaflow Asleep), under the dispatch gate the
    /// caller holds. The refusal names why the seat stays.
    fn close_at_rest(&self, flow_id: &str, node: &FlowNode) -> Result<(), Box<Outcome>>;
    /// Replaces a resting seat owed a successor. The caller has released
    /// the dispatch gate and holds the metaflow's effect lease, so another
    /// replacement or drain cannot run meanwhile: the successor is started and confirmed
    /// through Replace before the predecessor is stopped and closed. The
    /// successor is owed for `cause` until it is confirmed.
    fn refresh_successor_first(
        &self,
        flow_id: &str,
        metaflow: &Metaflow,
        cause: SuccessionCause,
    ) -> AtStop;
    /// Starts a successor an earlier Nexus owed after a Refresh ordered from
    /// outside or a Replace and did not see confirmed, its predecessor still
    /// the flow the metaflow is Awake as: under the metaflow's lock, whatever
    /// the predecessor's context. Once native intent was written, only that
    /// exact attempt can be reconciled. A Replace whose launch was never
    /// recorded had started nothing, and is forgotten.
    fn take_up_owed(&self, intent: SuccessorIntent) -> AtStop;
    /// Settles the successor owed at `faculty` by its Replace's answer: a
    /// launch with unresolved native custody stays owed under the same
    /// request, including when the response was a refusal.
    fn settle_owed(&self, faculty: &Faculty, response: &Output);
    /// The launch profile of the successor the metaflow's flow is owed: its
    /// declaration, else what the flow's own launch named. None when
    /// nothing names one or no model is configured for it.
    fn successor_profile(
        &self,
        flow_id: &str,
        metaflow: &Metaflow,
        launch_request_id: String,
    ) -> Option<LaunchProfile>;
    /// A seat kept because its successor was refused: notes it, so it is
    /// handed its queue though past its threshold, and hands it what is
    /// queued now, as its rest's drain would. The first time a refusal
    /// stands, the investigator receives the fault, and a Claude seat past
    /// its threshold is compacted.
    /// Takes the dispatch gate; the caller holds none.
    fn successor_refused(&self, flow_id: &str, reason: &KeptAtStop);
}

pub(crate) trait ReadsClaudeDelivery {
    fn claude_transcript(&self, node: &FlowNode) -> Option<std::path::PathBuf>;
}

impl ReadsClaudeDelivery for RunningNexus {
    fn claude_transcript(&self, node: &FlowNode) -> Option<std::path::PathBuf> {
        self.herdr
            .native_transcript_root(&HarnessKind::Claude, &node.flow_id.0, "")
            .ok()?
            .session_transcript(&node.session_id.0)
    }
}

/// What looking for a simplified seat's owed answer came to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum SimplifiedAnswer {
    /// The seat owes no answer.
    NoneOwed,
    /// The answer to `input` was queued to `recipient`, its binding complete.
    Queued {
        input: DeliveryId,
        recipient: Faculty,
    },
    /// The input's sender holds no seat here: no answer reaches it, and
    /// there is no seat to wake.
    Unreachable { input: DeliveryId },
    /// The bound input is not yet Delivered.
    InputUnreceived { input: DeliveryId },
    /// The bound input is Delivered, and the turn it opened shows no ended
    /// answer in the seat's transcript yet.
    TurnUnanswered { input: DeliveryId },
    /// The store took no answer: its recipient is unknown or the receipt
    /// no longer matches.
    Undelivered { input: DeliveryId },
    /// The store could not be read or written.
    StoreRefused,
}

/// A simplified seat answers the one input it was bound to: the answer is
/// read from its own transcript, whatever order its prompt hook, its user
/// row and its Stop came in.
pub(crate) trait QueuesSimplifiedAnswers {
    /// Under the dispatch gate the caller holds: when the flow's bound input
    /// is Delivered and the turn that input opened ended with an answer in
    /// the flow's transcript, queues that answer to the binding's recipient
    /// and completes the binding. Each recipient is woken once the gate is
    /// given back (`wake_deferred`).
    fn queue_simplified_answer(&self, flow_id: &str) -> SimplifiedAnswer;
}

impl QueuesSimplifiedAnswers for RunningNexus {
    fn queue_simplified_answer(&self, flow_id: &str) -> SimplifiedAnswer {
        let (binding, receipt) = match self.store.simplified_reply_receipt(flow_id) {
            Ok(SimplifiedReplyStanding::NoneOwed) => return SimplifiedAnswer::NoneOwed,
            Ok(SimplifiedReplyStanding::Unreceived(binding)) => {
                return SimplifiedAnswer::InputUnreceived {
                    input: binding.input_delivery_id.0,
                };
            }
            Ok(SimplifiedReplyStanding::Received(binding, receipt)) => (binding, receipt),
            Err(_) => return SimplifiedAnswer::StoreRefused,
        };
        let input = binding.input_delivery_id.0;
        let answer = self
            .store
            .flow_node(flow_id)
            .ok()
            .flatten()
            .filter(|node| {
                node.harness_kind == HarnessKind::Claude
                    && node.session_id.0 == receipt.native_session_id.0
            })
            .and_then(|node| self.claude_transcript(&node))
            .and_then(|transcript| {
                transcript.assistant_answer_after(
                    &receipt.native_session_id.0,
                    &receipt.native_prompt_id.0,
                )
            });
        let Some(answer) = answer else {
            return SimplifiedAnswer::TurnUnanswered { input };
        };
        match self.store.deliver_simplified_reply(
            flow_id,
            &input,
            &receipt.native_session_id.0,
            &receipt.native_prompt_id.0,
            &answer,
        ) {
            Ok(Some(crate::store::logical_delivery::SimplifiedReplyDestination::Queued(
                recipient,
            ))) => {
                self.defer_wake(recipient.clone());
                SimplifiedAnswer::Queued { input, recipient }
            }
            Ok(Some(crate::store::logical_delivery::SimplifiedReplyDestination::Unreachable)) => {
                SimplifiedAnswer::Unreachable { input }
            }
            Ok(None) => SimplifiedAnswer::Undelivered { input },
            Err(_) => SimplifiedAnswer::StoreRefused,
        }
    }
}

/// Whether a harness event is the flow's own. A hook runs in every process
/// its harness starts, a nested one included, under the same FLOW_ID; only
/// an event that names the flow's registered native session, and for a Stop
/// that session's own transcript, is taken for the flow's.
pub(crate) trait CorrelatesNativeEvents {
    /// The flow's own Claude turn end.
    fn correlated_stop(&self, flow_id: &str, stop: &impl IdentifiesNativeStop) -> bool;
    /// A prompt the flow's own Claude session took.
    fn correlated_prompt(&self, flow_id: &str, prompt: &NativePrompt) -> bool;
    /// Of the flow's own Stops and submitted prompts, the last recorded is
    /// a Stop: a turn end landed with no prompt taken after it.
    fn turn_end_recorded(&self, flow_id: &str) -> bool;
    /// That last Stop, when the last of the flow's own Stops and submitted
    /// prompts is a Stop.
    fn last_turn_end(&self, flow_id: &str) -> Option<RecordedStop>;
}

impl CorrelatesNativeEvents for RunningNexus {
    fn correlated_stop(&self, flow_id: &str, stop: &impl IdentifiesNativeStop) -> bool {
        let Ok(Some(node)) = self.store.flow_node(flow_id) else {
            return false;
        };
        let (Some(session), Some(reported)) = (
            stop.native_session().map(|value| value.0.as_str()),
            stop.transcript_path().map(|value| value.0.as_str()),
        ) else {
            return false;
        };
        let Some(transcript) = (node.harness_kind == HarnessKind::Claude
            && !node.session_id.0.is_empty()
            && session == node.session_id.0)
            .then(|| self.claude_transcript(&node))
            .flatten()
        else {
            return false;
        };
        let reported = std::path::Path::new(reported);
        reported == transcript
            || matches!(
                (reported.canonicalize(), transcript.canonicalize()),
                (Ok(reported), Ok(transcript)) if reported == transcript
            )
    }

    fn correlated_prompt(&self, flow_id: &str, prompt: &NativePrompt) -> bool {
        matches!(
            self.store.flow_node(flow_id),
            Ok(Some(node)) if node.harness_kind == HarnessKind::Claude
                && !node.session_id.0.is_empty()
                && prompt.native_session_id_option.as_ref().map(|value| value.0.as_str()) == Some(node.session_id.0.as_str())
        )
    }

    fn turn_end_recorded(&self, flow_id: &str) -> bool {
        self.last_turn_end(flow_id).is_some()
    }

    fn last_turn_end(&self, flow_id: &str) -> Option<RecordedStop> {
        let Ok(Some(events)) = self.store.events(flow_id) else {
            return None;
        };
        events
            .into_iter()
            .rev()
            .find_map(|event| match event {
                RecordedHarnessEvent::Stopped(stop) => {
                    self.correlated_stop(flow_id, &stop).then_some(Some(stop))
                }
                RecordedHarnessEvent::PromptSubmitted(prompt) => {
                    self.correlated_prompt(flow_id, &prompt).then_some(None)
                }
                RecordedHarnessEvent::Started(_)
                | RecordedHarnessEvent::ToolUsed(_)
                | RecordedHarnessEvent::Ended(_)
                | RecordedHarnessEvent::Cleared(_) => None,
            })
            .flatten()
    }
}

/// A known live resting seat may close.
pub(crate) trait JudgesClosingRest {
    fn rests_for_closing(&self, flow_id: &str) -> bool;
}

impl JudgesClosingRest for RunningNexus {
    fn rests_for_closing(&self, flow_id: &str) -> bool {
        use crate::generated::memory::{SeatActivity, SeatStanding};
        use crate::store::current_seat::CurrentSeatRead;
        matches!(self.store.current_seat(flow_id), Ok(CurrentSeatRead::Known(row))
            if row.seat_standing == SeatStanding::Alive(SeatActivity::Resting) && row.background_work.0.is_empty())
    }
}

pub(crate) trait ClassifiesSuccessorCause {
    fn is_automatic_refresh(&self) -> bool;
}

impl ClassifiesSuccessorCause for SuccessionCause {
    fn is_automatic_refresh(&self) -> bool {
        matches!(
            self,
            Self::Refresh | Self::EmergencyRefreshWithoutHandover(_)
        )
    }
}

pub(crate) trait PermitsAutomaticSuccessors {
    fn automatic_successor_allowed(
        &self,
        faculty: &Faculty,
    ) -> Result<bool, crate::store::StoreError>;
    /// Retire an ineligible intent only before its attempt's possible native
    /// effect. An issued attempt keeps its exact ID for explicit observation.
    fn forget_pre_native_successor(
        &self,
        intent: &SuccessorIntent,
    ) -> Result<(), crate::store::StoreError>;
    /// Queue custody, or an exact unresolved successor other than the
    /// proposed launch. A rejection is not proof of native teardown.
    fn unresolved_successor(
        &self,
        faculty: &Faculty,
        launch_request_id: &signal_flow::LaunchRequestId,
    ) -> Result<bool, crate::store::StoreError>;
}

trait ReadsSuccessorCustody {
    fn protected_parked_successor(
        &self,
        request: &signal_flow::LaunchRequestId,
    ) -> Result<bool, crate::store::StoreError>;

    fn successor_attempt(
        &self,
        intent: &SuccessorIntent,
    ) -> Result<Option<signal_flow::LaunchAttempt>, crate::store::StoreError>;

    fn clear_successor_effect(
        &self,
        request: &signal_flow::LaunchRequestId,
    ) -> Result<bool, crate::store::StoreError>;

    fn reconcile_historical_wake(
        &self,
        faculty: &Faculty,
    ) -> Result<bool, crate::store::StoreError>;
}

impl ReadsSuccessorCustody for RunningNexus {
    fn protected_parked_successor(
        &self,
        request: &signal_flow::LaunchRequestId,
    ) -> Result<bool, crate::store::StoreError> {
        use crate::generated::overriding::ParksHeldLaunches;
        use crate::store::RecordsLaunchOutcome;
        use crate::store::overriding::DecidesParkedLaunches;
        if request.0.is_empty() || self.store.launch_outcome(&request.0)?.is_some() {
            return Ok(false);
        }
        Ok(self.store.marked_held_launch(request.clone())?
            || self.store.ordered_launch_request(&request.0)?.is_some()
            || self.store.start_permitted(request)?)
    }

    fn successor_attempt(
        &self,
        intent: &SuccessorIntent,
    ) -> Result<Option<signal_flow::LaunchAttempt>, crate::store::StoreError> {
        if intent.launch_request_id.0.is_empty() {
            return Ok(None);
        }
        let attempt = self.store.launch_attempt(&intent.launch_request_id.0)?;
        if let Some(attempt) = &attempt {
            let predecessor = attempt.launch_profile.flow_id_option.as_ref();
            if attempt.launch_request_id != intent.launch_request_id
                || attempt.launch_profile.faculty != intent.faculty
                || !(predecessor.is_some_and(|id| id.0 == intent.predecessor.0)
                    || (predecessor.is_none() && intent.succession_cause == SuccessionCause::Exit))
                || attempt
                    .native_launch_intent_option
                    .as_ref()
                    .is_some_and(|native| native.launch_request_id != intent.launch_request_id)
            {
                return Err(crate::store::StoreError::StateInvariant);
            }
        }
        Ok(attempt)
    }

    fn clear_successor_effect(
        &self,
        request: &signal_flow::LaunchRequestId,
    ) -> Result<bool, crate::store::StoreError> {
        use crate::store::down::ReadsRefusedClaudePanes;
        use crate::store::launch_cleanup::KeepsLaunchCleanups;
        use crate::store::launch_no_pane::KeepsLaunchNoPane;
        use crate::store::native_absence::KeepsNativeAbsence;
        use crate::store::{LaunchOutcome, RecordsLaunchOutcome};
        // The refusal belongs to the launch request, not its native
        // resources; a terminal result without exact teardown is not Down.
        // A refused Claude launch's orphaned pane counts only with its
        // reservation returned, which waits for its harness to be shown gone.
        match self.store.launch_outcome(&request.0)? {
            Some(
                LaunchOutcome::Started(_)
                | LaunchOutcome::Replaced(_)
                | LaunchOutcome::ReapPending(_)
                | LaunchOutcome::HandoverPending(_)
                | LaunchOutcome::HandoverSuperseded(_),
            ) => Ok(true),
            Some(
                LaunchOutcome::StartRejected(_)
                | LaunchOutcome::ReplaceRejected(signal_flow::ReplaceRejection::LaunchRefused(_)),
            ) => Ok(self.store.reservation_clear(request)?
                && (self.store.completed_opened_cleanup(&request.0)?
                    || self.store.completed_native_absence(request)?
                    || self.store.completed_launch_no_pane(request)?
                    || self.store.completed_orphaned_claude_pane(request)?)),
            _ => Ok(false),
        }
    }

    fn reconcile_historical_wake(
        &self,
        faculty: &Faculty,
    ) -> Result<bool, crate::store::StoreError> {
        let Some(claim) = self.store.fresh_cohort(faculty)? else {
            return Ok(false);
        };
        let Some(_launch_effect) = self.launch_calls.try_effect(&claim.launch_request_id.0) else {
            return Ok(true);
        };
        self.store.reconcile_fresh(&claim)?;
        Ok(self.store.fresh_cohort(faculty)?.is_some())
    }
}

impl PermitsAutomaticSuccessors for RunningNexus {
    fn automatic_successor_allowed(
        &self,
        faculty: &Faculty,
    ) -> Result<bool, crate::store::StoreError> {
        Ok(self
            .store
            .metaflow_declaration(faculty)?
            .is_some_and(|declaration| {
                declaration.continuity == Continuity::Maintained
                    && declaration.refresh_mode == meta_signal_flow::RefreshMode::Automatic
            }))
    }
    fn forget_pre_native_successor(
        &self,
        intent: &SuccessorIntent,
    ) -> Result<(), crate::store::StoreError> {
        use crate::store::{LaunchOutcome, RecordsLaunchOutcome};
        if self.store.successor_intent(&intent.faculty)?.as_ref() != Some(intent) {
            return Ok(());
        }
        if self
            .store
            .pre_intent_claim_pending(&intent.launch_request_id)?
            || self.protected_parked_successor(&intent.launch_request_id)?
        {
            // An in-progress claim has its own reconciliation. A parked
            // disposition or permit still owns an untouched request.
            return Ok(());
        }
        if intent.succession_cause == SuccessionCause::Exit
            && self.reconcile_historical_wake(&intent.faculty)?
        {
            return Ok(());
        }
        let reservation_clear = self.store.reservation_clear(&intent.launch_request_id)?;
        if let Some(attempt) = self.successor_attempt(intent)? {
            if reservation_clear && self.store.launch_was_unissued(&attempt)? {
                if self
                    .store
                    .launch_outcome(&intent.launch_request_id.0)?
                    .is_none()
                {
                    // Settle before unlinking, so a competing Start is not
                    // stranded behind a reservation that will never run.
                    self.store.record_launch_outcome(
                        &intent.launch_request_id.0,
                        LaunchOutcome::StartRejected(signal_flow::StartRejection::StartRequired),
                    )?;
                }
            } else if (attempt.launch_attempt_phase == signal_flow::LaunchAttemptPhase::Reserved
                && !reservation_clear)
                || !self.clear_successor_effect(&intent.launch_request_id)?
            {
                return Ok(());
            }
        } else if !reservation_clear {
            return Ok(());
        }
        self.store.settle_successor_queue(intent)
    }

    fn unresolved_successor(
        &self,
        faculty: &Faculty,
        launch_request_id: &signal_flow::LaunchRequestId,
    ) -> Result<bool, crate::store::StoreError> {
        let Some(intent) = self.store.successor_intent(faculty)? else {
            return Ok(false);
        };
        use crate::store::down::RecordsDown;
        if self.store.successor_queue_fenced(&intent)?
            && !self.store.implicit_down_start(faculty, launch_request_id)?
        {
            return Ok(true);
        }
        if intent.launch_request_id == *launch_request_id {
            return Ok(false);
        }
        if self.protected_parked_successor(&intent.launch_request_id)?
            || self
                .store
                .pre_intent_claim_pending(&intent.launch_request_id)?
        {
            return Ok(true);
        }
        let reservation_clear = self.store.reservation_clear(&intent.launch_request_id)?;
        let Some(attempt) = self.successor_attempt(&intent)? else {
            return Ok(!reservation_clear);
        };
        if attempt.launch_attempt_phase == signal_flow::LaunchAttemptPhase::Reserved
            && !reservation_clear
        {
            return Ok(true);
        }
        Ok(!self.store.launch_was_unissued(&attempt)?
            && !self.clear_successor_effect(&intent.launch_request_id)?)
    }
}

/// What became of a successor owed under a request that holds a stored
/// launch refusal. That refusal answered its own request; it is never the
/// answer to a new Refresh, nor to the successor's take-up.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum RefusedSuccessor {
    /// The request holds no launch refusal.
    NotRefused,
    /// The refused launch's custody is proven clear: the successor is no
    /// longer owed under it.
    Retired,
    /// The refused launch's custody is not proven clear: the successor stays
    /// owed under the same request, and nothing is launched for it.
    Unsettled,
}

pub(crate) trait RetiresRefusedSuccessors {
    /// Whether the request holds a stored launch refusal.
    fn launch_refused(
        &self,
        request: &signal_flow::LaunchRequestId,
    ) -> Result<bool, crate::store::StoreError>;
    /// Retires the intent when its request holds a launch refusal whose
    /// custody is proven clear. The caller holds the dispatch turn.
    fn retire_refused_successor(
        &self,
        intent: &SuccessorIntent,
    ) -> Result<RefusedSuccessor, crate::store::StoreError>;
}

impl RetiresRefusedSuccessors for RunningNexus {
    fn launch_refused(
        &self,
        request: &signal_flow::LaunchRequestId,
    ) -> Result<bool, crate::store::StoreError> {
        use crate::store::{LaunchOutcome, RecordsLaunchOutcome};
        Ok(matches!(
            self.store.launch_outcome(&request.0)?,
            Some(
                LaunchOutcome::StartRejected(_)
                    | LaunchOutcome::ReplaceRejected(signal_flow::ReplaceRejection::LaunchRefused(
                        _
                    ))
            )
        ))
    }

    fn retire_refused_successor(
        &self,
        intent: &SuccessorIntent,
    ) -> Result<RefusedSuccessor, crate::store::StoreError> {
        if !self.launch_refused(&intent.launch_request_id)? {
            return Ok(RefusedSuccessor::NotRefused);
        }
        self.forget_pre_native_successor(intent)?;
        if self.store.successor_intent(&intent.faculty)?.as_ref() != Some(intent) {
            return Ok(RefusedSuccessor::Retired);
        }
        eprintln!(
            "flow-nexus: the successor owed at {:?} after {} stays owed under {}: that launch was refused earlier and its custody is not proven clear (its pane or harness may stand); nothing is launched, and this is not a new Herdr refusal",
            intent.faculty, intent.predecessor.0, intent.launch_request_id.0
        );
        Ok(RefusedSuccessor::Unsettled)
    }
}

pub(crate) trait ReadsRestedRefresh {
    fn refresh_standing(&self, flow_id: &str, faculty: &Faculty, warned: bool) -> Option<bool>;
    fn settlement_due_on_route(&self, flow_id: &str, faculty: &Faculty) -> bool;
}
impl ReadsRestedRefresh for RunningNexus {
    fn settlement_due_on_route(&self, flow_id: &str, faculty: &Faculty) -> bool {
        use crate::store::handover_reminders::SchedulesHandoverReminders;
        if !self.rests_for_closing(flow_id) {
            return false;
        }
        if matches!(self.store.continuity(faculty), Ok(Continuity::OneShot)) {
            return true;
        }
        if matches!(self.store.ordered_replacement(faculty),Ok(Some(order)) if order.predecessor.0==flow_id)
        {
            return true;
        }
        let Ok(warned) = self.store.warned(faculty, flow_id) else {
            return false;
        };
        self.refresh_standing(flow_id, faculty, warned)
            .unwrap_or(false)
    }
    fn refresh_standing(&self, flow_id: &str, faculty: &Faculty, warned: bool) -> Option<bool> {
        use crate::store::context::NamesFlowModel;
        use crate::store::context_warnings::ReadsContextWarningConfiguration;
        let warning_policy_configured = match self.store.flow_model(flow_id) {
            Ok(Some(model)) => match self.store.context_warning_policy(&model) {
                Ok(policy) => policy.is_some(),
                Err(_) => return None,
            },
            Ok(None) => false,
            Err(_) => return None,
        };
        let refresh_due = if !self.automatic_successor_allowed(faculty).ok()? {
            false
        } else {
            match self.store.threshold_standing(flow_id) {
                Ok(crate::store::context::ThresholdStanding::Past { .. }) => true,
                Ok(crate::store::context::ThresholdStanding::Below { refresh, .. }) => {
                    use crate::protecting::ProtectsFlows;
                    let warned = !warning_policy_configured
                        && (warned
                            || match self.store.handover_green(faculty, flow_id, refresh) {
                                Ok(green) => green,
                                Err(_) => return None,
                            });
                    warned
                        && match self.store.protected_faculty(flow_id) {
                            Ok(protected) => protected.is_none(),
                            Err(_) => return None,
                        }
                }
                Ok(_) => false,
                Err(_) => return None,
            }
        };
        Some(refresh_due)
    }
}

impl SleepsAndWakesSeats for RunningNexus {
    fn settle_stopped(&self, flow_id: &str) -> AtStop {
        match self.store.flow_node(flow_id) {
            Ok(Some(node)) => self.settle_rest(flow_id, &node.session_id.0, false),
            Ok(None) => AtStop::Kept(KeptAtStop::NotAwake),
            Err(_) => AtStop::Kept(KeptAtStop::StoreUnreadable),
        }
    }

    fn settle_native_rest(&self, flow_id: &str, session: &str) -> AtStop {
        self.settle_rest(flow_id, session, true)
    }

    fn settle_rest(&self, flow_id: &str, session: &str, live_idle_edge: bool) -> AtStop {
        use crate::generated::overriding::SerializesPermaflowEffects;
        use crate::registering::ObservesForeignRegistration;
        let _effect = match self.store.metaflow_awake_as(flow_id) {
            Ok(Some(metaflow)) => {
                use crate::store::down::RecordsDown;
                // The native rest was observed; any refresh, restart, or
                // OneShot close it could cause is a new effect here.
                match self
                    .observes_foreign_flow(&metaflow.faculty, &flow_ethos::FlowId(flow_id.into()))
                {
                    Ok(false) => {}
                    Ok(true) => return AtStop::Kept(KeptAtStop::NotAwake),
                    Err(_) => return AtStop::Kept(KeptAtStop::StoreUnreadable),
                }
                let effect = self.waking.effect(metaflow.faculty.clone());
                if !matches!(self.store.down(&metaflow.faculty), Ok(None))
                    || self.permaflow_held(metaflow.faculty)
                {
                    return AtStop::Idle;
                }
                Some(effect)
            }
            Ok(None) => None,
            Err(_) => return AtStop::Idle,
        };

        // A restart holds the Faculty: no drain, sleep or refresh of it.
        if !matches!(
            crate::store::restart::RecordsRestarts::restart_record(&*self.store, flow_id),
            Ok(None)
        ) {
            eprintln!(
                "flow-nexus: flow {flow_id} kept at its Stop: {:?}",
                KeptAtStop::Restarting
            );
            return AtStop::Kept(KeptAtStop::Restarting);
        }
        // A held Nexus does not act on its own: the seat is neither handed
        // work, put to sleep nor refreshed at its rest. Resume takes up what
        // is owed.
        if self.held() {
            eprintln!("flow-nexus: flow {flow_id} kept at its Stop: the Nexus is held");
            return AtStop::Idle;
        }
        let at_stop = self.settle_rested(flow_id, session, live_idle_edge);
        match &at_stop {
            AtStop::Kept(reason) if reason.successor_refused() => {
                eprintln!("flow-nexus: flow {flow_id} kept at its Stop: {reason:?}");
                self.successor_refused(flow_id, reason);
            }
            AtStop::Kept(reason) => {
                eprintln!("flow-nexus: flow {flow_id} kept at its Stop: {reason:?}");
            }
            // Work admitted before replacement goes to the running successor.
            AtStop::Refreshed(faculty) => {
                eprintln!("flow-nexus: flow {flow_id} refreshed at its rest");
                self.refresh_refusals.clear(flow_id);
                self.wake_due(faculty.clone());
            }
            AtStop::Slept(_) => {
                eprintln!("flow-nexus: flow {flow_id} slept at its rest");
                self.refresh_refusals.clear(flow_id);
            }
            AtStop::Restarted(_) => {
                eprintln!("flow-nexus: flow {flow_id} restarted at its idle event");
            }
            // The successor runs and receives; what queued meanwhile is
            // handed to it.
            AtStop::ReapPending(pending) => {
                eprintln!(
                    "flow-nexus: flow {flow_id} refreshed at its rest; its successor {} runs; its reap is {:?}",
                    pending.launched.flow_id.0, pending.reap_standing
                );
                self.refresh_refusals.clear(flow_id);
                self.wake_due(pending.faculty.clone());
            }
            AtStop::Idle | AtStop::Drained(_) => {}
        }
        // Answers queued at this rest are drained off the gate.
        self.wake_deferred();
        at_stop
    }

    fn drain_awake(&self, faculty: &Faculty) {
        use crate::generated::overriding::SerializesPermaflowEffects;
        let _effect = self.waking.effect(faculty.clone());
        if self.permaflow_held(faculty.clone()) {
            return;
        }

        // A held Nexus delivers nothing on its own.
        if self.held() {
            return;
        }
        let lease =
            {
                let _turn = self
                    .dispatch_gate
                    .lock()
                    .unwrap_or_else(|error| error.into_inner());
                if EffectAuthority::revoked() {
                    return;
                }
                let Ok(Some(metaflow)) = self.store.metaflow(faculty) else {
                    return;
                };
                let flow_ethos::State::Awake(id) = metaflow.state else {
                    return;
                };
                if !self.due_now(&metaflow.queue.0, &id.0)
                    || metaflow.queue.0.first().is_some_and(|entry| {
                        self.store.pane_input_waits_for_reply(&entry.request_id)
                    })
                    || !matches!(self.store.faculty_hold(&id.0), Ok(None))
                    || !matches!(
                        crate::store::restart::RecordsRestarts::restart_record(&*self.store, &id.0),
                        Ok(None)
                    )
                {
                    return;
                }
                let Some(lease) = self.waking.hold(faculty) else {
                    return;
                };
                lease
            };
        self.drain_due_held(faculty, lease);
        self.wake_deferred();
    }

    fn wake_due(&self, faculty: Faculty) {
        self.drain_awake(&faculty);
    }

    fn drain_due_held(&self, faculty: &Faculty, lease: WakingLease) {
        loop {
            let _turn = self
                .dispatch_gate
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            // What queued while the previous native operation ran waits
            // until it is due for this seat.
            if EffectAuthority::revoked() {
                return;
            }
            let due = match self.store.metaflow(faculty) {
                Ok(Some(Metaflow {
                    state: flow_ethos::State::Awake(flow_id),
                    queue,
                    ..
                })) => self.due_now(&queue.0, &flow_id.0),
                _ => false,
            };
            if !due {
                drop(lease);
                return;
            }
            drop(_turn);
            match self.drain_held(faculty.clone(), &lease) {
                Outcome::Drained(typed) if typed.is_empty() => {
                    drop(lease);
                    return;
                }
                Outcome::Drained(_) => {}
                _outcome => {
                    eprintln!("flow-nexus: work not handed over stays queued");
                    drop(lease);
                    return;
                }
            }
        }
    }

    fn recover_wakes(&self) {
        // A Nexus held when it starts reconciles what its store holds and
        // acts on none of it: no restart, successor or drain is taken
        // up until Resume.
        if self.held() {
            crate::reaping::TakesUpObligations::recover_obligations(self);
            eprintln!("flow-nexus: the Nexus is held; what it owes is taken up at Resume");
            return;
        }
        {
            let _turn = self
                .dispatch_gate
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            self.rest_every_ended_awake();
        }
        // A seat whose own turn end was recorded and which holds work is
        // settled as its Stop would settle it.
        let rested = {
            let _turn = self
                .dispatch_gate
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            self.store
                .list_metaflows()
                .unwrap_or_default()
                .into_iter()
                .filter(|metaflow| {
                    !metaflow.queue.0.is_empty()
                        || matches!(
                            self.store.continuity(&metaflow.faculty),
                            Ok(Continuity::OneShot)
                        )
                })
                .filter_map(|metaflow| match metaflow.state {
                    flow_ethos::State::Awake(flow_id) => Some(flow_id),
                    _ => None,
                })
                .filter(|flow_id| {
                    matches!(self.store.faculty_hold(&flow_id.0), Ok(None))
                        && self.rests_now(&flow_id.0)
                })
                .collect::<Vec<_>>()
        };
        for flow_id in rested {
            self.settle_stopped(&flow_id.0);
        }
        {
            use crate::generated::overriding::{ParksHeldLaunches, ResumesHeldLaunches};
            let faculties = self
                .store
                .held_launches()
                .unwrap_or_default()
                .into_iter()
                .filter_map(|marker| {
                    self.store
                        .launch_attempt(&marker.launch_request_id.0)
                        .ok()
                        .flatten()
                })
                .map(|attempt| attempt.launch_profile.faculty)
                .collect::<HashSet<_>>();
            for faculty in faculties {
                self.resume_held_launches(faculty);
            }
        }
        // A restart an earlier Nexus left is taken up first, so a seat it
        // binds is handed its queue below.
        crate::restarting::RestartsFlows::recover_restarts(self);
        // What a launch owed when the last Nexus stopped is written now, in
        // the store alone: a derived reap's W3, a confirmed fresh launch's
        // settlement. A pane still there is the reap worker's.
        crate::reaping::TakesUpObligations::recover_obligations(self);
        // What an earlier Nexus left queued for an Awake seat is handed
        // over now, each faculty's whole queue as one payload.
        let awake = {
            let _turn = self
                .dispatch_gate
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            self.store
                .list_metaflows()
                .unwrap_or_default()
                .into_iter()
                .filter(|metaflow| {
                    !metaflow.queue.0.is_empty()
                        && matches!(metaflow.state, flow_ethos::State::Awake(_))
                })
                .map(|metaflow| metaflow.faculty)
                .collect::<Vec<_>>()
        };
        for faculty in awake {
            self.drain_awake(&faculty);
        }
        // A successor an earlier Nexus owed and did not see confirmed is
        // taken up again while its predecessor is still the flow the
        // metaflow is Awake as. A threshold refresh's predecessor is
        // refreshed at its rest, under the same launch request. A Refresh
        // ordered from outside, or a Replace, has its successor started
        // whatever the predecessor's context. An intent another flow took
        // the Faculty for is forgotten, unless that flow's own launch is
        // still unconfirmed. An Asleep metaflow owes no new Start.
        let (refreshes, owed) = {
            let _turn = self
                .dispatch_gate
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            let mut refreshes = Vec::new();
            let mut owed = Vec::new();
            for intent in self.store.successor_intents().unwrap_or_default() {
                // An in-process successor is not historical, even before it
                // has a native intent. Its owner settles this exact queue.
                if self.refreshing.is_waking(&intent.faculty)
                    || self.waking.is_waking(&intent.faculty)
                {
                    continue;
                }
                let request = intent.launch_request_id.clone();
                let Some(_launch_effect) = self.launch_calls.try_effect(&request.0) else {
                    continue;
                };
                if intent.succession_cause == SuccessionCause::Exit {
                    let _ = self.forget_pre_native_successor(&intent);
                    continue;
                }
                match self.store.metaflow(&intent.faculty) {
                    Ok(Some(metaflow)) => match metaflow.state {
                        flow_ethos::State::Awake(current) if current.0 == intent.predecessor.0 => {
                            match intent.succession_cause {
                                // An emergency refresh is a threshold
                                // refresh: its predecessor is refreshed at
                                // its rest, as a plain one is.
                                SuccessionCause::Refresh
                                | SuccessionCause::EmergencyRefreshWithoutHandover(_) => {
                                    match self.automatic_successor_allowed(&intent.faculty) {
                                        Ok(true) => refreshes.push(current),
                                        Ok(false) => {
                                            let _ = self.forget_pre_native_successor(&intent);
                                        }
                                        Err(_) => {}
                                    }
                                }
                                SuccessionCause::Exit => {}
                                SuccessionCause::Ordered(_) | SuccessionCause::Replace => {
                                    owed.push(intent);
                                }
                            }
                        }
                        flow_ethos::State::Awake(current) => {
                            if matches!(self.store.faculty_hold(&current.0), Ok(None)) {
                                let _ = self.forget_pre_native_successor(&intent);
                            }
                        }
                        flow_ethos::State::Asleep
                            if intent.succession_cause == SuccessionCause::Replace
                                && metaflow
                                    .past
                                    .0
                                    .last()
                                    .is_some_and(|id| id.0 == intent.predecessor.0) =>
                        {
                            // Retire the exact order before disposing of its
                            // queue. take_up_owed takes its own effect leases.
                            owed.push(intent);
                        }
                        flow_ethos::State::Asleep => {
                            let _ = self.forget_pre_native_successor(&intent);
                        }
                    },
                    Ok(None) => {
                        let _ = self.forget_pre_native_successor(&intent);
                    }
                    Err(_) => {}
                }
            }
            (refreshes, owed)
        };
        for flow_id in refreshes {
            self.settle_stopped(&flow_id.0);
        }
        for intent in owed {
            let predecessor = intent.predecessor.0.clone();
            match self.take_up_owed(intent) {
                AtStop::Refreshed(faculty) => {
                    eprintln!(
                        "flow-nexus: flow {predecessor} replaced by the successor it was owed"
                    );
                    // What queued meanwhile is handed to the successor.
                    self.wake_due(faculty);
                }
                AtStop::ReapPending(pending) => {
                    eprintln!(
                        "flow-nexus: flow {predecessor} replaced by the successor it was owed; its reap is {:?}",
                        pending.reap_standing
                    );
                    self.wake_due(pending.faculty.clone());
                }
                kept => {
                    eprintln!(
                        "flow-nexus: successor owed after {predecessor} not started: {kept:?}"
                    );
                }
            }
        }
        // A replacement an earlier Nexus recorded waiting for its flow's
        // rest is carried out only while the predecessor is still running.
        self.recover_ordered_replacements();
    }
}

/// An ordered refresh owes a successor independently of continuity or queue.
pub trait RefreshesMetaflows {
    /// Takes the same hold as a wake, so incoming work queues. The current
    /// flow is only reaped after Replace confirms its successor. The queue
    /// belongs to that successor once the hold is released.
    ///
    /// A caller that is a flow of the Faculty refreshes only itself: while
    /// the Faculty is no longer Awake as that flow, the refresh is refused
    /// CallerNotCurrent, naming it and the flow the Faculty is Awake as.
    /// Any other caller refreshes the flow the Faculty is Awake as. Every
    /// refresh is logged with its caller.
    fn refresh(&self, faculty: &Faculty, caller: &RefreshCaller) -> Output;
    /// A Replace, as a Launch to the faculty of an Awake metaflow names one: a
    /// refresh whose successor is the profile's. Under the metaflow's lock
    /// the successor is started and confirmed, then the flow it replaces is
    /// reaped, given no turn; once the lock is released the queue is handed
    /// to the successor, oldest first. A metaflow another holds is refused
    /// Locked. Runs off the dispatch gate, taking it for the replacement.
    fn replace_held(&self, profile: LaunchProfile, origin: Origin) -> Output;
}

impl RefreshesMetaflows for RunningNexus {
    fn refresh(&self, faculty: &Faculty, caller: &RefreshCaller) -> Output {
        use crate::store::down::RecordsDown;
        use crate::store::metaflow_declaration::ReadsMetaflowDeclarations;
        use signal_flow::{CallerNotCurrent_Data, RefreshRejection, Refusal, Unknown_Data};
        let turn = self
            .dispatch_gate
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let _authority = self.store.effect_epochs.enter(faculty);
        use crate::registering::ObservesForeignRegistration;
        match self.observes_foreign_registration(faculty) {
            Ok(false) => {}
            Ok(true) => return Output::RefreshRejected(RefreshRejection::NotAwake),
            Err(error) => return Output::Refused(Refusal::Store(error.to_string())),
        }
        match self.store.down(faculty) {
            Ok(None) => {}
            Ok(Some(_)) => return Output::RefreshRejected(RefreshRejection::NotAwake),
            Err(error) => return Output::Refused(Refusal::Store(error.to_string())),
        }
        eprintln!(
            "flow-nexus: Refresh of {faculty:?} called by {caller:?}",
            faculty = faculty
        );
        // A flow of the Faculty refreshes only itself: a flow its Faculty
        // no longer runs as is refused, whatever else holds the Faculty.
        if let RefreshCaller::FacultyFlow(own) = caller {
            let current = match self.store.metaflow(faculty) {
                Ok(Some(Metaflow {
                    state: flow_ethos::State::Awake(current),
                    ..
                })) => Some(current),
                Ok(_) => None,
                Err(error) => return Output::Refused(Refusal::Store(error.to_string())),
            };
            if current.as_ref() != Some(own) {
                return Output::RefreshRejected(RefreshRejection::CallerNotCurrent(
                    CallerNotCurrent_Data {
                        flow_id: own.clone(),
                        flow_id_option: current,
                    },
                ));
            }
        }
        let Some(lock) = self.waking.hold(faculty) else {
            return Output::RefreshRejected(RefreshRejection::Locked);
        };
        self.rest_ended_awake(faculty);
        let metaflow = match self.store.metaflow(faculty) {
            Ok(Some(
                metaflow @ Metaflow {
                    state: flow_ethos::State::Awake(_),
                    ..
                },
            )) => metaflow,
            Ok(Some(_)) => return Output::RefreshRejected(RefreshRejection::NotAwake),
            Ok(None) => {
                return match self.store.metaflow_declaration(faculty) {
                    Ok(Some(_)) => Output::RefreshRejected(RefreshRejection::NotAwake),
                    Ok(None) => {
                        Output::Refused(Refusal::Unknown(Unknown_Data::Faculty(faculty.clone())))
                    }
                    Err(error) => Output::Refused(Refusal::Store(error.to_string())),
                };
            }
            Err(error) => return Output::Refused(Refusal::Store(error.to_string())),
        };
        // A restart holds the flow's Faculty as a refresh would.
        if let flow_ethos::State::Awake(current) = &metaflow.state
            && !matches!(
                crate::store::restart::RecordsRestarts::restart_record(&*self.store, &current.0),
                Ok(None)
            )
        {
            return Output::RefreshRejected(RefreshRejection::Locked);
        }
        let flow_ethos::State::Awake(flow_id) = metaflow.state.clone() else {
            return Output::RefreshRejected(RefreshRejection::NotAwake);
        };
        // A flow whose launch is not yet confirmed only holds its Faculty:
        // the launch that holds it is the owed successor's, still pending
        // or ambiguous, or a waking still running.
        match self.store.faculty_hold(&flow_id.0) {
            Ok(None) => {}
            Ok(Some(_)) => {
                return Output::RefreshRejected(match self.store.successor_intent(faculty) {
                    Ok(Some(_)) => RefreshRejection::SuccessorUnconfirmed,
                    Ok(None) => RefreshRejection::Locked,
                    Err(error) => return Output::Refused(Refusal::Store(error.to_string())),
                });
            }
            Err(error) => return Output::Refused(Refusal::Store(error.to_string())),
        }
        match self.store.flow_node(&flow_id.0) {
            Ok(Some(_)) => {}
            Ok(None) => {
                return Output::Refused(Refusal::Unknown(Unknown_Data::FlowId(flow_id)));
            }
            Err(error) => return Output::Refused(Refusal::Store(error.to_string())),
        };
        use crate::generated::memory::SeatStanding;
        use crate::store::current_seat::SeatDecision;
        match self.store.seat_decision(&flow_id.0) {
            Ok(SeatDecision::Observed(SeatStanding::Alive(_))) => {}
            Ok(SeatDecision::Observed(SeatStanding::Ended)) => {
                return Output::RefreshRejected(RefreshRejection::NotAwake);
            }
            Ok(SeatDecision::NoRecord) => return self.queue_refresh(faculty, &flow_id.0, caller),
            Err(error) => return Output::Refused(Refusal::Store(error.to_string())),
        }
        // A refresh never closes a working flow, whoever asks: one that does
        // not rest now is refreshed at its idle event.
        if self.permaflow_held(faculty.clone()) || !self.rests_for_closing(&flow_id.0) {
            return self.queue_refresh(faculty, &flow_id.0, caller);
        }
        self.refresh_held(faculty, metaflow, flow_id, caller, turn, lock)
    }

    fn replace_held(&self, profile: LaunchProfile, origin: Origin) -> Output {
        use crate::store::down::RecordsDown;
        use signal_flow::{ReplaceRejection, StartRejection};
        let faculty = profile.faculty.clone();
        let (response, _authority) = {
            let turn = self
                .dispatch_gate
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            let _authority = self.store.effect_epochs.enter(&faculty);
            if !matches!(
                self.store.launch_revoked(&profile.launch_request_id.0),
                Ok(false)
            ) {
                return Output::ReplaceRejected(ReplaceRejection::LaunchRefused(
                    StartRejection::StartRequired,
                ));
            }
            let refused = |why| Output::ReplaceRejected(ReplaceRejection::LaunchRefused(why));
            match self.store.down(&faculty) {
                Ok(None) => {}
                Ok(Some(_)) => return refused(StartRejection::StartRequired),
                Err(_) => return refused(StartRejection::LaunchPersistenceRefused),
            }
            let Some(lock) = self.waking.hold(&faculty) else {
                return Output::ReplaceRejected(ReplaceRejection::Locked);
            };
            // A restart holds the Faculty its predecessor runs at.
            if !matches!(self.unresolved_restart_of(&faculty), Ok(false)) {
                return Output::ReplaceRejected(ReplaceRejection::Locked);
            }
            // Retrying a pre-upgrade order without the new authorization
            // record cannot turn its pending status into a replacement.
            use crate::store::overriding::DecidesParkedLaunches;
            if let Ok(Some(order)) = self.store.ordered_replacement(&faculty)
                && let Some(launch) = order.ordered_launch()
                && launch.launch_profile.launch_request_id == profile.launch_request_id
                && !self.launch_known(&profile.launch_request_id.0)
                && !matches!(
                    self.store.start_permitted(&profile.launch_request_id),
                    Ok(true)
                )
            {
                return self.queue_replacement(profile, origin, FlowId(order.predecessor.0));
            }
            // A working predecessor is never closed: the replacement waits
            // for its idle event. One already under way or settled resumes.
            if let Some(predecessor) = profile.flow_id_option.clone()
                && matches!(
                    self.store.metaflow(&faculty),
                    Ok(Some(metaflow)) if metaflow.state == flow_ethos::State::Awake(predecessor.clone())
                )
                && !self.launch_known(&profile.launch_request_id.0)
                && (self.permaflow_held(faculty.clone()) || !self.rests_for_closing(&predecessor.0))
            {
                return self.queue_replacement(profile, origin, predecessor);
            }
            drop(turn);
            let response = self.replace_owed(profile, origin);
            drop(lock);
            (response, _authority)
        };
        if EffectAuthority::revoked() {
            return response;
        }
        self.wake_deferred();
        // What queued for the metaflow is handed to the flow it is Awake as
        // now, oldest first.
        self.wake_due(faculty);
        response
    }
}

/// Replacements ordered from outside wait for their flow's rest. A
/// Refresh.Faculty, whoever asks, and a Launch or Replace naming a live
/// flow, are carried out at once only when that flow rests; otherwise the
/// order is recorded, answered RefreshQueued or LaunchPending, and carried
/// out at the idle event that finds the flow resting. Until then the flow
/// is handed what it is sent; then, under the metaflow's hold, the queue
/// waits for the successor, as at a threshold refresh.
pub(crate) trait WaitsForRestToReplace {
    /// The refresh of a resting flow under the metaflow's `lock` and the
    /// gate `turn`, both released by it: see [`RefreshesMetaflows::refresh`].
    fn refresh_held(
        &self,
        faculty: &Faculty,
        metaflow: Metaflow,
        flow_id: FlowId,
        caller: &RefreshCaller,
        turn: std::sync::MutexGuard<'_, ()>,
        lock: WakingLease,
    ) -> Output;
    /// Records a Refresh of the working `flow_id` with its `caller`, under
    /// the gate, and answers RefreshQueued; a Refresh already waiting for it
    /// keeps the caller it was recorded with, and a Launch already waiting
    /// for it refuses it Locked.
    fn queue_refresh(&self, faculty: &Faculty, flow_id: &str, caller: &RefreshCaller) -> Output;
    /// Records the Launch or Replace of the working `predecessor`, under the
    /// gate, once its successor composes, and answers LaunchPending with the
    /// attempt it waits as; another order waiting for it refuses it Locked.
    fn queue_replacement(
        &self,
        profile: LaunchProfile,
        origin: Origin,
        predecessor: FlowId,
    ) -> Output;
    /// The replacement, under the metaflow's hold the caller has: its
    /// successor owed until confirmed, started and confirmed, then its
    /// predecessor reaped. Takes the gate.
    fn replace_owed(&self, profile: LaunchProfile, origin: Origin) -> Output;
    fn replace_owed_with_order(
        &self,
        profile: LaunchProfile,
        origin: Origin,
        order: Option<&OrderedReplacement>,
    ) -> Output;
    /// Whether Flow already holds an attempt, an outcome or a replacement of
    /// this launch request.
    fn launch_known(&self, launch_request_id: &str) -> bool;
    /// Carries out the order at the rest of its flow, under the gate `turn`
    /// the caller holds; the order is spent whatever it comes to.
    fn replace_as_ordered(
        &self,
        order: OrderedReplacement,
        metaflow: Metaflow,
        turn: std::sync::MutexGuard<'_, ()>,
    ) -> AtStop;
    /// At the Nexus's start: an order is carried out only while its
    /// predecessor is still current and running, when it rests.
    fn recover_ordered_replacements(&self);
}

trait ReconcilesLostOrders {
    fn reconcile_lost_order(
        &self,
        order: &OrderedReplacement,
        turn: &std::sync::MutexGuard<'_, ()>,
    );
    fn normalize_released_order(
        &self,
        order: &OrderedReplacement,
        normalize_seat: bool,
        turn: &std::sync::MutexGuard<'_, ()>,
    ) -> bool;
}

impl ReconcilesLostOrders for RunningNexus {
    fn reconcile_lost_order(
        &self,
        order: &OrderedReplacement,
        _turn: &std::sync::MutexGuard<'_, ()>,
    ) {
        if self.permaflow_held(order.faculty.clone()) {
            return;
        }
        // Same faculty admission as the actual ordered invocation, plus
        // the exact request's effect lease. The store rechecks loss and
        // current order under the seat transition gate before writing.
        let Some(_admission) = self.waking.hold(&order.faculty) else {
            return;
        };
        if let Some(launch) = order.ordered_launch() {
            let Some(_effect) = self
                .launch_calls
                .try_effect(&launch.launch_profile.launch_request_id.0)
            else {
                return;
            };
            let _ = self.store.retire_lost_ordered_replacement(order);
        } else {
            let _ = self.store.forget_ordered_replacement(order);
        }
    }

    fn normalize_released_order(
        &self,
        order: &OrderedReplacement,
        normalize_seat: bool,
        _turn: &std::sync::MutexGuard<'_, ()>,
    ) -> bool {
        // Failure to take custody is not permission for a second seat
        // normalization without the captured order.
        if self.permaflow_held(order.faculty.clone()) || self.refreshing.is_waking(&order.faculty) {
            return true;
        }
        let Some(launch) = order.ordered_launch() else {
            return false;
        };
        let Some(_admission) = self.waking.hold(&order.faculty) else {
            return true;
        };
        let Some(_effect) = self
            .launch_calls
            .try_effect(&launch.launch_profile.launch_request_id.0)
        else {
            return true;
        };
        self.store
            .reconcile_released_order(order, normalize_seat)
            .unwrap_or(true)
    }
}

impl WaitsForRestToReplace for RunningNexus {
    fn refresh_held(
        &self,
        faculty: &Faculty,
        metaflow: Metaflow,
        flow_id: FlowId,
        caller: &RefreshCaller,
        turn: std::sync::MutexGuard<'_, ()>,
        lock: WakingLease,
    ) -> Output {
        use signal_flow::{RefreshRejection, Refreshed};
        // Replace takes the gate for its own steps; the lock keeps any
        // wake, drain or delivery of the metaflow out meanwhile.
        drop(turn);
        let replaced = self.refresh_successor_first(
            &flow_id.0,
            &metaflow,
            SuccessionCause::Ordered(caller.clone()),
        );
        drop(lock);
        if EffectAuthority::revoked() {
            return Output::RefreshRejected(RefreshRejection::PersistenceRefused);
        }
        self.wake_deferred();
        let outcome = match replaced {
            // The successor runs; its predecessor's reap is pending.
            AtStop::ReapPending(pending) => {
                eprintln!(
                    "flow-nexus: flow {} refreshed; its successor {} runs; its reap is pending: {:?}",
                    flow_id.0, pending.launched.flow_id.0, pending.reap_standing
                );
                self.wake_due(faculty.clone());
                Output::ReapPending(*pending)
            }
            AtStop::Refreshed(_) => {
                eprintln!(
                    "flow-nexus: flow {flow_id} refreshed; {faculty:?} runs its successor",
                    flow_id = flow_id.0
                );
                // What queued while the lock stood is handed to the
                // successor, oldest first.
                self.wake_due(faculty.clone());
                Output::Refreshed(Refreshed {
                    faculty: faculty.clone(),
                    flow_id: flow_id.clone(),
                })
            }
            // A refused successor answers the Replace's own rejection;
            // one whose launch is still pending or ambiguous when the
            // confirmation wait ends is unconfirmed, and stays owed.
            AtStop::Kept(KeptAtStop::RefreshLaunchRefused(response)) => {
                Output::RefreshRejected(match *response {
                    Output::ReplaceRejected(rejection) => {
                        RefreshRejection::SuccessorRefused(rejection)
                    }
                    Output::StartRejected(rejection) => RefreshRejection::SuccessorRefused(
                        signal_flow::ReplaceRejection::LaunchRefused(rejection),
                    ),
                    Output::LaunchPending(_) | Output::StartAmbiguous(_) => {
                        RefreshRejection::SuccessorUnconfirmed
                    }
                    _ => RefreshRejection::PersistenceRefused,
                })
            }
            // An earlier launch refused and not yet settled is not refused
            // again: the successor stays unconfirmed, and owed.
            AtStop::Kept(KeptAtStop::RefreshLaunchUnsettled(_)) => {
                Output::RefreshRejected(RefreshRejection::SuccessorUnconfirmed)
            }
            AtStop::Kept(KeptAtStop::RefreshUnplaceable) => {
                Output::RefreshRejected(RefreshRejection::Undeclared)
            }
            _ => Output::RefreshRejected(RefreshRejection::PersistenceRefused),
        };
        if let Output::RefreshRejected(reason) = &outcome {
            eprintln!(
                "flow-nexus: refresh of {faculty:?} flow {} rejected: {reason:?}",
                flow_id.0
            );
        }
        outcome
    }

    fn queue_refresh(&self, faculty: &Faculty, flow_id: &str, caller: &RefreshCaller) -> Output {
        use signal_flow::{RefreshQueued, RefreshRejection, Refusal};
        match self.store.ordered_replacement(faculty) {
            Ok(Some(order)) if order.predecessor.0 == flow_id => {
                return match order.replacement_order {
                    ReplacementOrder::Refresh(_) => Output::RefreshQueued(RefreshQueued {
                        faculty: faculty.clone(),
                        flow_id: signal_flow::FlowId(flow_id.to_owned()),
                    }),
                    ReplacementOrder::Launch(_) | ReplacementOrder::Restart => {
                        Output::RefreshRejected(RefreshRejection::Locked)
                    }
                };
            }
            Ok(_) => {}
            Err(error) => return Output::Refused(Refusal::Store(error.to_string())),
        }
        if let Err(error) = self.store.order_replacement(OrderedReplacement {
            faculty: faculty.clone(),
            predecessor: crate::generated::memory::Predecessor(flow_id.to_owned()),
            replacement_order: ReplacementOrder::Refresh(caller.clone()),
        }) {
            return Output::Refused(Refusal::Store(error.to_string()));
        }
        eprintln!("flow-nexus: flow {flow_id} works; its refresh waits for its rest");
        Output::RefreshQueued(RefreshQueued {
            faculty: faculty.clone(),
            flow_id: signal_flow::FlowId(flow_id.to_owned()),
        })
    }

    fn queue_replacement(
        &self,
        mut profile: LaunchProfile,
        origin: Origin,
        predecessor: FlowId,
    ) -> Output {
        use crate::launching::{
            InterpretsLaunchObservations, NamesLaunchSession, ResumesReplacement,
        };
        use signal_flow::{ReplaceRejection, StartRejection};
        let persistence = || {
            Output::ReplaceRejected(ReplaceRejection::LaunchRefused(
                StartRejection::LaunchPersistenceRefused,
            ))
        };
        let faculty = profile.faculty.clone();
        // Persist the same session-normalized profile the eventually
        // admitted replacement will use for its exact provenance.
        profile.herdr_session_name = match self.launch_session() {
            Ok(session) => session,
            Err(_) => return persistence(),
        };
        // The model the Replace launches with, as it will at the rest.
        match self.store.configured_model(&faculty) {
            Ok(Some(model)) => profile.model_name = signal_flow::ModelName(model),
            Ok(None) | Err(_) => return persistence(),
        }
        match self.store.ordered_replacement(&faculty) {
            Ok(Some(order)) if order.predecessor.0 == predecessor.0 => {
                return match order.ordered_launch() {
                    Some(launch) if launch.launch_profile == profile && launch.origin == origin => {
                        Output::LaunchPending(launch.waiting_attempt())
                    }
                    _ => Output::ReplaceRejected(ReplaceRejection::Locked),
                };
            }
            Ok(_) => {}
            Err(_) => return persistence(),
        }
        // A successor that cannot compose is refused now, not at the rest.
        let mut composing = profile.clone();
        composing.launch_request_id =
            signal_flow::LaunchRequestId(crate::sending::MintsId::minted_id("compose"));
        let prompt_sha256 = match self.perform(Operation::Compose(composing)) {
            Outcome::Composed(launch) => launch.first_prompt_payload.prompt_sha256,
            refused => return Self::as_replacement(Self::composition_refused(refused)),
        };
        let launch = OrderedLaunch {
            launch_profile: profile,
            origin,
            prompt_sha256: crate::generated::memory::PromptSha256(prompt_sha256.0),
        };
        if self
            .store
            .order_replacement(OrderedReplacement {
                faculty,
                predecessor: crate::generated::memory::Predecessor(predecessor.clone().0),
                replacement_order: ReplacementOrder::Launch(Box::new(launch.clone())),
            })
            .is_err()
        {
            return persistence();
        }
        eprintln!(
            "flow-nexus: flow {predecessor} works; its replacement waits for its rest",
            predecessor = predecessor.0
        );
        Output::LaunchPending(launch.waiting_attempt())
    }

    fn replace_owed(&self, profile: LaunchProfile, origin: Origin) -> Output {
        self.replace_owed_with_order(profile, origin, None)
    }

    fn replace_owed_with_order(
        &self,
        profile: LaunchProfile,
        origin: Origin,
        ordered: Option<&OrderedReplacement>,
    ) -> Output {
        use signal_flow::{ReplaceRejection, StartRejection};
        let faculty = profile.faculty.clone();
        let turn = self
            .dispatch_gate
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let _authority = self.store.effect_epochs.enter(&faculty);
        if EffectAuthority::revoked()
            || !matches!(
                self.store.launch_revoked(&profile.launch_request_id.0),
                Ok(false)
            )
        {
            return Output::ReplaceRejected(ReplaceRejection::LaunchRefused(
                StartRejection::StartRequired,
            ));
        }
        let conflict = || {
            Output::ReplaceRejected(ReplaceRejection::LaunchRefused(
                StartRejection::LaunchRequestConflict,
            ))
        };
        let captured;
        let ordered = if let Some(order) = ordered {
            if !matches!(self.store.ordered_replacement(&faculty), Ok(Some(current)) if current == *order)
            {
                return conflict();
            }
            Some(order)
        } else {
            captured = match self
                .store
                .ordered_launch_request(&profile.launch_request_id.0)
            {
                Ok(order) => order,
                Err(_) => {
                    return Output::ReplaceRejected(ReplaceRejection::LaunchRefused(
                        StartRejection::LaunchPersistenceRefused,
                    ));
                }
            };
            captured.as_ref()
        };
        if ordered.is_some_and(|order| {
            order.faculty != faculty
                || profile.flow_id_option.as_ref().map(|id| id.0.as_str())
                    != Some(order.predecessor.0.as_str())
                || order.ordered_launch().is_none_or(|launch| {
                    launch.launch_profile.launch_request_id != profile.launch_request_id
                        || launch.origin != origin
                })
        }) {
            return conflict();
        }
        use crate::launching::AnswersLegacyParkedLaunch;
        use crate::store::unbegun_launch::TracksUnbegunLaunches;
        if !matches!(
            self.store
                .legacy_parked_unresolved(&profile.launch_request_id),
            Ok(false)
        ) {
            return self
                .legacy_parked_reply(&profile)
                .ok()
                .flatten()
                .unwrap_or_else(conflict);
        }
        match self.store.launch_attempt(&profile.launch_request_id.0) {
            Ok(Some(attempt))
                if attempt.launch_profile.faculty != faculty
                    || attempt.launch_profile.flow_id_option != profile.flow_id_option =>
            {
                return conflict();
            }
            Ok(_) => {}
            Err(_) => {
                return Output::ReplaceRejected(ReplaceRejection::LaunchRefused(
                    StartRejection::LaunchPersistenceRefused,
                ));
            }
        }
        use crate::store::{LaunchOutcome, RecordsLaunchOutcome};
        match self.store.launch_outcome(&profile.launch_request_id.0) {
            Ok(Some(LaunchOutcome::StartRejected(StartRejection::StartRequired))) => {
                // This exact reservation was already handed back. A replay
                // only reads its result; it cannot compete for the intent
                // now owed to another request.
                drop(turn);
                return self.replace_with_order(profile, origin, ordered);
            }
            Ok(_) => {}
            Err(_) => {
                return Output::ReplaceRejected(ReplaceRejection::LaunchRefused(
                    StartRejection::LaunchPersistenceRefused,
                ));
            }
        }
        let keep_intent = match self.store.successor_intent(&faculty) {
            Ok(Some(intent)) if intent.launch_request_id != profile.launch_request_id => {
                if self.forget_pre_native_successor(&intent).is_err() {
                    return Output::ReplaceRejected(ReplaceRejection::LaunchRefused(
                        StartRejection::LaunchPersistenceRefused,
                    ));
                }
                if !matches!(self.store.successor_intent(&faculty), Ok(None)) {
                    return Output::ReplaceRejected(ReplaceRejection::Locked);
                }
                false
            }
            Ok(Some(intent)) => {
                // A matching request can observe the ongoing replacement,
                // not overwrite the cause or its exact predecessor.
                if !profile
                    .flow_id_option
                    .as_ref()
                    .is_some_and(|id| id.0 == intent.predecessor.0)
                {
                    return conflict();
                }
                true
            }
            Ok(None) => false,
            Err(_) => {
                return Output::ReplaceRejected(ReplaceRejection::LaunchRefused(
                    StartRejection::LaunchPersistenceRefused,
                ));
            }
        };
        // The successor is owed until confirmed or proven to hold no
        // native effect. Reconciliation keeps that same request ID.
        if !keep_intent
            && let Some(predecessor) = profile.flow_id_option.clone()
            && self
                .store
                .owe_successor(SuccessorIntent {
                    faculty: faculty.clone(),
                    predecessor: crate::generated::memory::Predecessor(predecessor.0),
                    succession_cause: SuccessionCause::Replace,
                    launch_request_id: profile.launch_request_id.clone(),
                })
                .is_err()
        {
            return Output::ReplaceRejected(ReplaceRejection::LaunchRefused(
                StartRejection::LaunchPersistenceRefused,
            ));
        }
        drop(turn);
        let request = profile.launch_request_id.clone();
        let response = self.replace_with_order(profile, origin, ordered);
        let _turn = self.dispatch_gate.lock().unwrap_or_else(|e| e.into_inner());
        if matches!(self.store.successor_intent(&faculty), Ok(Some(intent))
            if intent.launch_request_id == request)
        {
            self.settle_owed(&faculty, &response);
        }
        response
    }

    fn launch_known(&self, launch_request_id: &str) -> bool {
        use crate::store::{RecordsLaunchOutcome, RecordsReplacement};
        !matches!(self.store.launch_attempt(launch_request_id), Ok(None))
            || !matches!(self.store.launch_outcome(launch_request_id), Ok(None))
            || !matches!(self.store.replacement(launch_request_id), Ok(None))
    }

    fn replace_as_ordered(
        &self,
        order: OrderedReplacement,
        metaflow: Metaflow,
        turn: std::sync::MutexGuard<'_, ()>,
    ) -> AtStop {
        use crate::store::overriding::DecidesParkedLaunches;
        if let Some(launch) = order.ordered_launch()
            && !matches!(
                self.store
                    .ordered_launch_admitted(&launch.launch_profile.launch_request_id),
                Ok(true)
            )
        {
            return AtStop::Kept(KeptAtStop::AwaitingLaunchDisposition);
        }
        let faculty = metaflow.faculty.clone();
        let _authority = self.store.effect_epochs.enter(&faculty);
        let Some(lock) = self.waking.hold(&faculty) else {
            return AtStop::Kept(KeptAtStop::Waking);
        };
        let mut lease = Some(lock);
        let ordered_request = order
            .ordered_launch()
            .map(|launch| launch.launch_profile.launch_request_id.clone());
        let processed_order = order.clone();
        eprintln!(
            "flow-nexus: flow {} rests; processing its ordered replacement",
            order.predecessor.0
        );
        let response = match order.replacement_order {
            // A restart takes the gate for its own steps and holds the
            // Faculty by its record: the waking lease is given back first.
            ReplacementOrder::Restart => {
                let _ = self.store.forget_ordered_replacement(&processed_order);
                drop(turn);
                drop(lease);
                let response = crate::restarting::RestartsFlows::restart_at_idle_event(
                    self,
                    &order.predecessor.0,
                );
                return match response {
                    Output::Restarted(_) => AtStop::Restarted(faculty),
                    response => AtStop::Kept(KeptAtStop::OrderedRefused(Box::new(response))),
                };
            }
            ReplacementOrder::Refresh(caller) => self.refresh_held(
                &faculty,
                metaflow,
                signal_flow::FlowId(order.predecessor.0),
                &caller,
                turn,
                lease.take().expect("ordered refresh owns its faculty"),
            ),
            ReplacementOrder::Launch(launch) => {
                drop(turn);
                let OrderedLaunch {
                    launch_profile,
                    origin,
                    ..
                } = *launch;
                self.replace_owed_with_order(launch_profile, origin, Some(&processed_order))
            }
        };
        let _turn = self.dispatch_gate.lock().unwrap_or_else(|e| e.into_inner());
        if EffectAuthority::revoked() {
            return AtStop::Kept(KeptAtStop::Unconfirmed);
        }
        if ordered_request
            .as_ref()
            .is_none_or(|request| matches!(self.store.pre_intent_claim_pending(request), Ok(false)))
        {
            let _ = self.store.forget_ordered_replacement(&processed_order);
        }
        drop(_turn);
        drop(lease);
        if ordered_request.is_some() {
            self.wake_deferred();
        }
        match response {
            Output::Refreshed(_) | Output::Replaced(_) => AtStop::Refreshed(faculty),
            // The successor started and receives; the predecessor's reap is
            // owed: the order was carried out.
            Output::ReapPending(pending) => AtStop::ReapPending(Box::new(pending)),
            response => AtStop::Kept(KeptAtStop::OrderedRefused(Box::new(response))),
        }
    }

    fn recover_ordered_replacements(&self) {
        let resting = {
            let _turn = self
                .dispatch_gate
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            let mut resting = Vec::new();
            for order in self.store.ordered_replacements().unwrap_or_default() {
                use crate::store::overriding::DecidesParkedLaunches;
                use crate::store::unbegun_launch::TracksUnbegunLaunches;
                if matches!(order.replacement_order, ReplacementOrder::Restart)
                    || self.permaflow_held(order.faculty.clone())
                    || order.ordered_launch().is_some_and(|launch| {
                        let request = &launch.launch_profile.launch_request_id;
                        !matches!(self.store.legacy_parked_unresolved(request), Ok(false))
                            || !matches!(self.store.pre_intent_claim_pending(request), Ok(false))
                            || (!self.launch_known(&request.0)
                                && !matches!(self.store.ordered_launch_admitted(request), Ok(true)))
                    })
                {
                    continue;
                }
                match self.store.metaflow(&order.faculty) {
                    Ok(Some(Metaflow {
                        state: flow_ethos::State::Awake(current),
                        ..
                    })) if current.0 == order.predecessor.0 => {
                        resting.push(current);
                    }
                    Ok(_) => self.reconcile_lost_order(&order, &_turn),
                    Err(_) => {}
                }
            }
            resting
        };
        // A flow that rests now has had its idle event; one that works is
        // kept for its next.
        for flow_id in resting {
            if self.rests_for_closing(&flow_id.0) {
                self.settle_stopped(&flow_id.0);
            }
        }
    }
}

impl PerformsWakeAndDrain for RunningNexus {
    fn wake(&self, _faculty: Faculty) -> Outcome {
        // The retired internal operation cannot confer Start authority.
        Outcome::Failed(Failed_Data::NotAwake)
    }

    fn drain(&self, faculty: Faculty) -> Outcome {
        let Some(lease) = self.waking.hold(&faculty) else {
            return Outcome::Failed(Failed_Data::NotAwake);
        };
        self.drain_held(faculty, &lease)
    }

    fn drain_all(&self, faculty: Faculty) -> Outcome {
        let Some(lease) = self.waking.hold(&faculty) else {
            return Outcome::Failed(Failed_Data::NotAwake);
        };
        self.drain_all_held(faculty, &lease)
    }
}

pub(crate) trait DrainsHeldSeats {
    /// With the metaflow's waking lease and no caller-held dispatch turn:
    /// hands the queue of the seat `faculty` is Awake as to its pane
    /// in one payload, oldest first, and records the pane writer's own
    /// result in the one store commit that takes those requests from the
    /// queue. Presented or Transported is Delivered and Uncertain is
    /// Uncertain, each final; a refused write leaves them queued.
    fn drain_held(&self, faculty: Faculty, lease: &WakingLease) -> Outcome;
    /// Hands over until the queue is empty or a hand-over takes nothing.
    fn drain_all_held(&self, faculty: Faculty, lease: &WakingLease) -> Outcome;
}

/// What a hand-over's requests are recorded as, read off the pane writer's
/// own result.
pub(crate) trait RecordsWriterResult {
    /// Delivered for Presented or Transported, naming the seat's session
    /// and `prompt`, the native prompt that took it; Uncertain for
    /// Uncertain.
    fn handed_over_state(&self, node: &FlowNode, prompt: String) -> signal_flow::DeliveryState;
}

impl RecordsWriterResult for meta_signal_flow::VisibleDelivery {
    fn handed_over_state(&self, node: &FlowNode, prompt: String) -> signal_flow::DeliveryState {
        match self.delivery_grade {
            meta_signal_flow::DeliveryGrade::Presented
            | meta_signal_flow::DeliveryGrade::Transported => {
                signal_flow::DeliveryState::Delivered(signal_flow::NativeReceipt {
                    harness_kind: node.harness_kind.clone(),
                    native_session_id: signal_flow::NativeSessionId(node.session_id.0.clone()),
                    native_prompt_id: signal_flow::NativePromptId(prompt),
                })
            }
            meta_signal_flow::DeliveryGrade::Uncertain => signal_flow::DeliveryState::Uncertain,
        }
    }
}

/// The native prompt a Claude seat's own UserPromptSubmit names, the word
/// a pane writer waits for: the id a Simplified seat's answer is read
/// after.
pub(crate) trait ReadsReportedPrompt {
    /// The prompt id of the flow's last submitted prompt its own session
    /// reported, of `digest` when one is named.
    fn reported_prompt(&self, flow_id: &str, digest: Option<&str>) -> Option<String>;
}

impl ReadsReportedPrompt for RunningNexus {
    fn reported_prompt(&self, flow_id: &str, digest: Option<&str>) -> Option<String> {
        self.store
            .events(flow_id)
            .ok()
            .flatten()?
            .into_iter()
            .rev()
            .find_map(|event| match event {
                RecordedHarnessEvent::PromptSubmitted(prompt)
                    if self.correlated_prompt(flow_id, &prompt)
                        && digest.is_none_or(|digest| prompt.prompt_sha256.0 == digest) =>
                {
                    prompt.prompt_id_option.map(|prompt_id| prompt_id.0)
                }
                _ => None,
            })
    }
}

impl DrainsHeldSeats for RunningNexus {
    fn drain_held(&self, faculty: Faculty, lease: &WakingLease) -> Outcome {
        use crate::store::down::RecordsDown;
        let (flow_id, node, cohort, typing_idempotency_key, digest, request) = {
            let _turn = self
                .dispatch_gate
                .lock()
                .unwrap_or_else(|error| error.into_inner());
            match self.store.down(&faculty) {
                Ok(None) => {}
                Ok(Some(_)) => return Outcome::Failed(Failed_Data::NotAwake),
                Err(_) => return Outcome::Failed(Failed_Data::StoreRefused),
            }
            use crate::registering::ObservesForeignRegistration;
            use crate::registering::RegistrationPresence::{Local, Visitor};
            if !matches!(self.faculty_registration(&faculty), Ok(Local | Visitor)) {
                return Outcome::Failed(Failed_Data::NotAwake);
            }
            if self.permaflow_held(faculty.clone()) || self.held() {
                return Outcome::Drained(Vec::new());
            }
            match self.store.stored_metaflow_lock(&faculty) {
                Ok(None) => {}
                Ok(Some(_)) => return Outcome::Drained(Vec::new()),
                Err(_) => return Outcome::Failed(Failed_Data::StoreRefused),
            }
            let flow_id = match self.store.metaflow(&faculty) {
                Ok(Some(Metaflow {
                    state: flow_ethos::State::Awake(flow_id),
                    ..
                })) => flow_id,
                Ok(_) => return Outcome::Failed(Failed_Data::NotAwake),
                Err(_) => return Outcome::Failed(Failed_Data::StoreRefused),
            };
            use crate::generated::memory::SeatStanding;
            use crate::store::current_seat::SeatDecision;
            match self.store.seat_decision(&flow_id.0) {
                Ok(SeatDecision::Observed(SeatStanding::Alive(_))) => {}
                Ok(SeatDecision::Observed(SeatStanding::Ended)) => {
                    return Outcome::Failed(Failed_Data::NotAwake);
                }
                Ok(SeatDecision::NoRecord) if self.waits_for_first_input(&flow_id.0) => {}
                Ok(SeatDecision::NoRecord) => return Outcome::Failed(Failed_Data::NoRecord),
                Err(_) => return Outcome::Failed(Failed_Data::StoreRefused),
            }
            let node = match self.store.flow_node(&flow_id.0) {
                Ok(Some(node)) => node,
                _ => return Outcome::Failed(Failed_Data::StoreRefused),
            };
            // A simplified seat's answer to the input it was bound to is queued
            // once its transcript shows it, so the binding is free for the
            // request now oldest.
            self.queue_simplified_answer(&flow_id.0);
            let queue = match self.store.metaflow(&faculty) {
                Ok(Some(metaflow)) => metaflow.queue,
                _ => return Outcome::Failed(Failed_Data::StoreRefused),
            };
            let Some(oldest) = queue.0.first().cloned() else {
                return Outcome::Drained(Vec::new());
            };
            if self.store.pane_input_waits_for_reply(&oldest.request_id)
                || matches!(
                    self.store
                        .queue_request_state(&oldest.delivery_id.record_key()),
                    Ok(Some(RequestState::InFlight))
                )
            {
                return Outcome::WaitingForTurn(oldest.delivery_id);
            }
            let simplified = self
                .last_launch_profile(&flow_id.0)
                .is_some_and(|profile| profile.flow_kind == signal_flow::FlowKind::Simplified);
            let dry = simplified && self.waits_for_first_input(&flow_id.0);
            let cohort: Vec<QueueEntry> = if dry {
                let through = queue
                    .0
                    .iter()
                    .position(WakesSleepingPermaflow::wakes_sleeping_permaflow)
                    .map_or(1, |index| index + 1);
                queue.0.iter().take(through).cloned().collect()
            } else if simplified {
                vec![oldest.clone()]
            } else {
                queue
                    .0
                    .into_iter()
                    .take_while(|entry| !self.store.pane_input_waits_for_reply(&entry.request_id))
                    .collect()
            };
            let response_input = cohort.iter().find(|entry| {
                matches!(
                    &entry.message,
                    signal_flow::Message::HardAbrupt(
                        signal_flow::Request::Order(_)
                            | signal_flow::Request::Question(_)
                            | signal_flow::Request::Living(_)
                            | signal_flow::Request::Task(_)
                    ) | signal_flow::Message::MiddleAbrupt(
                        signal_flow::Request::Order(_)
                            | signal_flow::Request::Question(_)
                            | signal_flow::Request::Living(_)
                            | signal_flow::Request::Task(_)
                    ) | signal_flow::Message::Soft(
                        signal_flow::Request::Order(_)
                            | signal_flow::Request::Question(_)
                            | signal_flow::Request::Living(_)
                            | signal_flow::Request::Task(_)
                    )
                )
            });
            if simplified
                && let Some(response_input) = response_input
                && let signal_flow::SentBy::Sender(recipient) = &response_input.sent_by
            {
                let binding = SimplifiedReplyBinding {
                    flow_id: flow_id.clone(),
                    input_delivery_id: crate::generated::memory::InputDeliveryId(
                        response_input.delivery_id,
                    ),
                    source: crate::generated::memory::Source(faculty.clone()),
                    recipient: crate::generated::memory::Recipient(recipient.clone()),
                    completed: crate::generated::memory::Completed(false),
                };
                if self.store.bind_simplified_reply(binding).is_err() {
                    return Outcome::WaitingForTurn(response_input.delivery_id);
                }
            }
            // One Waking carries the whole cohort, each a Reading under its own
            // id and sender, no priority shown. Every priority uses the same
            // pane delivery; only a cohort containing HardAbrupt interrupts a
            // working seat.
            use crate::message_projection::{ProjectsReading, ReadsAsSender};
            let waking = cohort
                .iter()
                .map(ProjectsReading::reading)
                .collect::<Vec<_>>();
            let message_sender = oldest.sent_by.message_sender();
            let letter = meta_signal_flow::Letter {
                message_sender,
                content: meta_signal_flow::Content::Waking(waking),
            };
            let message = if let Some(pushed) = lease.pushed() {
                // A Push delivers the whole queue at the priority it names.
                match pushed {
                    signal_flow::Priority::HardAbrupt => {
                        meta_signal_flow::Message::HardAbrupt(letter)
                    }
                    signal_flow::Priority::MiddleAbrupt => {
                        meta_signal_flow::Message::MiddleAbrupt(letter)
                    }
                    signal_flow::Priority::Soft => meta_signal_flow::Message::Soft(letter),
                }
            } else if cohort
                .iter()
                .any(|entry| matches!(entry.message, signal_flow::Message::HardAbrupt(_)))
            {
                meta_signal_flow::Message::HardAbrupt(letter)
            } else if cohort
                .iter()
                .any(|entry| matches!(entry.message, signal_flow::Message::MiddleAbrupt(_)))
            {
                meta_signal_flow::Message::MiddleAbrupt(letter)
            } else {
                meta_signal_flow::Message::Soft(letter)
            };
            // A Dry batch is one native first-input write named by the
            // request that asks; older Notices keep their own logical ids
            // inside the ordered cohort. Other writes retain the oldest id.
            let typing_idempotency_key = if dry {
                cohort
                    .iter()
                    .find(|entry| entry.wakes_sleeping_permaflow())
                    .map(|entry| entry.delivery_id.record_key())
                    .unwrap_or_else(|| oldest.delivery_id.record_key())
            } else {
                oldest.delivery_id.record_key()
            };
            let digest = {
                use crate::delivery::body::{RendersPaneText, ShowsPaneText};
                use flow_native::DigestsPrompt;
                message.pane_text().as_str().prompt_sha256()
            };
            let request = meta_signal_flow::DeliveryRequest {
                typing_idempotency_key: meta_signal_flow::TypingIdempotencyKey(
                    typing_idempotency_key.clone(),
                ),
                flow_id: flow_id.clone(),
                message,
            };
            if !matches!(
                self.store.begin_queue_write(&faculty, &flow_id.0, &cohort),
                Ok(true)
            ) {
                return Outcome::Failed(Failed_Data::StoreRefused);
            }
            (
                flow_id,
                node,
                cohort,
                typing_idempotency_key,
                digest,
                request,
            )
        };
        let state = match self.deliver_while_waking(request, lease) {
            meta_signal_flow::Output::MessageTyped(delivery) => {
                // A Claude seat that took the text named its prompt in its
                // UserPromptSubmit. Other hand-overs use the pane write id.
                let prompt = match (&delivery.delivery_grade, &node.harness_kind) {
                    (meta_signal_flow::DeliveryGrade::Presented, HarnessKind::Claude) => {
                        self.reported_prompt(&flow_id.0, Some(&digest))
                    }
                    _ => None,
                }
                .unwrap_or(typing_idempotency_key);
                Some(delivery.handed_over_state(&node, prompt))
            }
            refused => {
                eprintln!(
                    "flow-nexus: HerdrRefused flow={} delivery={typing_idempotency_key} outcome={refused:?}; it stays queued",
                    flow_id.0
                );
                None
            }
        };
        let _turn = self
            .dispatch_gate
            .lock()
            .unwrap_or_else(|error| error.into_inner());
        let rejected = state.is_none();
        match self
            .store
            .finish_queue_write(&faculty, &flow_id.0, &cohort, state)
        {
            Ok(true) if rejected => Outcome::Failed(Failed_Data::HerdrRefused),
            Ok(true) => Outcome::Drained(cohort),
            answer => {
                eprintln!(
                    "flow-nexus: pane write outcome for flow {} was not recorded: {answer:?}; it stays in flight",
                    flow_id.0
                );
                Outcome::Failed(Failed_Data::StoreRefused)
            }
        }
    }

    fn drain_all_held(&self, faculty: Faculty, lease: &WakingLease) -> Outcome {
        let mut delivered = Vec::new();
        loop {
            match self.drain_held(faculty.clone(), lease) {
                Outcome::Drained(entries) if entries.is_empty() => {
                    return Outcome::Drained(delivered);
                }
                Outcome::Drained(mut entries) => delivered.append(&mut entries),
                outcome if delivered.is_empty() => return outcome,
                _ => return Outcome::Drained(delivered),
            }
        }
    }
}

impl WakesInParts for RunningNexus {
    fn last_launch_profile(&self, flow_id: &str) -> Option<LaunchProfile> {
        let launch_request_id = self.store.launch_requests_bound_to(flow_id).ok()?.pop()?;
        self.store
            .composable_launch_profile(&launch_request_id)
            .ok()
            .flatten()
    }

    fn close_at_rest(&self, flow_id: &str, node: &FlowNode) -> Result<(), Box<Outcome>> {
        let HerdrRouteSelection::Available(route) = &node.herdr_route_selection else {
            return Err(Box::new(Outcome::Failed(Failed_Data::HerdrRefused)));
        };
        let closed = {
            let _lease = self.pane_leases.hold(route);
            self.perform(Operation::Close(node.clone()))
        };
        if closed != Outcome::Closed {
            return Err(Box::new(closed));
        }
        let recorded = self.perform(Operation::Record(Record_Data::Stopped(
            signal_flow::FlowId(flow_id.to_owned()),
        )));
        if recorded != Outcome::Recorded {
            return Err(Box::new(recorded));
        }
        Ok(())
    }

    fn refresh_successor_first(
        &self,
        flow_id: &str,
        metaflow: &Metaflow,
        cause: SuccessionCause,
    ) -> AtStop {
        use crate::launching::SettlesRefusedClaudeLaunches;
        use crate::store::{AnswersLaunchOutcome, RecordsLaunchOutcome};
        let faculty = metaflow.faculty.clone();
        // A refused Claude launch of this faculty whose pane and harness are
        // shown gone is settled first, off the dispatch turn: its successor
        // intent can then be retired below, and this Refresh launch anew.
        self.resume_refused_claude_launches(&faculty);
        let response = {
            let turn = self
                .dispatch_gate
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            let _authority = self.store.effect_epochs.enter(&faculty);
            if EffectAuthority::revoked()
                || !matches!(self.store.metaflow(&faculty), Ok(Some(current))
                    if current.state == flow_ethos::State::Awake(FlowId(flow_id.into())))
            {
                return AtStop::Kept(KeptAtStop::Unconfirmed);
            }
            let Some(in_flight) = self.refreshing.hold(&faculty) else {
                return AtStop::Kept(KeptAtStop::Waking);
            };
            let mut existing = match self.store.successor_intent(&faculty) {
                Ok(intent) => intent,
                Err(_) => return AtStop::Kept(KeptAtStop::StoreUnreadable),
            };
            if cause.is_automatic_refresh() {
                match self.automatic_successor_allowed(&faculty) {
                    Ok(true) => {}
                    Ok(false) => {
                        return match existing
                            .as_ref()
                            .filter(|intent| intent.succession_cause.is_automatic_refresh())
                            .map_or(Ok(()), |intent| self.forget_pre_native_successor(intent))
                        {
                            Ok(()) => AtStop::Idle,
                            Err(_) => AtStop::Kept(KeptAtStop::StoreUnreadable),
                        };
                    }
                    Err(_) => return AtStop::Kept(KeptAtStop::StoreUnreadable),
                }
            }
            if let Some(intent) = existing.as_ref()
                && (intent.predecessor.0 != flow_id
                    || intent.launch_request_id.0.is_empty()
                    || !(intent.succession_cause.is_automatic_refresh()
                        || matches!(intent.succession_cause, SuccessionCause::Ordered(_))))
            {
                if self.forget_pre_native_successor(intent).is_err() {
                    return AtStop::Kept(KeptAtStop::StoreUnreadable);
                }
                match self.store.successor_intent(&faculty) {
                    Ok(None) => existing = None,
                    Ok(Some(_)) => return AtStop::Kept(KeptAtStop::Unconfirmed),
                    Err(_) => return AtStop::Kept(KeptAtStop::StoreUnreadable),
                }
            }
            // A refusal stored for the intent answered its own request, never
            // this one. The intent is retired once its custody is proven
            // clear, and this Refresh launches under a new request; until
            // then it stays owed, and nothing is launched.
            if let Some(intent) = existing.as_ref() {
                match self.retire_refused_successor(intent) {
                    Ok(RefusedSuccessor::NotRefused) => {}
                    Ok(RefusedSuccessor::Retired) => existing = None,
                    Ok(RefusedSuccessor::Unsettled) => {
                        return AtStop::Kept(KeptAtStop::RefreshLaunchUnsettled(
                            intent.launch_request_id.clone(),
                        ));
                    }
                    Err(_) => return AtStop::Kept(KeptAtStop::StoreUnreadable),
                }
            }
            let launch = if let Some(intent) = existing {
                let attempt = match self.successor_attempt(&intent) {
                    Ok(attempt) => attempt,
                    Err(_) => return AtStop::Kept(KeptAtStop::StoreUnreadable),
                };
                match self.store.launch_outcome(&intent.launch_request_id.0) {
                    Ok(Some(outcome)) => Err(outcome.response(&self.store)),
                    Ok(None) => {
                        // An explicit caller can take up a plain threshold
                        // refresh under its existing identity. Emergency
                        // provenance survives once native custody may exist.
                        let Ok(reservation_clear) =
                            self.store.reservation_clear(&intent.launch_request_id)
                        else {
                            return AtStop::Kept(KeptAtStop::StoreUnreadable);
                        };
                        let pre_native = match attempt.as_ref() {
                            Some(attempt) => match self.store.launch_was_unissued(attempt) {
                                Ok(value) => value,
                                Err(_) => return AtStop::Kept(KeptAtStop::StoreUnreadable),
                            },
                            None => true,
                        };
                        if reservation_clear
                            && matches!(&cause, SuccessionCause::Ordered(_))
                            && (intent.succession_cause == SuccessionCause::Refresh
                                || (pre_native && intent.succession_cause.is_automatic_refresh()))
                            && self
                                .store
                                .owe_successor(SuccessorIntent {
                                    succession_cause: cause,
                                    ..intent.clone()
                                })
                                .is_err()
                        {
                            return AtStop::Kept(KeptAtStop::StoreUnreadable);
                        }
                        match attempt {
                            // Never mint a second ID around an issued launch.
                            // Its exact profile and origin are also immutable.
                            Some(attempt) => Ok((attempt.launch_profile, attempt.origin)),
                            None => {
                                let Some(profile) = self.successor_profile(
                                    flow_id,
                                    metaflow,
                                    intent.launch_request_id.0,
                                ) else {
                                    return AtStop::Kept(KeptAtStop::RefreshUnplaceable);
                                };
                                Ok((profile, Origin::Unbound))
                            }
                        }
                    }
                    Err(_) => return AtStop::Kept(KeptAtStop::StoreUnreadable),
                }
            } else {
                let Some(profile) = self.successor_profile(
                    flow_id,
                    metaflow,
                    crate::sending::MintsId::minted_id("refresh"),
                ) else {
                    return AtStop::Kept(KeptAtStop::RefreshUnplaceable);
                };
                let intent = SuccessorIntent {
                    faculty: faculty.clone(),
                    predecessor: crate::generated::memory::Predecessor(flow_id.to_owned()),
                    succession_cause: cause,
                    launch_request_id: profile.launch_request_id.clone(),
                };
                if self.store.owe_successor(intent).is_err() {
                    return AtStop::Kept(KeptAtStop::StoreUnreadable);
                }
                Ok((profile, Origin::Unbound))
            };
            // The per-faculty fence and its exact durable successor are
            // published together. Release global admission before native
            // work; this faculty's input waits behind the per-faculty lease.
            drop(turn);
            let response = match launch {
                Ok((profile, origin)) => self.replace(profile, origin),
                Err(answered) => answered,
            };
            // Reacquire admission authority for the durable handoff.  A Send
            // may have entered the faculty queue while native replacement ran;
            // settling the exact successor and releasing its fence must be
            // serialized with that admission.
            let settle_turn = self
                .dispatch_gate
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            let revoked = EffectAuthority::revoked();
            if !revoked {
                self.settle_owed(&faculty, &response);
            }
            // Drop admission authority before releasing this dispatch turn.
            drop(in_flight);
            drop(settle_turn);
            if revoked {
                return AtStop::Kept(KeptAtStop::Unconfirmed);
            }
            response
        };
        match response {
            Output::Replaced(_) => AtStop::Refreshed(faculty),
            // The successor is confirmed and receiving; its predecessor's
            // reap is owed.
            Output::ReapPending(pending) => AtStop::ReapPending(Box::new(pending)),
            response => AtStop::Kept(KeptAtStop::RefreshLaunchRefused(Box::new(response))),
        }
    }

    fn successor_profile(
        &self,
        flow_id: &str,
        metaflow: &Metaflow,
        launch_request_id: String,
    ) -> Option<LaunchProfile> {
        let faculty = metaflow.faculty.clone();
        // The successor's context is the running metaflow's declaration.
        use crate::launching::NamesLaunchSession;
        use crate::store::remembering_depth::ReadsRememberingDepth;
        let declaration = self.store.metaflow_declaration(&faculty).ok().flatten()?;
        let session = self.launch_session().ok()?;
        let model = self.store.configured_model(&faculty).ok().flatten()?;
        let seat = FreshSeat {
            faculty: faculty.clone(),
            launch_request_id,
            model_name: model,
            effort: self.store.configured_effort(&faculty).ok()?,
            herdr_session_name: session.0,
            system_modules: declaration.system_modules,
            prompt_modules: declaration.prompt_modules,
            leave_outs_option: None,
            flow_kind: declaration.flow_kind,
            tool_set: declaration.tool_set,
            prompt: "".with_purpose(&declaration.purpose.0),
            remembering_depth: self.store.remembering_depth().ok()?,
        };
        let mut profile = seat.fresh_profile();
        profile.flow_id_option = Some(signal_flow::FlowId(flow_id.to_owned()));
        Some(profile)
    }

    fn successor_refused(&self, flow_id: &str, reason: &KeptAtStop) {
        use crate::delivery::DeliversMessages;
        use crate::store::logical_delivery::RecordsLogicalDeliveries;
        let faculty = match self.store.metaflow_awake_as(flow_id) {
            Ok(Some(metaflow)) => metaflow.faculty,
            _ => return,
        };
        // A standing refusal is reported once. The kept seat still drains.
        let first = self.refresh_refusals.note(flow_id);
        let harness = self
            .store
            .flow_node(flow_id)
            .ok()
            .flatten()
            .map(|node| node.harness_kind);
        let past = matches!(
            self.store.threshold_standing(flow_id),
            Ok(crate::store::context::ThresholdStanding::Past { .. })
        );
        let compact = first && past && harness == Some(HarnessKind::Claude);
        let drain_due = {
            let _turn = self
                .dispatch_gate
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            if first {
                match self.store.configured_investigator() {
                    Ok(Some(investigator)) => {
                        let fault = format!(
                            "Investigate the refused successor for {faculty:?}, flow {flow_id}: {reason:?}.",
                        );
                        match self.store.accept_logical_delivery(
                            &investigator,
                            signal_flow::SentBy::Flow,
                            flow_ethos::Delivery::Wake,
                            signal_flow::Message::Soft(signal_flow::Request::Order(fault)),
                            None,
                        ) {
                            Ok(signal_flow::PrivateSendResponse::SendAccepted(_)) => {
                                // If the investigator is this seat, its drain below
                                // carries the order under the effect already held.
                                if investigator != faculty {
                                    self.defer_wake(investigator);
                                }
                            }
                            refusal => eprintln!(
                                "flow-nexus: investigator fault for {flow_id} was not queued: {refusal:?}"
                            ),
                        }
                    }
                    Ok(None) => eprintln!(
                        "flow-nexus: investigator is not configured; successor fault for {flow_id} stays in the log"
                    ),
                    Err(error) => eprintln!(
                        "flow-nexus: investigator unreadable; successor fault for {flow_id} stays in the log: {error}"
                    ),
                }
            }
            matches!(
                self.store.metaflow(&faculty),
                Ok(Some(metaflow)) if self.due_at_rest(&metaflow.queue.0)
            )
        };
        if drain_due {
            let _ = self.perform(Operation::Drain(faculty.clone()));
        }
        {
            let _turn = self
                .dispatch_gate
                .lock()
                .unwrap_or_else(|error| error.into_inner());
            // The compaction types into the pane and may record the flow
            // Exited when its pane is gone: it runs under the same gate hold,
            // as a meta Command does (the gate is not reentrant, and
            // `command` takes none itself).
            if compact
                && matches!(
                    self.store.refresh_mode(&faculty),
                    Ok(meta_signal_flow::RefreshMode::Automatic)
                )
            {
                let compacted = self.command(meta_signal_flow::CommandRequest {
                    flow_id: signal_flow::FlowId(flow_id.to_owned()),
                    harness_command_kind: meta_signal_flow::HarnessCommandKind::Compact,
                });
                eprintln!("flow-nexus: the kept flow {flow_id}, past its threshold: {compacted:?}");
            }
        }
    }

    fn settle_owed(&self, faculty: &Faculty, response: &Output) {
        if EffectAuthority::revoked() {
            return;
        }
        match response {
            Output::LaunchPending(_) | Output::StartAmbiguous(_) => {}
            _ => {
                if let Ok(Some(intent)) = self.store.successor_intent(faculty) {
                    let _ = self.forget_pre_native_successor(&intent);
                }
            }
        }
    }

    fn take_up_owed(&self, intent: SuccessorIntent) -> AtStop {
        let faculty = intent.faculty.clone();
        use crate::generated::overriding::SerializesPermaflowEffects;
        use crate::registering::ObservesForeignRegistration;
        use crate::store::down::RecordsDown;
        use crate::store::ordered_replacement::OwedOrderedDecision;
        let _authority = self.store.effect_epochs.enter(&faculty);
        let _effect = self.waking.effect(faculty.clone());
        let (lock, metaflow) = {
            let _turn = self.dispatch_gate.lock().unwrap_or_else(|e| e.into_inner());
            if !matches!(self.store.down(&faculty), Ok(None))
                || self.held()
                || self.permaflow_held(faculty.clone())
            {
                return AtStop::Idle;
            }
            // A live successor owns this intent even before it reserves a
            // native launch. Do not decide that its queue can be rejected
            // or its intent forgotten until admission excludes that owner.
            if self.refreshing.is_waking(&faculty) {
                return AtStop::Kept(KeptAtStop::Waking);
            }
            let Some(lock) = self.waking.hold(&faculty) else {
                return AtStop::Kept(KeptAtStop::Waking);
            };
            let Some(_launch_effect) = self.launch_calls.try_effect(&intent.launch_request_id.0)
            else {
                return AtStop::Kept(KeptAtStop::Waking);
            };
            match self.store.successor_intent(&faculty) {
                Ok(current) if current.as_ref() == Some(&intent) => {}
                Ok(_) => return AtStop::Idle,
                Err(_) => return AtStop::Kept(KeptAtStop::StoreUnreadable),
            }
            match self.observes_foreign_registration(&faculty) {
                Ok(false) => {}
                Ok(true) => return AtStop::Kept(KeptAtStop::NotAwake),
                Err(_) => return AtStop::Kept(KeptAtStop::StoreUnreadable),
            }
            #[cfg(test)]
            {
                use crate::test_faults::PausesOwedReconciliation;
                self.store.faults.await_owed_reconciliation();
            }
            let metaflow = match self.store.reconcile_owed_order(&intent) {
                // Use the same fenced snapshot that decided not to retire.
                // Ended after it still cannot authorize a first effect.
                Ok(OwedOrderedDecision::Awake(metaflow)) => metaflow,
                Ok(OwedOrderedDecision::Preserve) => return AtStop::Idle,
                Ok(OwedOrderedDecision::Lost) => {
                    // Retire only eligible order custody; existing recovery
                    // preserves other custody and rejects the exact Down
                    // queue before giving up its successor obligation.
                    return match self.forget_pre_native_successor(&intent) {
                        Ok(()) => AtStop::Idle,
                        Err(_) => AtStop::Kept(KeptAtStop::StoreUnreadable),
                    };
                }
                Ok(OwedOrderedDecision::NoMatchingOrder) => match self.store.metaflow(&faculty) {
                    Ok(Some(metaflow))
                        if matches!(&metaflow.state, flow_ethos::State::Awake(id)
                            if id.0 == intent.predecessor.0) =>
                    {
                        metaflow
                    }
                    Ok(_) => {
                        return match self.forget_pre_native_successor(&intent) {
                            Ok(()) => AtStop::Idle,
                            Err(_) => AtStop::Kept(KeptAtStop::StoreUnreadable),
                        };
                    }
                    Err(_) => return AtStop::Kept(KeptAtStop::StoreUnreadable),
                },
                Err(_) => return AtStop::Kept(KeptAtStop::StoreUnreadable),
            };
            let allowed = if intent.succession_cause == SuccessionCause::Exit {
                Ok(false)
            } else if intent.succession_cause.is_automatic_refresh() {
                self.automatic_successor_allowed(&faculty)
            } else {
                Ok(true)
            };
            match allowed {
                // Give back the exact probe before the launch takes its
                // own effect lease; retain the faculty lease throughout.
                Ok(true) => (lock, metaflow),
                Ok(false) => {
                    return match self.forget_pre_native_successor(&intent) {
                        Ok(()) => AtStop::Idle,
                        Err(_) => AtStop::Kept(KeptAtStop::StoreUnreadable),
                    };
                }
                Err(_) => return AtStop::Kept(KeptAtStop::StoreUnreadable),
            }
        };
        // A refusal stored for the owed successor answered its own request
        // and is not replayed as a new one. Once a refused Claude launch is
        // shown gone, off the dispatch turn, the intent is retired; nothing
        // is launched for it here either way.
        match self.launch_refused(&intent.launch_request_id) {
            Ok(false) => {}
            Ok(true) => {
                use crate::launching::SettlesRefusedClaudeLaunches;
                self.resume_refused_claude_launches(&faculty);
                let _turn = self.dispatch_gate.lock().unwrap_or_else(|e| e.into_inner());
                if EffectAuthority::revoked() {
                    return AtStop::Kept(KeptAtStop::Unconfirmed);
                }
                match self.store.successor_intent(&faculty) {
                    Ok(current) if current.as_ref() == Some(&intent) => {}
                    Ok(_) => return AtStop::Idle,
                    Err(_) => return AtStop::Kept(KeptAtStop::StoreUnreadable),
                }
                return match self.retire_refused_successor(&intent) {
                    Ok(RefusedSuccessor::NotRefused | RefusedSuccessor::Retired) => AtStop::Idle,
                    Ok(RefusedSuccessor::Unsettled) => AtStop::Kept(
                        KeptAtStop::RefreshLaunchUnsettled(intent.launch_request_id.clone()),
                    ),
                    Err(_) => AtStop::Kept(KeptAtStop::StoreUnreadable),
                };
            }
            Err(_) => return AtStop::Kept(KeptAtStop::StoreUnreadable),
        }
        let taken = match intent.succession_cause {
            SuccessionCause::Replace => {
                use crate::store::{AnswersLaunchOutcome, RecordsLaunchOutcome};
                let turn = self
                    .dispatch_gate
                    .lock()
                    .unwrap_or_else(|poisoned| poisoned.into_inner());
                let attempt = match self.successor_attempt(&intent) {
                    Ok(Some(attempt)) => attempt,
                    // A Replace whose launch was never recorded started
                    // nothing: its predecessor was never touched.
                    Ok(None) => {
                        let _ = self.forget_pre_native_successor(&intent);
                        return AtStop::Kept(KeptAtStop::Unconfirmed);
                    }
                    Err(_) => return AtStop::Kept(KeptAtStop::StoreUnreadable),
                };
                let outcome = match self.store.launch_outcome(&intent.launch_request_id.0) {
                    Ok(outcome) => outcome,
                    Err(_) => return AtStop::Kept(KeptAtStop::StoreUnreadable),
                };
                let order = match self
                    .store
                    .ordered_launch_request(&intent.launch_request_id.0)
                {
                    Ok(order) => order,
                    Err(_) => return AtStop::Kept(KeptAtStop::StoreUnreadable),
                };
                drop(turn);
                let response = match outcome {
                    Some(outcome) => outcome.response(&self.store),
                    None => self.replace_with_order(
                        attempt.launch_profile,
                        attempt.origin,
                        order.as_ref(),
                    ),
                };
                let _turn = self.dispatch_gate.lock().unwrap_or_else(|e| e.into_inner());
                if matches!(self.store.successor_intent(&faculty), Ok(Some(current)) if current == intent)
                {
                    self.settle_owed(&faculty, &response);
                }
                match response {
                    Output::Replaced(_) => AtStop::Refreshed(faculty),
                    Output::ReapPending(pending) => AtStop::ReapPending(Box::new(pending)),
                    response => AtStop::Kept(KeptAtStop::RefreshLaunchRefused(Box::new(response))),
                }
            }
            cause => self.refresh_successor_first(&intent.predecessor.0, &metaflow, cause),
        };
        drop(lock);
        if EffectAuthority::revoked() {
            return AtStop::Kept(KeptAtStop::Unconfirmed);
        }
        self.wake_deferred();
        taken
    }

    fn settle_rested(&self, flow_id: &str, session: &str, live_idle_edge: bool) -> AtStop {
        if matches!(self.store.flow_node(flow_id), Ok(Some(node)) if node.session_id.0 != session) {
            return AtStop::Kept(KeptAtStop::OtherSession);
        }
        crate::context_warnings::ObservesClaudeContext::observe_claude_context(self, flow_id);
        // Whether the flow was sent its handover warning before this idle
        // event: one warned only by this event's own reminder pass has yet
        // to read it, and is refreshed at its next idle event.
        let warned = {
            use crate::store::handover_reminders::SchedulesHandoverReminders;
            match self.store.metaflow_awake_as(flow_id) {
                Ok(Some(metaflow)) => self
                    .store
                    .warned(&metaflow.faculty, flow_id)
                    .unwrap_or(false),
                _ => false,
            }
        };
        // The stop measurement is the warning-window opening witness. Run the
        // ordinary reminder admission now; the worker remains responsible for
        // anchored repeats and recovery after a restart.
        use crate::handover_reminding::RemindsHandoverCallers;
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|duration| duration.as_secs() as i64)
            .unwrap_or_default();
        self.send_due_handover_reminders(now);
        if !self.rests_now(flow_id) {
            return AtStop::Kept(KeptAtStop::InTurn);
        }
        let turn = self
            .dispatch_gate
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let metaflow = match self.store.metaflow_awake_as(flow_id) {
            Ok(Some(metaflow)) => metaflow,
            Ok(None) => return AtStop::Kept(KeptAtStop::NotAwake),
            Err(_) => return AtStop::Kept(KeptAtStop::StoreUnreadable),
        };
        // A seat whose launch is not yet confirmed only holds its Faculty:
        // it is not drained until confirmation keeps it.
        match self.store.faculty_hold(flow_id) {
            Ok(None) => {}
            Ok(Some(_)) => return AtStop::Kept(KeptAtStop::Unconfirmed),
            Err(_) => return AtStop::Kept(KeptAtStop::StoreUnreadable),
        }
        let faculty = metaflow.faculty.clone();
        if self.waking.is_waking(&faculty) {
            return AtStop::Kept(KeptAtStop::Waking);
        }
        // The flow's rest bears on what its launch still owes: each reap it
        // follows and the handover at its Faculty, taken up once, in the
        // store alone; a reap's pane step is the worker's, armed again here.
        crate::reaping::TakesUpObligations::take_up_at_rest(self, flow_id);
        let stored_node = match self.store.flow_node(flow_id) {
            Ok(Some(node)) if node.session_id.0 == session => node,
            Ok(Some(_)) => return AtStop::Kept(KeptAtStop::OtherSession),
            Ok(None) => return AtStop::Kept(KeptAtStop::UnknownFlow),
            Err(_) => return AtStop::Kept(KeptAtStop::StoreUnreadable),
        };
        let node = self.herdr.refresh_route(stored_node);
        let continuity = match self.store.continuity(&faculty) {
            Ok(continuity) => continuity,
            Err(_) => return AtStop::Kept(KeptAtStop::StoreUnreadable),
        };
        // A replacement ordered from outside is carried out once the seat
        // rests; until then the seat is handed what it is sent. A Refresh or
        // a Restart ordered is carried out at this idle event, its
        // background work ended, as a refresh past the threshold is.
        let ordered = match self.store.ordered_replacement(&faculty) {
            Ok(order) => order.filter(|order| order.predecessor.0 == flow_id),
            Err(_) => return AtStop::Kept(KeptAtStop::StoreUnreadable),
        };
        if !self.rests_now(flow_id) {
            return AtStop::Kept(KeptAtStop::InTurn);
        }
        let closable = self.rests_for_closing(flow_id);
        if closable
            && let Some(order) = ordered
            && (live_idle_edge || !matches!(order.replacement_order, ReplacementOrder::Restart))
        {
            return self.replace_as_ordered(order, metaflow, turn);
        }
        // The warning's own delivery is not proof that the harness has
        // started a turn. Do not sleep or auto-refresh it on this very
        // rest; wait for its next authoritative rest edge.
        use crate::store::handover_reminders::SchedulesHandoverReminders;
        if continuity == Continuity::Maintained && !warned {
            match self.store.warned(&faculty, flow_id) {
                Ok(true) => return AtStop::Idle,
                Ok(false) => {}
                Err(_) => return AtStop::Kept(KeptAtStop::StoreUnreadable),
            }
        }
        if continuity == Continuity::Maintained {
            let Some(refresh_due) = self.refresh_standing(flow_id, &faculty, warned) else {
                return AtStop::Kept(KeptAtStop::StoreUnreadable);
            };
            if refresh_due {
                if !closable {
                    return AtStop::Idle;
                }
                let _authority = self.store.effect_epochs.enter(&faculty);
                let Some(refreshing) = self.waking.hold(&faculty) else {
                    return AtStop::Kept(KeptAtStop::Waking);
                };
                drop(turn);
                let refreshed =
                    self.refresh_successor_first(flow_id, &metaflow, SuccessionCause::Refresh);
                drop(refreshing);
                if EffectAuthority::revoked() {
                    return AtStop::Kept(KeptAtStop::Unconfirmed);
                }
                self.wake_deferred();
                return refreshed;
            }
        }
        // A simplified seat's answer is queued before the seat is handed
        // more or sleeps.
        self.queue_simplified_answer(flow_id);
        // Only work due at rest starts the running seat's next turn;
        // Soft Notices alone do not require another turn.
        let metaflow = match self.store.metaflow(&faculty) {
            Ok(Some(metaflow)) => metaflow,
            _ => return AtStop::Kept(KeptAtStop::StoreUnreadable),
        };
        if self.due_at_rest(&metaflow.queue.0) {
            let Some(lease) = self.waking.hold(&faculty) else {
                return AtStop::Kept(KeptAtStop::Waking);
            };
            drop(turn);
            let handed = self.drain_held(faculty.clone(), &lease);
            return match handed {
                Outcome::Drained(mut typed) if !typed.is_empty() => {
                    self.drain_due_held(&faculty, lease);
                    AtStop::Drained(typed.remove(0))
                }
                outcome => AtStop::Kept(KeptAtStop::DrainRefused(Box::new(outcome))),
            };
        }
        // OneShot does not owe a successor or a preflight of its next
        // start. A notification alone must not keep it running.
        match continuity {
            Continuity::Maintained => AtStop::Idle,
            Continuity::OneShot if !closable => AtStop::Idle,
            Continuity::OneShot => match self.close_at_rest(flow_id, &node) {
                Ok(()) => AtStop::Slept(faculty),
                Err(outcome) => AtStop::Kept(KeptAtStop::SleepRefused(outcome)),
            },
        }
    }
}

impl crate::generated::overriding::ResumesPermaflowWork for RunningNexus {
    fn resume_permaflow<N: crate::generated::overriding::NamesFaculty>(&self, input: N) -> bool {
        self.resume_released_permaflow(input.faculty(), None)
    }
}

trait ResumesReleasedPermaflow {
    fn resume_released_permaflow(
        &self,
        faculty: Faculty,
        order: Option<&OrderedReplacement>,
    ) -> bool;
}

impl ResumesReleasedPermaflow for RunningNexus {
    fn resume_released_permaflow(
        &self,
        faculty: Faculty,
        order: Option<&OrderedReplacement>,
    ) -> bool {
        use crate::generated::overriding::{
            RecoversRecordedRestarts, ResumesHeldLaunches, ResumesPermaflowCleanup,
            SerializesPermaflowEffects,
        };
        use crate::reaping::ReapsPredecessors;
        use crate::store::restart::RecordsRestarts;
        let _effect = self.waking.effect(faculty.clone());
        if self.held() || self.permaflow_held(faculty.clone()) {
            if let Some(order) = order {
                let turn = self.dispatch_gate.lock().unwrap_or_else(|e| e.into_inner());
                // Explicit Release.Start can still settle the exact abandoned
                // attempt, but a broader hold suppresses ordinary seat work.
                self.normalize_released_order(order, false, &turn);
            }
            return false;
        }
        // Only this Faculty's deferred work is taken up by its release.
        self.resume_permaflow_cleanup(faculty.clone());
        self.resume_held_launches(faculty.clone());
        for record in self.store.restart_records().unwrap_or_default() {
            if record.faculty == faculty {
                self.recover_restart(record);
            }
        }
        {
            #[cfg(test)]
            if order.is_some() {
                use crate::test_faults::PausesReleaseNormalization;
                self.store.faults.await_release_normalization();
            }
            let turn = self
                .dispatch_gate
                .lock()
                .unwrap_or_else(|error| error.into_inner());
            if !order.is_some_and(|order| self.normalize_released_order(order, true, &turn)) {
                self.rest_ended_awake(&faculty);
            }
        }
        if let Ok(Some(metaflow)) = self.store.metaflow(&faculty)
            && let flow_ethos::State::Awake(flow_id) = metaflow.state
        {
            self.settle_stopped(&flow_id.0);
        }
        if let Ok(Some(intent)) = self.store.successor_intent(&faculty) {
            self.take_up_owed(intent);
        }
        // Reconcile a historical wake's recorded effects, never launch it.
        {
            let _turn = self.dispatch_gate.lock().unwrap_or_else(|e| e.into_inner());
            let _ = self.reconcile_historical_wake(&faculty);
        }
        for row in self.store.pending_reaps().unwrap_or_default() {
            if row.faculty == faculty {
                self.rearm(&row.predecessor.0);
            }
        }
        self.wake_due(faculty);
        true
    }
}

pub(crate) trait ParksForgetBinding {
    /// The caller holds dispatch from exact FlowId lookup through commit.
    fn park_forget_binding(
        &self,
        faculty: &Faculty,
        id: &signal_flow::FlowId,
    ) -> Result<signal_flow::FlowId, meta_signal_flow::Output>;
}

impl ParksForgetBinding for RunningNexus {
    fn park_forget_binding(
        &self,
        faculty: &Faculty,
        id: &signal_flow::FlowId,
    ) -> Result<signal_flow::FlowId, meta_signal_flow::Output> {
        use crate::assignment_authority::OrdersAssignmentEffects;
        use crate::store::unregistration::{ParkResult, ParksUnregisteredSeats};
        use meta_signal_flow::{Output, Refused_Data, StoreFailure};
        let busy = || Output::Refused(Refused_Data::Harnessed(id.clone()));
        // Do not join the wait for a control or wake: a workflow still
        // taking new effect steps competes with removing its binding.
        let _control = self.waking.manual_control.try_lock().map_err(|_| busy())?;
        let effects = self.waking.effects.try_lock().map_err(|_| busy())?;
        if effects.contains_key(faculty) {
            return Err(busy());
        }
        match self
            .store
            .effect_epochs
            .when_unassigned(faculty, || self.store.park_forget_binding(faculty, id))
            .ok_or_else(busy)?
            .map_err(|error| {
                Output::Refused(Refused_Data::StoreRefused(StoreFailure(error.to_string())))
            })? {
            ParkResult::Parked => Ok(id.clone()),
            ParkResult::NotCurrent => Err(Output::Refused(Refused_Data::UnknownFlow(id.clone()))),
            ParkResult::Competing => Err(busy()),
        }
    }
}
