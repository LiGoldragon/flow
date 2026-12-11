//! A Codex launch whose first answer outlasted its receipt wait is left
//! pending; the end of a turn of its thread reads the receipt again, and a
//! receipt that is there confirms and settles the launch. Nothing else is
//! touched: no prompt is typed again and no launch is begun.

use super::codex_turns::{completed, started};
use super::{NexusFixture, STAGED_SESSION, StagedLaunch};
use crate::codex_turns::SettlesRestingCodexSeats as _;
use crate::send_tool::KeepsLaunchEffects as _;
use crate::store::ReadsFlowRows as _;
use crate::store::ReadsLaunchAttempt as _;
use crate::store::RecordsLaunchOutcome as _;
use crate::store::down::RecordsDown as _;
use crate::store::faculty_hold::HoldsLaunchFaculty as _;
use crate::store::metaflow::SleepsMetaflows as _;
use crate::waking::NotesStopsAtConfirmation as _;
use signal_flow::{FlowLifecycle, LaunchAttemptPhase};
use std::fs;

const SLOW_FLOW: &str = "908786";

/// A Codex launch staged as its own wait left it: bound, its prompt
/// submitted, its result ambiguous, and no outcome.
fn lapsed(fixture: &NexusFixture, request: &str) -> StagedLaunch {
    let mut launch = fixture.staged_launch(request, None);
    launch.stage_to_ambiguity(&fixture.nexus);
    launch
}

/// One whole turn of the staged thread, opened and completed.
fn turn_ends(fixture: &NexusFixture, thread: &str, turn: &str) {
    fixture
        .nexus
        .codex_events(thread, vec![started(turn), completed(turn)]);
}

fn still_pending(fixture: &NexusFixture, request: &str) {
    let nexus = &fixture.nexus;
    assert_eq!(nexus.store.launch_outcome(request).unwrap(), None);
    assert_eq!(
        nexus
            .store
            .launch_attempt(request)
            .unwrap()
            .expect("the attempt stands")
            .launch_attempt_phase,
        LaunchAttemptPhase::PromptAmbiguous
    );
    assert!(nexus.store.faculty_hold(SLOW_FLOW).unwrap().is_some());
    assert_eq!(
        nexus
            .store
            .flow_node(SLOW_FLOW)
            .unwrap()
            .expect("the flow stands")
            .flow_lifecycle,
        FlowLifecycle::Pending
    );
}

fn confirmed(fixture: &NexusFixture, request: &str) {
    let nexus = &fixture.nexus;
    assert!(
        matches!(
            nexus.store.launch_outcome(request).unwrap(),
            Some(crate::store::LaunchOutcome::Started(_))
        ),
        "{:?}",
        nexus.store.launch_outcome(request)
    );
    assert_eq!(
        nexus
            .store
            .flow_node(SLOW_FLOW)
            .unwrap()
            .expect("the flow stands")
            .flow_lifecycle,
        FlowLifecycle::Active
    );
    assert_eq!(
        nexus.store.faculty_hold(SLOW_FLOW).unwrap(),
        None,
        "confirmation keeps the faculty and drops the hold"
    );
    assert!(
        nexus.store.metaflow_awake_as(SLOW_FLOW).unwrap().is_some(),
        "the faculty is Awake as the slow flow"
    );
}

/// What was asked of Herdr: reading the pane is all a turn end may do.
fn typed_nothing(log: &std::path::Path) {
    let calls = fs::read_to_string(log).unwrap_or_default();
    for call in calls.lines() {
        assert!(
            !call.contains(" send") && !call.contains("agent start") && !call.contains(" run "),
            "a turn end typed or launched: {call}"
        );
    }
}

/// The receipt the launch gave up on arrives with a later answer: the turn
/// end that follows it confirms the launch; a turn end before it changes
/// nothing.
#[test]
fn a_slow_first_answer_confirms_its_launch_at_the_turn_end() {
    let fixture = NexusFixture::new();
    let log = fixture.herdr_for_replacement(0);
    let launch = lapsed(&fixture, "slow-request");

    turn_ends(&fixture, STAGED_SESSION, "first");
    still_pending(&fixture, "slow-request");

    launch.write_receipt();
    turn_ends(&fixture, STAGED_SESSION, "second");
    confirmed(&fixture, "slow-request");
    typed_nothing(&log);

    // A later turn end finds the launch settled and changes nothing.
    let outcome = fixture.nexus.store.launch_outcome("slow-request").unwrap();
    turn_ends(&fixture, STAGED_SESSION, "third");
    assert_eq!(
        fixture.nexus.store.launch_outcome("slow-request").unwrap(),
        outcome
    );
}

/// A Start at a Down faculty whose launch lapsed leaves its Down row and
/// marker: the confirmation at the turn end retracts both, as a replayed
/// Start would.
#[test]
fn a_lapsed_implicit_start_is_confirmed_and_its_down_row_retracted() {
    use crate::store::down::ImplicitStartAdmission;
    let fixture = NexusFixture::new();
    let log = fixture.herdr_for_replacement(0);
    let launch = fixture.staged_launch("implicit-request", None);
    let faculty = launch.profile.faculty.clone();
    let request = launch.profile.launch_request_id.clone();
    assert!(matches!(
        fixture
            .nexus
            .store
            .begin_implicit_down_start(&faculty, &request, None, String::new())
            .unwrap(),
        ImplicitStartAdmission::Started
    ));
    let mut launch = launch;
    launch.stage_to_ambiguity(&fixture.nexus);
    assert!(fixture.nexus.store.down(&faculty).unwrap().is_some());

    launch.write_receipt();
    turn_ends(&fixture, STAGED_SESSION, "first");
    confirmed(&fixture, "implicit-request");
    assert_eq!(fixture.nexus.store.down(&faculty).unwrap(), None);
    {
        use crate::Dispatches as _;
        use signal_flow::{Current_Data, Input, Output, SendableMessage, SendableRequest};
        assert_eq!(
            fixture.nexus.dispatch(Input::Current(faculty.clone())),
            Output::Current(Current_Data::Awake(signal_flow::FlowId(SLOW_FLOW.into())))
        );
        let sent = fixture.nexus.dispatch(super::send_input(
            &faculty,
            SendableMessage::Soft(SendableRequest::Notice("reachable".into())),
        ));
        assert!(matches!(sent, Output::SendAccepted(_)), "{sent:?}");
    }
    assert!(
        !fixture
            .nexus
            .store
            .implicit_down_start(&faculty, &request)
            .unwrap(),
        "the implicit-start marker is retracted"
    );
    typed_nothing(&log);
}

/// A launch its own call still owns reads its own receipt: a turn end
/// during that call is noted, and taken up once the call has given the
/// launch back, after the reply that ends it.
#[test]
fn a_turn_end_during_the_launch_call_is_taken_up_after_it() {
    use crate::waking::SettlesStopsAtConfirmation as _;
    let fixture = NexusFixture::new();
    fixture.herdr_for_replacement(0);
    let launch = lapsed(&fixture, "owned-request");
    launch.write_receipt();
    {
        let _owned = fixture
            .nexus
            .launch_calls
            .try_effect("owned-request")
            .expect("no other effect owns the launch");
        turn_ends(&fixture, STAGED_SESSION, "first");
        still_pending(&fixture, "owned-request");
        fixture.nexus.settle_stops_at_confirmation();
        still_pending(&fixture, "owned-request");
    }
    fixture.nexus.settle_stops_at_confirmation();
    confirmed(&fixture, "owned-request");
}

/// The launch's own connection can apply the turn end first, while the
/// launch holds its lease: it is noted there too, and taken up after.
#[test]
fn a_turn_end_the_launch_connection_applies_is_taken_up_after_it() {
    use crate::waking::SettlesStopsAtConfirmation as _;
    let fixture = NexusFixture::new();
    fixture.herdr_for_replacement(0);
    let launch = lapsed(&fixture, "opening-request");
    launch.write_receipt();
    {
        let _owned = fixture
            .nexus
            .launch_calls
            .try_effect("opening-request")
            .expect("no other effect owns the launch");
        fixture
            .nexus
            .observe_codex_events(STAGED_SESSION, vec![started("first"), completed("first")]);
        still_pending(&fixture, "opening-request");
    }
    // The responder's own copy of that turn end ends no turn again.
    fixture
        .nexus
        .codex_events(STAGED_SESSION, vec![completed("first")]);
    still_pending(&fixture, "opening-request");
    fixture.nexus.settle_stops_at_confirmation();
    confirmed(&fixture, "opening-request");
}

/// A turn end the launch call kept from the turn-end reading, by holding
/// its exact lease, is handed back to that call once the lease drops: its
/// own answer becomes the confirmation, which its caller settles, with no
/// reply written and no sweep. The thread's ledger is that evidence too,
/// when the note was taken by a reading that has not yet given it back.
#[test]
fn a_turn_end_kept_by_the_launch_call_is_handed_back_to_it() {
    use crate::launching::LaunchesFlows as _;
    use crate::slow_start::ConfirmsAtTurnEnd as _;
    use signal_flow::Output;
    for taken in [false, true] {
        let fixture = NexusFixture::new();
        fixture.herdr_for_replacement(0);
        let launch = lapsed(&fixture, "handed-request");
        launch.write_receipt();
        let pending = || {
            Output::LaunchPending(
                fixture
                    .nexus
                    .store
                    .launch_attempt("handed-request")
                    .unwrap()
                    .expect("the attempt stands"),
            )
        };
        // No turn end seen: the call's answer is its own.
        assert_eq!(fixture.nexus.hand_off_turn_end(pending()), pending());
        still_pending(&fixture, "handed-request");
        {
            let _owned = fixture
                .nexus
                .launch_calls
                .try_effect("handed-request")
                .expect("no other effect owns the launch");
            turn_ends(&fixture, STAGED_SESSION, "first");
            still_pending(&fixture, "handed-request");
        }
        if taken {
            assert!(fixture.nexus.receipts_owed.take_for(SLOW_FLOW));
        }
        let answer = fixture.nexus.hand_off_turn_end(pending());
        assert!(matches!(answer, Output::Started(_)), "{answer:?}");
        let settled = fixture.nexus.settle("handed-request", answer);
        assert!(matches!(settled, Output::Started(_)), "{settled:?}");
        confirmed(&fixture, "handed-request");
    }
}

/// A thread that closed confirms nothing: not a turn end noted before the
/// close and taken up after it, by the sweep or by the launch call, and not
/// a turn end that arrives after it.
#[test]
fn a_closed_thread_confirms_nothing_noted_before_or_seen_after() {
    use crate::generated::turn_ledger::LedgerEvent;
    use crate::slow_start::ConfirmsAtTurnEnd as _;
    use crate::waking::SettlesStopsAtConfirmation as _;
    use signal_flow::Output;
    let fixture = NexusFixture::new();
    fixture.herdr_for_replacement(0);
    let launch = lapsed(&fixture, "closed-request");
    launch.write_receipt();
    {
        let _owned = fixture
            .nexus
            .launch_calls
            .try_effect("closed-request")
            .expect("no other effect owns the launch");
        turn_ends(&fixture, STAGED_SESSION, "first");
        fixture
            .nexus
            .codex_events(STAGED_SESSION, vec![LedgerEvent::ThreadClosed]);
    }
    fixture.nexus.settle_stops_at_confirmation();
    still_pending(&fixture, "closed-request");

    // A note the launch call kept from before the close.
    fixture.nexus.receipts_owed.note(SLOW_FLOW);
    let pending = Output::LaunchPending(
        fixture
            .nexus
            .store
            .launch_attempt("closed-request")
            .unwrap()
            .expect("the attempt stands"),
    );
    assert_eq!(fixture.nexus.hand_off_turn_end(pending.clone()), pending);
    still_pending(&fixture, "closed-request");

    turn_ends(&fixture, STAGED_SESSION, "after-close");
    still_pending(&fixture, "closed-request");
}

/// What the receipt's read took time for admits no write: a thread that
/// closed, or a stop asked of the Nexus, while it was read.
#[test]
fn a_close_or_a_stop_during_the_read_admits_no_write() {
    use crate::HoldsStopRequest as _;
    use crate::generated::turn_ledger::LedgerEvent;
    use crate::test_faults::{PausesReceiptObservation as _, ReceiptObservationPoint};
    let disturbances: [&dyn Fn(&NexusFixture); 2] = [
        &|fixture| {
            fixture
                .nexus
                .codex_events(STAGED_SESSION, vec![LedgerEvent::ThreadClosed]);
        },
        &|fixture| fixture.nexus.stopping.request(),
    ];
    for disturb in disturbances {
        let fixture = NexusFixture::new();
        fixture.herdr_for_replacement(0);
        let launch = lapsed(&fixture, "read-request");
        launch.write_receipt();
        let (reached, release) = fixture
            .nexus
            .store
            .faults
            .hold_receipt_observation(ReceiptObservationPoint::DuringRead);
        std::thread::scope(|scope| {
            let reading = scope.spawn(|| turn_ends(&fixture, STAGED_SESSION, "first"));
            reached
                .recv_timeout(std::time::Duration::from_secs(15))
                .expect("the turn end reads the receipt");
            disturb(&fixture);
            release.send(()).unwrap();
            reading.join().unwrap();
        });
        still_pending(&fixture, "read-request");
    }
}

/// A launch already settled is not taken up again: its outcome stands.
#[test]
fn a_settled_launch_is_not_revived_by_a_turn_end() {
    use crate::store::LaunchOutcome;
    let fixture = NexusFixture::new();
    fixture.herdr_for_replacement(0);
    let launch = lapsed(&fixture, "settled-request");
    let outcome = LaunchOutcome::StartRejected(signal_flow::StartRejection::StartRequired);
    fixture
        .nexus
        .store
        .record_launch_outcome("settled-request", outcome.clone())
        .unwrap();
    launch.write_receipt();
    turn_ends(&fixture, STAGED_SESSION, "first");
    assert_eq!(
        fixture
            .nexus
            .store
            .launch_outcome("settled-request")
            .unwrap(),
        Some(outcome)
    );
    assert_eq!(
        fixture
            .nexus
            .store
            .flow_node(SLOW_FLOW)
            .unwrap()
            .expect("the flow stands")
            .flow_lifecycle,
        FlowLifecycle::Pending
    );
}

/// Only the launch's own thread confirms it: a turn end of another thread,
/// an event that ends no turn, and a turn end with the thread closing
/// change nothing.
#[test]
fn only_a_turn_end_of_its_own_open_thread_reads_the_receipt() {
    use crate::generated::turn_ledger::LedgerEvent;
    let fixture = NexusFixture::new();
    fixture.herdr_for_replacement(0);
    let launch = lapsed(&fixture, "own-thread-request");
    launch.write_receipt();

    turn_ends(&fixture, "01a0b22c-0000-7000-8000-000000000000", "first");
    still_pending(&fixture, "own-thread-request");

    fixture
        .nexus
        .codex_events(STAGED_SESSION, vec![started("opened")]);
    still_pending(&fixture, "own-thread-request");

    fixture.nexus.codex_events(
        STAGED_SESSION,
        vec![completed("opened"), LedgerEvent::ThreadClosed],
    );
    still_pending(&fixture, "own-thread-request");
}

/// A refresh's successor whose first answer outlasted its wait is left
/// pending with its successor intent owed; the turn end that brings its
/// receipt confirms it and owes its predecessor's reap, as the replayed
/// Refresh would. The turn end itself closes nothing and types nothing.
#[test]
fn a_lapsed_refresh_successor_is_confirmed_with_its_predecessors_reap_owed() {
    use super::refresh_and_compaction::{
        SUCCESSOR_REQUEST, declare_seat, owe_staged_successor, seat_metaflow,
        staged_refresh_successor,
    };
    use super::waking::{CLAUDE_SEAT, claude_agent, claude_seat};
    use crate::generated::memory::ReapResponsibility;
    use crate::store::RecordsReplacement as _;
    use crate::store::pending_reap::RecordsPendingReaps as _;
    use crate::store::successor::OwesSuccessors as _;
    use signal_flow::ReapStanding;

    let fixture = NexusFixture::new();
    claude_seat(&fixture, 200_000);
    let mut successor = staged_refresh_successor(&fixture);
    let faculty = successor.profile.faculty.clone();
    fixture
        .nexus
        .store
        .record_replacement(crate::store::Replacement {
            launch_request_id: signal_flow::LaunchRequestId(SUCCESSOR_REQUEST.into()),
            predecessor: crate::generated::memory::Predecessor(CLAUDE_SEAT.into()),
        })
        .unwrap();
    successor.stage_to_ambiguity(&fixture.nexus);
    declare_seat(
        &fixture,
        meta_signal_flow::Continuity::Maintained,
        vec!["spirit:core:0".into(), "intent:flow:0".into()],
    );
    seat_metaflow(&fixture, vec![]);
    owe_staged_successor(&fixture);
    let log = fixture.herdr_for_replacement_showing(0, vec![claude_agent(&fixture)]);
    let predecessor_lifecycle = || {
        fixture
            .nexus
            .store
            .flow_node(CLAUDE_SEAT)
            .unwrap()
            .expect("the predecessor's row is kept")
            .flow_lifecycle
    };
    assert_eq!(predecessor_lifecycle(), FlowLifecycle::Active);
    let predecessor_closed = || {
        fs::read_to_string(&log)
            .unwrap_or_default()
            .contains("pane close w1:p3")
    };

    // No receipt yet: the turn end changes nothing.
    turn_ends(&fixture, STAGED_SESSION, "first");
    still_pending(&fixture, SUCCESSOR_REQUEST);
    assert!(
        fixture
            .nexus
            .store
            .successor_intent(&faculty)
            .unwrap()
            .is_some(),
        "the successor is still owed"
    );
    assert_eq!(
        fixture.nexus.store.pending_reap(CLAUDE_SEAT).unwrap(),
        None,
        "no reap is owed before confirmation"
    );
    assert_eq!(predecessor_lifecycle(), FlowLifecycle::Active);

    successor.write_receipt();
    turn_ends(&fixture, STAGED_SESSION, "second");

    let outcome = fixture
        .nexus
        .store
        .launch_outcome(SUCCESSOR_REQUEST)
        .unwrap();
    assert!(
        matches!(outcome, Some(crate::store::LaunchOutcome::ReapPending(_))),
        "{outcome:?}"
    );
    let node = fixture
        .nexus
        .store
        .flow_node(SLOW_FLOW)
        .unwrap()
        .expect("the successor stands");
    assert_eq!(node.flow_lifecycle, FlowLifecycle::Active);
    assert_eq!(fixture.nexus.store.faculty_hold(SLOW_FLOW).unwrap(), None);
    assert_eq!(
        fixture
            .nexus
            .store
            .metaflow_awake_as(SLOW_FLOW)
            .unwrap()
            .map(|metaflow| metaflow.faculty),
        Some(faculty.clone()),
        "the faculty is Awake as the successor"
    );
    assert_eq!(
        fixture.nexus.store.successor_intent(&faculty).unwrap(),
        None,
        "the owed successor is given"
    );
    let reap = fixture
        .nexus
        .store
        .pending_reap(CLAUDE_SEAT)
        .unwrap()
        .expect("the predecessor's reap is owed");
    assert_eq!(reap.launch_request_id.0, SUCCESSOR_REQUEST);
    assert_eq!(reap.faculty, faculty);
    assert_eq!(reap.reap_standing, ReapStanding::Owed);
    assert_eq!(
        reap.reap_responsibility,
        ReapResponsibility::LaunchSuccessor
    );
    // The reap is owed, not done: the predecessor is recorded Stopped in
    // the write that owes its reap, as a Refresh's owe_reap records it, and
    // its pane is left to the reap worker.
    assert_eq!(predecessor_lifecycle(), FlowLifecycle::Stopped);
    assert!(!predecessor_closed(), "the turn end closed no pane");
    typed_nothing(&log);
}

/// The responder the Nexus keeps for every live Codex thread serves a
/// Pending flow's thread too: the turn end its app-server reports for a
/// lapsed launch's thread confirms that launch.
#[test]
fn the_responder_of_a_pending_flows_thread_confirms_its_lapsed_launch() {
    use super::send_tool::{
        FakeAppServer, FakeConnection, RunsFakeAppServer as _, SeatsCodexFlows as _, turn_notice,
    };
    use crate::send_tool::{KeepsSendToolResponders as _, SendToolResponders};
    use crate::store::AnnouncesLaunchChanges as _;
    use crate::store::opened_thread::RecordsOpenedThreads as _;

    let mut fixture = NexusFixture::new();
    let log = fixture.herdr_for_replacement(0);
    let launch = lapsed(&fixture, "responded-request");
    // A Codex launch records the thread it opened as its own before
    // anything runs on it.
    assert!(
        fixture
            .nexus
            .store
            .record_opened_thread("responded-request", STAGED_SESSION)
            .unwrap()
    );
    launch.write_receipt();
    still_pending(&fixture, "responded-request");

    let fake = FakeAppServer::install_sessions(
        Some(STAGED_SESSION),
        vec![FakeConnection {
            requests: vec![
                turn_notice("turn/started", STAGED_SESSION, "turn-slow"),
                turn_notice("turn/completed", STAGED_SESSION, "turn-slow"),
            ],
            closes: false,
            running: Some("turn-slow".into()),
        }],
    );
    fixture.adapter("fixture-model", &fake);

    let mut responders = SendToolResponders::default();
    assert!(
        responders
            .wanted(&fixture.nexus)
            .contains_key(STAGED_SESSION),
        "the Pending flow's thread is wanted"
    );
    let held = std::thread::scope(|scope| {
        responders.pass(&fixture.nexus, scope);
        let held = fixture.nexus.store.launch_changes.until_holds(
            std::time::Instant::now() + std::time::Duration::from_secs(30),
            &mut || {
                fixture
                    .nexus
                    .store
                    .launch_outcome("responded-request")
                    .is_ok_and(|outcome| outcome.is_some())
            },
        );
        responders.stop_all();
        held
    });
    assert!(held, "the responder's turn end settled the launch");
    confirmed(&fixture, "responded-request");
    typed_nothing(&log);
}
