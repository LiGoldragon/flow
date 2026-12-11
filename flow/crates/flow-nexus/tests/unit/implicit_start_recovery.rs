//! Offline recovery of the actual implicit Start and its durable pane receipt.

use super::NexusFixture;
use super::waking::{
    FreshWorld, ReadsFreshWorld, WakesFreshClaude, address, maintain, maintain_without_prompt,
    metaflow,
};
use crate::Dispatches;
use crate::fixture_executable::{FixtureExecutable, InstallsScript};
use crate::generated::operation::{LaunchReservation, Operation, Outcome, Reserved_Data};
use crate::generated::starter::CarriesFlowId;
use crate::herdr::launch::ChecksComposedLaunch;
use crate::launching::ReconcilesInterruptedLaunches;
use crate::performing::Performs;
use crate::sending::LaunchesDeclared;
use crate::store::down::{DownPhase, ImplicitStartAdmission, RecordsDown};
use crate::store::launch_reservation_owner::TracksLaunchClaims;
use crate::store::logical_delivery::RecordsLogicalDeliveries;
use crate::store::metaflow::{SeedsMetaflow, SleepsMetaflows};
use crate::store::{
    LaunchOutcome, ReadsCreatedLaunchPane, ReadsLaunchAttempt, RecordsCreatedLaunchPane,
    RecordsLaunchOutcome, RecordsNativeLaunchIntent,
};
use flow_ethos::{Delivery, State};
use signal_flow::{
    Address, DeliveryId, DeliveryState, HarnessKind, HerdrAgentName, HerdrPaneBinding, HerdrPaneId,
    HerdrTerminalId, HerdrWorkspaceId, Input, InstructionPrompt, LaunchAttemptReservation,
    LaunchRequest, LaunchRequestId, Message, Model, NativeLaunchIntent, Origin, Output,
    PrivateSendResponse, Remembering, RememberingDepth, Request, SentBy,
};
use std::fs;

#[derive(Clone, Copy)]
enum Snapshot {
    Bare,
    Absent,
    Incomplete,
}

struct CrashFoundStart {
    fixture: NexusFixture,
    world: FreshWorld,
    address: Address,
    request: LaunchRequestId,
    queued: DeliveryId,
    pane: HerdrPaneBinding,
}

impl CrashFoundStart {
    fn new(snapshot: Snapshot, spawn_requested: bool) -> Self {
        let mut fixture = NexusFixture::new();
        let world = fixture.fresh_claude_world();
        let address = address(Model::Sol);
        maintain(&fixture, address.clone());
        fixture
            .nexus
            .store
            .seed_metaflow(metaflow(Model::Sol, State::Asleep, vec![], vec![]));
        let PrivateSendResponse::SendAccepted(delivery) = fixture
            .nexus
            .store
            .accept_logical_delivery(
                &address,
                SentBy::Sender(super::waking::address(Model::Opus)),
                Delivery::Queue,
                Message::Soft(Request::Notice(
                    "the exact Start owns this admission".into(),
                )),
                None,
            )
            .unwrap()
        else {
            panic!("fixture delivery must be admitted");
        };
        let (mut profile, predecessor) = fixture
            .nexus
            .declared_profile(
                LaunchRequest {
                    address: address.clone(),
                    remembering: Remembering::Predecessors(RememberingDepth(0)),
                    instruction_prompt: InstructionPrompt(String::new()),
                },
                false,
            )
            .unwrap();
        assert!(predecessor.is_none());
        profile.prompt_modules.0.clear();
        profile.instruction_prompt.0.clear();
        let request = profile.launch_request_id.clone();
        assert_eq!(
            fixture
                .nexus
                .store
                .begin_implicit_down_start(&address, &request, None, String::new())
                .unwrap(),
            ImplicitStartAdmission::Started
        );
        let composed = fixture.nexus.perform(Operation::Compose(profile));
        let Outcome::Composed(composed) = composed else {
            panic!("fixture Start did not compose: {composed:?}");
        };
        assert_eq!(composed.harness_kind, HarnessKind::Claude);
        let reserved = fixture.nexus.perform(Operation::Reserve(LaunchReservation {
            composed_launch: composed.clone(),
            origin: Origin::Unbound,
        }));
        let Outcome::Reserved(Reserved_Data {
            launch_attempt_reservation: LaunchAttemptReservation::Reserved(_),
            flow_id_option: Some(alias),
        }) = reserved
        else {
            panic!("fixture Start did not reserve its Claude identity: {reserved:?}");
        };
        let composed = composed.carrying_flow_id(&alias.0);
        assert!(
            fixture
                .nexus
                .store
                .record_native_launch_intent(NativeLaunchIntent {
                    launch_request_id: request.clone(),
                    prompt_sha256: composed.first_prompt_payload.prompt_sha256.clone(),
                    harness_kind: composed.harness_kind.clone(),
                    model_name: composed.launch_profile.model_name.clone(),
                    effort: composed.launch_profile.effort.clone(),
                    system_prompt_sha256: composed.system_prompt.system_prompt_sha256.clone(),
                    prompt_sha256_vector: composed.part_hashes(),
                })
                .unwrap()
        );
        // The synthetic Open already returned these IDs before the crash;
        // no workspace create or harness start is performed by fixture setup.
        let pane = HerdrPaneBinding {
            launch_request_id: request.clone(),
            herdr_session_name: composed.launch_profile.herdr_session_name.clone(),
            herdr_agent_name: HerdrAgentName(composed.launch_agent_name()),
            herdr_workspace_id: HerdrWorkspaceId("w7".into()),
            herdr_pane_id: HerdrPaneId("w7:p1".into()),
            herdr_terminal_id: HerdrTerminalId("term-fresh".into()),
        };
        assert!(
            fixture
                .nexus
                .store
                .record_created_launch_pane(pane.clone())
                .unwrap()
        );
        if spawn_requested {
            // A crash after this one-shot write may have submitted Spawn
            // even though no harness is visible in the later inventory.
            assert_eq!(
                fixture
                    .nexus
                    .store
                    .request_harness_start(&request.0)
                    .unwrap(),
                Some(pane.clone())
            );
        }
        fs::write(world.state.join("workspace"), "7").unwrap();
        if !matches!(snapshot, Snapshot::Incomplete) {
            fs::write(world.state.join("bare-inventory-full"), "").unwrap();
        }
        if matches!(snapshot, Snapshot::Absent) {
            fs::write(world.state.join("closed-7"), "").unwrap();
        }

        // The stock fake has a complete strict snapshot for the pre-Spawn
        // probe. After agent start restore its ordinary live-agent roster so
        // the real Register/Title/Confirm tail sees the started agent.
        let base = world.state.join("herdr-base");
        fs::rename(&fixture.snapshot_program, &base).unwrap();
        FixtureExecutable {
            path: fixture.snapshot_program.clone(),
        }
        .install(&format!(
            "#!/bin/sh\ncase \"$*\" in *'agent start'*) rm -f '{}/bare-inventory-full';; esac\nexec '{}' \"$@\"\n",
            world.state.display(),
            base.display()
        ));
        fixture.restarted();
        fs::write(world.state.join("calls"), "").unwrap();
        let crash = Self {
            fixture,
            world,
            address,
            request,
            queued: delivery.delivery_id,
            pane,
        };
        crash.assert_fenced();
        crash
    }

    fn assert_fenced(&self) {
        let store = &self.fixture.nexus.store;
        assert!(
            store
                .implicit_down_start(&self.address, &self.request)
                .unwrap()
        );
        assert_eq!(
            store.down(&self.address).unwrap().unwrap().phase,
            DownPhase::Starting(self.request.clone())
        );
        assert_eq!(
            store.metaflow(&self.address).unwrap().unwrap().queue.0[0].delivery_id,
            self.queued
        );
        assert_eq!(
            store
                .logical_delivery_snapshot(&self.queued)
                .unwrap()
                .unwrap()
                .delivery_state,
            DeliveryState::Queued
        );
        assert!(store.launch_outcome(&self.request.0).unwrap().is_none());
    }

    fn native_calls(&self, command: &str) -> usize {
        self.world
            .calls()
            .lines()
            .filter(|line| line.contains(command))
            .count()
    }

    fn start_replay(&self) -> Output {
        self.fixture
            .nexus
            .dispatch(Input::Start(self.address.clone()))
    }
}

#[test]
fn implicit_start_recovery_adopts_exact_bare_pane_without_opening_another() {
    let crash = CrashFoundStart::new(Snapshot::Bare, false);
    crash.fixture.nexus.reconcile_interrupted_launches();
    let store = &crash.fixture.nexus.store;
    assert!(
        store.down(&crash.address).unwrap().is_none(),
        "{}",
        crash.world.calls()
    );
    assert_eq!(crash.native_calls("workspace create"), 0);
    assert_eq!(crash.world.claude_starts(), 1);
    let attempt = store.launch_attempt(&crash.request.0).unwrap().unwrap();
    assert!(matches!(
        store.launch_outcome(&crash.request.0).unwrap(),
        Some(LaunchOutcome::Started(_))
    ));
    assert_eq!(
        attempt
            .native_launch_binding_option
            .unwrap()
            .herdr_pane_binding,
        crash.pane
    );
}

#[test]
fn implicit_start_recovery_proven_absence_reopens_same_request_once() {
    let crash = CrashFoundStart::new(Snapshot::Absent, false);
    let response = crash.start_replay();
    assert!(
        matches!(response, Output::StartedDry(_)),
        "{response:?}; {}",
        crash.world.calls()
    );
    let store = &crash.fixture.nexus.store;
    assert!(store.down(&crash.address).unwrap().is_none());
    let new = store
        .recorded_launch_pane(&crash.request.0)
        .unwrap()
        .unwrap();
    assert_eq!(new.launch_request_id, crash.request);
    assert_eq!(new.herdr_pane_id.0, "w8:p1");
    assert_eq!(new.herdr_terminal_id.0, "term-fresh-8");
    assert_eq!(crash.native_calls("workspace create"), 1);
    assert_eq!(crash.world.claude_starts(), 1);
    crash.fixture.nexus.reconcile_interrupted_launches();
    assert_eq!(crash.native_calls("workspace create"), 1);
    assert_eq!(crash.world.claude_starts(), 1);
}

#[test]
fn implicit_start_recovery_incomplete_snapshot_keeps_exact_pane_and_queue() {
    let crash = CrashFoundStart::new(Snapshot::Incomplete, false);
    assert!(
        matches!(crash.start_replay(), Output::LaunchPending(attempt)
        if attempt.launch_request_id == crash.request)
    );
    crash.assert_fenced();
    let store = &crash.fixture.nexus.store;
    assert_eq!(
        store.recorded_launch_pane(&crash.request.0).unwrap(),
        Some(crash.pane.clone())
    );
    assert!(crash.native_calls("api snapshot") > 0);
    assert_eq!(crash.native_calls("workspace create"), 0);
    assert_eq!(crash.native_calls("agent start"), 0);
}

#[test]
fn implicit_start_recovery_issued_spawn_cannot_retry_on_pane_absence() {
    let crash = CrashFoundStart::new(Snapshot::Absent, true);
    assert!(
        matches!(crash.start_replay(), Output::LaunchPending(attempt)
        if attempt.launch_request_id == crash.request)
    );
    crash.assert_fenced();
    assert_eq!(
        crash
            .fixture
            .nexus
            .store
            .recoverable_launch_pane(&crash.request.0)
            .unwrap(),
        Some(crash.pane.clone())
    );
    assert!(crash.native_calls("api snapshot") > 0);
    assert_eq!(crash.native_calls("workspace create"), 0);
    assert_eq!(crash.native_calls("agent start"), 0);
}

/// A Claude implicit Start that Herdr refused `agent_not_ready`, as it does
/// at the workspace-trust prompt, while its pane still shows the agent.
struct FailedOwnerForensic {
    fixture: NexusFixture,
    world: FreshWorld,
    address: Address,
    request: LaunchRequestId,
    refused: Output,
}

impl FailedOwnerForensic {
    fn snapshot(panes: Vec<serde_json::Value>, agents: Vec<serde_json::Value>) -> String {
        use serde_json::json;
        let rect = json!({"x":0,"y":0,"width":80,"height":24});
        let (mut workspaces, mut tabs, mut layouts) = (Vec::new(), Vec::new(), Vec::new());
        for (index, pane) in panes.iter().enumerate() {
            let (workspace, tab, id) = (&pane["workspace_id"], &pane["tab_id"], &pane["pane_id"]);
            let (focused, status) = (&pane["focused"], &pane["agent_status"]);
            workspaces.push(json!({
                "workspace_id":workspace, "number":index+1, "label":"fixture",
                "focused":focused, "pane_count":1, "tab_count":1,
                "active_tab_id":tab, "agent_status":status
            }));
            tabs.push(json!({
                "tab_id":tab, "workspace_id":workspace, "number":1, "label":"fixture",
                "focused":focused, "pane_count":1, "agent_status":status
            }));
            layouts.push(json!({
                "workspace_id":workspace, "tab_id":tab, "zoomed":false,
                "area":rect, "focused_pane_id":id,
                "panes":[{"pane_id":id,"focused":true,"rect":rect}], "splits":[]
            }));
        }
        let focus = panes.last().unwrap().clone();
        json!({
            "id":"cli:api:snapshot",
            "result":{"type":"session_snapshot","snapshot":{
                "focused_workspace_id":focus["workspace_id"],
                "focused_tab_id":focus["tab_id"],
                "focused_pane_id":focus["pane_id"],
                "workspaces":workspaces, "tabs":tabs, "layouts":layouts,
                "panes":panes, "agents":agents, "protocol":20, "version":"0.8.2"
            }}
        })
        .to_string()
    }

    fn with_handover(text: Option<&str>) -> Self {
        use crate::store::{FlowStore, ManagesMetaflowState, OpensFlowStore};
        let configured = super::configuring::ConfiguredStore::new();
        let mut fixture = NexusFixture::with_opened_store(|path| {
            fs::copy(configured.path(), path).unwrap();
            let store = FlowStore::open_configured(path).unwrap();
            let mut config = store
                .configuration_snapshot()
                .unwrap()
                .unwrap()
                .configured_nexus
                .0;
            config.source_root.0 = path.parent().unwrap().to_str().unwrap().into();
            config.herdr_config_root.0 = path
                .parent()
                .unwrap()
                .join("herdr-config")
                .to_str()
                .unwrap()
                .into();
            store
                .configure_change(meta_signal_flow::ConfigurationChange::Nexus(config))
                .unwrap();
            store
        });
        let world = fixture.fresh_claude_world();
        let address = address(Model::Sol);
        maintain_without_prompt(&fixture, address.clone());
        Self::install_herdr(&fixture, &world);
        let input = if let Some(text) = text {
            let path = world.state.join("handover.md");
            fs::write(&path, text).unwrap();
            Input::StartWithHandover(signal_flow::StartWithHandover_Data {
                address: address.clone(),
                handover_path: signal_flow::HandoverPath(path.to_str().unwrap().into()),
            })
        } else {
            Input::Start(address.clone())
        };
        let refused = fixture.nexus.dispatch(input);
        let DownPhase::Starting(request) =
            fixture.nexus.store.down(&address).unwrap().unwrap().phase
        else {
            panic!("the refused Start still owns Down.Starting: {refused:?}");
        };
        let start = Self {
            fixture,
            world,
            address,
            request,
            refused,
        };
        start.assert_fenced();
        start
    }

    /// The fresh world's Herdr, refusing `agent start` `agent_not_ready`
    /// while the `agent-not-ready` flag stands, and showing the refused agent
    /// in its pane, w7:p1, until `pane-gone` makes the pane gone. Its calls
    /// are counted from here.
    fn install_herdr(fixture: &NexusFixture, world: &FreshWorld) {
        use serde_json::json;
        fs::write(world.state.join("restart-world"), "").unwrap();
        let other = json!({
            "pane_id":"w5:p2", "terminal_id":"term-other", "workspace_id":"w5",
            "tab_id":"w5:t1", "focused":false, "agent_status":"idle", "revision":1,
            "agent":"claude",
            "agent_session":{"source":"herdr:claude","agent":"claude","kind":"id","value":"unrelated-session"}
        });
        let mut other_agent = other.clone();
        other_agent["name"] = json!("unrelated");
        let target = json!({
            "pane_id":"w7:p1", "terminal_id":"term-fresh", "workspace_id":"w7",
            "tab_id":"w7:t1", "focused":true, "agent_status":"idle", "revision":1,
            "agent":"claude"
        });
        let mut target_agent = target.clone();
        target_agent["name"] = json!("__REFUSED_NAME__");
        fs::write(
            world.state.join("snapshot-with-agent"),
            Self::snapshot(
                vec![other.clone(), target],
                vec![other_agent.clone(), target_agent],
            ),
        )
        .unwrap();
        // The refused pane gone, the other pane is the session's focus.
        let mut focused = other;
        focused["focused"] = json!(true);
        let mut focused_agent = other_agent;
        focused_agent["focused"] = json!(true);
        fs::write(
            world.state.join("snapshot-pane-gone"),
            Self::snapshot(vec![focused], vec![focused_agent]),
        )
        .unwrap();
        fs::write(world.state.join("agent-not-ready"), "").unwrap();
        // Herdr refuses `agent start` while the flag stands, and shows the
        // refused agent in its pane until the pane is made to be gone.
        let base = world.state.join("herdr-base");
        fs::rename(&fixture.snapshot_program, &base).unwrap();
        FixtureExecutable {
            path: fixture.snapshot_program.clone(),
        }
        .install(&format!(
            r##"#!/bin/sh
S='{state}'
case "$*" in
  *'agent start'*)
    if [ -f "$S/agent-not-ready" ]; then
      printf '%s\n' "$*" >> "$S/calls"
      printf '%s' "$5" > "$S/refused-name"
      printf '%s\n' '{{"id":"cli:agent:start","error":{{"code":"agent_not_ready","message":"agent is blocked during startup and is not ready for prompts"}}}}'
      exit 1
    fi ;;
  *'api snapshot'*)
    if [ -f "$S/pane-gone" ]; then
      printf '%s\n' "$*" >> "$S/calls"
      cat "$S/snapshot-pane-gone"; exit 0
    fi
    if [ -f "$S/agent-not-ready" ] && [ -f "$S/refused-name" ]; then
      printf '%s\n' "$*" >> "$S/calls"
      sed "s/__REFUSED_NAME__/$(cat "$S/refused-name")/" "$S/snapshot-with-agent"; exit 0
    fi ;;
esac
exec '{base}' "$@"
"##,
            state = world.state.display(),
            base = base.display(),
        ));
        fs::write(world.state.join("calls"), "").unwrap();
    }

    /// Run the exact incumbent's open on an exported fixture Matrix when
    /// qualification names that binary. No source or production path is read.
    fn incumbent_opens_fixture(&self, label: &str) {
        use crate::store::ExportsDatabase;
        let Some(checker) = std::env::var_os("FLOW_TEST_INCUMBENT_STORE_CHECK") else {
            return;
        };
        let path = self.fixture.directory.path().join(format!("{label}.sema"));
        self.fixture.nexus.store.export(&path).unwrap();
        let result = std::process::Command::new(checker)
            .arg(format!("{{ {} }}", path.display()))
            .output()
            .unwrap();
        let answer = String::from_utf8(result.stdout).unwrap();
        assert!(
            result.status.success() && answer.starts_with("Opens."),
            "{answer}"
        );
        eprintln!("incumbent {label}: {}", answer.trim());
    }

    fn assert_fenced(&self) {
        let store = &self.fixture.nexus.store;
        assert!(
            matches!(
                &self.refused,
                Output::StartRejected(signal_flow::StartRejection::HarnessSpawnRefused(_))
            ),
            "{:?}; {}",
            self.refused,
            self.world.calls()
        );
        assert!(
            store
                .implicit_down_start(&self.address, &self.request)
                .unwrap()
        );
        assert_eq!(
            store.down(&self.address).unwrap().unwrap().phase,
            DownPhase::Starting(self.request.clone())
        );
        let pane = store
            .launch_pane_custody(&self.request.0)
            .unwrap()
            .expect("the refused launch keeps its pane custody");
        assert!(!pane.orphaned.0);
        assert!(!store.reservation_clear(&self.request).unwrap());
        assert!(!matches!(
            self.fixture
                .nexus
                .dispatch(Input::Current(self.address.clone())),
            Output::Current(_)
        ));
    }
}

#[test]
fn exact_failed_owner_backport_preserves_custody_and_never_wakes() {
    use crate::send_tool::ServesLaunchCalls;
    use crate::store::force_assign::PlacesForcedSeats;
    use crate::store::launch_reservation_owner::ClaimAttemptPhase;
    use crate::store::metaflow_declaration::ReadsMetaflowDeclarations;
    use crate::{DispatchesSerially, store::ReadsFlowRows};
    use meta_signal_flow::{
        Input as Meta, Output as Answer, ParkedLaunchDisposition, ParkedLaunchRelease,
    };

    const HANDOVER: &str = "Exact saved handover.\nSecond line.\n";
    let mut start = FailedOwnerForensic::with_handover(Some(HANDOVER));
    start.incumbent_opens_fixture("before");
    let store = &start.fixture.nexus.store;
    let claim = store.launch_claim(&start.request).unwrap().unwrap();
    let ClaimAttemptPhase::Held(ref alias) = claim.phase else {
        panic!("claim not held")
    };
    let custody = store.down(&start.address).unwrap().unwrap();
    assert_eq!(custody.crystals, HANDOVER);
    let declaration = store.metaflow_declaration(&start.address).unwrap();
    let outcome = store.launch_outcome(&start.request.0).unwrap();
    let status = start
        .fixture
        .nexus
        .dispatch(Input::LaunchStatus(start.request.clone()));
    let before = start.world.calls().lines().count();
    let marker = std::path::Path::new(&claim.flows_root).join(format!(".{}.flow-id", alias.0));
    let saved = fs::read_to_string(&marker).unwrap();
    let other = address(Model::Opus);
    store.seed_metaflow(metaflow(Model::Opus, State::Asleep, vec![], vec![]));
    let enqueue = |target| {
        let PrivateSendResponse::SendAccepted(delivery) = store
            .accept_logical_delivery(
                target,
                SentBy::Sender(other.clone()),
                Delivery::Queue,
                Message::Soft(Request::Notice("forensic queue evidence".into())),
                None,
            )
            .unwrap()
        else {
            panic!("fixture queue admission")
        };
        delivery.delivery_id
    };
    let other_delivery = enqueue(&other);
    let queue = store.metaflow(&other).unwrap();
    let unrelated = store.logical_delivery_snapshot(&other_delivery).unwrap();
    start.fixture.nexus.defer_wake(other.clone());

    let release = ParkedLaunchRelease {
        address: start.address.clone(),
        parked_launch_disposition: ParkedLaunchDisposition::Drop,
        launch_request_id_vector: vec![start.request.clone()],
    };
    let apply = |release| {
        start
            .fixture
            .nexus
            .dispatch_meta_serially(Meta::ReleaseParkedLaunches(release), None)
    };
    let refused = |reply| {
        assert!(
            matches!(reply, Answer::ParkedLaunchReleaseRejected(_)),
            "{reply:?}"
        )
    };

    let registry = &start.fixture.nexus.herdr.claude_sessions.directory;
    assert!(registry.starts_with(start.fixture.directory.path()));
    fs::create_dir_all(registry).unwrap();
    refused(apply(release.clone())); // pane still present
    fs::write(start.world.state.join("pane-gone"), "").unwrap();
    refused(apply(ParkedLaunchRelease {
        address: other.clone(),
        ..release.clone()
    }));
    refused(apply(ParkedLaunchRelease {
        launch_request_id_vector: vec![signal_flow::LaunchRequestId("wrong-attempt".into())],
        ..release.clone()
    }));
    let birth = fs::read_to_string("/proc/self/stat")
        .unwrap()
        .rsplit_once(") ")
        .unwrap()
        .1
        .split_whitespace()
        .nth(19)
        .unwrap()
        .to_owned();
    let live = registry.join("fixture-live.json");
    fs::write(
        &live,
        serde_json::json!({
            "sessionId": claim.native_session_id.0, "pid": std::process::id(), "procStart": birth
        })
        .to_string(),
    )
    .unwrap();
    refused(apply(release.clone())); // pane absence alone is not enough
    fs::remove_file(&live).unwrap();
    let inventory = start.world.state.join("snapshot-pane-gone");
    let unrelated_inventory = fs::read_to_string(&inventory).unwrap();
    fs::write(
        &inventory,
        unrelated_inventory.replace("unrelated-session", &claim.native_session_id.0),
    )
    .unwrap();
    refused(apply(release.clone())); // the UUID elsewhere is still owned
    fs::write(&inventory, unrelated_inventory).unwrap();
    fs::write(&live, serde_json::json!({
        "sessionId": claim.native_session_id.0, "pid": std::process::id(), "procStart": "unknown"
    }).to_string()).unwrap();
    refused(apply(release.clone())); // unreadable native identity is not absence
    fs::remove_file(&live).unwrap();

    // Recovery must not settle an admitted queue, even at the exact address.
    store.seed_metaflow(metaflow(Model::Sol, State::Asleep, vec![], vec![]));
    let target_delivery = enqueue(&start.address);
    let target_queue = store.metaflow(&start.address).unwrap();
    refused(apply(release.clone()));
    assert_eq!(store.metaflow(&start.address).unwrap(), target_queue);
    assert_eq!(
        start
            .fixture
            .nexus
            .dispatch_meta(Meta::Withdraw(meta_signal_flow::Withdraw_Data {
                address: start.address.clone(),
                delivery_id: target_delivery,
            })),
        Answer::Withdrawn,
    );

    let unrelated_id = "01010101010101010101010101010101";
    let wrong_marker = saved
        .lines()
        .map(|line| {
            if line.starts_with("identity=") {
                format!("identity={unrelated_id}")
            } else {
                line.to_owned()
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
        + "\n";
    fs::write(&marker, wrong_marker.as_bytes()).unwrap();
    assert!(matches!(apply(release.clone()), Answer::Refused(_)));
    assert_eq!(fs::read_to_string(&marker).unwrap(), wrong_marker);
    assert_eq!(store.down(&start.address).unwrap(), Some(custody.clone()));
    assert!(!store.reservation_clear(&start.request).unwrap());
    fs::write(&marker, saved).unwrap();
    let lock = fs::OpenOptions::new()
        .read(true)
        .write(true)
        .open(marker.with_file_name(format!(".{}.flow-id.lock", alias.0)))
        .unwrap();
    lock.lock().unwrap();
    assert!(matches!(apply(release.clone()), Answer::Refused(_)));
    assert!(marker.exists());
    lock.unlock().unwrap();

    assert!(
        matches!(apply(release.clone()), Answer::ParkedLaunchesReleased(value) if value == release)
    );
    refused(apply(release)); // no repeat handback or wake
    assert!(!marker.exists());
    assert!(store.reservation_clear(&start.request).unwrap());
    assert!(store.launch_revoked(&start.request.0).unwrap());
    assert!(!store.down_has_competing_launch(&start.address).unwrap());
    assert!(store.flow_node(&alias.0).unwrap().is_none());
    assert!(
        store
            .launch_pane_custody(&start.request.0)
            .unwrap()
            .unwrap()
            .orphaned
            .0
    );
    assert_eq!(
        store.down(&start.address).unwrap().unwrap().phase,
        DownPhase::Down
    );
    assert_eq!(
        store.down(&start.address).unwrap().unwrap().crystals,
        HANDOVER
    );
    assert_eq!(store.metaflow(&other).unwrap(), queue);
    assert_eq!(
        store.logical_delivery_snapshot(&other_delivery).unwrap(),
        unrelated
    );
    assert!(start.fixture.nexus.has_deferred_wake(&other));
    assert_eq!(
        store.metaflow_declaration(&start.address).unwrap(),
        declaration
    );
    assert_eq!(store.launch_outcome(&start.request.0).unwrap(), outcome);
    assert_eq!(
        start
            .fixture
            .nexus
            .dispatch(Input::LaunchStatus(start.request.clone())),
        status
    );
    assert_eq!(
        start
            .fixture
            .nexus
            .dispatch(Input::Current(start.address.clone())),
        Output::Current(signal_flow::Current_Data::Down)
    );

    let calls = start.world.calls();
    assert!(calls.lines().count() > before);
    assert!(
        calls
            .lines()
            .skip(before)
            .all(|line| line.contains("api snapshot")),
        "{calls}"
    );
    start.incumbent_opens_fixture("after");
    use crate::store::{FlowStore, OpensFlowStore};
    start
        .fixture
        .restarted_with(|path| FlowStore::open_configured(path).unwrap());
    assert_eq!(
        start
            .fixture
            .nexus
            .dispatch(Input::Current(start.address.clone())),
        Output::Current(signal_flow::Current_Data::Down)
    );
}
