//! Test-build faults: the one-shot crash switches and refusal switches the
//! obligation safeguards are proved with.
//!
//! A crash loses every in-memory state and keeps only the store. A test
//! arms one crash point; when the code reaches it, after the commit it
//! names has returned and before its announcement or any later step, the
//! operation ends there by unwinding. The test then drops its Nexus and
//! opens a new one over the same store (`restarted`), which is the Nexus
//! start. A refusal switch makes the next write it names fail before its
//! commit, as a refused commit does: sema-engine commits atomically, so a
//! commit that did not land is a write refused whole.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Condvar, Mutex, mpsc};

/// The points after a successor's confirmation a crash is injected at.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum CrashPoint {
    AfterFreshClaim,
    AfterFreshReservation,
    AfterExternalClaimBeforeHold,
    AfterReservationMarkerRemoval,
    AfterFreshSubmission,
    /// Both kinds of no-native proof and terminal result are durable, but
    /// the exact Claude reservation has not yet been returned.
    BeforeProvenReservationRelease,
    /// K0: W1 landed; the successor holds its Address, unconfirmed.
    AfterAcknowledgement,
    /// K1, K6, K8, and K10 at a later launch: W2 landed, before the
    /// settlement's first commit.
    AfterConfirm,
    /// K2: W3 landed, before any pane step.
    AfterReapOwed,
    /// K3: Herdr answered the close, before the Reaped commit.
    AfterPaneClosed,
    /// K4: a ReapRefused rewrite landed.
    AfterReapRefused,
    /// K5: Reaped landed.
    AfterReaped,
    /// K7, and K11 at a superseding one: HandoverOwed landed.
    AfterHandoverOwed,
    /// K9: HandedOver or StartedHandedOver landed.
    AfterHandedOver,
    /// K12: the reap worker saw the pane gone, before it takes the gate.
    WatchAfterGone,
    /// A flow's end (Stopped, Retired or Exited) landed, with the
    /// reassignment of what it owed, before its announcement.
    AfterFlowEnded,
}

/// The writes a refusal switch fails once.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum RefusedWrite {
    NativeLaunchIntent,
    LaunchReservationRelease,
    /// Record the workspace/pane identity after Open answered.
    CreatedLaunchPane,
    /// Record the exact binding after the native harness has attached.
    NativeLaunchBinding,
    /// A native hook and its current state, at their shared commit boundary.
    SeatReport,
    /// A seat's override transition, before the commit.
    OverrideTransition,
    /// W3, ReapOwed.
    ReapOwing,
    /// A ReapRefused rewrite.
    ReapRewrite,
    /// Reaped.
    ReapSettle,
    /// The flow row read an owner or predecessor is judged by.
    FlowRead,
    /// C1, StartedHandedOver.
    StartedSettle,
    /// C2, HandoverOwed.
    HandoverOwing,
    /// A HandoverRefused rewrite.
    HandoverRewrite,
    /// HandedOver.
    HandedOver,
    /// The end of a flow: Stopped, Retired or Exited, with its reassignment.
    FlowEnded,
    /// An adoption of an existing seat (MetaBindExisting), with its
    /// reassignment.
    Adoption,
    /// A Bind of a metaflow to a process or a launched flow, with its
    /// reassignment.
    MetaflowBind,
    /// A repair that rebinds an Address's current flow, with its
    /// reassignment.
    CurrentFlowRebind,
    /// A Record.Asleep of an ended flow's metaflow, with its reassignment.
    MetaflowSleep,
    /// A Record.Awoken of a metaflow as a flow, with its reassignment.
    MetaflowAwaken,
    /// The forgetting of an Address held only through an ended binding,
    /// The reap supervisor's read of the pending reaps in its next pass.
    PassRead,
    /// The superseding read of the Address's current receiver.
    SupersedingRead,
}

type HeldSnapshot = (mpsc::Sender<()>, mpsc::Receiver<()>);

/// One-shot synchronization for the actual registration-acknowledgement
/// store transaction, after it has staged the queue and before it commits.
pub(crate) trait PausesAckCommit {
    /// Arm the pause, returning the reached notification and release signal.
    fn hold_ack_commit(&self) -> (mpsc::Receiver<()>, mpsc::Sender<()>);
    fn await_ack_commit(&self);
}

/// Pause just after a refused launch has read the queue it will hand back.
pub(crate) trait PausesRefusalHandback {
    fn hold_refusal_handback(&self) -> (mpsc::Receiver<()>, mpsc::Sender<()>);
    fn await_refusal_handback(&self);
}

/// Pause after the inner Start returned its refusal and before the outer
/// Replace can take a settlement turn. No dispatch guard is held here.
pub(crate) trait PausesOuterReplacement {
    fn hold_outer_replacement(&self) -> (mpsc::Receiver<()>, mpsc::Sender<()>);
    fn await_outer_replacement(&self);
}

/// Pause just after a tool Send has staged its queue write.
pub(crate) trait PausesToolAdmission {
    fn hold_tool_admission(&self) -> (mpsc::Receiver<()>, mpsc::Sender<()>);
    fn await_tool_admission(&self);
}

/// Pause immediately before release-local normalization of an ordered launch.
/// Tests use this to mutate the predecessor evidence while Release.Start is
/// between its disposition and reconciliation steps.
pub(crate) trait PausesReleaseNormalization {
    fn hold_release_normalization(&self) -> (mpsc::Receiver<()>, mpsc::Sender<()>);
    fn await_release_normalization(&self);
}

/// Pause after owed-successor intent admission, before predecessor
/// normalization/reconciliation.
pub(crate) trait PausesOwedReconciliation {
    fn hold_owed_reconciliation(&self) -> (mpsc::Receiver<()>, mpsc::Sender<()>);
    fn await_owed_reconciliation(&self);
}

/// One-shot pauses around admission to the synchronous receipt read.
#[derive(Clone, Copy, Debug)]
pub(crate) enum ReceiptObservationPoint {
    BeforePoll,
    DuringRead,
}

pub(crate) trait PausesReceiptObservation {
    fn hold_receipt_observation(
        &self,
        point: ReceiptObservationPoint,
    ) -> (mpsc::Receiver<()>, mpsc::Sender<()>);
    fn await_receipt_observation(&self, point: ReceiptObservationPoint);
}

fn hold_snapshot(slot: &Mutex<Option<HeldSnapshot>>) -> (mpsc::Receiver<()>, mpsc::Sender<()>) {
    let (staged, reached) = mpsc::channel();
    let (release, resumed) = mpsc::channel();
    let mut snapshot = slot.lock().unwrap();
    assert!(snapshot.is_none(), "snapshot pause already armed");
    *snapshot = Some((staged, resumed));
    (reached, release)
}

fn await_snapshot(slot: &Mutex<Option<HeldSnapshot>>) {
    let paused = slot.lock().unwrap().take();
    if let Some((staged, release)) = paused {
        staged.send(()).unwrap();
        release
            .recv_timeout(std::time::Duration::from_secs(15))
            .unwrap();
    }
}

/// The armed switches of one store, each fired once.
#[derive(Debug, Default)]
pub(crate) struct StoreFaults {
    crashes: Mutex<BTreeSet<CrashPoint>>,
    /// Each armed refusal with the number of times it still refuses.
    refusals: Mutex<BTreeMap<RefusedWrite, usize>>,
    /// Every obligation commit attempted, in order, for the counting hook.
    attempts: Mutex<Vec<String>>,
    /// Announced each time an armed crash fires.
    fired: Condvar,
    ack_snapshot: Mutex<Option<HeldSnapshot>>,
    handback_snapshot: Mutex<Option<HeldSnapshot>>,
    outer_replacement: Mutex<Option<HeldSnapshot>>,
    tool_snapshot: Mutex<Option<HeldSnapshot>>,
    release_normalization_snapshot: Mutex<Option<HeldSnapshot>>,
    owed_reconciliation_snapshot: Mutex<Option<HeldSnapshot>>,
    receipt_before_poll: Mutex<Option<HeldSnapshot>>,
    receipt_during_read: Mutex<Option<HeldSnapshot>>,
}

impl StoreFaults {
    fn receipt_pause(&self, point: ReceiptObservationPoint) -> &Mutex<Option<HeldSnapshot>> {
        match point {
            ReceiptObservationPoint::BeforePoll => &self.receipt_before_poll,
            ReceiptObservationPoint::DuringRead => &self.receipt_during_read,
        }
    }
}

impl PausesReceiptObservation for StoreFaults {
    fn hold_receipt_observation(
        &self,
        point: ReceiptObservationPoint,
    ) -> (mpsc::Receiver<()>, mpsc::Sender<()>) {
        hold_snapshot(self.receipt_pause(point))
    }

    fn await_receipt_observation(&self, point: ReceiptObservationPoint) {
        await_snapshot(self.receipt_pause(point));
    }
}

impl PausesAckCommit for StoreFaults {
    fn hold_ack_commit(&self) -> (mpsc::Receiver<()>, mpsc::Sender<()>) {
        hold_snapshot(&self.ack_snapshot)
    }

    fn await_ack_commit(&self) {
        await_snapshot(&self.ack_snapshot);
    }
}

impl PausesRefusalHandback for StoreFaults {
    fn hold_refusal_handback(&self) -> (mpsc::Receiver<()>, mpsc::Sender<()>) {
        hold_snapshot(&self.handback_snapshot)
    }

    fn await_refusal_handback(&self) {
        await_snapshot(&self.handback_snapshot);
    }
}

impl PausesOuterReplacement for StoreFaults {
    fn hold_outer_replacement(&self) -> (mpsc::Receiver<()>, mpsc::Sender<()>) {
        hold_snapshot(&self.outer_replacement)
    }

    fn await_outer_replacement(&self) {
        await_snapshot(&self.outer_replacement);
    }
}

impl PausesToolAdmission for StoreFaults {
    fn hold_tool_admission(&self) -> (mpsc::Receiver<()>, mpsc::Sender<()>) {
        hold_snapshot(&self.tool_snapshot)
    }

    fn await_tool_admission(&self) {
        await_snapshot(&self.tool_snapshot);
    }
}

impl PausesReleaseNormalization for StoreFaults {
    fn hold_release_normalization(&self) -> (mpsc::Receiver<()>, mpsc::Sender<()>) {
        hold_snapshot(&self.release_normalization_snapshot)
    }

    fn await_release_normalization(&self) {
        await_snapshot(&self.release_normalization_snapshot);
    }
}

impl PausesOwedReconciliation for StoreFaults {
    fn hold_owed_reconciliation(&self) -> (mpsc::Receiver<()>, mpsc::Sender<()>) {
        hold_snapshot(&self.owed_reconciliation_snapshot)
    }

    fn await_owed_reconciliation(&self) {
        await_snapshot(&self.owed_reconciliation_snapshot);
    }
}

/// The message a crash unwinds with, so a test tells it from a failure.
pub(crate) const CRASH_MESSAGE: &str = "flow-nexus test crash";

pub(crate) trait InjectsCrashes {
    /// Arms one crash at `point`.
    fn crash_at(&self, point: CrashPoint);
    /// Unwinds when `point` is armed, disarming it.
    fn crash_if_armed(&self, point: CrashPoint);
    /// Arms one refusal of `write`.
    fn refuse_next(&self, write: RefusedWrite);
    /// Arms `write` to be refused the next `times` times it is attempted.
    fn refuse_times(&self, write: RefusedWrite, times: usize);
    /// Whether `write` is refused now, spending one armed refusal.
    fn refused_now(&self, write: RefusedWrite) -> bool;
    /// Notes one obligation commit attempted, named.
    fn attempted(&self, name: &str);
    /// Every obligation commit attempted so far, in order.
    fn attempts(&self) -> Vec<String>;
    /// Waits, bounded, until `point` has fired; whether it did.
    fn fired_by(&self, point: CrashPoint, deadline: std::time::Instant) -> bool;
}

impl InjectsCrashes for StoreFaults {
    fn crash_at(&self, point: CrashPoint) {
        self.crashes
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .insert(point);
    }

    fn crash_if_armed(&self, point: CrashPoint) {
        let armed = self
            .crashes
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .remove(&point);
        if armed {
            self.fired.notify_all();
            std::panic::panic_any(format!("{CRASH_MESSAGE} at {point:?}"));
        }
    }

    fn refuse_next(&self, write: RefusedWrite) {
        self.refuse_times(write, 1);
    }

    fn refuse_times(&self, write: RefusedWrite, times: usize) {
        let mut refusals = self
            .refusals
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        if times == 0 {
            refusals.remove(&write);
        } else {
            refusals.insert(write, times);
        }
    }

    fn refused_now(&self, write: RefusedWrite) -> bool {
        let mut refusals = self
            .refusals
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let Some(left) = refusals.get_mut(&write) else {
            return false;
        };
        *left -= 1;
        if *left == 0 {
            refusals.remove(&write);
        }
        true
    }

    fn attempted(&self, name: &str) {
        self.attempts
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .push(name.to_owned());
    }

    fn attempts(&self) -> Vec<String> {
        self.attempts
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .clone()
    }

    fn fired_by(&self, point: CrashPoint, deadline: std::time::Instant) -> bool {
        let mut crashes = self
            .crashes
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        while crashes.contains(&point) {
            let Some(remaining) = deadline.checked_duration_since(std::time::Instant::now()) else {
                return false;
            };
            crashes = self
                .fired
                .wait_timeout(crashes, remaining)
                .unwrap_or_else(|poisoned| poisoned.into_inner())
                .0;
        }
        true
    }
}
