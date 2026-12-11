//! Registration finds the thread's Herdr pane by its session and by nothing
//! else: the pane whose agent of the right harness reports the session, or,
//! for an agent that reports none, whose foreground process runs it. The
//! pane's label is read nowhere, so a pane with no label and one labelled
//! unlike the flow title register alike.

use super::waking::SpawnedProcess;
use super::{
    NexusFixture, configure_existing_binding_model, existing_binding, write_native_identity_claim,
};
use crate::registering::ObservesRegistration;
use crate::store::faculty_fixture::NamesFixtureFaculty as _;
use meta_signal_flow::Session;
use signal_flow::{Faculty, HarnessKind};
use std::fs;
use std::path::PathBuf;
use std::process::Command;

const CLAUDE_SESSION: &str = "01a0b22c-e24f-4452-9940-64490878680f";
const CODEX_SESSION: &str = "01a0b22c-e24f-7452-9940-64490878680f";
const OTHER_SESSION: &str = "01a0b22c-e24f-7452-9940-64490878ffff";
const FLOW: &str = "a1b2c3";

/// One pane of the fixture Herdr: its agent as the snapshot shows it, the
/// label `pane get` would answer, and the process in its foreground.
struct ShownPane {
    agent: serde_json::Value,
    label: Option<&'static str>,
    process_id: u32,
}

fn agent(harness: &str, pane: &str, reported: Option<&str>) -> serde_json::Value {
    let mut agent = serde_json::json!({
        "agent": harness,
        "agent_status": "idle",
        "interactive_ready": true,
        "name": format!("agent-{pane}"),
        "pane_id": pane,
        "terminal_id": format!("terminal-{pane}"),
        "workspace_id": "w1",
        "tab_id": format!("tab-{pane}"),
    });
    if let Some(session) = reported {
        agent["agent_session"] = serde_json::json!({
            "source": format!("herdr:{harness}"), "agent": harness, "kind": "id", "value": session,
        });
    }
    agent
}

fn claude_pane(pane: &str, reported: &str, label: Option<&'static str>) -> ShownPane {
    ShownPane {
        agent: agent("claude", pane, Some(reported)),
        label,
        process_id: std::process::id(),
    }
}

/// A Codex pane that reports no session, its foreground process resuming
/// `resumed` under the configured endpoint, as a remote-resumed Codex TUI
/// runs.
fn codex_pane(
    pane: &str,
    resumed: &str,
    label: Option<&'static str>,
) -> (ShownPane, SpawnedProcess) {
    let tui = SpawnedProcess(
        Command::new("sh")
            .args([
                "-c",
                "sleep 60; :",
                "codex",
                "--remote",
                "unix://unused",
                "resume",
                resumed,
            ])
            .spawn()
            .unwrap(),
    );
    let shown = ShownPane {
        agent: agent("codex", pane, None),
        label,
        process_id: tui.0.id(),
    };
    (shown, tui)
}

/// A fixture Herdr that shows `panes` in its one session, logging every call.
fn herdr_shows(fixture: &NexusFixture, panes: &[ShownPane]) -> PathBuf {
    let log = fixture.directory.path().join("herdr-calls.log");
    let snapshot = serde_json::json!({
        "id": "cli:api:snapshot",
        "result": {"snapshot": {
            "agents": panes.iter().map(|pane| pane.agent.clone()).collect::<Vec<_>>(),
            "protocol": 22, "version": "0.9.5",
        }, "type": "session_snapshot"}
    });
    let mut labels = String::new();
    let mut processes = String::new();
    for pane in panes {
        let id = pane.agent["pane_id"].as_str().unwrap();
        let label = pane
            .label
            .map(|label| format!(",\"label\":\"{label}\""))
            .unwrap_or_default();
        labels.push_str(&format!(
            "    \"{id}\") printf '{{\"result\":{{\"pane\":{{\"pane_id\":\"{id}\"{label}}}}}}}\\n' ;;\n"
        ));
        processes.push_str(&format!(
            "    \"{id}\") printf '{{\"result\":{{\"process_info\":{{\"pane_id\":\"{id}\",\"foreground_processes\":[{{\"pid\":{}}}]}}}}}}\\n' ;;\n",
            pane.process_id
        ));
    }
    use crate::fixture_executable::{FixtureExecutable, InstallsScript};
    FixtureExecutable {
        path: fixture.snapshot_program.clone(),
    }
    .install(&format!(
        "#!/bin/sh\nprintf '%s\\n' \"$*\" >> '{}'\n{}\ncase \"$3 $4\" in\n  \"api snapshot\") printf '%s\\n' '{}' ;;\n  \"pane get\") case \"$5\" in\n{labels}  esac ;;\n  \"pane process-info\") case \"$6\" in\n{processes}  esac ;;\n  *) exit 64 ;;\nesac\n",
        log.display(),
        fixture.session_listing(),
        snapshot,
    ));
    log
}

/// The fixture lists only its one Herdr session.
fn one_herdr_session(fixture: &NexusFixture) {
    fixture.list_herdr_sessions(&[(
        "messaging-build",
        fixture
            .directory
            .path()
            .join("herdr-config/sessions/messaging-build/herdr.sock"),
    )]);
}

/// A Mind Sol thread of `harness` running `session`, claimed under FLOW.
struct Thread {
    address: Faculty,
    session: Session,
    harness: HarnessKind,
}

impl Thread {
    fn of(fixture: &NexusFixture, harness: HarnessKind, session: &str) -> Self {
        configure_existing_binding_model(fixture);
        one_herdr_session(fixture);
        let mut binding = existing_binding(FLOW, "w1:p1");
        binding.harness_kind = harness.clone();
        binding.native_session_id = signal_flow::NativeSessionId(session.into());
        write_native_identity_claim(fixture, &binding);
        if harness == HarnessKind::Codex {
            let rollouts = fixture.directory.path().join("native-transcripts/codex");
            fs::create_dir_all(&rollouts).unwrap();
            fs::write(
                rollouts.join(format!("rollout-{session}.jsonl")),
                format!(
                    "{}\n",
                    serde_json::json!({"type":"session_meta","payload":{"id":session}})
                ),
            )
            .unwrap();
        }
        let address = "registerSeatMindSol".fixture_faculty();
        super::waking::declare_maintained(fixture, address.clone(), signal_flow::Model::Sol);
        Self {
            address,
            session: Session(session.into()),
            harness,
        }
    }

    fn registers(
        &self,
        fixture: &NexusFixture,
    ) -> Result<(meta_signal_flow::FlowBinding, signal_flow::FlowNode), String> {
        fixture.nexus.registration_seat(
            &self.address,
            &self.session,
            signal_flow::FlowId(FLOW.into()),
            self.harness.clone(),
        )
    }
}

fn pane_of(
    registered: Result<(meta_signal_flow::FlowBinding, signal_flow::FlowNode), String>,
) -> String {
    registered.expect("the thread registers").0.herdr_pane_id.0
}

fn never_read_a_label(log: &PathBuf) {
    let calls = fs::read_to_string(log).unwrap();
    assert!(
        calls.lines().next().is_some() && !calls.contains("pane get"),
        "registration read a pane label: {calls}"
    );
}

#[test]
fn a_claude_pane_with_no_label_registers() {
    let fixture = NexusFixture::new();
    let thread = Thread::of(&fixture, HarnessKind::Claude, CLAUDE_SESSION);
    let log = herdr_shows(&fixture, &[claude_pane("w1:p1", CLAUDE_SESSION, None)]);
    assert_eq!(pane_of(thread.registers(&fixture)), "w1:p1");
    never_read_a_label(&log);
}

#[test]
fn a_claude_pane_labelled_unlike_the_title_registers_and_a_pane_labelled_as_the_title_does_not() {
    let fixture = NexusFixture::new();
    let thread = Thread::of(&fixture, HarnessKind::Claude, CLAUDE_SESSION);
    // The pane that carries the exact title runs another session; the pane
    // that runs this one is labelled as the living named it.
    let log = herdr_shows(
        &fixture,
        &[
            claude_pane("w1:p1", OTHER_SESSION, Some("{ Code registerSeatMindSol }")),
            claude_pane("w1:p2", CLAUDE_SESSION, Some("Design Ethos One")),
        ],
    );
    assert_eq!(pane_of(thread.registers(&fixture)), "w1:p2");
    never_read_a_label(&log);
}

#[test]
fn a_codex_pane_with_no_label_registers() {
    let fixture = NexusFixture::new();
    let thread = Thread::of(&fixture, HarnessKind::Codex, CODEX_SESSION);
    let (pane, _tui) = codex_pane("w1:p1", CODEX_SESSION, None);
    let log = herdr_shows(&fixture, &[pane]);
    assert_eq!(pane_of(thread.registers(&fixture)), "w1:p1");
    never_read_a_label(&log);
}

#[test]
fn a_codex_pane_labelled_unlike_the_title_registers_and_a_pane_labelled_as_the_title_does_not() {
    let fixture = NexusFixture::new();
    let thread = Thread::of(&fixture, HarnessKind::Codex, CODEX_SESSION);
    let (decoy, _decoy_tui) =
        codex_pane("w1:p1", OTHER_SESSION, Some("{ Code registerSeatMindSol }"));
    let (exact, _tui) = codex_pane("w1:p2", CODEX_SESSION, Some("Design Nexus One"));
    let log = herdr_shows(&fixture, &[decoy, exact]);
    assert_eq!(pane_of(thread.registers(&fixture)), "w1:p2");
    never_read_a_label(&log);
}

#[test]
fn a_session_that_no_pane_runs_is_refused_for_claude_and_for_codex() {
    let fixture = NexusFixture::new();
    let thread = Thread::of(&fixture, HarnessKind::Claude, CLAUDE_SESSION);
    herdr_shows(
        &fixture,
        &[claude_pane(
            "w1:p1",
            OTHER_SESSION,
            Some("{ Code registerSeatMindSol }"),
        )],
    );
    assert_eq!(
        thread.registers(&fixture).err().as_deref(),
        Some("no Herdr pane runs the native session")
    );

    let fixture = NexusFixture::new();
    let thread = Thread::of(&fixture, HarnessKind::Codex, CODEX_SESSION);
    let (pane, _tui) = codex_pane("w1:p1", OTHER_SESSION, Some("{ Code registerSeatMindSol }"));
    herdr_shows(&fixture, &[pane]);
    assert_eq!(
        thread.registers(&fixture).err().as_deref(),
        Some("no Herdr pane runs the native session")
    );
}

#[test]
fn a_session_that_two_panes_run_is_refused_for_claude_and_for_codex() {
    let fixture = NexusFixture::new();
    let thread = Thread::of(&fixture, HarnessKind::Claude, CLAUDE_SESSION);
    herdr_shows(
        &fixture,
        &[
            claude_pane(
                "w1:p1",
                CLAUDE_SESSION,
                Some("{ Code registerSeatMindSol }"),
            ),
            claude_pane("w1:p2", CLAUDE_SESSION, None),
        ],
    );
    assert_eq!(
        thread.registers(&fixture).err().as_deref(),
        Some("the native session runs in more than one Herdr pane")
    );

    let fixture = NexusFixture::new();
    let thread = Thread::of(&fixture, HarnessKind::Codex, CODEX_SESSION);
    let (first, _first_tui) = codex_pane("w1:p1", CODEX_SESSION, None);
    let (second, _second_tui) = codex_pane("w1:p2", CODEX_SESSION, Some("Design Nexus One"));
    herdr_shows(&fixture, &[first, second]);
    assert_eq!(
        thread.registers(&fixture).err().as_deref(),
        Some("the native session runs in more than one Herdr pane")
    );
}

#[test]
fn a_session_that_two_herdr_sessions_run_is_refused() {
    let fixture = NexusFixture::new();
    let thread = Thread::of(&fixture, HarnessKind::Claude, CLAUDE_SESSION);
    herdr_shows(&fixture, &[claude_pane("w1:p1", CLAUDE_SESSION, None)]);
    // The fixture's Herdr answers every session with the same snapshot.
    let directory = fixture.directory.path().join("herdr-config");
    fixture.list_herdr_sessions(&[
        ("default", directory.join("herdr.sock")),
        (
            "messaging-build",
            directory.join("sessions/messaging-build/herdr.sock"),
        ),
    ]);
    assert_eq!(
        thread.registers(&fixture).err().as_deref(),
        Some("the native session runs in more than one Herdr pane")
    );
}

/// Register and RegisterVisitor at a faculty the directory does not hold
/// are refused UnknownFaculty, naming it, as any meta input's unknown
/// faculty is; nothing is observed and nothing is stored.
#[test]
fn registration_at_an_undeclared_faculty_is_refused_unknown_faculty() {
    use crate::Dispatches;
    use crate::store::ReadsFlowRows;
    use meta_signal_flow::{Input, Output, Refused_Data};
    let fixture = NexusFixture::new();
    let undeclared = "registerSeatMindSol".fixture_faculty();
    let session = || Session(CLAUDE_SESSION.into());
    for input in [
        Input::Register(meta_signal_flow::Register_Data {
            faculty: undeclared.clone(),
            session: session(),
        }),
        Input::RegisterVisitor(meta_signal_flow::RegisterVisitor_Data {
            faculty: undeclared.clone(),
            session: session(),
        }),
    ] {
        assert_eq!(
            fixture.nexus.dispatch_meta(input),
            Output::Refused(Refused_Data::UnknownFaculty(undeclared.clone()))
        );
    }
    assert_eq!(fixture.nexus.store.flow_node(FLOW).unwrap(), None);
}
