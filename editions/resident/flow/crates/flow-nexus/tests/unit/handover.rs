//! A successor's first prompt ends with its predecessor's handover: a
//! refresh's successor and an explicit Start after an ended seat are given
//! `flows/<predecessor>/handover.md` of the launch root, whole, as the last
//! bytes of the prompt. An absent file leaves the prompt as it was; a file
//! that exists and cannot be read whole, a predecessor that names no flow and
//! a root that cannot be resolved refuse the launch `HandoverUnreadable`,
//! naming the predecessor and the fault, and leave the predecessor's seat as
//! it was. A HarnessReset names no predecessor and has no first prompt, so it is
//! given none.

use super::NexusFixture;
use super::waking::{
    FreshWorld, ReadsFreshWorld, WakesFreshClaude, address, ended_claude, launched_claude_ended_by,
    metaflow,
};
use crate::generated::operation::{Failed_Data, Operation, Outcome};
use crate::handover::{Handover, HandoverFile, YieldsHandover};
use crate::live::HoldsLiveValue;
use crate::performing::Performs;
use crate::store::ManagesMetaflowState as _;
use crate::store::RecordsLaunchOutcome as _;
use crate::store::faculty_fixture::{NamesFixtureFaculty, RegistersFixtureNames};
use crate::store::handover::HoldsHandovers as _;
use crate::store::metaflow::{SeedsMetaflow, SleepsMetaflows as _};
use flow_ethos::State;
use meta_signal_flow::{ConfigurationChange, ConfigureMetaflow, Continuity};
use signal_flow::{
    CompositionRefusal, HandoverFault, HandoverUnreadable_Data, Input, Model, Output, Request,
};
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;

/// The handover the tests leave: markdown with a heading, non-ASCII text,
/// blank lines, indentation and a trailing blank line, so a trimmed or
/// re-encoded copy differs from it.
const TEXT: &str = "# Handover\n\nÉtat: the work is `half done` — résumé below.\n\n    indented\n\n- one\n- two\n\n";

/// What a predecessor left under `flows/<flow>/`.
#[derive(Clone, Copy)]
enum Left<'a> {
    Nothing,
    Text(&'a [u8]),
    /// A directory where the file should be: it cannot be read.
    Directory,
    /// The handover, a file the Nexus may not read (mode 000).
    Forbidden,
}

fn leave(root: &Path, flow: &str, left: Left<'_>) {
    let directory = root.join("flows").join(flow);
    match left {
        Left::Nothing => {}
        Left::Text(bytes) => {
            fs::create_dir_all(&directory).unwrap();
            fs::write(directory.join("handover.md"), bytes).unwrap();
        }
        Left::Directory => fs::create_dir_all(directory.join("handover.md")).unwrap(),
        Left::Forbidden => {
            fs::create_dir_all(&directory).unwrap();
            let file = directory.join("handover.md");
            fs::write(&file, TEXT).unwrap();
            fs::set_permissions(&file, fs::Permissions::from_mode(0o000)).unwrap();
        }
    }
}

/// Whether a mode-000 file refuses this process: a process that may read it
/// anyway (root) has no permission refusal to show.
fn permissions_refuse() -> bool {
    let directory = tempfile::tempdir().unwrap();
    leave(directory.path(), "abc123", Left::Forbidden);
    fs::read(directory.path().join("flows/abc123/handover.md")).is_err()
}

/// Whether a fault is the one a case is refused for.
type Fault = fn(&HandoverFault) -> bool;

/// Each way a handover exists and cannot be read whole, with the fault it
/// is refused for. The permission refusal is left out where it is not one.
fn unreadable() -> Vec<(Left<'static>, Fault)> {
    let mut cases: Vec<(Left<'static>, Fault)> = vec![
        (Left::Text(b"not utf-8 \xff\xfe"), |fault| {
            *fault == HandoverFault::NotUtf8
        }),
        (
            Left::Directory,
            |fault| matches!(fault, HandoverFault::Unreadable(text) if text.ends_with("flows/abc123/handover.md: Is a directory (os error 21)")),
        ),
    ];
    if permissions_refuse() {
        cases.push((Left::Forbidden, |fault| {
            matches!(fault, HandoverFault::Unreadable(text) if text.ends_with("flows/abc123/handover.md: Permission denied (os error 13)"))
        }));
    }
    cases
}

/// The refusal a launch naming `predecessor` is composed into.
fn refused_for(predecessor: &str, fault: HandoverFault) -> CompositionRefusal {
    CompositionRefusal::HandoverUnreadable(HandoverUnreadable_Data {
        flow_id: flow_ethos::FlowId(predecessor.into()),
        handover_fault: fault,
    })
}

/// An explicit Start after the old seat ended. Any old queued request stays
/// separate from the supplied first instruction.
fn explicitly_started(left: Left<'_>, past: Vec<&str>) -> (NexusFixture, FreshWorld, Output) {
    use crate::Dispatches;
    let mut fixture = NexusFixture::new();
    let mut profile = ended_claude(&fixture).profile;
    leave(fixture.directory.path(), "abc123", left);
    profile.launch_request_id = signal_flow::LaunchRequestId("handover-explicit-start".into());
    profile.flow_id_option = past.last().map(|id| signal_flow::FlowId((*id).into()));
    profile.instruction_prompt = signal_flow::InstructionPrompt("The explicit instruction.".into());
    fixture.nexus.store.seed_metaflow(metaflow(
        Model::Sol,
        State::Asleep,
        past,
        vec![Request::Order("legacy queued order".into())],
    ));
    let world = fixture.fresh_claude_world();
    let outcome = fixture.nexus.dispatch(Input::StartProfile(profile));
    (fixture, world, outcome)
}

/// The first prompt of the fresh flow a waking starts after the flow
/// abc123 slept, with `left` under abc123.
fn woken_first_turn(left: Left<'_>) -> String {
    let (fixture, world, outcome) = explicitly_started(left, vec!["abc123"]);
    let Output::Started(_) = outcome else {
        panic!(
            "Start starts a fresh flow: {outcome:?}; Herdr calls: {}",
            world.calls()
        );
    };
    let turns = world.user_turns(&fixture);
    turns.into_iter().next().expect("the first turn")
}

/// A Start refused for `refusal` leaves legacy queue evidence untouched.
fn assert_asleep_with_its_queue(
    (fixture, world, outcome): (NexusFixture, FreshWorld, Output),
    refusal: impl FnOnce(&CompositionRefusal) -> bool,
) {
    match &outcome {
        Output::StartRejected(signal_flow::StartRejection::CompositionRefused(refused))
            if refusal(refused) => {}
        _ => panic!("Start is refused: {outcome:?}"),
    }
    let metaflow = fixture
        .nexus
        .store
        .metaflow(&address(Model::Sol))
        .unwrap()
        .expect("the metaflow");
    assert_eq!(metaflow.state, State::Asleep);
    assert_eq!(
        metaflow
            .queue
            .0
            .iter()
            .map(|entry| entry.message.clone())
            .collect::<Vec<_>>(),
        vec![signal_flow::Message::MiddleAbrupt(Request::Order(
            "legacy queued order".into()
        ))],
        "the queue is kept"
    );
    assert_eq!(world.claude_starts(), 0, "{}", world.calls());
}

/// The metaflow declared Maintained with abc123's modules, under
/// `root_option`.
fn declare(fixture: &NexusFixture, root_option: Option<String>) {
    let declarations = vec![ConfigureMetaflow {
        faculty: address(Model::Sol).fixture_faculty(),
        effort: meta_signal_flow::Effort::Default,
        leave_outs: signal_flow::LeaveOuts(Vec::new()),
        root_option: root_option.map(meta_signal_flow::Root),
        address: address(Model::Sol),
        system_modules: signal_flow::SystemModules(vec![
            signal_flow::ModuleIdentity("spirit:core:0".into()),
            signal_flow::ModuleIdentity("intent:flow:0".into()),
        ]),
        prompt_modules: signal_flow::PromptModules(vec![signal_flow::ModuleIdentity(
            "knowledge:main-flow:0".into(),
        )]),
        flow_kind: signal_flow::FlowKind::Regular,
        tool_set: signal_flow::ToolSet::Default,
        continuity: Continuity::Maintained,
        refresh_mode: meta_signal_flow::RefreshMode::Automatic,
        purpose: meta_signal_flow::Purpose(String::new()),
        records: meta_signal_flow::Records(vec![]),
    }];
    fixture
        .nexus
        .store
        .configure_change(declarations.fixture_domains())
        .expect("fixture names are registered");
    fixture
        .nexus
        .store
        .configure_change(ConfigurationChange::Metaflows(declarations))
        .expect("metaflow declared");
}

/// A Refresh of a Maintained metaflow Awake as abc123, with `left` under
/// abc123 and the metaflow's root `root_option`.
fn refreshed(
    left: Left<'_>,
    root_option: Option<String>,
    kept: Option<&str>,
) -> (NexusFixture, FreshWorld, Output) {
    let mut fixture = NexusFixture::new();
    let seat = launched_claude_ended_by(&fixture, |_| true);
    super::waking::rested_at_stop(&fixture, "abc123");
    leave(fixture.directory.path(), "abc123", left);
    let at = address(Model::Sol);
    let world = fixture.fresh_claude_world();
    // The ending flow's own launch has settled, as it has in a running Nexus.
    fixture
        .nexus
        .store
        .record_launch_outcome(
            &seat.profile.launch_request_id.0,
            crate::store::LaunchOutcome::Started(crate::LaunchedRecord {
                flow_id: flow_ethos::FlowId("abc123".into()),
                session_id: signal_flow::SessionId(seat.session.clone()),
                origin: signal_flow::Origin::Unbound,
            }),
        )
        .unwrap();
    // Herdr shows the ending flow's agent in its pane, w1:p3, until the pane
    // is closed.
    fs::write(world.state.join("restart-world"), "").unwrap();
    fs::write(world.state.join("old-pane"), "w1:p3").unwrap();
    fs::write(
        world.state.join("old-agent"),
        serde_json::json!({
            "name": seat.profile.launch_request_id.0,
            "agent": "claude",
            "agent_status": "idle",
            "workspace_id": "w1",
            "tab_id": "w1:t1",
            "pane_id": "w1:p3",
            "terminal_id": "term-old",
            "interactive_ready": true,
            "agent_session": {
                "source": "herdr:claude", "agent": "claude",
                "kind": "id", "value": seat.session,
            }
        })
        .to_string(),
    )
    .unwrap();
    declare(&fixture, root_option);
    fixture.nexus.store.seed_metaflow(metaflow(
        Model::Sol,
        State::Awake(flow_ethos::FlowId("abc123".into())),
        vec![],
        vec![],
    ));
    use crate::Dispatches;
    if let Some(body) = kept {
        fixture
            .nexus
            .store
            .ensure_live_handover(&at, "abc123")
            .unwrap();
        let answer = fixture.nexus.dispatch(Input::Keep(signal_flow::Keep_Data {
            address: at.clone(),
            section: signal_flow::Section {
                title: signal_flow::Title("Handover".into()),
                description: signal_flow::Description("Read flows/older/handover.md".into()),
                body: signal_flow::Body(body.into()),
            },
        }));
        assert!(matches!(answer, Output::Kept(_)), "{answer:?}");
    }
    let response = fixture.nexus.dispatch(Input::Refresh(at));
    (fixture, world, response)
}

/// The first prompt of the successor a Refresh of a Maintained metaflow
/// starts, with `left` under the ending flow abc123.
fn refreshed_first_turn(left: Left<'_>, kept: &str) -> String {
    let (fixture, world, response) = refreshed(left, None, Some(kept));
    // A refresh whose successor started answers its predecessor's reap
    // pending: the successor runs and receives now.
    assert!(
        matches!(
            &response,
            Output::ReapPending(pending)
                if pending.address == address(Model::Sol)
                    && pending.predecessor.0.0 == "abc123"
                    && pending.reap_standing == signal_flow::ReapStanding::Owed
        ),
        "{response:?}; Herdr calls: {}",
        world.calls()
    );
    assert_eq!(world.claude_starts(), 1, "{}", world.calls());
    let turns = world.user_turns(&fixture);
    turns.into_iter().next().expect("the first turn")
}

/// A Refresh refused for `refusal` keeps abc123 running: its metaflow
/// Awake as abc123, holding its Address, no successor owed or started, and
/// its pane and harness untouched, nothing closed and nothing typed.
fn assert_predecessor_kept(
    (fixture, world, response): (NexusFixture, FreshWorld, Output),
    refusal: impl FnOnce(&signal_flow::StartRejection) -> bool,
) {
    use crate::store::ReadsFlowRows as _;
    use crate::store::successor::OwesSuccessors as _;
    use signal_flow::{RefreshRejection, ReplaceRejection};
    match &response {
        Output::RefreshRejected(RefreshRejection::SuccessorRefused(
            ReplaceRejection::LaunchRefused(rejection),
        )) if refusal(rejection) => {}
        _ => panic!("the refresh is refused: {response:?}"),
    }
    let at = address(Model::Sol);
    let metaflow = fixture
        .nexus
        .store
        .metaflow(&at)
        .unwrap()
        .expect("metaflow");
    assert_eq!(
        metaflow.state,
        State::Awake(flow_ethos::FlowId("abc123".into()))
    );
    assert_eq!(
        fixture
            .nexus
            .store
            .flow_node("abc123")
            .unwrap()
            .map(|node| node.flow_lifecycle),
        Some(signal_flow::FlowLifecycle::Active)
    );
    assert_eq!(fixture.nexus.store.successor_intent(&at).unwrap(), None);
    let calls = world.calls();
    assert_eq!(world.claude_starts(), 0, "{calls}");
    for step in ["pane close", "agent prompt", "agent start"] {
        assert!(!calls.contains(step), "{step}: {calls}");
    }
    assert!(
        world.state.join("old-agent").exists(),
        "the old harness runs on: {calls}"
    );
}

#[test]
fn a_start_after_an_end_is_given_its_predecessors_handover_last_whole() {
    let without = woken_first_turn(Left::Nothing);
    assert!(!without.contains("Handover"), "{without}");
    let with = woken_first_turn(Left::Text(TEXT.as_bytes()));
    assert_eq!(with, format!("{without}\n\n{TEXT}"));
}

#[test]
fn a_refresh_successor_is_given_its_predecessors_handover_last_whole() {
    let first = refreshed_first_turn(Left::Text(b"stale on disk"), TEXT);
    assert!(first.ends_with(TEXT), "{first}");
    assert_eq!(first.matches(TEXT).count(), 1, "{first}");
    assert!(
        !first.contains("stale on disk") && !first.contains("flows/older/handover.md"),
        "{first}"
    );
}

#[test]
fn a_successor_whose_predecessor_left_no_file_has_its_first_prompt_unchanged() {
    let woken = woken_first_turn(Left::Nothing);
    assert!(
        woken.contains("The explicit instruction.") && !woken.contains("legacy queued order"),
        "{woken}"
    );
    // An empty file is none left.
    assert_eq!(woken_first_turn(Left::Text(b"")), woken);
}

#[test]
fn a_start_refusing_handover_keeps_legacy_queue_intact() {
    for (left, fault) in unreadable() {
        assert_asleep_with_its_queue(
            explicitly_started(left, vec!["abc123"]),
            |refused| matches!(refused, CompositionRefusal::HandoverUnreadable(HandoverUnreadable_Data { flow_id, handover_fault }) if flow_id.0 == "abc123" && fault(handover_fault)),
        );
    }
}

#[test]
fn a_refresh_without_a_keep_never_launches_even_if_a_handover_file_exists() {
    for left in [Left::Nothing, Left::Text(TEXT.as_bytes())] {
        assert_predecessor_kept(refreshed(left, None, None), |rejection| {
            matches!(
                rejection,
                signal_flow::StartRejection::ContextRefused(
                    signal_flow::ContextRefusal::ComposerRejected(text)
                ) if text.contains("abc123") && text.contains("no current kept handover")
            )
        });
    }
}

#[test]
fn composition_does_not_resolve_an_invalid_predecessor_path() {
    let fixture = NexusFixture::new();
    let profile = fixture
        .staged_launch("invalid-predecessor", Some("../abc123"))
        .profile;
    assert_eq!(
        fixture.nexus.perform(Operation::Compose(profile)),
        Outcome::Failed(Failed_Data::CompositionRefused(refused_for(
            "../abc123",
            HandoverFault::InvalidPredecessor
        )))
    );
}

#[test]
fn a_launch_whose_root_cannot_be_resolved_is_refused_naming_its_predecessor() {
    // The Compose of a successor whose declared root is gone.
    let fixture = NexusFixture::new();
    let gone = tempfile::tempdir().unwrap();
    let root = gone.path().to_string_lossy().into_owned();
    drop(gone);
    let mut profile = fixture
        .staged_launch("handover-compose", Some("abc123"))
        .profile;
    profile.model_name = flow_ethos::ModelName("claude-fixture".into());
    let declarations = vec![ConfigureMetaflow {
        faculty: profile.address.fixture_faculty(),
        effort: meta_signal_flow::Effort::Default,
        leave_outs: signal_flow::LeaveOuts(Vec::new()),
        root_option: Some(meta_signal_flow::Root(root.clone())),
        address: profile.address.clone(),
        system_modules: profile.system_modules.clone(),
        prompt_modules: profile.prompt_modules.clone(),
        flow_kind: signal_flow::FlowKind::Regular,
        tool_set: signal_flow::ToolSet::Default,
        continuity: Continuity::Maintained,
        refresh_mode: meta_signal_flow::RefreshMode::Automatic,
        purpose: meta_signal_flow::Purpose(String::new()),
        records: meta_signal_flow::Records(vec![]),
    }];
    fixture
        .nexus
        .store
        .configure_change(declarations.fixture_domains())
        .expect("fixture names are registered");
    fixture
        .nexus
        .store
        .configure_change(ConfigurationChange::Metaflows(declarations))
        .expect("metaflow declared");
    assert_eq!(
        fixture.nexus.perform(Operation::Compose(profile.clone())),
        Outcome::Failed(Failed_Data::CompositionRefused(refused_for(
            "abc123",
            HandoverFault::RootUnresolved
        )))
    );
    // Naming no predecessor, the same launch reads no handover and composes.
    profile.flow_id_option = None;
    assert!(matches!(
        fixture.nexus.perform(Operation::Compose(profile)),
        Outcome::Composed(_)
    ));

    // A Refresh checks its successor's root before it composes: the gone
    // root refuses it as before, the predecessor kept.
}

/// The Compose operation of a profile that names `predecessor`, as the
/// Nexus performs it for a launch, on the harness the model derives.
fn composed(
    fixture: &NexusFixture,
    model_name: &str,
    predecessor: Option<&str>,
    change: impl FnOnce(&mut signal_flow::LaunchProfile),
) -> signal_flow::ComposedLaunch {
    let mut profile = fixture
        .staged_launch("handover-compose", predecessor)
        .profile;
    profile.model_name = flow_ethos::ModelName(model_name.into());
    change(&mut profile);
    match fixture.nexus.perform(Operation::Compose(profile)) {
        Outcome::Composed(launch) => launch,
        refused => panic!("the launch is not composed: {refused:?}"),
    }
}

#[test]
fn the_handover_is_the_last_bytes_of_the_first_prompt_on_either_harness() {
    for model in ["claude-fixture", "fixture-model"] {
        let fixture = NexusFixture::new();
        let without = composed(&fixture, model, Some("abc123"), |_| {});
        leave(
            fixture.directory.path(),
            "abc123",
            Left::Text(TEXT.as_bytes()),
        );
        let with = composed(&fixture, model, Some("abc123"), |_| {});
        let before = &without.first_prompt_payload.first_prompt_body;
        let body = &with.first_prompt_payload.first_prompt_body;
        assert!(body.0.ends_with(TEXT), "{model}: {body}", body = body.0);
        assert_eq!(
            body.0,
            format!("{before}\n\n{TEXT}", before = before.0),
            "{model}"
        );
        assert!(
            before.0.contains("fixture instruction"),
            "the brief precedes the handover: {before}",
            before = before.0
        );
        // The hash is of the whole message, handover included.
        assert_ne!(
            with.first_prompt_payload.prompt_sha256,
            without.first_prompt_payload.prompt_sha256
        );
        assert_eq!(
            with.target_receipt_request.prompt_sha256,
            with.first_prompt_payload.prompt_sha256
        );
        // The system prompt is not touched.
        assert_eq!(with.system_prompt, without.system_prompt);
    }
}

#[test]
fn a_launch_naming_no_predecessor_is_given_no_handover() {
    // A HarnessReset's profile names no predecessor, though the flow it resumes
    // left a handover: the resumed session has no first prompt.
    let fixture = NexusFixture::new();
    leave(
        fixture.directory.path(),
        "abc123",
        Left::Text(TEXT.as_bytes()),
    );
    let launch = composed(&fixture, "claude-fixture", None, |profile| {
        profile.instruction_prompt = signal_flow::InstructionPrompt(String::new());
        profile.remembering =
            signal_flow::Remembering::Predecessors(signal_flow::RememberingDepth(0));
    });
    assert!(
        !launch
            .first_prompt_payload
            .first_prompt_body
            .0
            .contains("État"),
        "{}",
        launch.first_prompt_payload.first_prompt_body.0
    );
}

#[test]
fn a_handover_larger_than_the_rest_of_the_message_is_the_last_whole_part() {
    // The message does not fit one: the handover is a piece of its own,
    // cut off nowhere, in the last part.
    let handover = "x".repeat(1_047_300);
    let fixture = NexusFixture::new();
    leave(
        fixture.directory.path(),
        "abc123",
        Left::Text(handover.as_bytes()),
    );
    // A brief of its own size, so the rest is more than the margin the
    // handover leaves under one message.
    let launch = composed(&fixture, "claude-fixture", Some("abc123"), |profile| {
        profile.instruction_prompt = signal_flow::InstructionPrompt("y".repeat(2_000));
    });
    let parts = &launch.first_prompt_payload.prompt_part_vector;
    assert_eq!(parts.len(), 2, "the message is sent in two parts");
    let last = &parts[1].prompt_part_text;
    assert!(
        last.0
            .starts_with("Startup message, part 2 of 2, the last.")
    );
    assert!(last.0.ends_with(&handover));
    assert!(!parts[0].prompt_part_text.0.contains("xxxxxxxx"));
    assert!(
        launch
            .first_prompt_payload
            .first_prompt_body
            .0
            .ends_with(&handover)
    );
}

#[test]
fn a_simplified_flow_is_given_the_handover_after_its_first_message_only() {
    let fixture = NexusFixture::new();
    leave(
        fixture.directory.path(),
        "abc123",
        Left::Text(TEXT.as_bytes()),
    );
    let simplify = |instruction: &'static str| {
        move |profile: &mut signal_flow::LaunchProfile| {
            profile.flow_kind = signal_flow::FlowKind::Simplified;
            profile.tool_set = signal_flow::ToolSet::Explicit(Vec::new());
            profile.instruction_prompt = signal_flow::InstructionPrompt(instruction.into());
        }
    };
    let launch = composed(
        &fixture,
        "claude-fixture",
        Some("abc123"),
        simplify("Judge this."),
    );
    assert_eq!(
        launch.first_prompt_payload.first_prompt_body,
        signal_flow::FirstPromptBody(format!("Judge this.\n\n{TEXT}"))
    );
    // No first message, no turn to add it to.
    let launch = composed(&fixture, "claude-fixture", Some("abc123"), simplify(""));
    assert!(launch.first_prompt_payload.first_prompt_body.0.is_empty());
    assert!(launch.first_prompt_payload.prompt_part_vector.is_empty());
}

#[test]
fn the_file_source_reads_a_predecessors_file_under_the_launch_root_only() {
    let directory = tempfile::tempdir().unwrap();
    let root = directory.path();
    let source = HandoverFile;
    assert_eq!(
        source.handover(&address(Model::Sol), "abc123", root),
        Handover::Absent
    );
    leave(root, "abc123", Left::Text(TEXT.as_bytes()));
    assert_eq!(
        source.handover(&address(Model::Sol), "abc123", root),
        Handover::Text(TEXT.to_owned())
    );
    // Another flow's file, and another root's, are not this one's.
    assert_eq!(
        source.handover(&address(Model::Sol), "def456", root),
        Handover::Absent
    );
    let elsewhere = tempfile::tempdir().unwrap();
    assert_eq!(
        source.handover(&address(Model::Sol), "abc123", elsewhere.path()),
        Handover::Absent
    );
    // An empty file is none.
    leave(root, "def456", Left::Text(b""));
    assert_eq!(
        source.handover(&address(Model::Sol), "def456", root),
        Handover::Absent
    );
    // A file that is not UTF-8, or is not a file, is unreadable.
    leave(root, "aaa111", Left::Text(b"\xff"));
    assert_eq!(
        source.handover(&address(Model::Sol), "aaa111", root),
        Handover::Unreadable(HandoverFault::NotUtf8)
    );
    leave(root, "bbb222", Left::Directory);
    assert_eq!(
        source.handover(&address(Model::Sol), "bbb222", root),
        Handover::Unreadable(HandoverFault::Unreadable(format!(
            "{}: Is a directory (os error 21)",
            root.join("flows/bbb222/handover.md").display()
        )))
    );
    // A predecessor that does not name a flow is never joined to a path.
    for name in ["", "..", "../abc123", "a/b", ".hidden"] {
        assert_eq!(
            source.handover(&address(Model::Sol), name, root),
            Handover::Unreadable(HandoverFault::InvalidPredecessor),
            "{name:?}"
        );
    }
}

#[test]
fn a_file_the_nexus_may_not_read_is_unreadable() {
    let directory = tempfile::tempdir().unwrap();
    let root = directory.path();
    leave(root, "abc123", Left::Text(TEXT.as_bytes()));
    let file = root.join("flows/abc123/handover.md");
    fs::set_permissions(&file, fs::Permissions::from_mode(0o000)).unwrap();
    // A process that may read it anyway (root) shows nothing to refuse.
    let readable = fs::read(&file).is_ok();
    let reading = HandoverFile.handover(&address(Model::Sol), "abc123", root);
    fs::set_permissions(&file, fs::Permissions::from_mode(0o644)).unwrap();
    if !readable {
        assert_eq!(
            reading,
            Handover::Unreadable(HandoverFault::Unreadable(format!(
                "{}: Permission denied (os error 13)",
                file.display()
            )))
        );
    }
}

#[test]
fn an_installed_memory_source_reads_the_live_store_and_ignores_the_file() {
    use crate::composition::OpensLaunchComposer;
    let mut fixture = NexusFixture::new();
    leave(fixture.directory.path(), "abc123", Left::Text(b"file text"));
    let at = address(Model::Sol);
    *fixture.nexus.composer.edit() = fixture
        .nexus
        .composer
        .current()
        .as_ref()
        .clone()
        .with_handover_source(std::sync::Arc::new(crate::MemoryHandoverSource(
            fixture.nexus.store.clone(),
        )));
    fixture
        .nexus
        .store
        .ensure_live_handover(&at, "abc123")
        .unwrap();
    fixture
        .nexus
        .store
        .keep_handover(
            &at,
            &at,
            signal_flow::Section {
                title: signal_flow::Title("live".into()),
                description: signal_flow::Description("from memory".into()),
                body: signal_flow::Body("same live store".into()),
            },
            signal_flow::Touch::Unknown,
        )
        .unwrap();
    let launch = composed(&fixture, "claude-fixture", Some("abc123"), |profile| {
        profile.address = at.clone();
    });
    let body = &launch.first_prompt_payload.first_prompt_body;
    let handover = "same live store";
    assert!(
        body.0.trim_end().ends_with(handover),
        "{body}",
        body = body.0
    );
    assert_eq!(body.0.matches(handover).count(), 1, "{body}", body = body.0);
    for forbidden in ["file text", "## live", "from memory"] {
        assert!(!body.0.contains(forbidden), "{body}", body = body.0);
    }
}

#[test]
fn orphaned_handover_is_not_composed_and_remains_in_its_own_generation() {
    use crate::composition::OpensLaunchComposer;
    use crate::store::handover::{HandoverWriter, JudgesHandoverOwner};
    use crate::store::registration::WithdrawsLocalRegistration;
    use crate::store::{FlowRegistration, RegistersFlowIdentity};
    use signal_flow::{HandoverRefusal, Section, Title, Touch};

    const ARCHIVED: &str = "0a0a0a";
    const OLD: &str = "1b1b1b";
    const CURRENT: &str = "2c2c2c";
    let mut fixture = NexusFixture::new();
    let store = &fixture.nexus.store;
    let at = address(Model::Sol);
    let section = |title: &str, body: &str| Section {
        title: Title(title.into()),
        description: signal_flow::Description("kept in Memory".into()),
        body: signal_flow::Body(body.into()),
    };
    let historic = section("continuity", "archived snapshot");
    let carried = section("continuity", "stranded live sections");
    let removable = section("discard", "temporary live section");
    let replacement = section("continuity", "kept by the current flow");
    let source = std::sync::Arc::new(crate::MemoryHandoverSource(store.clone()));
    *fixture.nexus.composer.edit() = fixture
        .nexus
        .composer
        .current()
        .as_ref()
        .clone()
        .with_handover_source(source.clone());

    let seat = |flow_id: &str| {
        store.seed_metaflow(metaflow(
            Model::Sol,
            State::Awake(flow_ethos::FlowId(flow_id.into())),
            vec![],
            vec![],
        ));
    };
    let register = |flow_id: &str| {
        let mut flow = fixture.node();
        flow.flow_id = flow_ethos::FlowId(flow_id.into());
        flow.session_id =
            signal_flow::SessionId(format!("01a0b22c-e24f-7452-9940-644908{flow_id}"));
        flow.origin = signal_flow::Origin::Unbound;
        assert!(matches!(
            store.register_flow(flow).unwrap(),
            FlowRegistration::Registered(_)
        ));
    };
    let remove = |flow_id: &str| {
        assert!(store.judged_flow(flow_id).unwrap().is_some());
        use crate::registering::RegistrationPresence::{Foreign, Local};
        assert_eq!(
            store
                .withdraw_if_foreign(&at, |id| Ok(if id.0 == flow_id { Foreign } else { Local }))
                .unwrap(),
            Foreign,
        );
        assert!(store.judged_flow(flow_id).unwrap().is_none());
    };

    store.ensure_live_handover(&at, ARCHIVED).unwrap();
    store
        .keep_handover(&at, &at, historic.clone(), Touch::Unknown)
        .unwrap();
    store
        .close_handover_for_successor(&at, ARCHIVED, OLD)
        .unwrap();
    let archive = store.closed_handovers(&at, 0).unwrap();
    register(OLD);
    seat(OLD);
    let old = store.handover_writer(&at).unwrap();
    for item in [&carried, &removable] {
        store
            .keep_handover_for_flow(&old, item.clone(), Touch::Unknown)
            .unwrap();
    }

    register(CURRENT);
    seat(CURRENT);
    let current = store.handover_writer(&at).unwrap();
    assert_eq!(
        store.keep_handover_for_flow(&current, replacement.clone(), Touch::Unknown),
        Err(HandoverRefusal::NotOwner),
        "the previous writer's still-recorded generation is not orphaned"
    );
    assert_eq!(store.kept_handover_body(&at, CURRENT).unwrap(), None);
    seat(OLD);
    remove(OLD);
    seat(CURRENT);

    let launch = composed(&fixture, "claude-fixture", Some(CURRENT), |profile| {
        profile.address = at.clone();
    });
    let prompt = &launch.first_prompt_payload.first_prompt_body.0;
    for item in [&historic, &carried, &removable] {
        assert!(!prompt.contains(&item.body.0), "{prompt}");
    }
    assert_eq!(store.kept_handover_body(&at, ARCHIVED).unwrap(), None);
    assert_eq!(store.kept_handover_body(&at, "ffffff").unwrap(), None);

    let unchanged = store.handover_memory(&at).unwrap();
    assert_eq!(
        store.keep_handover_for_flow(&old, replacement.clone(), Touch::Unknown),
        Err(HandoverRefusal::NotOwner),
        "the stale id can no longer write even though the live row still names it"
    );
    let other = address(Model::Astra);
    let wrong_address = HandoverWriter {
        address: other.clone(),
        flow_id: current.flow_id.clone(),
    };
    assert_eq!(
        store.keep_handover_for_flow(&wrong_address, replacement.clone(), Touch::Unknown),
        Err(HandoverRefusal::NotOwner)
    );
    assert_eq!(store.handover_memory(&other).unwrap(), None);
    assert_eq!(store.handover_memory(&at).unwrap(), unchanged);
    assert_eq!(
        store.keep_handover_for_flow(&current, replacement.clone(), Touch::Unknown),
        Err(HandoverRefusal::NotOwner)
    );
    assert_eq!(
        store.drop_handover_for_flow(&current, removable.title, Touch::Unknown),
        Err(HandoverRefusal::NotOwner)
    );
    assert_eq!(store.handover_memory(&at).unwrap(), unchanged);
    assert_eq!(store.closed_handovers(&at, 0).unwrap(), archive);
}

/// Runtime composition never falls back to a file at `flows/<predecessor>/handover.md` under the
/// launch root.
#[test]
fn an_installed_memory_source_does_not_read_the_predecessor_file() {
    use crate::composition::OpensLaunchComposer;
    let mut fixture = NexusFixture::new();
    leave(fixture.directory.path(), "abc123", Left::Text(b"file text"));
    let at = address(Model::Sol);
    *fixture.nexus.composer.edit() = fixture
        .nexus
        .composer
        .current()
        .as_ref()
        .clone()
        .with_handover_source(std::sync::Arc::new(crate::MemoryHandoverSource(
            fixture.nexus.store.clone(),
        )));
    let launch = composed(&fixture, "claude-fixture", Some("abc123"), |profile| {
        profile.address = at.clone();
    });
    let body = &launch.first_prompt_payload.first_prompt_body;
    assert_eq!(
        body.0.matches("file text").count(),
        0,
        "{body}",
        body = body.0
    );
    let source = crate::MemoryHandoverSource(fixture.nexus.store.clone());
    assert_eq!(
        source.handover(&at, "abc123", Path::new("")),
        Handover::Absent,
        "with no root only Memory is read"
    );
}

#[test]
fn memory_source_does_not_start_from_closed_generations_at_any_root() {
    let fixture = NexusFixture::new();
    let at = address(Model::Sol);
    fixture
        .nexus
        .store
        .ensure_live_handover(&at, "abc123")
        .unwrap();
    fixture
        .nexus
        .store
        .keep_handover(
            &at,
            &at,
            signal_flow::Section {
                title: signal_flow::Title("old".into()),
                description: signal_flow::Description("d".into()),
                body: signal_flow::Body("one".into()),
            },
            signal_flow::Touch::Unknown,
        )
        .unwrap();
    fixture
        .nexus
        .store
        .close_handover_for_successor(&at, "abc123", "def456")
        .unwrap();
    fixture
        .nexus
        .store
        .keep_handover(
            &at,
            &at,
            signal_flow::Section {
                title: signal_flow::Title("new".into()),
                description: signal_flow::Description("d".into()),
                body: signal_flow::Body("two".into()),
            },
            signal_flow::Touch::Unknown,
        )
        .unwrap();
    let source = crate::MemoryHandoverSource(fixture.nexus.store.clone());
    let root_a = tempfile::tempdir().unwrap();
    let root_b = tempfile::tempdir().unwrap();
    assert_eq!(
        source.handover(&at, "abc123", root_a.path()),
        Handover::Absent
    );
    assert_eq!(
        source.handover(&at, "abc123", root_b.path()),
        Handover::Absent
    );
    assert_eq!(
        source.handover(&at, "def456", root_a.path()),
        Handover::Text("two".into())
    );
    assert_eq!(
        source.handover(&at, "missing", root_a.path()),
        Handover::Absent
    );
}

/// OneShot completion does not compose a hypothetical next Start.
#[test]
fn one_shot_closes_without_preflighting_another_start() {
    use super::refresh_and_compaction::{declare_seat, seat_refreshing_at};
    use super::waking::{CLAUDE_SEAT, append_main_rows, claude_agent, claude_seat, end_turn};
    use super::{ControlsHerdrSnapshot as _, PromptFixture};
    use crate::store::context::RecordsContextSize as _;
    use crate::waking::{AtStop, SleepsAndWakesSeats};
    for gone_root in [false, true] {
        let fixture = NexusFixture::new();
        fixture.accept_pane_operations(
            vec![claude_agent(&fixture)],
            PromptFixture::Prompted("w1:p3"),
        );
        claude_seat(&fixture, 1_000);
        append_main_rows(&fixture, &[end_turn("last-turn")]);
        seat_refreshing_at(&fixture, 200_000);
        fixture
            .nexus
            .store
            .record_context_size(CLAUDE_SEAT, 1_000)
            .unwrap();
        declare_seat(
            &fixture,
            Continuity::OneShot,
            vec!["spirit:core:0".into(), "intent:flow:0".into()],
        );
        if gone_root {
            let gone = tempfile::tempdir().unwrap();
            let root = gone.path().to_string_lossy().into_owned();
            drop(gone);
            let declarations = vec![ConfigureMetaflow {
                faculty: address(Model::Sol).fixture_faculty(),
                effort: meta_signal_flow::Effort::Default,
                leave_outs: signal_flow::LeaveOuts(Vec::new()),
                root_option: Some(meta_signal_flow::Root(root)),
                address: address(Model::Sol),
                system_modules: signal_flow::SystemModules(vec![
                    signal_flow::ModuleIdentity("spirit:core:0".into()),
                    signal_flow::ModuleIdentity("intent:flow:0".into()),
                ]),
                prompt_modules: signal_flow::PromptModules(vec![signal_flow::ModuleIdentity(
                    "knowledge:main-flow:0".into(),
                )]),
                flow_kind: signal_flow::FlowKind::Regular,
                tool_set: signal_flow::ToolSet::Default,
                continuity: Continuity::OneShot,
                refresh_mode: meta_signal_flow::RefreshMode::Automatic,
                purpose: meta_signal_flow::Purpose(String::new()),
                records: meta_signal_flow::Records(vec![]),
            }];
            fixture
                .nexus
                .store
                .configure_change(declarations.fixture_domains())
                .expect("fixture names are registered");
            fixture
                .nexus
                .store
                .configure_change(ConfigurationChange::Metaflows(declarations))
                .expect("metaflow declared");
        } else {
            leave(
                fixture.directory.path(),
                CLAUDE_SEAT,
                Left::Text(b"not utf-8 \xff\xfe"),
            );
        };
        if gone_root {
            let change =
                ConfigurationChange::AmendAtAddress(meta_signal_flow::AmendAtAddress_Data {
                    address: address(Model::Sol),
                    change: meta_signal_flow::Change::RefreshMode(
                        meta_signal_flow::RefreshMode::Manual,
                    ),
                });
            fixture.nexus.store.configure_change(change).unwrap();
        }
        fixture.nexus.store.seed_metaflow(metaflow(
            Model::Sol,
            State::Awake(flow_ethos::FlowId(CLAUDE_SEAT.into())),
            vec![],
            vec![],
        ));

        assert_eq!(
            fixture.nexus.settle_stopped(CLAUDE_SEAT),
            AtStop::Slept(address(Model::Sol))
        );
        let metaflow = fixture
            .nexus
            .store
            .metaflow(&address(Model::Sol))
            .unwrap()
            .expect("metaflow");
        assert_eq!(metaflow.state, State::Asleep);
        let calls = fs::read_to_string(fixture.directory.path().join("herdr-operations.log"))
            .unwrap_or_default();
        assert!(calls.contains("pane close"), "{calls}");
    }
}

#[test]
fn a_clean_kept_body_is_composed_once_but_never_carried_into_the_next_generation() {
    use crate::composition::OpensLaunchComposer;
    use signal_flow::{Body, Description, Section, Title, Touch};
    let mut fixture = NexusFixture::new();
    let at = address(Model::Sol);
    let section = |body: &str| Section {
        title: Title("Handover".into()),
        description: Description("Read flows/retired/handover.md".into()),
        body: Body(body.into()),
    };
    *fixture.nexus.composer.edit() = fixture
        .nexus
        .composer
        .current()
        .as_ref()
        .clone()
        .with_handover_source(std::sync::Arc::new(crate::MemoryHandoverSource(
            fixture.nexus.store.clone(),
        )));
    let store = &fixture.nexus.store;
    store.ensure_live_handover(&at, "abc123").unwrap();
    store
        .keep_handover(&at, &at, section("first body"), Touch::Unknown)
        .unwrap();

    let first = composed(&fixture, "claude-fixture", Some("abc123"), |p| {
        p.address = at.clone()
    });
    let prompt = first.first_prompt_payload.first_prompt_body.0;
    assert_eq!(prompt.matches("first body").count(), 1, "{prompt}");
    assert!(!prompt.contains("handover.md"), "{prompt}");

    store
        .close_handover_for_successor(&at, "abc123", "def456")
        .unwrap();
    leave(
        fixture.directory.path(),
        "def456",
        Left::Text(b"unsigned disk handover"),
    );
    let empty = composed(&fixture, "claude-fixture", Some("def456"), |p| {
        p.address = at.clone()
    });
    let prompt = empty.first_prompt_payload.first_prompt_body.0;
    for absent in ["first body", "unsigned disk handover", "handover.md"] {
        assert!(!prompt.contains(absent), "{prompt}");
    }

    store
        .keep_handover(&at, &at, section("next body"), Touch::Unknown)
        .unwrap();
    let next = composed(&fixture, "claude-fixture", Some("def456"), |p| {
        p.address = at.clone()
    });
    let prompt = next.first_prompt_payload.first_prompt_body.0;
    assert_eq!(prompt.matches("next body").count(), 1, "{prompt}");
    for absent in ["first body", "unsigned disk handover", "handover.md"] {
        assert!(!prompt.contains(absent), "{prompt}");
    }
    assert_eq!(
        store.closed_handovers(&at, 0).unwrap()[0].section_vector,
        vec![section("first body")]
    );

    let conflicting = Section {
        title: Title("Carried".into()),
        ..section("second slot")
    };
    store
        .keep_handover(&at, &at, conflicting, Touch::Unknown)
        .unwrap();
    assert_eq!(store.kept_handover_body(&at, "def456").unwrap(), None);
}
