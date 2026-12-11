//! A Claude launch's FlowId exists before its harness: Reserve claims it
//! for the session Flow chose and holds the flow in Memory, so the
//! harness hook's first `Report` lands even though the flow is not yet
//! registered. A FlowId Flow never reserved or registered stays refused,
//! and a launch refused after Reserve gives back the flow and the claim.

use super::NexusFixture;
use crate::Dispatches;
use crate::fixture_executable::{FixtureExecutable, InstallsScript};
use meta_signal_flow::{Input as MetaQuery, Output as MetaResponse};
use signal_flow::{Event, Input, Output, Report_Data, StartRejection};
use std::fs;

impl NexusFixture {
    /// A `flow-id` stand-in that claims a Claude session as the real one
    /// does for an unclaimed lane: the alias is the identity's first six
    /// hex digits, the marker is written under the flows root, the alias
    /// printed. Every call is logged.
    pub(super) fn claims_flow_ids(&self) {
        let helper_root = self.directory.path().join("native-transcripts");
        fs::create_dir_all(&helper_root).expect("flow-id root");
        let calls = self.directory.path().join("flow-id-calls");
        FixtureExecutable {
            path: helper_root.join("flow-id"),
        }
        .install(&format!(
            r#"#!/bin/sh
printf '%s\n' "$*" >> '{calls}'
[ "$1" = claude ] && [ "$2" = --flows-root ] && [ "$4" = --parent-session ] || exit 2
identity=$(printf '%s' "$5" | tr -d - | tr 'A-F' 'a-f')
alias=$(printf '%s' "$identity" | cut -c1-6)
: > "$3/.$alias.flow-id.lock"
mkdir -p "$3/$alias"
printf 'version=1\nharness=claude\nidentity=%s\nalias=%s\nuuid-version=uuid-v5\n' "$identity" "$alias" > "$3/.$alias.flow-id"
printf '%s\n' "$alias"
"#,
            calls = calls.display()
        ));
    }

    /// A Herdr stand-in that logs every call and refuses it.
    fn herdr_logging_every_call(&self) -> std::path::PathBuf {
        let log = self.directory.path().join("herdr-every-call.log");
        FixtureExecutable {
            path: self.snapshot_program.clone(),
        }
        .install(&format!(
            "#!/bin/sh\nprintf '%s\\n' \"$*\" >> '{}'\nexit 64\n",
            log.display()
        ));
        log
    }

    fn flow_id_calls(&self) -> Vec<String> {
        fs::read_to_string(self.directory.path().join("flow-id-calls"))
            .unwrap_or_default()
            .lines()
            .map(str::to_owned)
            .collect()
    }

    fn report(&self, flow_id: &str, event: Event) -> Output {
        self.nexus.dispatch(Input::Report(Report_Data {
            flow_id: flow_ethos::FlowId(flow_id.into()),
            process_option: None,
            event,
        }))
    }
}

#[test]
fn a_claude_launch_refused_after_reserve_gives_back_its_flow_and_claim() {
    let fixture = NexusFixture::new();
    fixture.claims_flow_ids();
    // Herdr cannot open the pane: the launch is refused after Reserve,
    // before any harness exists.
    let _ = fs::remove_file(&fixture.snapshot_program);
    let mut launch = fixture.staged_launch("reserved-request", None);
    launch.profile.model_name = flow_ethos::ModelName("claude-fixture".into());
    fixture.configure_model_of(&launch.profile);
    assert_eq!(
        fixture
            .nexus
            .dispatch(Input::StartProfile(launch.request())),
        Output::StartRejected(StartRejection::NativeLaunchRefused(
            signal_flow::NativeLaunchRefusal {
                native_launch_stage: signal_flow::NativeLaunchStage::Open,
                native_launch_failure: signal_flow::NativeLaunchFailure::AdapterRefused,
            }
        ))
    );

    let calls = fixture.flow_id_calls();
    assert_eq!(calls.len(), 1, "one claim, at Reserve: {calls:?}");
    let fields = calls[0].split(' ').collect::<Vec<_>>();
    assert_eq!(fields[0], "claude");
    assert_eq!(fields[3], "--parent-session");
    let flows_root = std::path::Path::new(fields[2]);
    let session = fields[4];
    // The session Flow chose is a canonical UUIDv5: version nibble 5,
    // RFC 4122 variant.
    assert_eq!(session.len(), 36);
    assert_eq!(&session[14..15], "5");
    assert!(matches!(&session[19..20], "8" | "9" | "a" | "b"));
    let flow_id = session.replace('-', "")[..6].to_owned();

    // The refused launch's flow is no longer held: its hook's Report is
    // refused like any unknown FlowId, and the claim is given back.
    assert_eq!(
        fixture
            .nexus
            .dispatch_meta(MetaQuery::ReadEvents(flow_ethos::FlowId(flow_id.clone()))),
        MetaResponse::ReadEventsRejected(meta_signal_flow::ReadEventsRejected_Data::UnknownFlow)
    );
    assert_eq!(
        fixture.report(&flow_id, Event::Started(None)),
        Output::Refused(signal_flow::Refusal::Unknown(
            signal_flow::Unknown_Data::FlowId(flow_ethos::FlowId(flow_id.clone()))
        ))
    );
    assert!(!flows_root.join(format!(".{flow_id}.flow-id")).exists());
    assert!(!flows_root.join(&flow_id).exists());

    // The settled launch is not reserved again.
    assert_eq!(
        fixture
            .nexus
            .dispatch(Input::StartProfile(launch.request())),
        Output::StartRejected(StartRejection::NativeLaunchRefused(
            signal_flow::NativeLaunchRefusal {
                native_launch_stage: signal_flow::NativeLaunchStage::Open,
                native_launch_failure: signal_flow::NativeLaunchFailure::AdapterRefused,
            }
        ))
    );
    assert_eq!(fixture.flow_id_calls().len(), 1);
}

#[derive(Clone, Copy)]
enum ProvenReservationReleaseFault {
    Crash,
    RefusedMemoryWrite,
}

fn proven_reservation_release_recovers(fault: ProvenReservationReleaseFault) {
    use crate::launching::ReconcilesInterruptedLaunches;
    use crate::store::events::RecordsHarnessEvents;
    use crate::store::launch_no_pane::KeepsLaunchNoPane;
    use crate::store::launch_reservation_owner::KeepsLaunchReservationOwners;
    use crate::store::{LaunchOutcome, RecordsLaunchOutcome};
    use crate::test_faults::{CRASH_MESSAGE, CrashPoint, InjectsCrashes, RefusedWrite};

    let mut fixture = NexusFixture::new();
    fixture.claims_flow_ids();
    assert!(
        !fixture.snapshot_program.exists(),
        "the fixture's Herdr process must fail to spawn"
    );
    let mut launch = fixture.staged_launch("proven-reservation-release", None);
    launch.profile.model_name = flow_ethos::ModelName("claude-fixture".into());
    fixture.configure_model_of(&launch.profile);
    let request = &launch.profile.launch_request_id;
    let expected = StartRejection::NativeLaunchRefused(signal_flow::NativeLaunchRefusal {
        native_launch_stage: signal_flow::NativeLaunchStage::Open,
        native_launch_failure: signal_flow::NativeLaunchFailure::AdapterRefused,
    });
    let start = Input::StartProfile(launch.request());
    match fault {
        ProvenReservationReleaseFault::Crash => {
            fixture
                .nexus
                .store
                .faults
                .crash_at(CrashPoint::BeforeProvenReservationRelease);
            let crash = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                fixture.nexus.dispatch(start.clone())
            }))
            .expect_err("crash after terminal settlement, before claim release");
            assert!(
                crash
                    .downcast_ref::<String>()
                    .is_some_and(|message| message.starts_with(CRASH_MESSAGE)),
                "only the armed crash can stop this launch here"
            );
        }
        ProvenReservationReleaseFault::RefusedMemoryWrite => {
            fixture
                .nexus
                .store
                .faults
                .refuse_next(RefusedWrite::LaunchReservationRelease);
            let _ = fixture.nexus.dispatch(start.clone());
        }
    }

    let calls = fixture.flow_id_calls();
    assert_eq!(calls.len(), 1, "only the real Reserve claimed a FlowId");
    let fields = calls[0].split(' ').collect::<Vec<_>>();
    let flows_root = std::path::Path::new(fields[2]);
    let native_session = fields[4].replace('-', "").to_ascii_lowercase();
    let flow_id = &native_session[..6];
    let marker = flows_root.join(format!(".{flow_id}.flow-id"));
    let lane = flows_root.join(flow_id);
    let terminal = LaunchOutcome::StartRejected(expected.clone());
    let held = |fixture: &NexusFixture| {
        assert!(
            marker.is_file(),
            "the exact Claude claim still needs release"
        );
        assert!(lane.is_dir());
        let store = &fixture.nexus.store;
        assert_eq!(store.events(flow_id).unwrap(), Some(Vec::new()));
        let owner = store.reservation_for_launch(request).unwrap().unwrap();
        assert_eq!(owner.request, *request);
        assert_eq!(owner.flow_id.0, flow_id);
        assert_eq!(
            owner
                .native_session_id
                .0
                .replace('-', "")
                .to_ascii_lowercase(),
            native_session,
        );
        assert!(!owner.lane_released);
        assert!(store.completed_launch_no_pane(request).unwrap());
        assert_eq!(
            store.launch_outcome(&request.0).unwrap(),
            Some(terminal.clone())
        );
    };
    held(&fixture);
    let log = fixture.herdr_logging_every_call();
    fixture.restarted();
    held(&fixture);

    let resume = |fixture: &NexusFixture| match fault {
        ProvenReservationReleaseFault::Crash => fixture.nexus.reconcile_interrupted_launches(),
        ProvenReservationReleaseFault::RefusedMemoryWrite => {
            let at = launch.profile.faculty.clone();
            assert_eq!(
                fixture
                    .nexus
                    .dispatch_meta(MetaQuery::ReleasePermaflow(at.clone())),
                MetaResponse::PermaflowReleased(at)
            );
        }
    };
    for _ in 0..2 {
        resume(&fixture);
        assert!(!marker.exists(), "recovery released the exact claim");
        assert!(!lane.exists(), "recovery removed its empty lane");
        assert_eq!(fixture.nexus.store.events(flow_id).unwrap(), None);
        assert!(
            fixture
                .nexus
                .store
                .reservation_for_launch(request)
                .unwrap()
                .is_none()
        );
        assert_eq!(
            fixture.nexus.dispatch(start.clone()),
            Output::StartRejected(expected.clone()),
            "same-request replay retains its recorded refusal"
        );
        assert_eq!(fixture.flow_id_calls(), calls, "no recovery-time re-claim");
    }
    assert!(
        fs::read_to_string(log)
            .unwrap_or_default()
            .lines()
            .all(|line| ![
                "workspace create",
                "agent start",
                "agent prompt",
                "pane close"
            ]
            .iter()
            .any(|effect| line.contains(effect))),
        "release recovery and refused replay issue no native operations"
    );
}

#[test]
fn no_pane_boot_recovers_the_exact_reserved_claude_flow_after_crash() {
    proven_reservation_release_recovers(ProvenReservationReleaseFault::Crash);
}

#[test]
fn no_pane_permaflow_release_retries_an_exact_reserved_claude_release_write() {
    proven_reservation_release_recovers(ProvenReservationReleaseFault::RefusedMemoryWrite);
}

#[derive(Clone, Copy)]
enum PreIntentClaudeInterruption {
    IntentAndReturnRefused,
    AfterReserve,
    AfterExternalClaim,
    AfterMarkerRemoval,
}

fn recovers_pre_intent_claude_reservation(interruption: PreIntentClaudeInterruption) {
    use super::waking::{ReadsFreshWorld, WakesFreshClaude, address, maintain};
    use crate::launching::ReconcilesInterruptedLaunches;
    use crate::store::down::{DownPhase, RecordsDown};
    use crate::store::events::RecordsHarnessEvents;
    use crate::store::launch_reservation_owner::{
        ClaimAttemptPhase, KeepsLaunchReservationOwners, TracksLaunchClaims,
    };
    use crate::store::opened_thread::RecordsOpenedThreads;
    use crate::store::{
        LaunchOutcome, ReadsCreatedLaunchPane, ReadsLaunchAttempt, RecordsLaunchOutcome,
    };
    use crate::test_faults::{CRASH_MESSAGE, CrashPoint, InjectsCrashes, RefusedWrite};
    use signal_flow::{FlowId, LaunchAttemptPhase, Model};

    let mut fixture = NexusFixture::new();
    let world = fixture.fresh_claude_world();
    let at = address(Model::Sol);
    maintain(&fixture, at.clone(), Model::Sol);
    fs::write(world.state.join("restart-world"), "").unwrap();
    let extended_alias = matches!(
        interruption,
        PreIntentClaudeInterruption::AfterExternalClaim
    );
    if extended_alias {
        let helper = fixture.directory.path().join("native-transcripts/flow-id");
        let source = fs::read_to_string(&helper).unwrap();
        assert!(source.contains("cut -c1-6"));
        FixtureExecutable { path: helper }.install(&source.replace("cut -c1-6", "cut -c1-8"));
    }
    assert_eq!(
        fixture.nexus.dispatch(Input::TakeDown(at.clone())),
        Output::TakenDown(at.clone())
    );
    assert!(matches!(
        fixture.nexus.store.down(&at).unwrap().map(|row| row.phase),
        Some(DownPhase::Down)
    ));
    let faults = &fixture.nexus.store.faults;
    let crash = match interruption {
        PreIntentClaudeInterruption::IntentAndReturnRefused => {
            faults.refuse_next(RefusedWrite::NativeLaunchIntent);
            faults.refuse_next(RefusedWrite::LaunchReservationRelease);
            None
        }
        PreIntentClaudeInterruption::AfterReserve => Some(CrashPoint::AfterFreshReservation),
        PreIntentClaudeInterruption::AfterExternalClaim => {
            Some(CrashPoint::AfterExternalClaimBeforeHold)
        }
        PreIntentClaudeInterruption::AfterMarkerRemoval => {
            faults.refuse_next(RefusedWrite::NativeLaunchIntent);
            Some(CrashPoint::AfterReservationMarkerRemoval)
        }
    };
    let start = || fixture.nexus.dispatch(Input::Start(at.clone()));
    let pending = if let Some(crash) = crash {
        faults.crash_at(crash);
        let error = std::panic::catch_unwind(std::panic::AssertUnwindSafe(start))
            .expect_err("launch must stop at its armed custody boundary");
        assert_eq!(
            error.downcast_ref::<String>().unwrap(),
            &format!("{CRASH_MESSAGE} at {crash:?}"),
        );
        None
    } else {
        let answer = start();
        let Output::LaunchPending(pending) = answer else {
            panic!("an exact reserved Claude release refusal must not settle Start: {answer:?}");
        };
        Some(pending.launch_request_id)
    };

    let calls = fixture.flow_id_calls();
    assert_eq!(calls.len(), 1, "one real claim, no replay");
    let fields = calls[0].split(' ').collect::<Vec<_>>();
    let root = std::path::Path::new(fields[2]);
    let session = fields[4];
    let identity = session.replace('-', "").to_ascii_lowercase();
    let alias = &identity[..if extended_alias { 8 } else { 6 }];
    let flow = FlowId(alias.into());
    let marker = root.join(format!(".{alias}.flow-id"));
    let lane = root.join(alias);
    let after_marker_removal = matches!(
        interruption,
        PreIntentClaudeInterruption::AfterMarkerRemoval
    );
    let release_refused = matches!(
        interruption,
        PreIntentClaudeInterruption::IntentAndReturnRefused
    );
    let store = &fixture.nexus.store;
    let mut expected_down = store.down(&at).unwrap().unwrap();
    let DownPhase::Starting(request) = expected_down.phase.clone() else {
        panic!("the exact Start must still own Down until recovery");
    };
    assert!(!store.implicit_down_start(&at, &request).unwrap());
    expected_down.phase = DownPhase::Down;
    assert!(pending.as_ref().is_none_or(|pending| *pending == request));
    let attempt = store.launch_attempt(&request.0).unwrap().unwrap();
    assert_eq!(attempt.launch_profile.faculty, at);
    assert_eq!(attempt.launch_attempt_phase, LaunchAttemptPhase::Reserved);
    assert!(attempt.native_launch_intent_option.is_none());
    assert!(store.recorded_launch_pane(&request.0).unwrap().is_none());
    assert!(store.opened_thread(&request.0).unwrap().is_none());
    let claim = store.launch_claim(&request).unwrap().unwrap();
    assert_eq!(claim.request, request);
    assert_eq!(claim.native_session_id.0, session);
    assert_eq!(claim.flows_root, fields[2]);
    match interruption {
        PreIntentClaudeInterruption::IntentAndReturnRefused
        | PreIntentClaudeInterruption::AfterReserve => {
            assert_eq!(claim.phase, ClaimAttemptPhase::Held(flow.clone()));
            let owner = store.reservation_for_launch(&request).unwrap().unwrap();
            assert_eq!(owner.flow_id, flow);
            assert!(!owner.lane_released);
            assert_eq!(store.events(alias).unwrap(), Some(Vec::new()));
        }
        PreIntentClaudeInterruption::AfterExternalClaim => {
            assert_eq!(claim.phase, ClaimAttemptPhase::Begun);
            assert!(store.reservation_for_launch(&request).unwrap().is_none());
            assert!(store.events(alias).unwrap().is_none());
        }
        PreIntentClaudeInterruption::AfterMarkerRemoval => {
            assert_eq!(claim.phase, ClaimAttemptPhase::Returning(flow.clone()));
            assert!(store.events(alias).unwrap().is_none());
        }
    }
    assert_eq!(marker.is_file(), !after_marker_removal);
    assert_eq!(lane.is_dir(), !after_marker_removal);
    assert!(
        store.launch_outcome(&request.0).unwrap().is_none(),
        "the interrupted request cannot settle before exact reservation return finishes",
    );

    // The pre-Held claim has an actual extended alias. Its ordinary short
    // prefix can already belong to somebody else. At the other crash cut
    // the exact old alias was freed and may meanwhile have been reused.
    let competing = (extended_alias || after_marker_removal).then(|| {
        let other_alias = &identity[..6];
        let other_marker = root.join(format!(".{other_alias}.flow-id"));
        let other_lock = root.join(format!(".{other_alias}.flow-id.lock"));
        let foreign_identity = if identity == "1234567890ab5def8fedcba098765432" {
            "1234567890ab5def8fedcba098765431"
        } else {
            "1234567890ab5def8fedcba098765432"
        };
        let bytes = format!(
            "version=1\nharness=claude\nidentity={foreign_identity}\nalias={other_alias}\nuuid-version=uuid-v5\n"
        );
        if !other_lock.exists() {
            fs::write(other_lock, "").unwrap();
        }
        let foreign_lane = root.join(other_alias);
        fs::create_dir(&foreign_lane).unwrap();
        let sentinel = foreign_lane.join("foreign-data");
        fs::write(&sentinel, b"not the interrupted launch").unwrap();
        fs::write(&other_marker, &bytes).unwrap();
        (other_marker, bytes, sentinel)
    });
    let no_native = || {
        let log = world.calls();
        assert!(
            log.lines().all(|line| ![
                "workspace create",
                "agent start",
                "agent prompt",
                "pane close"
            ]
            .iter()
            .any(|effect| line.contains(effect))),
            "recovery issues no Herdr mutation: {log}"
        );
    };
    no_native();
    fixture.restarted();
    assert_eq!(
        fixture.nexus.store.down(&at).unwrap().unwrap().phase,
        DownPhase::Starting(request.clone())
    );
    // Even the exact session name is not enough if two aliases claim
    // it. Recovery must leave both markers and the pending request alone.
    if extended_alias {
        let (other_marker, foreign, sentinel) = competing.as_ref().unwrap();
        let duplicate = format!(
            "version=1\nharness=claude\nidentity={identity}\nalias={}\nuuid-version=uuid-v5\n",
            &identity[..6]
        );
        fs::write(other_marker, &duplicate).unwrap();
        fixture.nexus.reconcile_interrupted_launches();
        assert_eq!(
            fixture.nexus.store.down(&at).unwrap().unwrap().phase,
            DownPhase::Starting(request.clone())
        );
        assert!(
            fixture
                .nexus
                .store
                .launch_outcome(&request.0)
                .unwrap()
                .is_none()
        );
        assert!(marker.is_file());
        assert_eq!(fs::read_to_string(other_marker).unwrap(), duplicate);
        assert_eq!(fs::read(sentinel).unwrap(), b"not the interrupted launch");
        assert_eq!(fixture.flow_id_calls(), calls);
        no_native();
        fs::write(other_marker, foreign).unwrap();
    }
    if release_refused {
        assert_eq!(
            fixture
                .nexus
                .dispatch_meta(MetaQuery::ReleasePermaflow(at.clone())),
            MetaResponse::PermaflowReleased(at.clone())
        );
    } else if matches!(interruption, PreIntentClaudeInterruption::AfterReserve) {
        assert_eq!(
            fixture
                .nexus
                .dispatch(Input::StartProfile(attempt.launch_profile.clone())),
            Output::StartRejected(StartRejection::LaunchPersistenceRefused),
            "exact same-ID Start reconciles instead of claiming or opening again",
        );
    } else {
        fixture.nexus.reconcile_interrupted_launches();
    }
    assert_eq!(fixture.nexus.store.down(&at).unwrap(), Some(expected_down));
    assert!(fixture.nexus.store.reservation_clear(&request).unwrap());
    assert!(fixture.nexus.store.events(alias).unwrap().is_none());
    assert_eq!(
        fixture
            .nexus
            .store
            .launch_claim(&request)
            .unwrap()
            .unwrap()
            .phase,
        ClaimAttemptPhase::Returned(flow),
        "the exact alias and return survive as durable history"
    );
    let rejection = StartRejection::LaunchPersistenceRefused;
    let outcome = LaunchOutcome::StartRejected(rejection.clone());
    assert_eq!(
        fixture.nexus.store.launch_outcome(&request.0).unwrap(),
        Some(outcome.clone()),
        "the original exact request is terminal before allowing a fresh Start",
    );
    if let Some(refusal) = claim.refusal {
        assert_eq!(
            rejection, refusal,
            "return retains the exact recorded refusal"
        );
    }
    if !after_marker_removal {
        assert!(
            !marker.exists() && !lane.exists(),
            "the exact released claim is gone"
        );
    }
    if let Some((other_marker, bytes, sentinel)) = competing {
        assert_eq!(fs::read_to_string(other_marker).unwrap(), bytes);
        assert_eq!(fs::read(sentinel).unwrap(), b"not the interrupted launch");
    }
    fixture.nexus.reconcile_interrupted_launches();
    assert_eq!(
        fixture
            .nexus
            .dispatch(Input::StartProfile(attempt.launch_profile)),
        Output::StartRejected(rejection.clone())
    );
    assert_eq!(
        fixture.flow_id_calls(),
        calls,
        "recovery and old replay never claim again"
    );
    no_native();

    let fresh = fixture.nexus.dispatch(Input::Start(at));
    assert!(
        matches!(fresh, Output::Started(_)),
        "only a separately explicit Start may run: {fresh:?}; {}",
        world.calls()
    );
    let fresh_calls = fixture.flow_id_calls();
    assert!(fresh_calls.len() > calls.len());
    // Successful Bind can ask the helper for the same fresh session
    // again. No helper invocation after recovery belongs to the old ID.
    let mut fresh_sessions = fresh_calls[calls.len()..]
        .iter()
        .map(|call| call.split_whitespace().last().unwrap());
    let fresh_session = fresh_sessions.next().unwrap();
    assert_ne!(fresh_session, session);
    assert!(fresh_sessions.all(|claimed| claimed == fresh_session));
    assert_eq!(world.claude_starts(), 1);
    let log = world.calls();
    let open = log
        .lines()
        .filter(|line| line.contains("workspace create"))
        .collect::<Vec<_>>();
    assert_eq!(open.len(), 1);
    assert!(!open[0].contains(&format!("FLOW_LAUNCH_REQUEST_ID={}", request.0)));
    assert_eq!(
        fixture.nexus.store.launch_outcome(&request.0).unwrap(),
        Some(outcome)
    );
}

#[test]
fn pre_intent_claude_refused_return_keeps_exact_down_until_release() {
    recovers_pre_intent_claude_reservation(PreIntentClaudeInterruption::IntentAndReturnRefused);
}

#[test]
fn pre_intent_claude_held_reservation_recovers_after_crash() {
    recovers_pre_intent_claude_reservation(PreIntentClaudeInterruption::AfterReserve);
}

#[test]
fn pre_intent_claude_recovers_exact_extended_claim_before_memory_hold() {
    recovers_pre_intent_claude_reservation(PreIntentClaudeInterruption::AfterExternalClaim);
}

#[test]
fn pre_intent_claude_finishes_post_marker_removal_without_touching_rebound_alias() {
    recovers_pre_intent_claude_reservation(PreIntentClaudeInterruption::AfterMarkerRemoval);
}

#[test]
fn implicit_pre_intent_claude_held_crash_retains_exact_start_and_queue() {
    use super::waking::{ReadsFreshWorld, WakesFreshClaude, address, maintain, metaflow};
    use crate::launching::ReconcilesInterruptedLaunches;
    use crate::store::down::{DownPhase, RecordsDown};
    use crate::store::events::RecordsHarnessEvents;
    use crate::store::launch_reservation_owner::{
        ClaimAttemptPhase, KeepsLaunchReservationOwners, TracksLaunchClaims,
    };
    use crate::store::logical_delivery::RecordsLogicalDeliveries;
    use crate::store::metaflow::{SeedsMetaflow, SleepsMetaflows};
    use crate::store::{ReadsCreatedLaunchPane, ReadsLaunchAttempt, RecordsLaunchOutcome};
    use crate::test_faults::{CRASH_MESSAGE, CrashPoint, InjectsCrashes};
    use flow_ethos::{Delivery, State};
    use signal_flow::{
        DeliveryState, LaunchAttemptPhase, Message, Model, PrivateSendResponse, Request, SentBy,
    };

    let mut fixture = NexusFixture::new();
    let world = fixture.fresh_claude_world();
    let at = address(Model::Sol);
    maintain(&fixture, at.clone(), Model::Sol);
    fs::write(world.state.join("restart-world"), "").unwrap();
    let store = &fixture.nexus.store;
    store.seed_metaflow(metaflow(Model::Sol, State::Asleep, vec![], vec![]));
    let sender = SentBy::Sender(address(Model::Opus));
    let PrivateSendResponse::SendAccepted(accepted) = store
        .accept_logical_delivery(
            &at,
            sender.clone(),
            Delivery::Queue,
            Message::Soft(Request::Order("held by the exact implicit Start".into())),
            None,
        )
        .unwrap()
    else {
        panic!("delivery must be admitted");
    };
    let queue = store.metaflow(&at).unwrap().unwrap().queue;
    assert_eq!(queue.0.len(), 1);
    assert_eq!(queue.0[0].delivery_id, accepted.delivery_id);

    let crash = CrashPoint::AfterFreshReservation;
    store.faults.crash_at(crash);
    let error = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        fixture.nexus.dispatch(Input::Start(at.clone()))
    }))
    .expect_err("implicit Start must stop after taking the Claude reservation");
    assert_eq!(
        error.downcast_ref::<String>().unwrap(),
        &format!("{CRASH_MESSAGE} at {crash:?}"),
    );
    let down = store.down(&at).unwrap().unwrap();
    let DownPhase::Starting(request) = &down.phase else {
        panic!("the interrupted Start must own the address");
    };
    assert!(store.implicit_down_start(&at, request).unwrap());
    let attempt = store.launch_attempt(&request.0).unwrap().unwrap();
    assert_eq!(attempt.launch_attempt_phase, LaunchAttemptPhase::Reserved);
    assert!(attempt.native_launch_intent_option.is_none());
    let claim = store.launch_claim(request).unwrap().unwrap();
    let owner = store.reservation_for_launch(request).unwrap().unwrap();
    assert_eq!(claim.phase, ClaimAttemptPhase::Held(owner.flow_id.clone()));
    assert_eq!(&owner.request, request);
    assert!(!owner.lane_released);
    let root = std::path::Path::new(&owner.flows_root);
    let alias = &owner.flow_id.0;
    let marker = root.join(format!(".{alias}.flow-id"));
    let marker_bytes = fs::read(&marker).unwrap();
    let calls = fixture.flow_id_calls();
    assert_eq!(calls.len(), 1);

    fixture.restarted();
    fixture.nexus.reconcile_interrupted_launches();
    assert_eq!(
        fixture
            .nexus
            .dispatch_meta(MetaQuery::ReleasePermaflow(at.clone())),
        MetaResponse::PermaflowReleased(at.clone())
    );
    assert_eq!(
        fixture.nexus.dispatch(Input::Start(at.clone())),
        Output::LaunchPending(attempt.clone())
    );
    let store = &fixture.nexus.store;
    assert_eq!(store.down(&at).unwrap().as_ref(), Some(&down));
    assert!(store.implicit_down_start(&at, request).unwrap());
    assert_eq!(store.launch_attempt(&request.0).unwrap(), Some(attempt));
    assert!(store.launch_outcome(&request.0).unwrap().is_none());
    assert!(store.recorded_launch_pane(&request.0).unwrap().is_none());
    assert_eq!(store.launch_claim(request).unwrap(), Some(claim));
    assert_eq!(
        store.reservation_for_launch(request).unwrap().as_ref(),
        Some(&owner)
    );
    assert_eq!(store.events(alias).unwrap(), Some(Vec::new()));
    assert_eq!(fs::read(marker).unwrap(), marker_bytes);
    assert!(root.join(alias).is_dir());
    assert_eq!(store.metaflow(&at).unwrap().unwrap().queue, queue);
    let delivery = store
        .logical_delivery_snapshot(&accepted.delivery_id)
        .unwrap()
        .unwrap();
    assert_eq!(delivery.sent_by, sender);
    assert_eq!(delivery.request_id, accepted.request_id);
    assert_eq!(delivery.delivery_state, DeliveryState::Queued);
    assert_eq!(
        fixture.flow_id_calls(),
        calls,
        "no reclaim or replacement claim"
    );
    let log = world.calls();
    assert!(
        log.lines().all(|line| ![
            "workspace create",
            "pane run",
            "agent start",
            "agent prompt",
            "pane close"
        ]
        .iter()
        .any(|effect| line.contains(effect))),
        "Unknown recovery issues no Herdr mutation: {log}"
    );
}

#[test]
fn begun_parked_claude_permit_settles_only_with_the_exact_return() {
    use super::waking::{ReadsFreshWorld, WakesFreshClaude, address, ended_claude, metaflow};
    use crate::generated::overriding::{ParksHeldLaunches, ResumesHeldLaunches};
    use crate::launching::{LaunchesFlows, ReconcilesInterruptedLaunches};
    use crate::store::launch_reservation_owner::{ClaimAttemptPhase, TracksLaunchClaims};
    use crate::store::metaflow::SeedsMetaflow;
    use crate::store::overriding::DecidesParkedLaunches;
    use crate::store::{LaunchOutcome, RecordsLaunchOutcome};
    use crate::test_faults::{CRASH_MESSAGE, CrashPoint, InjectsCrashes};

    let mut fixture = NexusFixture::new();
    let mut profile = ended_claude(&fixture).profile;
    let at = address(signal_flow::Model::Sol);
    fixture.nexus.store.seed_metaflow(metaflow(
        signal_flow::Model::Sol,
        flow_ethos::State::Asleep,
        vec!["abc123"],
        vec![],
    ));
    let world = fixture.fresh_claude_world();
    profile.launch_request_id = signal_flow::LaunchRequestId("parked-before-claim".into());
    let request = profile.launch_request_id.clone();
    let _ = fixture
        .nexus
        .dispatch_meta(MetaQuery::HoldPermaflow(at.clone()));
    assert!(matches!(
        fixture.nexus.start(profile, signal_flow::Origin::Unbound),
        Output::LaunchPending(_)
    ));
    let mut release = meta_signal_flow::ParkedLaunchRelease {
        faculty: at.clone(),
        parked_launch_disposition: meta_signal_flow::ParkedLaunchDisposition::Start,
        launch_request_id_vector: vec![request.clone()],
    };
    let store = &fixture.nexus.store;
    assert_eq!(
        store.decide_launch_release(&at, Some(&release)).unwrap(),
        Ok(())
    );
    fixture.nexus.reconcile_interrupted_launches();
    assert!(store.start_permitted(&request).unwrap());
    assert!(store.launch_claim(&request).unwrap().is_none());
    assert!(fixture.flow_id_calls().is_empty());

    let cut = CrashPoint::AfterFreshReservation;
    store.faults.crash_at(cut);
    let error = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        fixture.nexus.resume_held_launches(at.clone())
    }))
    .expect_err("permitted launch must actually reach Reserve");
    assert_eq!(
        error.downcast_ref::<String>().unwrap(),
        &format!("{CRASH_MESSAGE} at {cut:?}")
    );
    assert!(matches!(
        store.launch_claim(&request).unwrap().unwrap().phase,
        ClaimAttemptPhase::Held(_)
    ));
    assert!(store.start_permitted(&request).unwrap());
    assert!(store.marked_held_launch(request.clone()).unwrap());
    assert!(store.launch_outcome(&request.0).unwrap().is_none());
    assert_eq!(fixture.flow_id_calls().len(), 1);

    fixture.restarted();
    let _ = fixture
        .nexus
        .dispatch_meta(MetaQuery::HoldPermaflow(at.clone()));
    release.parked_launch_disposition = meta_signal_flow::ParkedLaunchDisposition::Drop;
    assert!(matches!(
        fixture.nexus.dispatch_meta(MetaQuery::ReleaseParkedLaunches(release)),
        MetaResponse::ParkedLaunchReleaseRejected(rejected) if rejected.launch_request_id_vector.is_empty()
    ));
    let store = &fixture.nexus.store;
    assert!(store.launch_outcome(&request.0).unwrap().is_none());
    assert!(store.start_permitted(&request).unwrap());
    assert_eq!(
        fixture
            .nexus
            .dispatch_meta(MetaQuery::ReleasePermaflow(at.clone())),
        MetaResponse::PermaflowReleased(at)
    );
    assert_eq!(
        store.launch_outcome(&request.0).unwrap(),
        Some(LaunchOutcome::StartRejected(
            StartRejection::LaunchPersistenceRefused
        ))
    );
    assert!(store.reservation_clear(&request).unwrap());
    assert!(!store.start_permitted(&request).unwrap());
    assert!(!store.marked_held_launch(request).unwrap());
    assert_eq!(fixture.flow_id_calls().len(), 1);
    assert!(!world.calls().contains("workspace create"));
    assert_eq!(world.claude_starts(), 0);
}

#[test]
fn a_claude_claim_helper_that_cannot_start_is_refused_before_any_pane() {
    use crate::store::launch_reservation_owner::{ClaimAttemptPhase, TracksLaunchClaims};

    let mut fixture = NexusFixture::new();
    // The helper executable is absent; a failed spawn affirmatively means
    // this invocation could not have left an external reservation.
    let mut launch = fixture.staged_launch("unclaimed-request", None);
    launch.profile.model_name = flow_ethos::ModelName("claude-fixture".into());
    fixture.configure_model_of(&launch.profile);
    let log = fixture.herdr_logging_every_call();
    let input = Input::StartProfile(launch.request());
    let refused = StartRejection::BindingRefused(signal_flow::BindingRefusal::ClaimUnavailable);
    assert_eq!(
        fixture.nexus.dispatch(input.clone()),
        Output::StartRejected(refused.clone()),
    );
    fixture.restarted();
    let request = &launch.profile.launch_request_id;
    let store = &fixture.nexus.store;
    let claim = store.launch_claim(request).unwrap().unwrap();
    assert_eq!(claim.phase, ClaimAttemptPhase::NotClaimed);
    assert_eq!(claim.refusal, Some(refused.clone()));
    assert!(store.reservation_clear(request).unwrap());
    assert_eq!(
        fixture.nexus.dispatch(input),
        Output::StartRejected(refused),
    );
    assert_eq!(fs::read_to_string(log).unwrap_or_default(), "");
}

#[test]
fn a_claude_claim_helper_with_an_ambiguous_failure_stays_fenced_without_reclaiming() {
    use crate::launching::ReconcilesInterruptedLaunches;
    use crate::store::RecordsLaunchOutcome;
    use crate::store::launch_reservation_owner::{ClaimAttemptPhase, TracksLaunchClaims};

    let mut fixture = NexusFixture::new();
    fixture.claims_flow_ids();
    let helper = fixture.directory.path().join("native-transcripts/flow-id");
    let calls = fixture.directory.path().join("flow-id-calls");
    FixtureExecutable { path: helper }.install(&format!(
        "#!/bin/sh
printf '%s\n' \"$*\" >> '{}'
exit 64
",
        calls.display(),
    ));
    let mut launch = fixture.staged_launch("uncertain-claim", None);
    launch.profile.model_name = flow_ethos::ModelName("claude-fixture".into());
    fixture.configure_model_of(&launch.profile);
    let log = fixture.herdr_logging_every_call();
    let request = &launch.profile.launch_request_id;
    let input = Input::StartProfile(launch.request());

    let Output::LaunchPending(attempt) = fixture.nexus.dispatch(input.clone()) else {
        panic!("a started helper's failure does not prove a reservation was never installed");
    };
    assert_eq!(attempt.launch_request_id, *request);
    fixture.restarted();
    fixture.nexus.reconcile_interrupted_launches();
    assert_eq!(
        fixture.nexus.dispatch(input),
        Output::LaunchPending(attempt)
    );
    let store = &fixture.nexus.store;
    let claim = store.launch_claim(request).unwrap().unwrap();
    assert_eq!(claim.phase, ClaimAttemptPhase::Begun);
    assert_eq!(
        claim.refusal,
        Some(StartRejection::BindingRefused(
            signal_flow::BindingRefusal::ClaimUnavailable
        )),
    );
    assert!(!store.reservation_clear(request).unwrap());
    assert!(store.launch_outcome(&request.0).unwrap().is_none());
    assert_eq!(fixture.flow_id_calls().len(), 1);
    assert_eq!(fs::read_to_string(log).unwrap_or_default(), "");
}

#[test]
fn a_codex_launch_reserves_no_flow_id() {
    let fixture = NexusFixture::new();
    fixture.claims_flow_ids();
    let _ = fs::remove_file(&fixture.snapshot_program);
    let launch = fixture.staged_launch("codex-request", None);
    assert_eq!(
        fixture
            .nexus
            .dispatch(Input::StartProfile(launch.request())),
        Output::StartRejected(StartRejection::NativeLaunchRefused(
            signal_flow::NativeLaunchRefusal {
                native_launch_stage: signal_flow::NativeLaunchStage::Open,
                native_launch_failure: signal_flow::NativeLaunchFailure::AdapterRefused,
            }
        ))
    );
    assert!(fixture.flow_id_calls().is_empty());
}

/// Herdr refuses a Claude start: the Start is answered HarnessSpawnRefused
/// carrying Herdr's own error code and message, LaunchStatus keeps them, and
/// the composed system prompt never reached Herdr's command.
#[test]
fn a_claude_start_herdr_refuses_is_answered_with_herdrs_own_refusal() {
    let fixture = NexusFixture::new();
    fixture.claims_flow_ids();
    let log = fixture.directory.path().join("herdr-calls.log");
    let marker = fixture.directory.path().join("marker-output");
    FixtureExecutable {
        path: fixture.snapshot_program.clone(),
    }
    .install(&format!(
        r#"#!/bin/sh
printf '%s\n' "$*" >> '{log}'
case "$*" in
  *"workspace create"*) printf '%s\n' '{{"result":{{"workspace":{{"workspace_id":"w7"}},"root_pane":{{"pane_id":"w7:p1","terminal_id":"term-native"}}}}}}' ;;
  *"pane run"*) sh -c "$6" > '{marker}' ;;
  *"pane wait-output"*) line=$(grep -F FLOW_CLAUDE_ENV_READY_ '{marker}'); printf '{{"result":{{"pane_id":"w7:p1","matched_line":"%s"}}}}\n' "$line" ;;
  *"agent start"*) printf '%s\n' '{{"error":{{"code":"invalid_agent_argument","message":"agent arguments cannot be encoded safely for the target shell"}},"id":"cli:agent:start"}}' >&2; exit 1 ;;
  *"pane close"*) printf '%s\n' '{{"result":{{}}}}' ;;
  *) exit 64 ;;
esac
"#,
        log = log.display(),
        marker = marker.display(),
    ));
    let mut launch = fixture.staged_launch("herdr-refused-request", None);
    launch.profile.model_name = flow_ethos::ModelName("claude-fixture".into());
    fixture.configure_model_of(&launch.profile);
    let expected = StartRejection::HarnessSpawnRefused(signal_flow::HarnessSpawnRefusal {
        spawn_refusal_cause: signal_flow::SpawnRefusalCause::Herdr(signal_flow::HerdrRefusal {
            herdr_error_code_option: Some(signal_flow::HerdrErrorCode(
                "invalid_agent_argument".into(),
            )),
            herdr_error_message: signal_flow::HerdrErrorMessage(
                "agent arguments cannot be encoded safely for the target shell".into(),
            ),
        }),
        opened_thread_option: None,
    });
    assert_eq!(
        fixture
            .nexus
            .dispatch(Input::StartProfile(launch.request())),
        Output::StartRejected(expected.clone())
    );
    let Output::LaunchInspected(inspection) =
        fixture
            .nexus
            .dispatch(Input::LaunchStatus(signal_flow::LaunchRequestId(
                "herdr-refused-request".into(),
            )))
    else {
        panic!("the refused launch is inspected");
    };
    assert_eq!(
        inspection.launch_status_outcome_option,
        Some(signal_flow::LaunchStatusOutcome::StartRejected(expected))
    );
    let calls = fs::read_to_string(&log).expect("Herdr calls");
    let start = calls
        .lines()
        .find(|line| line.contains("agent start"))
        .expect("the start reached Herdr");
    assert!(start.contains(" --system-prompt-file /proc/"));
    assert!(!start.contains("--system-prompt "));
}

impl NexusFixture {
    /// A Codex launch left at its native intent with its pane created and
    /// its harness start requested, as a Nexus that died after Spawn left
    /// it; Herdr shows the pane's Codex agent ready and reports no agent
    /// session, as for a remote-resumed TUI; the `flow-id` stand-in claims
    /// the fixture's Codex flow for exactly the staged thread.
    fn codex_launch_left_after_spawn(&self, launch_request_id: &str) -> super::StagedLaunch {
        use crate::herdr::launch::ChecksComposedLaunch;
        use crate::store::RecordsCreatedLaunchPane;
        let mut launch = self.staged_launch(launch_request_id, None);
        // The pane Open created carries the launch's own agent name.
        launch.pane.herdr_agent_name =
            signal_flow::HerdrAgentName(launch.composed.launch_agent_name());
        launch.reserve(&self.nexus);
        launch.record_native_intent(&self.nexus);
        assert!(
            self.nexus
                .store
                .record_created_launch_pane(launch.pane.clone())
                .unwrap()
        );
        assert!(
            self.nexus
                .store
                .request_harness_start(launch_request_id)
                .unwrap()
                .is_some()
        );
        let agent = serde_json::json!({"result":{"agent":{
            "name":launch.pane.herdr_agent_name.0,
            "agent":"codex",
            "workspace_id":"fixture-workspace",
            "pane_id":"w1:p1",
            "terminal_id":"fixture-terminal",
            "interactive_ready":true
        }}});
        FixtureExecutable {
            path: self.snapshot_program.clone(),
        }
        .install(&format!(
            "#!/bin/sh\ncase \"$3 $4\" in\n  \"agent wait\") ;;\n  \"agent get\") printf '%s\\n' '{agent}' ;;\n  *) exit 64 ;;\nesac\n"
        ));
        let helper_root = self.directory.path().join("native-transcripts");
        fs::create_dir_all(&helper_root).expect("flow-id root");
        FixtureExecutable {
            path: helper_root.join("flow-id"),
        }
        .install(&format!(
            "#!/bin/sh\n[ \"$1\" = codex ] && [ \"$2\" = --flows-root ] && [ \"$CODEX_SESSION_ID\" = '{}' ] || exit 2\nprintf '908786\\n'\n",
            super::STAGED_SESSION
        ));
        launch
    }
}

/// A Codex launch recovered after its harness start binds to the thread its
/// Spawn recorded: Herdr reports no session for the remote-resumed TUI, and
/// the recognized pane, the claim and that thread are the binding.
#[test]
fn a_codex_launch_recovered_after_its_start_binds_to_the_recorded_thread() {
    use crate::store::opened_thread::RecordsOpenedThreads;
    let fixture = NexusFixture::new();
    let launch = fixture.codex_launch_left_after_spawn("recovered-request");
    assert!(
        fixture
            .nexus
            .store
            .record_opened_thread("recovered-request", super::STAGED_SESSION)
            .unwrap()
    );
    let Output::LaunchPending(attempt) = fixture
        .nexus
        .dispatch(Input::StartProfile(launch.request()))
    else {
        panic!("the recovered launch is pending with its binding");
    };
    assert_eq!(
        attempt.launch_attempt_phase,
        signal_flow::LaunchAttemptPhase::NativeBound
    );
    let binding = attempt
        .native_launch_binding_option
        .expect("the recovered binding is recorded");
    assert_eq!(binding.native_session_id.0, super::STAGED_SESSION);
    assert_eq!(binding.flow_id, flow_ethos::FlowId("908786".into()));
}

/// With no thread recorded, the same recovery has only Herdr's report,
/// which names no session: the Start is refused at Bind, the stage and
/// category on the wire, and LaunchStatus reports the same.
#[test]
fn a_codex_launch_recovered_without_its_thread_is_refused_at_bind_on_the_wire() {
    let fixture = NexusFixture::new();
    let launch = fixture.codex_launch_left_after_spawn("unrecorded-request");
    let expected = StartRejection::NativeLaunchRefused(signal_flow::NativeLaunchRefusal {
        native_launch_stage: signal_flow::NativeLaunchStage::Bind,
        native_launch_failure: signal_flow::NativeLaunchFailure::NativeSessionMissing,
    });
    assert_eq!(
        fixture
            .nexus
            .dispatch(Input::StartProfile(launch.request())),
        Output::StartRejected(expected.clone())
    );
    let Output::LaunchInspected(inspection) =
        fixture
            .nexus
            .dispatch(Input::LaunchStatus(signal_flow::LaunchRequestId(
                "unrecorded-request".into(),
            )))
    else {
        panic!("the refused launch is inspected");
    };
    assert_eq!(
        inspection.launch_status_outcome_option,
        Some(signal_flow::LaunchStatusOutcome::StartRejected(expected))
    );
}

/// A registration refused at a stage is settled with that stage, and
/// LaunchStatus reports it: here the native target was not exact.
#[test]
fn a_refused_registration_is_reported_with_its_stage() {
    use crate::herdr::launch::{NativeTargetRefusal, RegistrationRefusal};
    use crate::launching::LaunchesFlows;
    let fixture = NexusFixture::new();
    let launch = fixture.staged_launch("registration-request", None);
    launch.reserve(&fixture.nexus);
    let refused = RegistrationRefusal::NativeTarget(NativeTargetRefusal::IdentityInexact);
    let expected = StartRejection::RegistrationRefused((&refused).into());
    assert_eq!(
        expected,
        StartRejection::RegistrationRefused(signal_flow::RegistrationRefusal::NativeTarget(
            signal_flow::NativeTargetRefusal::IdentityInexact
        ))
    );
    assert_eq!(
        fixture.nexus.settle(
            "registration-request",
            Output::StartRejected(expected.clone())
        ),
        Output::StartRejected(expected.clone())
    );
    let Output::LaunchInspected(inspection) =
        fixture
            .nexus
            .dispatch(Input::LaunchStatus(signal_flow::LaunchRequestId(
                "registration-request".into(),
            )))
    else {
        panic!("the refused launch is inspected");
    };
    assert_eq!(
        inspection.launch_status_outcome_option,
        Some(signal_flow::LaunchStatusOutcome::StartRejected(expected))
    );
}

/// A Codex Start naming a Claude leave-out is refused at composition, before
/// Flow reserves its launch or asks Herdr for anything.
#[test]
fn a_codex_start_naming_a_claude_leave_out_is_refused_before_reserve_or_open() {
    use crate::store::ReadsLaunchAttempt;
    let fixture = NexusFixture::new();
    fixture.claims_flow_ids();
    let log = fixture.herdr_logging_every_call();
    let mut launch = fixture.staged_launch("codex-claude-leave-out", None);
    launch.profile.leave_outs_option = Some(signal_flow::LeaveOuts(vec![signal_flow::LeaveOut(
        flow_ethos::FeatureName("ClaudeMd".to_string()),
    )]));
    assert_eq!(
        fixture
            .nexus
            .dispatch(Input::StartProfile(launch.request())),
        Output::StartRejected(StartRejection::LeaveOutRefused(
            signal_flow::LeaveOutRefusal(signal_flow::LeaveOut(flow_ethos::FeatureName(
                "ClaudeMd".to_string()
            )))
        ))
    );
    assert_eq!(
        fixture
            .nexus
            .store
            .launch_attempt("codex-claude-leave-out")
            .expect("attempts read"),
        None,
        "no launch was reserved"
    );
    assert!(fixture.flow_id_calls().is_empty());
    assert_eq!(fs::read_to_string(log).unwrap_or_default(), "");
}

#[test]
fn foreign_registration_leaves_a_held_launch_unbegun() {
    use super::waking::{WakesFreshClaude, address, ended_claude, metaflow};
    use crate::generated::overriding::{ParksHeldLaunches, ResumesHeldLaunches};
    use crate::launching::LaunchesFlows;
    use crate::socket_link::{LaunchSockets, LinksOrdinarySocket};
    use crate::store::RecordsLaunchOutcome;
    use crate::store::launch_reservation_owner::TracksLaunchClaims;
    use crate::store::metaflow::SeedsMetaflow;
    use crate::store::overriding::DecidesParkedLaunches;
    use crate::store::socket_links::ConfiguresSocketLinks;
    use std::os::unix::net::UnixListener;

    let mut fixture = NexusFixture::new();
    let mut profile = ended_claude(&fixture).profile;
    let at = address(signal_flow::Model::Sol);
    let predecessor = "abc123";
    fixture.nexus.store.seed_metaflow(metaflow(
        signal_flow::Model::Sol,
        flow_ethos::State::Asleep,
        vec![predecessor],
        vec![],
    ));
    let _world = fixture.fresh_claude_world();
    profile.launch_request_id = signal_flow::LaunchRequestId("parked-before-register".into());
    let request = profile.launch_request_id.clone();
    let _ = fixture
        .nexus
        .dispatch_meta(MetaQuery::HoldPermaflow(at.clone()));
    assert!(matches!(
        fixture.nexus.start(profile, signal_flow::Origin::Unbound),
        Output::LaunchPending(_)
    ));
    let store = &fixture.nexus.store;
    assert_eq!(
        store
            .decide_launch_release(
                &at,
                Some(&meta_signal_flow::ParkedLaunchRelease {
                    faculty: at.clone(),
                    parked_launch_disposition: meta_signal_flow::ParkedLaunchDisposition::Start,
                    launch_request_id_vector: vec![request.clone()],
                })
            )
            .unwrap(),
        Ok(())
    );

    let links = tempfile::tempdir().unwrap();
    let other = links.path().join("other.sock");
    let _other = UnixListener::bind(&other).unwrap();
    store
        .configure_socket_link(&meta_signal_flow::SocketLinkChange::Directory(Some(
            meta_signal_flow::SocketLinkDirectory(links.path().to_string_lossy().into_owned()),
        )))
        .unwrap();
    let sockets = LaunchSockets {
        directory: Some(links.path().to_owned()),
        mcp: None,
        fixed_mcp: None,
        configured_mcp: Vec::new(),
        ..LaunchSockets::default()
    };
    sockets
        .publish_link(&signal_flow::FlowId(predecessor.into()), &other)
        .unwrap();

    assert!(!fixture.nexus.resume_held_launches(at));
    assert!(store.start_permitted(&request).unwrap());
    assert!(store.marked_held_launch(request.clone()).unwrap());
    assert!(store.launch_claim(&request).unwrap().is_none());
    assert!(store.launch_outcome(&request.0).unwrap().is_none());
    assert!(fixture.flow_id_calls().is_empty());
}
