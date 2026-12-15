//! The send tool against a fake Codex app-server: each connection Flow
//! opens is one run of a script that answers the WebSocket upgrade, prints
//! the frames prepared for that connection, records what the client wrote,
//! and stays open or closes. A confirmed seat scripts the send-tool probe,
//! subscription and independent read-only family observation, in that order.

use super::{ControlsHerdrSnapshot, NexusFixture};
use crate::Dispatches;
use crate::HoldsStopRequest;
use crate::codex::FixturesCodexEndpoints;
use crate::codex::{CodexAdapter, ResponderSignal, SelectsCodexEndpoint};
use crate::fixture_executable::{FixtureExecutable, InstallsScript};
use crate::generated::send_tool::DeclaresSendTool;
use crate::generated::send_tool::{
    AnswersToolCall, HandlesSendCall, ReadsToolCall, SendCall, SendOutcome, SendRefusal, Target,
    ToolCall, ToolCallKey,
};
use crate::live::HoldsLiveValue;
use crate::send_tool::{
    DescribesSendInvocation, HandlesSendCallAnswers, KeepsLaunchEffects, RespondsToSendCalls,
    SendTool, ServesSendTool,
};
use crate::sending::{MAX_SEND_PAYLOAD_BYTES, MeasuresSendPayload};
use crate::store::logical_delivery::{MintsRequestIds, RecordsLogicalDeliveries};
use crate::store::metaflow::{SeedsMetaflow, SleepsMetaflows};
use crate::store::send_call::KeepsSendCalls;
use crate::store::{AnnouncesLaunchChanges, RecordsFlowLifecycle, RegistersFlowIdentity};
use crate::title::TitlesFlow;
use flow_ethos::Metaflow;
use flow_ethos::State;
use signal_flow::{
    Address, Aspect, CallerIdentity, FlowNode, HerdrRoute, HerdrRouteSelection, Message, Model,
    QueueEntry, Request, SentBy,
};
use std::{
    path::{Path, PathBuf},
    sync::mpsc,
    time::{Duration, Instant},
};

const THREAD_A: &str = "01a0b22c-0000-7000-8000-00000000000a";
const THREAD_B: &str = "01a0b22c-0000-7000-8000-00000000000b";
const CHILD_THREAD: &str = "01a0b22c-0000-7000-8000-00000000000c";
const TURN: &str = "01a0b22c-0000-7000-8000-0000000000f0";

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct TestRequest {
    sent_by: SentBy,
    request: Request,
}

fn queue_entry(id: i64, queued: TestRequest) -> QueueEntry {
    QueueEntry {
        delivery_id: flow_ethos::DeliveryId(id),
        request_id: flow_ethos::RequestId("test".into()),
        sent_by: queued.sent_by,
        delivery: flow_ethos::Delivery::Wake,
        message: Message::Soft(queued.request),
    }
}

fn address(topic: &str, model: Model) -> Address {
    Address {
        aspect: Aspect::Mind,
        topic: flow_ethos::Topic(topic.into()),
        model,
    }
}

fn sender_a() -> Address {
    address("alpha", Model::Luna)
}

fn sender_b() -> Address {
    address("beta", Model::Luna)
}

fn target() -> Address {
    address("gamma", Model::Sol)
}

/// One server-to-client WebSocket text frame, as `printf %b` octal escapes.
pub(super) fn frame(json: &serde_json::Value) -> String {
    let json = json.to_string();
    let mut bytes = vec![0x81];
    match u8::try_from(json.len()) {
        Ok(short) if short < 126 => bytes.push(short),
        _ => {
            bytes.push(126);
            bytes.extend_from_slice(&u16::try_from(json.len()).unwrap().to_be_bytes());
        }
    }
    bytes.extend_from_slice(json.as_bytes());
    bytes.iter().map(|byte| format!("\\{byte:03o}")).collect()
}

/// The app-server's item/tool/call server request, sending an Order to
/// the target.
fn tool_call_request(request_id: u64, thread: &str, call: &str, body: &str) -> serde_json::Value {
    send_request(request_id, thread, call, &target(), "Order", body)
}

/// The app-server's item/tool/call server request, sending `kind` to `to`.
fn send_request(
    request_id: u64,
    thread: &str,
    call: &str,
    to: &Address,
    kind: &str,
    body: &str,
) -> serde_json::Value {
    serde_json::json!({
        "method": "item/tool/call",
        "id": request_id,
        "params": {
            "threadId": thread,
            "turnId": TURN,
            "callId": call,
            "namespace": null,
            "tool": "send",
            "arguments": {
                "target": {
                    "aspect": format!("{:?}", to.aspect),
                    "topic": to.topic.0,
                    "model": format!("{:?}", to.model)
                },
            "kind": kind,
                "body": body
            }
        }
    })
}

pub(super) fn tool_call(thread: &str, call: &str, body: &str) -> ToolCall {
    ToolCall {
        tool_call_key: ToolCallKey {
            thread_id: crate::generated::send_tool::ThreadId(thread.into()),
            turn_id: crate::generated::send_tool::TurnId(TURN.into()),
            call_id: crate::generated::send_tool::CallId(call.into()),
        },
        tool_name: SendTool::tool_name(),
        arguments: crate::generated::send_tool::Arguments(
            serde_json::json!({
                "target": { "aspect": "Mind", "topic": "gamma", "model": "Sol" },
                "kind": "Order",
                "body": body
            })
            .to_string(),
        ),
    }
}

fn native_family_reply(thread: &str, status: &str) -> String {
    [
        frame(&serde_json::json!({"id":1,"result":{}})),
        frame(&serde_json::json!({"id":2,"result":{"data":[thread],"nextCursor":null}})),
        frame(&serde_json::json!({"id":3,"result":{"thread":{"id":thread,"parentThreadId":null,"status":{"type":status}}}})),
    ].concat()
}

/// An idle root whose child, listed on the second loaded-thread page, has
/// `child_status`. This is the native shape of a main flow waiting on a
/// subagent after its own turn has ended.
fn native_family_with_child_reply(root: &str, child: &str, child_status: &str) -> String {
    [
        frame(&serde_json::json!({"id":1,"result":{}})),
        frame(&serde_json::json!({"id":2,"result":{"data":[root],"nextCursor":"children"}})),
        frame(&serde_json::json!({"id":2,"result":{"data":[child],"nextCursor":null}})),
        // The adapter reads loaded ids in lexical order. CHILD_THREAD sorts before
        // SEAT_THREAD in this fixture, hence child is request 3 and root 4.
        frame(&serde_json::json!({"id":3,"result":{"thread":{"id":child,"parentThreadId":root,"status":{"type":child_status}}}})),
        frame(&serde_json::json!({"id":4,"result":{"thread":{"id":root,"parentThreadId":null,"status":{"type":"idle"}}}})),
    ].concat()
}

/// What one subscribed connection of the fake does: the server requests it
/// sends after the initialize and resume answers, and whether it closes once
/// it has sent them; else it holds the connection until the client closes
/// it.
pub(super) struct FakeConnection {
    requests: Vec<serde_json::Value>,
    closes: bool,
    /// The turn the subscription's cut shows running, if any.
    running: Option<String>,
}

pub(super) struct FakeAppServer {
    pub(super) directory: tempfile::TempDir,
    pub(super) executable: PathBuf,
}

pub(super) trait RunsFakeAppServer {
    fn install(connections: Vec<FakeConnection>) -> FakeAppServer {
        Self::install_sessions(None, connections)
    }
    fn install_sessions(
        confirmed_thread: Option<&str>,
        connections: Vec<FakeConnection>,
    ) -> FakeAppServer;
    /// The JSON messages the client wrote on run `run`, waiting until one
    /// satisfies `wanted`.
    fn written_on(
        &self,
        run: u64,
        wanted: impl Fn(&serde_json::Value) -> bool,
    ) -> Vec<serde_json::Value>;
    fn runs(&self) -> u64;
    /// Adds app-server sessions that resume `thread` and authentically
    /// acknowledge any durable queued-turn JSON-RPC id in the test range.
    fn accept_queued_turns(&self, thread: &str, runs: std::ops::RangeInclusive<u64>);
    fn queued_turn_texts(&self) -> Vec<String>;
}

impl RunsFakeAppServer for FakeAppServer {
    fn install_sessions(
        confirmed_thread: Option<&str>,
        connections: Vec<FakeConnection>,
    ) -> FakeAppServer {
        let directory = tempfile::tempdir().expect("fake app-server directory");
        let root = directory.path();
        let initialized = frame(&serde_json::json!({ "id": 1, "result": {} }));
        let probe = [
            initialized.clone(),
            frame(&serde_json::json!({ "id": 2, "error": {
                "code": -32600,
                "message": "thread/start.dynamicTools requires experimentalApi capability"
            }})),
        ]
        .concat();
        for (index, connection) in connections.iter().enumerate() {
            let run = (if confirmed_thread.is_some() { 3 } else { 2 }) * index + 1;
            if let Some(thread) = confirmed_thread {
                let family = native_family_reply(thread, "active");
                std::fs::write(root.join(format!("frames-{}", run + 2)), family).unwrap();
            }
            std::fs::write(root.join(format!("frames-{run}")), &probe).unwrap();
            // The resume answers the cut: a thread with no turn, or in the
            // one turn the connection names running; the terminal list
            // after it names no process.
            let page = connection
                .running
                .iter()
                .map(|turn| serde_json::json!({ "id": turn, "status": "inProgress", "items": [] }))
                .collect::<Vec<_>>();
            let frames = [
                initialized.clone(),
                frame(&serde_json::json!({ "id": 2, "result": {
                    "thread": {},
                    "initialTurnsPage": { "data": page }
                } })),
                frame(&serde_json::json!({ "id": 3, "result": { "data": [] } })),
            ];
            std::fs::write(root.join(format!("frames-{}", run + 1)), frames.concat()).unwrap();
            let calls = connection.requests.iter().map(frame).collect::<String>();
            std::fs::write(root.join(format!("calls-{}", run + 1)), calls).unwrap();
            if connection.closes {
                std::fs::write(root.join(format!("close-{}", run + 1)), "").unwrap();
            }
        }
        let executable = root.join("codex");
        FixtureExecutable {
            path: executable.clone(),
        }
        .install(&format!(
            "#!/bin/sh\nd='{root}'\nn=$(cat \"$d/count\" 2>/dev/null || printf 0); n=$((n + 1)); printf '%s' \"$n\" > \"$d/count\"\nwhile IFS= read -r line; do line=$(printf '%s' \"$line\" | tr -d '\\r'); [ -z \"$line\" ] && break; done\nexec 3<&0; cat <&3 > \"$d/record-$n\" &\nprintf '%b' 'HTTP/1.1 101 Switching Protocols\\r\\nUpgrade: websocket\\r\\nConnection: Upgrade\\r\\nSec-WebSocket-Accept: s3pPLMBiTxaQ9kYGzzhZRbK+xOo=\\r\\n\\r\\n'\n[ -f \"$d/frames-$n\" ] || exit 1\nprintf '%b' \"$(cat \"$d/frames-$n\")\"\n[ -f \"$d/calls-$n\" ] && printf '%b' \"$(cat \"$d/calls-$n\")\"\n[ -f \"$d/close-$n\" ] && {{ kill $! 2>/dev/null; exit 0; }}\nwait\n",
            root = root.display(),
        ));
        FakeAppServer {
            directory,
            executable,
        }
    }

    fn written_on(
        &self,
        run: u64,
        wanted: impl Fn(&serde_json::Value) -> bool,
    ) -> Vec<serde_json::Value> {
        use crate::event_wait::AwaitsDirectory;
        let path = self.directory.path().join(format!("record-{run}"));
        let deadline = Instant::now() + Duration::from_secs(30);
        // The fake app-server appends each client frame to the record; each
        // write is a change in its directory.
        self.directory
            .path()
            .until_holds(deadline, &mut || path.client_messages().iter().any(&wanted));
        path.client_messages()
    }

    fn runs(&self) -> u64 {
        std::fs::read_to_string(self.directory.path().join("count"))
            .ok()
            .and_then(|count| count.parse().ok())
            .unwrap_or(0)
    }

    fn accept_queued_turns(&self, thread: &str, runs: std::ops::RangeInclusive<u64>) {
        let initialized = frame(&serde_json::json!({ "id": 1, "result": {} }));
        // One answer serves every request a queued turn's connections make
        // as id 2: the anchor's `thread/turns/list` (a thread with no turn
        // yet), and the `thread/resume` before `turn/start`.
        let resumed = frame(&serde_json::json!({
            "id": 2,
            "result": {
                "thread": { "id": thread, "status": { "type": "idle" } },
                "data": [],
                "nextCursor": null
            }
        }));
        let receipts = (3..=64)
            .map(|id| {
                frame(&serde_json::json!({
                    "id": id,
                    "result": { "turn": { "id": format!("queued-turn-{id}") } }
                }))
            })
            .collect::<String>();
        for run in runs {
            std::fs::write(
                self.directory.path().join(format!("frames-{run}")),
                format!("{initialized}{resumed}{receipts}"),
            )
            .unwrap();
        }
    }

    fn queued_turn_texts(&self) -> Vec<String> {
        (1..=self.runs())
            .flat_map(|run| {
                self.directory
                    .path()
                    .join(format!("record-{run}"))
                    .client_messages()
            })
            .filter(|message| message["method"] == "turn/start")
            .filter_map(|message| {
                message
                    .pointer("/params/input/0/text")?
                    .as_str()
                    .map(str::to_owned)
            })
            .collect()
    }
}

/// The JSON messages a recorded client stream holds: each masked client
/// frame unmasked (RFC 6455 5.3).
pub(super) trait ReadsClientFrames {
    fn client_messages(&self) -> Vec<serde_json::Value>;
}

impl ReadsClientFrames for Path {
    fn client_messages(&self) -> Vec<serde_json::Value> {
        let bytes = std::fs::read(self).unwrap_or_default();
        let mut messages = Vec::new();
        let mut at = 0;
        while at + 2 <= bytes.len() {
            let (length, header) = match bytes[at + 1] & 0x7f {
                126 if at + 4 <= bytes.len() => (
                    u16::from_be_bytes([bytes[at + 2], bytes[at + 3]]) as usize,
                    4,
                ),
                127 if at + 10 <= bytes.len() => (
                    u64::from_be_bytes(bytes[at + 2..at + 10].try_into().unwrap()) as usize,
                    10,
                ),
                short if short < 126 => (short as usize, 2),
                _ => break,
            };
            let start = at + header + 4;
            if start + length > bytes.len() {
                break;
            }
            let mask = &bytes[at + header..start];
            let payload = bytes[start..start + length]
                .iter()
                .enumerate()
                .map(|(index, byte)| byte ^ mask[index % 4])
                .collect::<Vec<_>>();
            if let Ok(message) = serde_json::from_slice(&payload) {
                messages.push(message);
            }
            at = start + length;
        }
        messages
    }
}

/// The answer the client wrote to server request `request_id`.
fn answer_to(messages: &[serde_json::Value], request_id: u64) -> Option<serde_json::Value> {
    messages
        .iter()
        .find(|message| message["id"] == request_id && message.get("result").is_some())
        .map(|message| message["result"].clone())
}

/// An Order as the target's queue holds it: with the Sender Flow resolved.
fn sent(sender: Address, body: &str) -> TestRequest {
    TestRequest {
        sent_by: SentBy::Sender(sender),
        request: Request::Order(body.into()),
    }
}

fn accepted_text(text: &str) {
    assert!(
        text.starts_with("Accepted."),
        "unexpected tool response: {text}"
    );
}

/// The launch that opened `thread` as flow `flow_id`, driven through the
/// store as Start drives it: reserved, its native intent and binding
/// recorded, its registration acknowledged (which takes `at`), the thread it
/// opened recorded. This is the authority a Codex seat answers its dynamic
/// tool calls by (`may_resume_codex_at`); a seat that is only registered has
/// none. The launch names a model no Codex server of the store lists, so it
/// is left unpinned and the seat's own model places it, as the fixture's
/// live endpoints say.
pub(super) fn launched_as(
    fixture: &NexusFixture,
    flow_id: &str,
    thread: &str,
    at: &Address,
    route: &HerdrRoute,
) {
    use crate::composition::ComposesLaunch;
    use crate::composition::tests::{fixture_composer, fixture_profile};
    use crate::herdr::launch::ChecksComposedLaunch;
    use crate::store::opened_thread::RecordsOpenedThreads;
    use crate::store::{
        RecordsNativeLaunchBinding, RecordsNativeLaunchIntent, RecordsRegistrationAcknowledgement,
        ReservesLaunchAttempt,
    };
    let mut profile = fixture_profile();
    profile.address = at.clone();
    profile.launch_request_id = signal_flow::LaunchRequestId(format!("seat-launch-{flow_id}"));
    profile.model_name = flow_ethos::ModelName("gpt-sol".into());
    profile.flow_id_option = None;
    let composed = fixture_composer()
        .compose(
            crate::composition::HarnessedProfile {
                remembered_flows: crate::generated::starter::RememberedFlows(Vec::new()),
                harness_kind: signal_flow::HarnessKind::Codex,
                launch_profile: profile.clone(),
            },
            vec![signal_flow::LeaveOut(flow_ethos::FeatureName(
                "AgentsMd".to_string(),
            ))],
        )
        .expect("the seat's launch composes");
    let store = &fixture.nexus.store;
    store
        .reserve_launch_attempt(&composed, signal_flow::Origin::Unbound)
        .expect("the seat's launch is reserved");
    assert!(
        store
            .record_native_launch_intent(signal_flow::NativeLaunchIntent {
                launch_request_id: profile.launch_request_id.clone(),
                prompt_sha256: composed.first_prompt_payload.prompt_sha256.clone(),
                harness_kind: signal_flow::HarnessKind::Codex,
                model_name: profile.model_name.clone(),
                effort: profile.effort.clone(),
                system_prompt_sha256: composed.system_prompt.system_prompt_sha256.clone(),
                prompt_sha256_vector: composed.part_hashes(),
            })
            .unwrap()
    );
    let pane = signal_flow::HerdrPaneBinding {
        launch_request_id: profile.launch_request_id.clone(),
        herdr_session_name: route.herdr_session_name.clone(),
        herdr_agent_name: route.herdr_agent_name.clone(),
        herdr_workspace_id: signal_flow::HerdrWorkspaceId("w1".into()),
        herdr_pane_id: route.herdr_pane_id.clone(),
        herdr_terminal_id: route.herdr_terminal_id.clone(),
    };
    let native_session_id = signal_flow::NativeSessionId(thread.into());
    assert!(
        store
            .record_native_launch_binding(signal_flow::NativeLaunchBinding {
                launch_request_id: profile.launch_request_id.clone(),
                flow_id: flow_ethos::FlowId(flow_id.into()),
                native_session_id: native_session_id.clone(),
                harness_kind: signal_flow::HarnessKind::Codex,
                herdr_pane_binding: pane.clone(),
            })
            .unwrap()
    );
    assert!(
        store
            .record_registration_acknowledgement(signal_flow::RegistrationAcknowledgement {
                launch_request_id: profile.launch_request_id.clone(),
                flow_id: flow_ethos::FlowId(flow_id.into()),
                native_session_id,
                herdr_pane_binding: pane,
            })
            .unwrap()
    );
    assert!(
        store
            .record_opened_thread(&profile.launch_request_id.0, thread)
            .unwrap()
    );
    // Confirmation keeps the Address and drops the hold the acknowledgement
    // took; until then the flow's succession is Unconfirmed and nothing is
    // delivered to it.
    use crate::store::ConfirmsStartedFlow;
    assert!(matches!(
        store.confirm_started(flow_id).unwrap(),
        signal_flow::Output::Started(_)
    ));
}

pub(super) trait SeatsCodexFlows {
    /// A live Codex flow `flow_id` on `thread`, in pane `pane`, launched
    /// for `model`, its metaflow at `at` Awake as it.
    fn codex_seat(&self, flow_id: &str, thread: &str, pane: &str, model: &str, at: Address);
    /// The target metaflow with a positively observed working seat.
    fn awake_target(&self);
    fn target_queue(&self) -> Vec<TestRequest>;
    /// The adapter of the endpoint `model` selects, its client the fake.
    fn adapter(&mut self, model: &str, fake: &FakeAppServer) -> CodexAdapter;
}

impl SeatsCodexFlows for NexusFixture {
    fn codex_seat(&self, flow_id: &str, thread: &str, pane: &str, model: &str, at: Address) {
        let mut node: FlowNode = self.node();
        node.flow_id = flow_ethos::FlowId(flow_id.into());
        node.session_id = signal_flow::SessionId(thread.into());
        let route = HerdrRoute {
            herdr_session_name: signal_flow::HerdrSessionName("messaging-build".into()),
            herdr_agent_name: signal_flow::HerdrAgentName(format!("agent-{flow_id}")),
            herdr_pane_id: signal_flow::HerdrPaneId(pane.into()),
            herdr_terminal_id: signal_flow::HerdrTerminalId(format!("terminal-{flow_id}")),
        };
        node.herdr_route_selection = HerdrRouteSelection::Available(route.clone());
        self.nexus
            .store
            .register_flow_in_role(
                node,
                CallerIdentity {
                    flow_id: flow_ethos::FlowId(flow_id.into()),
                    aspect: Aspect::Mind,
                    model_name: flow_ethos::ModelName(model.into()),
                },
            )
            .expect("Codex seat registered");
        launched_as(self, flow_id, thread, &at, &route);
        use crate::generated::memory::{SeatActivity, SeatStanding};
        use crate::store::current_seat::RecordsCurrentSeats;
        self.nexus
            .store
            .record_observation(flow_id, Some(SeatStanding::Alive(SeatActivity::Working)))
            .unwrap();
        self.nexus.store.seed_metaflow(Metaflow {
            address: at,
            state: State::Awake(flow_ethos::FlowId(flow_id.into())),
            past: flow_ethos::Past(vec![]),
            queue: flow_ethos::Queue(vec![]),
        });
    }

    fn awake_target(&self) {
        use crate::generated::memory::SeatActivity;
        let mut node = self.node();
        node.flow_id = flow_ethos::FlowId("c0ffee".into());
        node.session_id = signal_flow::SessionId("01a0b22c-0000-7000-8000-000000c0ffee".into());
        node.harness_kind = signal_flow::HarnessKind::Claude;
        node.herdr_route_selection = HerdrRouteSelection::Available(HerdrRoute {
            herdr_session_name: signal_flow::HerdrSessionName("messaging-build".into()),
            herdr_agent_name: signal_flow::HerdrAgentName("fixture-tool-target".into()),
            herdr_pane_id: signal_flow::HerdrPaneId("w1:p70".into()),
            herdr_terminal_id: signal_flow::HerdrTerminalId("terminal-tool-target".into()),
        });
        let flow_id = node.flow_id.clone();
        assert!(matches!(
            self.nexus.store.register_flow_in_role(
                node,
                CallerIdentity {
                    flow_id: flow_id.clone(),
                    aspect: Aspect::Mind,
                    model_name: flow_ethos::ModelName("claude-fixture".into()),
                },
            ),
            Ok(crate::store::FlowRegistration::Registered(_))
        ));
        self.native_activity(&flow_id.0, SeatActivity::Working);
        self.nexus.store.seed_metaflow(Metaflow {
            address: target(),
            state: State::Awake(flow_id),
            past: flow_ethos::Past(vec![]),
            queue: flow_ethos::Queue(vec![]),
        });
    }

    fn target_queue(&self) -> Vec<TestRequest> {
        self.nexus
            .store
            .metaflow(&target())
            .expect("target readable")
            .expect("target held")
            .queue
            .0
            .into_iter()
            .map(|entry| TestRequest {
                sent_by: entry.sent_by,
                request: match entry.message {
                    Message::HardAbrupt(request)
                    | Message::MiddleAbrupt(request)
                    | Message::Soft(request) => request,
                },
            })
            .collect()
    }

    fn adapter(&mut self, model: &str, fake: &FakeAppServer) -> CodexAdapter {
        let endpoints = self.nexus.codex_endpoints.edit();
        endpoints.timeout = Duration::from_secs(5);
        if endpoints
            .legacy(flow_ethos::CodexServer::First)
            .model_names
            .contains(model)
        {
            endpoints
                .legacy_mut(flow_ethos::CodexServer::First)
                .client_path = fake.executable.clone();
        } else {
            endpoints
                .legacy_mut(flow_ethos::CodexServer::Second)
                .client_path = fake.executable.clone();
        }
        endpoints
            .adapter_for(&crate::codex::CodexPlacement::ByModel, model)
            .expect("model selects an endpoint")
    }
}

/// Runs `runs` of `fake` answer an interrupt of a running turn: the
/// thread's newest turn, `turn`, listed in progress, then the interrupt's
/// answer once the turn has stopped.
pub(super) fn serve_running_turn(
    fake: &FakeAppServer,
    runs: std::ops::RangeInclusive<u64>,
    turn: &str,
) {
    let frames = [
        frame(&serde_json::json!({ "id": 1, "result": {} })),
        frame(&serde_json::json!({
            "id": 2,
            "result": {
                "data": [{ "id": turn, "status": "inProgress", "items": [] }],
                "nextCursor": null
            }
        })),
        frame(&serde_json::json!({ "id": 3, "result": {} })),
    ]
    .concat();
    for run in runs {
        std::fs::write(fake.directory.path().join(format!("frames-{run}")), &frames).unwrap();
    }
}

pub(super) fn accepting_codex_endpoint(
    fixture: &mut NexusFixture,
    model: &str,
    thread: &str,
) -> FakeAppServer {
    let fake = FakeAppServer::install(vec![]);
    fake.accept_queued_turns(thread, 1..=16);
    let _ = fixture.adapter(model, &fake);
    fake
}

/// Stop even when a handshake assertion unwinds; the scoped join cannot
/// otherwise finish while the responder is sleeping on its socket watch.
struct StopFixtureResponder(mpsc::Sender<ResponderSignal>);

impl Drop for StopFixtureResponder {
    fn drop(&mut self) {
        let _ = self.0.send(ResponderSignal::Stop);
    }
}

/// Runs a responder for `thread` until `done` returns, then stops it.
fn responding<T>(
    fixture: &NexusFixture,
    thread: &str,
    adapter: &CodexAdapter,
    done: impl FnOnce() -> T,
) -> T {
    std::thread::scope(|scope| {
        let (signals, inbox) = mpsc::channel();
        let stop = StopFixtureResponder(signals.clone());
        let responder =
            scope.spawn(move || fixture.nexus.respond_for(thread, adapter, signals, inbox));
        let result = done();
        drop(stop);
        responder.join().expect("responder ends when told to stop");
        result
    })
}

#[test]
fn two_threads_are_each_attributed_to_their_own_metaflow() {
    let mut fixture = NexusFixture::new();
    fixture.codex_seat("a1a1a1", THREAD_A, "w1:p5", "gpt-sol", sender_a());
    fixture.codex_seat("b2b2b2", THREAD_B, "w1:p6", "gpt-6-sol", sender_b());
    fixture.awake_target();
    let fake_a = FakeAppServer::install_sessions(
        Some(THREAD_A),
        vec![FakeConnection {
            requests: vec![tool_call_request(10, THREAD_A, "call-a", "from a")],
            closes: false,
            running: None,
        }],
    );
    let fake_b = FakeAppServer::install_sessions(
        Some(THREAD_B),
        vec![FakeConnection {
            requests: vec![tool_call_request(11, THREAD_B, "call-b", "from b")],
            closes: false,
            running: None,
        }],
    );
    let adapter_a = fixture.adapter("gpt-sol", &fake_a);
    let adapter_b = fixture.adapter("gpt-6-sol", &fake_b);

    let answer_a = responding(&fixture, THREAD_A, &adapter_a, || {
        answer_to(&fake_a.written_on(2, |m| m["id"] == 10), 10)
    })
    .expect("thread A's call answered");
    let answer_b = responding(&fixture, THREAD_B, &adapter_b, || {
        answer_to(&fake_b.written_on(2, |m| m["id"] == 11), 11)
    })
    .expect("thread B's call answered");

    assert_eq!(answer_a["success"], true);
    accepted_text(answer_a["contentItems"][0]["text"].as_str().unwrap());
    accepted_text(answer_b["contentItems"][0]["text"].as_str().unwrap());
    assert_eq!(
        fixture.target_queue(),
        vec![sent(sender_a(), "from a"), sent(sender_b(), "from b")]
    );
    // Each subscribed connection initialized with the experimental API and
    // resumed exactly its own thread.
    let written = fake_a.written_on(2, |_| true);
    assert_eq!(
        written[0]["params"]["capabilities"]["experimentalApi"],
        true
    );
    let resume = written
        .iter()
        .find(|m| m["method"] == "thread/resume")
        .expect("thread A resumed");
    assert_eq!(resume["params"]["threadId"], THREAD_A);
    for (fake, thread) in [(&fake_a, THREAD_A), (&fake_b, THREAD_B)] {
        let observed = fake.written_on(3, |message| message["method"] == "thread/read");
        assert!(
            observed
                .iter()
                .any(|message| message["method"] == "thread/loaded/list")
        );
        assert!(
            observed
                .iter()
                .any(|message| message["method"] == "thread/read"
                    && message["params"]["threadId"] == thread)
        );
    }
    let recorded = fixture
        .nexus
        .store
        .send_call(&tool_call(THREAD_B, "call-b", "from b").tool_call_key)
        .unwrap()
        .expect("thread B's call recorded");
    assert!(matches!(recorded.send_outcome, SendOutcome::Accepted(_)));
}

#[test]
fn a_lost_fixture_handshake_releases_the_responder_on_unwind() {
    use crate::event_wait::AwaitsDirectory;
    let mut fixture = NexusFixture::new();
    fixture.codex_seat("a1a1a1", THREAD_A, "w1:p5", "gpt-sol", sender_a());
    let fake = FakeAppServer::install(Vec::new());
    let adapter = fixture.adapter("gpt-sol", &fake);
    let deadline = Instant::now() + Duration::from_secs(5);
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        responding(&fixture, THREAD_A, &adapter, || {
            // Let the first connection reach the deliberately unscripted
            // endpoint. It cannot resume this seat or answer any call.
            assert!(
                fake.directory
                    .path()
                    .until_holds(deadline, &mut || fake.runs() > 0)
            );
            let path = fake.directory.path().join("record-2");
            let answered = fake.directory.path().until_holds(
                Instant::now() + Duration::from_millis(100),
                &mut || {
                    path.client_messages()
                        .iter()
                        .any(|message| message["id"] == 10)
                },
            );
            if !answered {
                std::panic::panic_any("lost fixture handshake");
            }
        })
    }));
    let failure = result.expect_err("the missing handshake must not succeed");
    assert_eq!(
        failure.downcast_ref::<&str>(),
        Some(&"lost fixture handshake")
    );
    assert!(Instant::now() < deadline + Duration::from_secs(5));
}

/// A call from a thread no live flow of an Awake metaflow runs is sent as
/// Unbound, as a caller in no flow sends on the ordinary socket: accepted,
/// queued, and recorded under its key.
#[test]
fn a_call_from_a_thread_no_flow_holds_is_sent_as_unbound() {
    let mut fixture = NexusFixture::new();
    fixture.codex_seat("a1a1a1", THREAD_A, "w1:p5", "gpt-sol", sender_a());
    fixture.awake_target();
    let foreign = "01a0b22c-0000-7000-8000-0000000000ff";
    let fake = FakeAppServer::install_sessions(
        Some(THREAD_A),
        vec![FakeConnection {
            requests: vec![tool_call_request(12, foreign, "call-x", "intruder")],
            closes: false,
            running: None,
        }],
    );
    let adapter = fixture.adapter("gpt-sol", &fake);
    let answer = responding(&fixture, THREAD_A, &adapter, || {
        answer_to(&fake.written_on(2, |m| m["id"] == 12), 12)
    })
    .expect("the foreign call answered");
    assert_eq!(answer["success"], true);
    let text = answer["contentItems"][0]["text"]
        .as_str()
        .unwrap_or_default();
    assert!(text.starts_with("Accepted.{ Unbound "), "{text}");
    assert_eq!(
        fixture.target_queue(),
        vec![TestRequest {
            sent_by: SentBy::Unbound,
            request: Request::Order("intruder".into()),
        }]
    );
    assert!(matches!(
        fixture
            .nexus
            .store
            .send_call(&tool_call(foreign, "call-x", "intruder").tool_call_key)
            .unwrap()
            .map(|call| call.send_outcome),
        Some(SendOutcome::Accepted(accepted)) if accepted.sent_by == SentBy::Unbound
    ));
}

/// A replayed call of a retired flow is answered from its record, queued
/// once; a call of a flow its metaflow is no longer Awake as is sent as
/// Unbound.
#[test]
fn a_replayed_call_of_a_retired_flow_is_answered_from_its_record_and_a_superseded_one_sends_as_unbound()
 {
    let fixture = NexusFixture::new();
    fixture.codex_seat("a1a1a1", THREAD_A, "w1:p5", "gpt-sol", sender_a());
    fixture.codex_seat("b2b2b2", THREAD_B, "w1:p6", "gpt-sol", sender_b());
    fixture.awake_target();
    let call_a = tool_call(THREAD_A, "call-a", "before retirement");
    assert!(matches!(
        fixture.nexus.handle_send_call(call_a.clone()),
        SendOutcome::Accepted(_)
    ));
    // Retired: the replay finds the flow ended, though its call was queued.
    assert!(fixture.nexus.store.record_retired("a1a1a1").unwrap());
    let replayed = fixture.nexus.handle_send_call(call_a);
    assert!(
        matches!(&replayed, SendOutcome::Accepted(accepted)
            if accepted.sent_by == SentBy::Sender(sender_a())),
        "{replayed:?}"
    );
    // Superseded: a fresh wake made the metaflow Awake as a successor.
    let call_b = tool_call(THREAD_B, "call-b", "pending while superseded");
    assert!(
        fixture
            .nexus
            .store
            .sleep_metaflow(&sender_b(), "b2b2b2")
            .unwrap()
    );
    // The successor is a live flow: while the Address is held by a live
    // flow, the superseded flow's launch does not stand for it.
    let mut successor: FlowNode = fixture.node();
    successor.flow_id = flow_ethos::FlowId("b3b3b3".into());
    successor.session_id = signal_flow::SessionId("01a0b22c-0000-7000-8000-0000000000b3".into());
    successor.herdr_route_selection = HerdrRouteSelection::Available(HerdrRoute {
        herdr_session_name: signal_flow::HerdrSessionName("messaging-build".into()),
        herdr_agent_name: signal_flow::HerdrAgentName("agent-b3b3b3".into()),
        herdr_pane_id: signal_flow::HerdrPaneId("w1:p7".into()),
        herdr_terminal_id: signal_flow::HerdrTerminalId("terminal-b3b3b3".into()),
    });
    fixture
        .nexus
        .store
        .register_flow_in_role(
            successor,
            CallerIdentity {
                flow_id: flow_ethos::FlowId("b3b3b3".into()),
                aspect: Aspect::Mind,
                model_name: flow_ethos::ModelName("gpt-sol".into()),
            },
        )
        .expect("the successor registered");
    fixture.nexus.store.seed_metaflow(Metaflow {
        address: sender_b(),
        state: State::Awake(flow_ethos::FlowId("b3b3b3".into())),
        past: flow_ethos::Past(vec![flow_ethos::FlowId("b2b2b2".into())]),
        queue: flow_ethos::Queue(vec![]),
    });
    assert!(matches!(
        fixture.nexus.handle_send_call(call_b),
        SendOutcome::Accepted(accepted) if accepted.sent_by == SentBy::Unbound
    ));
    assert_eq!(
        fixture.target_queue(),
        vec![
            sent(sender_a(), "before retirement"),
            TestRequest {
                sent_by: SentBy::Unbound,
                request: Request::Order("pending while superseded".into()),
            },
        ]
    );
}

#[test]
fn a_call_queued_before_a_crash_is_answered_from_its_record_when_replayed() {
    let mut fixture = NexusFixture::new();
    fixture.codex_seat("a1a1a1", THREAD_A, "w1:p5", "gpt-sol", sender_a());
    fixture.awake_target();
    // The Nexus queued the call and recorded it, then died before answering.
    let handled = fixture
        .nexus
        .handle_send_call(tool_call(THREAD_A, "call-a", "exactly once"));
    assert!(matches!(handled, SendOutcome::Accepted(_)));
    // The app-server replays the pending call to the next subscriber.
    let fake = FakeAppServer::install_sessions(
        Some(THREAD_A),
        vec![FakeConnection {
            requests: vec![tool_call_request(13, THREAD_A, "call-a", "exactly once")],
            closes: false,
            running: None,
        }],
    );
    let adapter = fixture.adapter("gpt-sol", &fake);
    let answer = responding(&fixture, THREAD_A, &adapter, || {
        answer_to(&fake.written_on(2, |m| m["id"] == 13), 13)
    })
    .expect("the replayed call answered");
    accepted_text(answer["contentItems"][0]["text"].as_str().unwrap());
    let replayed = fixture
        .nexus
        .store
        .send_call(&tool_call(THREAD_A, "call-a", "exactly once").tool_call_key)
        .unwrap()
        .expect("the original acceptance remains recorded")
        .send_outcome;
    assert_eq!(
        replayed, handled,
        "the same call key returns its first answer"
    );
    assert_eq!(
        fixture.target_queue(),
        vec![sent(sender_a(), "exactly once")]
    );
}

#[test]
fn an_admitted_send_tool_call_holds_archive_until_its_answer_object_is_released() {
    use crate::store::queue_delivery::AccountsQueueDelivery;

    let fixture = NexusFixture::new();
    fixture.codex_seat("a1a1a1", THREAD_A, "w1:p5", "gpt-sol", sender_a());
    fixture.awake_target();
    let answer = fixture.nexus.handle_send_call_answer(tool_call(
        THREAD_A,
        "answer-hold",
        "hold the tool answer",
    ));
    let SendOutcome::Accepted(accepted) = &answer.outcome else {
        panic!("the send-tool call is admitted")
    };
    let accepted = accepted.clone();
    assert_eq!(
        fixture
            .nexus
            .store
            .withdraw_queued(&target(), &accepted.send_acceptance.delivery_id)
            .unwrap(),
        Ok(())
    );
    assert_eq!(
        fixture
            .nexus
            .store
            .archive_request(&accepted.send_acceptance.request_id.0)
            .unwrap(),
        Err(signal_flow::ArchiveRejection::NotYet(
            signal_flow::ArchiveHold::AdmissionPending
        ))
    );
    drop(answer);
    let replay = fixture.nexus.handle_send_call_answer(tool_call(
        THREAD_A,
        "answer-hold",
        "hold the tool answer",
    ));
    let SendOutcome::Accepted(replayed) = &replay.outcome else {
        panic!("the recorded accepted call replays as accepted")
    };
    assert_eq!(
        replayed.send_acceptance.delivery_id,
        accepted.send_acceptance.delivery_id
    );
    assert_eq!(
        replayed.send_acceptance.request_id,
        accepted.send_acceptance.request_id
    );
    assert_eq!(
        fixture
            .nexus
            .store
            .archive_request(&accepted.send_acceptance.request_id.0)
            .unwrap(),
        Err(signal_flow::ArchiveRejection::NotYet(
            signal_flow::ArchiveHold::AdmissionPending
        )),
        "the replayed answer object holds archive until its write completes"
    );
    drop(replay);
    assert_eq!(
        fixture
            .nexus
            .store
            .archive_request(&accepted.send_acceptance.request_id.0)
            .unwrap(),
        Ok(())
    );
}

/// The launched Claude seat's metaflow, Asleep with nothing queued.
fn asleep_target() -> Address {
    address("flow", Model::Sol)
}

trait SeatsAsleepTargets {
    /// The metaflow at `at`, Asleep, its last flow the launched abc123.
    fn asleep_at(&self, at: Address);
    fn stored_at(&self, at: &Address) -> Metaflow;
}

impl SeatsAsleepTargets for NexusFixture {
    fn asleep_at(&self, at: Address) {
        self.nexus.store.seed_metaflow(Metaflow {
            address: at,
            state: State::Asleep,
            past: flow_ethos::Past(vec![flow_ethos::FlowId("abc123".into())]),
            queue: flow_ethos::Queue(vec![]),
        });
    }

    fn stored_at(&self, at: &Address) -> Metaflow {
        self.nexus
            .store
            .metaflow(at)
            .expect("metaflow readable")
            .expect("metaflow held")
    }
}

#[test]
fn a_call_key_recorded_with_other_content_is_refused() {
    let fixture = NexusFixture::new();
    fixture.codex_seat("a1a1a1", THREAD_A, "w1:p5", "gpt-sol", sender_a());
    fixture.awake_target();
    fixture
        .nexus
        .handle_send_call(tool_call(THREAD_A, "call-a", "first"));
    assert_eq!(
        fixture
            .nexus
            .handle_send_call(tool_call(THREAD_A, "call-a", "second")),
        SendOutcome::Refused(SendRefusal::KeyReused)
    );
    assert_eq!(fixture.target_queue(), vec![sent(sender_a(), "first")]);
    // The record keeps what the key first asked.
    let recorded: SendCall = fixture
        .nexus
        .store
        .send_call(&tool_call(THREAD_A, "call-a", "first").tool_call_key)
        .unwrap()
        .unwrap();
    assert_eq!(
        recorded.content_sha256,
        crate::generated::send_tool::ReadsSendArguments::content_sha256(&tool_call(
            THREAD_A, "call-a", "first"
        ))
    );
}

#[test]
fn dynamic_send_way_is_optional_and_a_priority_is_refused() {
    use crate::generated::send_tool::{ReadsSendArguments, SendWay};

    let plain = tool_call(THREAD_A, "plain", "typed admission");
    let arguments = plain
        .send_arguments()
        .expect("a call without a way is valid");
    assert_eq!(arguments.send_way, SendWay::Send);

    let mut interrupting = plain.clone();
    interrupting.arguments = crate::generated::send_tool::Arguments(
        serde_json::json!({
            "target": { "aspect": "Mind", "topic": "gamma", "model": "Sol" },
            "way": "Interrupt",
            "kind": "Order",
            "body": "stop now"
        })
        .to_string(),
    );
    assert_eq!(
        interrupting
            .send_arguments()
            .expect("Interrupt is a way")
            .send_way,
        SendWay::Interrupt
    );

    let mut old_shape = plain;
    old_shape.arguments = crate::generated::send_tool::Arguments(
        serde_json::json!({
            "target": { "aspect": "Mind", "topic": "gamma", "model": "Sol" },
            "priority": "Soft",
            "kind": "Order",
            "body": "old priority"
        })
        .to_string(),
    );
    assert!(old_shape.send_arguments().is_none());
}

#[test]
fn the_declared_result_shape_names_and_requires_the_request_id_the_parser_reads() {
    use crate::generated::send_tool::{ReadsSendArguments, SendKind};

    let specification = SendTool::tool_spec();
    let schema = &specification["inputSchema"];
    assert_eq!(schema["properties"]["request"]["type"], "string");
    assert_eq!(
        schema["allOf"][0]["if"]["properties"]["kind"]["const"],
        "Result"
    );
    assert_eq!(schema["allOf"][0]["then"]["required"][0], "request");

    let mut result = tool_call(THREAD_A, "result-shape", "reviewed");
    result.arguments = crate::generated::send_tool::Arguments(
        serde_json::json!({
            "target": { "aspect": "Mind", "topic": "gamma", "model": "Sol" },
            "kind": "Result",
            "body": "reviewed",
            "request": "a001"
        })
        .to_string(),
    );
    assert_eq!(
        result
            .send_arguments()
            .expect("declared Result parses")
            .send_kind,
        SendKind::Result(flow_ethos::RequestId("a001".into()))
    );

    for malformed in [
        serde_json::json!({
            "target": { "aspect": "Mind", "topic": "gamma", "model": "Sol" },
            "kind": "Result", "body": "missing id"
        }),
        serde_json::json!({
            "target": { "aspect": "Mind", "topic": "gamma", "model": "Sol" },
            "kind": "Result", "body": "wrong id", "request": 1
        }),
        serde_json::json!({
            "target": { "aspect": "Mind", "topic": "gamma", "model": "Sol" },
            "kind": "Order", "body": "extra id", "request": "a001"
        }),
        serde_json::json!({
            "target": { "aspect": "Mind", "topic": "gamma", "model": "Sol" },
            "kind": "Result", "body": "extra field",
            "request": "a001", "unknown": true
        }),
    ] {
        result.arguments = crate::generated::send_tool::Arguments(malformed.to_string());
        assert!(result.send_arguments().is_none());
    }
}

/// Every way is Down for a tool call to a seat with no running flow.
#[test]
fn dynamic_send_to_a_down_seat_keeps_nothing() {
    use crate::store::counters::ConfiguresCounters;

    let fixture = NexusFixture::new();
    fixture.codex_seat("a1a1a1", THREAD_A, "w1:p5", "gpt-sol", sender_a());
    fixture.asleep_at(asleep_target());
    let store = &fixture.nexus.store;
    let before = store.counters().unwrap();

    for way in ["Send", "Interrupt"] {
        let mut call = tool_call(THREAD_A, way, "not retained");
        call.arguments = crate::generated::send_tool::Arguments(
            serde_json::json!({
                "target": { "aspect": "Mind", "topic": "flow", "model": "Sol" },
                "way": way,
                "kind": "Order",
                "body": "not retained"
            })
            .to_string(),
        );
        let key = call.tool_call_key.clone();
        let outcome = fixture.nexus.handle_send_call(call);
        assert_eq!(outcome, SendOutcome::Down(Target(asleep_target())));
        let response = outcome.tool_response();
        assert_eq!(response["success"], false);
        assert_eq!(
            response["contentItems"][0]["text"],
            "Down.{ Mind flow Sol }"
        );
        assert!(store.send_call(&key).unwrap().is_none());
    }
    assert_eq!(store.counters().unwrap(), before);
    let held = fixture.stored_at(&asleep_target());
    assert_eq!(held.state, State::Asleep);
    assert!(held.queue.0.is_empty());
    assert!(store.delivery_purposes().unwrap().is_empty());
}

/// Real Codex opening connections carry early calls during two concurrent
/// launch lifetimes. A Claude start between open and Submit must not close
/// either, and callback writes share ordinary admission's dispatch turn.
#[test]
fn two_launch_responders_survive_claude_cleanup_and_serialize_callbacks() {
    use super::waking::{ReadsFreshWorld, WakesFreshClaude};
    use crate::codex::OpensCodexThread;
    use crate::composition::ComposesLaunch;
    use crate::composition::tests::{fixture_composer, fixture_profile};
    use crate::send_tool::ServesLaunchCalls;
    use crate::store::ReservesLaunchAttempt;
    use crate::store::opened_thread::RecordsOpenedThreads;
    use std::sync::Barrier;

    const MODEL: &str = "gpt-sol";
    let open = |thread: &str, rpc, call, body, title: &str| {
        let fake = FakeAppServer::install(vec![FakeConnection {
            requests: vec![tool_call_request(rpc, thread, call, body)],
            closes: false,
            running: None,
        }]);
        let frames = [
            serde_json::json!({"id":1,"result":{}}),
            serde_json::json!({"id":2,"result":{"thread":{"id":thread},"model":MODEL,
                "reasoningEffort":"medium","instructionSources":[]}}),
            serde_json::json!({"id":3,"result":{}}),
            serde_json::json!({"id":4,"result":{"thread":{"id":thread,"name":title}}}),
            serde_json::json!({"id":5,"result":{}}),
        ];
        std::fs::write(
            fake.directory.path().join("frames-2"),
            frames.iter().map(frame).collect::<String>(),
        )
        .unwrap();
        fake
    };
    let fake_a = open(
        THREAD_A,
        51,
        "launch-a-call",
        "first launch",
        "{ Mind alpha Luna a1a1a1 }",
    );
    let fake_b = open(
        THREAD_B,
        52,
        "launch-b-call",
        "second launch",
        "{ Mind beta Luna b2b2b2 }",
    );

    let mut fixture = NexusFixture::new();
    let world = fixture.fresh_claude_world();
    fixture.awake_target();
    let adapter_a = fixture.adapter(MODEL, &fake_a);
    let adapter_b = fixture.adapter(MODEL, &fake_b);
    let nexus = &fixture.nexus;
    let composed = |id: &str, at| {
        let mut profile = fixture_profile();
        profile.address = at;
        profile.launch_request_id.0 = id.into();
        profile.model_name.0 = MODEL.into();
        profile.flow_id_option = None;
        fixture_composer()
            .compose(
                crate::composition::HarnessedProfile {
                    remembered_flows: crate::generated::starter::RememberedFlows(Vec::new()),
                    harness_kind: signal_flow::HarnessKind::Codex,
                    launch_profile: profile,
                },
                vec![signal_flow::LeaveOut(flow_ethos::FeatureName(
                    "AgentsMd".to_string(),
                ))],
            )
            .unwrap()
    };
    let install = |adapter: &CodexAdapter,
                   id,
                   launch: signal_flow::ComposedLaunch,
                   expected,
                   flow_id: &str| {
        nexus
            .store
            .reserve_launch_attempt(&launch, signal_flow::Origin::Unbound)
            .unwrap();
        let (thread, responder) = adapter
            .open_thread(&launch, &mut |thread| {
                assert!(nexus.store.record_opened_thread(id, thread).unwrap());
                Ok(launch
                    .launch_profile
                    .native_title(None, signal_flow::FlowId(flow_id.into()))
                    .unwrap())
            })
            .unwrap();
        assert_eq!(thread, expected);
        nexus.hold_launch_responder(id, responder);
    };
    let _a = nexus.launch_calls.try_effect("a-launch").unwrap();
    let _b = nexus.launch_calls.try_effect("b-launch").unwrap();
    // A failed claim must not release the live owner.
    assert!(nexus.launch_calls.try_effect("a-launch").is_none());
    assert!(nexus.launch_calls.try_effect("a-launch").is_none());
    std::thread::scope(|scope| {
        scope.spawn(|| {
            install(
                &adapter_a,
                "a-launch",
                composed("a-launch", sender_a()),
                THREAD_A,
                "a1a1a1",
            )
        });
        scope.spawn(|| {
            install(
                &adapter_b,
                "b-launch",
                composed("b-launch", sender_b()),
                THREAD_B,
                "b2b2b2",
            )
        });
    });

    let claude_address = super::waking::address(Model::Sol);
    super::waking::maintain(&fixture, claude_address.clone());
    let claude = nexus.dispatch(signal_flow::Input::Start(claude_address));
    assert!(
        matches!(
            claude,
            signal_flow::Output::Started(_) | signal_flow::Output::StartedDry(_)
        ),
        "{claude:?}"
    );
    assert_eq!(world.claude_starts(), 1, "actual cross-harness cleanup");

    let workers = Barrier::new(3);
    let held = nexus.dispatch_gate.lock().unwrap();
    let key_a = tool_call(THREAD_A, "launch-a-call", "first launch").tool_call_key;
    let key_b = tool_call(THREAD_B, "launch-b-call", "second launch").tool_call_key;
    let (answer_a, answer_b) = std::thread::scope(|scope| {
        let a = scope.spawn(|| {
            nexus.serving_launch_calls("a-launch", || {
                workers.wait();
                answer_to(&fake_a.written_on(2, |m| m["id"] == 51), 51)
            })
        });
        let b = scope.spawn(|| {
            nexus.serving_launch_calls("b-launch", || {
                workers.wait();
                answer_to(&fake_b.written_on(2, |m| m["id"] == 52), 52)
            })
        });
        workers.wait();
        // Both waits and opening connections are live. No callback can
        // persist its admission while another dispatch owns the turn.
        let until = Instant::now() + Duration::from_millis(200);
        while Instant::now() < until {
            assert!(nexus.store.send_call(&key_a).unwrap().is_none());
            assert!(nexus.store.send_call(&key_b).unwrap().is_none());
            std::thread::yield_now();
        }
        drop(held);
        (a.join().unwrap(), b.join().unwrap())
    });
    for answer in [answer_a, answer_b] {
        let answer = answer.expect("each exact live opening connection answers its own call");
        accepted_text(answer["contentItems"][0]["text"].as_str().unwrap());
    }
    nexus.close_launch_responder("a-launch");
    nexus.close_launch_responder("b-launch");
    assert!(nexus.store.send_call(&key_a).unwrap().is_some());
    assert!(nexus.store.send_call(&key_b).unwrap().is_some());
    assert_eq!(fixture.target_queue().len(), 2);
}

#[test]
fn a_pending_call_is_answered_after_start_and_reconnect() {
    let mut fixture = NexusFixture::new();
    fixture.codex_seat("a1a1a1", THREAD_A, "w1:p5", "gpt-sol", sender_a());
    fixture.awake_target();
    let fake = FakeAppServer::install_sessions(
        Some(THREAD_A),
        vec![
            FakeConnection {
                requests: vec![],
                closes: true,
                running: None,
            },
            FakeConnection {
                requests: vec![tool_call_request(14, THREAD_A, "call-a", "after restart")],
                closes: false,
                running: None,
            },
        ],
    );
    fixture.adapter("gpt-sol", &fake);
    let answer = std::thread::scope(|scope| {
        let nexus = &fixture.nexus;
        let server = scope.spawn(move || nexus.serve_send_tool(scope));
        let answer = answer_to(&fake.written_on(5, |m| m["id"] == 14), 14);
        nexus.stopping.request();
        nexus.store.launch_changes.announce();
        server.join().expect("the send tool stops with the Nexus");
        answer
    })
    .unwrap_or_else(|| {
        panic!(
            "the pending call was not answered; runs={}, run2={:?}, run3={:?}, run4={:?}",
            fake.runs(),
            fake.directory.path().join("record-2").client_messages(),
            fake.directory.path().join("record-3").client_messages(),
            fake.directory.path().join("record-4").client_messages(),
        )
    });
    accepted_text(answer["contentItems"][0]["text"].as_str().unwrap());
    assert_eq!(
        fixture.target_queue(),
        vec![sent(sender_a(), "after restart")]
    );
    assert!(
        fake.runs() >= 5,
        "probe, subscription, family read, probe, subscription"
    );
}

#[test]
fn a_malformed_call_is_refused_and_recorded() {
    let fixture = NexusFixture::new();
    fixture.codex_seat("a1a1a1", THREAD_A, "w1:p5", "gpt-sol", sender_a());
    fixture.awake_target();
    let mut call = tool_call(THREAD_A, "call-m", "x");
    call.arguments = crate::generated::send_tool::Arguments(
        serde_json::json!({
            "target": { "aspect": "Mind", "topic": "gamma", "model": "Sol" },
            "kind": "Psyche",
            "body": "the living's words are not a flow's to send"
        })
        .to_string(),
    );
    assert_eq!(
        fixture.nexus.handle_send_call(call.clone()),
        SendOutcome::Refused(SendRefusal::Malformed)
    );
    assert!(fixture.target_queue().is_empty());
    assert!(
        fixture
            .nexus
            .store
            .send_call(&call.tool_call_key)
            .unwrap()
            .is_some()
    );
}

/// A target whose topic is not an uncapitalized camelCase identifier is
/// refused TopicRefused, carrying the topic as written: a capital is never
/// lowered into the metaflow it would then name. The refusal is the call's
/// recorded answer, and a replay is answered the same.
#[test]
fn a_call_to_a_topic_that_is_not_camel_case_is_refused_as_written() {
    let fixture = NexusFixture::new();
    fixture.codex_seat("a1a1a1", THREAD_A, "w1:p5", "gpt-sol", sender_a());
    fixture.awake_target();
    for (call_id, topic) in [("call-capital", "Gamma"), ("call-snake", "gamma_two")] {
        let mut call = tool_call(THREAD_A, call_id, "x");
        call.arguments = crate::generated::send_tool::Arguments(
            serde_json::json!({
                "target": { "aspect": "Mind", "topic": topic, "model": "Sol" },
                "kind": "Order",
                "body": "x"
            })
            .to_string(),
        );
        let refused =
            SendOutcome::Refused(SendRefusal::TopicRefused(flow_ethos::Topic(topic.into())));
        assert_eq!(fixture.nexus.handle_send_call(call.clone()), refused);
        assert!(fixture.target_queue().is_empty(), "nothing reaches gamma");
        assert_eq!(
            fixture
                .nexus
                .store
                .send_call(&call.tool_call_key)
                .unwrap()
                .unwrap()
                .send_outcome,
            refused
        );
        assert_eq!(fixture.nexus.handle_send_call(call), refused);
    }
}

#[test]
fn an_oversized_dynamic_send_is_typed_durable_and_not_queued() {
    let fixture = NexusFixture::new();
    fixture.codex_seat("a1a1a1", THREAD_A, "w1:p5", "gpt-sol", sender_a());
    fixture.awake_target();
    // A call with no `way` is a plain Send, admitted at the configured plain
    // priority, MiddleAbrupt as seeded: that message is the one measured.
    let admitted = |request| Message::MiddleAbrupt(request);
    let overhead = admitted(Request::Order("x".into())).native_prompt_bytes(&sender_a()) - 1;
    let body = "x".repeat(MAX_SEND_PAYLOAD_BYTES - overhead + 1);
    assert_eq!(
        admitted(Request::Order(body.clone())).native_prompt_bytes(&sender_a()),
        MAX_SEND_PAYLOAD_BYTES + 1
    );
    let call = tool_call(THREAD_A, "call-oversized", &body);
    let outcome = fixture.nexus.handle_send_call(call.clone());
    assert!(matches!(
        outcome,
        SendOutcome::Refused(SendRefusal::Oversized(signal_flow::SendPayloadSize {
            actual_bytes,
            maximum_bytes,
        })) if actual_bytes == signal_flow::ActualBytes((MAX_SEND_PAYLOAD_BYTES + 1) as i64)
            && maximum_bytes == signal_flow::MaximumBytes(MAX_SEND_PAYLOAD_BYTES as i64)
    ));
    assert!(fixture.target_queue().is_empty());
    assert_eq!(
        fixture
            .nexus
            .store
            .send_call(&call.tool_call_key)
            .unwrap()
            .unwrap()
            .send_outcome,
        outcome
    );
    assert_eq!(fixture.nexus.handle_send_call(call), outcome);
    assert!(fixture.target_queue().is_empty());
}

#[test]
fn each_dynamic_send_invocation_has_a_unique_typed_content_free_journal_event() {
    let call = tool_call(THREAD_A, "call-audit", "sensitive body text");
    let outcome = SendOutcome::Refused(SendRefusal::Malformed);
    let first = call.send_invocation(outcome.clone());
    let second = call.send_invocation(outcome);
    assert_ne!(first.send_invocation_id, second.send_invocation_id);
    assert_eq!(first.tool_call_key, call.tool_call_key);
    assert_eq!(first.tool_name, SendTool::tool_name());
    assert!(!format!("{first:?}").contains("sensitive body text"));
}

/// Starts a witness launch's first turn, its one part, on the connection
/// that opened its thread, as Submit starts it once the TUI attached.
fn start_first_turn(
    connection: &mut crate::codex::ThreadConnection,
    launch: &signal_flow::ComposedLaunch,
    thread: &str,
) {
    use crate::codex::ExchangesOnSubscription;
    let crate::codex::ThreadConnection {
        subscription,
        inbox,
        ..
    } = connection;
    if subscription
        .exchange(
            inbox,
            5,
            "turn/start",
            serde_json::json!({
                "threadId": thread,
                "effort": launch.launch_profile.effort.0,
                "model": launch.launch_profile.model_name.0,
                "input": [{
                    "type": "text",
                    "text": launch.first_prompt_payload.prompt_part_vector[0].prompt_part_text.0,
                    "text_elements": []
                }],
                "turnTrigger": "flow-nexus"
            }),
        )
        .is_err()
    {
        panic!("the first turn starts");
    }
}

/// A real scratch app-server replays a call whose answer was lost on
/// disconnect. An inactive target answers Down both times and retains
/// nothing. Run only by name against a separately authorized scratch
/// app-server, with the three FLOW_SEND_TOOL_WITNESS variables set.
#[test]
#[ignore = "needs the FLOW_SEND_TOOL_WITNESS variables naming a scratch codex app-server"]
fn witness_a_real_call_to_a_down_seat_keeps_nothing_across_reconnect() {
    use crate::codex::{ExchangesOnSubscription, OpensCodexThread, ProxyEvent, SubscribesThread};
    use crate::composition::ComposesLaunch;
    use crate::composition::tests::{fixture_composer, fixture_profile};
    use sha2::{Digest, Sha256};
    let client = std::env::var_os("FLOW_SEND_TOOL_WITNESS_CODEX").expect("codex client");
    let socket = std::env::var("FLOW_SEND_TOOL_WITNESS_SOCKET").expect("app-server socket");
    let home = PathBuf::from(std::env::var_os("FLOW_SEND_TOOL_WITNESS_HOME").expect("codex home"));
    let mut fixture = NexusFixture::new();
    fixture
        .nexus
        .codex_endpoints
        .edit()
        .legacy_mut(flow_ethos::CodexServer::Second)
        .client_path = PathBuf::from(client);
    fixture
        .nexus
        .codex_endpoints
        .edit()
        .legacy_mut(flow_ethos::CodexServer::Second)
        .socket = socket;
    fixture.nexus.codex_endpoints.edit().timeout = Duration::from_secs(60);
    let adapter = fixture
        .nexus
        .codex_endpoints
        .current()
        .adapter_for(&crate::codex::CodexPlacement::ByModel, "gpt-6-luna")
        .expect("gpt-6-luna selects the next endpoint");

    let mut profile = fixture_profile();
    profile.model_name = flow_ethos::ModelName("gpt-6-luna".into());
    profile.effort = signal_flow::Effort("low".into());
    let mut launch = fixture_composer()
        .compose(
            crate::composition::HarnessedProfile {
                remembered_flows: crate::generated::starter::RememberedFlows(Vec::new()),
                harness_kind: signal_flow::HarnessKind::Codex,
                launch_profile: profile,
            },
            vec![signal_flow::LeaveOut(flow_ethos::FeatureName(
                "AgentsMd".to_string(),
            ))],
        )
        .expect("launch composes");
    let instruction = "Call the send tool exactly once with target aspect Mind, topic flow, model Sol, kind Order and body witness-order. Then reply with the exact text the tool returned.";
    let digest = format!("{:x}", Sha256::digest(instruction.as_bytes()));
    launch.first_prompt_payload.first_prompt_body =
        signal_flow::FirstPromptBody(instruction.into());
    launch.first_prompt_payload.prompt_sha256 = signal_flow::PromptSha256(digest.clone());
    launch.first_prompt_payload.prompt_part_vector = vec![signal_flow::PromptPart {
        prompt_part_text: signal_flow::PromptPartText(instruction.into()),
        prompt_sha256: signal_flow::PromptSha256(digest.clone()),
    }];
    launch.target_receipt_request.prompt_sha256 = signal_flow::PromptSha256(digest);

    let (thread, mut connection) = adapter
        .open_thread(&launch, &mut |_| {
            Ok(launch
                .launch_profile
                .native_title(None, signal_flow::FlowId("a1a1a1".into()))
                .unwrap())
        })
        .expect("the thread opens declaring the send tool");
    start_first_turn(&mut connection, &launch, &thread);
    drop(connection);
    eprintln!("witness thread {thread}");
    super::waking::ended_claude(&fixture);
    let world = super::waking::WakesFreshClaude::fresh_claude_world(&mut fixture);
    fixture.codex_seat("a1a1a1", &thread, "w1:p5", "gpt-6-luna", sender_a());
    fixture.asleep_at(asleep_target());

    // The first connection receives the call and loses the Down reply.
    let (signals, inbox) = mpsc::channel();
    let notes: std::sync::Arc<dyn crate::submission::NotesAppServerMessage> =
        fixture.nexus.seat_submissions.clone();
    let mut first =
        match adapter.subscribe_thread(&thread, &Default::default(), 1, &signals, &inbox, &notes) {
            Ok(subscription) => subscription,
            Err(crate::codex::SubscriptionEnd::Failed(error)) => {
                panic!("first subscription: {error}")
            }
            Err(
                crate::codex::SubscriptionEnd::Stopped | crate::codex::SubscriptionEnd::WorkEnded,
            ) => {
                panic!("first subscription stopped")
            }
        };
    let mut pending = std::mem::take(&mut first.early);
    let deadline = Instant::now() + Duration::from_secs(120);
    let call = loop {
        if let Some(index) = pending
            .iter()
            .position(|request| request["method"] == "item/tool/call")
        {
            break pending.swap_remove(index);
        }
        match first.next_event(&inbox, Some(deadline)) {
            Ok(ProxyEvent::Reply(Ok(message))) if message.get("id").is_some() => {
                pending.push(message)
            }
            Ok(_) => {}
            Err(_) => panic!("no tool call reached the first connection"),
        }
    };
    eprintln!("witness call {call}");
    let tool_call = ToolCall::read_tool_call::<serde_json::Value>(call["params"].clone())
        .expect("the call reads");
    let handled = fixture.nexus.handle_send_call(tool_call.clone());
    eprintln!("witness first handling {:?}", handled);
    assert_eq!(handled, SendOutcome::Down(Target(asleep_target())));
    assert!(
        fixture
            .nexus
            .store
            .send_call(&tool_call.tool_call_key)
            .unwrap()
            .is_none()
    );
    first.close();
    drop(signals);
    drop(inbox);

    // The pending call is decided again rather than replayed from storage.
    let replied_down = std::thread::scope(|scope| {
        use crate::fixture_executable::AwaitsTree;
        let (signals, inbox) = mpsc::channel();
        let stop = signals.clone();
        let nexus = &fixture.nexus;
        let adapter = &adapter;
        let native_thread = thread.as_str();
        let responder =
            scope.spawn(move || nexus.respond_for(native_thread, adapter, signals, inbox));
        let sessions = home.join("sessions");
        let answered = || {
            walk(&sessions)
                .into_iter()
                .filter(|path| path.to_string_lossy().contains(&thread))
                .filter_map(|path| std::fs::read_to_string(path).ok())
                .any(|rollout| {
                    rollout.lines().any(|line| {
                        (line.contains("tool_call_output") || line.contains("function_call_output"))
                            && line.contains("Down.{ Mind flow Sol }")
                    })
                })
        };
        let seen = sessions
            .until_holds_below(Instant::now() + Duration::from_secs(120), &mut || {
                answered()
            });
        stop.send(ResponderSignal::Stop).unwrap();
        responder.join().expect("responder stops");
        seen
    });
    assert!(
        replied_down,
        "the native rollout reports Down after reconnect"
    );
    let target = fixture.stored_at(&asleep_target());
    assert_eq!(target.state, State::Asleep);
    assert!(target.queue.0.is_empty());
    assert_eq!(super::waking::ReadsFreshWorld::claude_starts(&world), 0);
    assert!(
        fixture
            .nexus
            .store
            .send_call(&tool_call.tool_call_key)
            .unwrap()
            .is_none()
    );
}

/// A scratch app-server's first-turn call is served while Start is active
/// without holding the dispatch gate across native waiting. The connection that opened the thread answers Down
/// for the inactive target, with neither delivery nor launch. Run only by
/// name, with the three FLOW_SEND_TOOL_WITNESS variables set.
#[test]
#[ignore = "needs FLOW_SEND_TOOL_WITNESS_CODEX, FLOW_SEND_TOOL_WITNESS_SOCKET and FLOW_SEND_TOOL_WITNESS_HOME naming a scratch codex app-server"]
fn witness_a_first_turn_call_is_served_while_the_launch_holds_the_gate() {
    use crate::codex::OpensCodexThread;
    use crate::composition::ComposesLaunch;
    use crate::composition::tests::{fixture_composer, fixture_profile};
    use crate::send_tool::ServesLaunchCalls;
    use crate::store::opened_thread::RecordsOpenedThreads;
    use crate::store::{RecordsNativeLaunchIntent, ReservesLaunchAttempt};
    use sha2::{Digest, Sha256};
    let client = std::env::var_os("FLOW_SEND_TOOL_WITNESS_CODEX").expect("codex client");
    let socket = std::env::var("FLOW_SEND_TOOL_WITNESS_SOCKET").expect("app-server socket");
    let home = PathBuf::from(std::env::var_os("FLOW_SEND_TOOL_WITNESS_HOME").expect("codex home"));
    let mut fixture = NexusFixture::new();
    fixture
        .nexus
        .codex_endpoints
        .edit()
        .legacy_mut(flow_ethos::CodexServer::Second)
        .client_path = PathBuf::from(client);
    fixture
        .nexus
        .codex_endpoints
        .edit()
        .legacy_mut(flow_ethos::CodexServer::Second)
        .socket = socket;
    fixture.nexus.codex_endpoints.edit().timeout = Duration::from_secs(60);
    let adapter = fixture
        .nexus
        .codex_endpoints
        .current()
        .adapter_for(&crate::codex::CodexPlacement::ByModel, "gpt-6-luna")
        .expect("gpt-6-luna selects the next endpoint");
    let mut profile = fixture_profile();
    profile.model_name = flow_ethos::ModelName("gpt-6-luna".into());
    profile.effort = signal_flow::Effort("low".into());
    let mut launch = fixture_composer()
        .compose(
            crate::composition::HarnessedProfile {
                remembered_flows: crate::generated::starter::RememberedFlows(Vec::new()),
                harness_kind: signal_flow::HarnessKind::Codex,
                launch_profile: profile.clone(),
            },
            vec![signal_flow::LeaveOut(flow_ethos::FeatureName(
                "AgentsMd".to_string(),
            ))],
        )
        .expect("launch composes");
    let instruction = "Call the send tool exactly once with target aspect Mind, topic flow, model Sol, kind Order and body first-turn-witness. Then reply with the exact text the tool returned, and end your turn.";
    let digest = format!("{:x}", Sha256::digest(instruction.as_bytes()));
    launch.first_prompt_payload.first_prompt_body =
        signal_flow::FirstPromptBody(instruction.into());
    launch.first_prompt_payload.prompt_sha256 = signal_flow::PromptSha256(digest.clone());
    launch.first_prompt_payload.prompt_part_vector = vec![signal_flow::PromptPart {
        prompt_part_text: signal_flow::PromptPartText(instruction.into()),
        prompt_sha256: signal_flow::PromptSha256(digest.clone()),
    }];
    launch.target_receipt_request.prompt_sha256 = signal_flow::PromptSha256(digest);
    // The launch as Start leaves it before its Spawn: reserved, its native
    // intent recorded.
    fixture
        .nexus
        .store
        .reserve_launch_attempt(&launch, signal_flow::Origin::Unbound)
        .unwrap();
    assert!(
        fixture
            .nexus
            .store
            .record_native_launch_intent(signal_flow::NativeLaunchIntent {
                launch_request_id: profile.launch_request_id.clone(),
                prompt_sha256: launch.first_prompt_payload.prompt_sha256.clone(),
                harness_kind: signal_flow::HarnessKind::Codex,
                model_name: profile.model_name.clone(),
                effort: profile.effort.clone(),
                system_prompt_sha256: launch.system_prompt.system_prompt_sha256.clone(),
                prompt_sha256_vector: launch
                    .first_prompt_payload
                    .prompt_part_vector
                    .iter()
                    .map(|part| part.prompt_sha256.clone())
                    .collect(),
            })
            .unwrap()
    );
    super::waking::ended_claude(&fixture);
    let world = super::waking::WakesFreshClaude::fresh_claude_world(&mut fixture);
    fixture.asleep_at(asleep_target());

    let nexus = &fixture.nexus;
    let (thread, mut connection) = adapter
        .open_thread(&launch, &mut |thread| {
            assert!(
                nexus
                    .store
                    .record_opened_thread(&profile.launch_request_id.0, thread)
                    .unwrap()
            );
            eprintln!("witness thread {thread} recorded before its first turn");
            Ok(launch
                .launch_profile
                .native_title(None, signal_flow::FlowId("a1a1a1".into()))
                .unwrap())
        })
        .expect("the thread opens and is named");
    start_first_turn(&mut connection, &launch, &thread);
    nexus.hold_launch_responder(&profile.launch_request_id.0, connection);
    let rollout_shows_turn_complete = || {
        use crate::fixture_executable::AwaitsTree;
        let sessions = home.join("sessions");
        let found = || {
            walk(&sessions)
                .into_iter()
                .filter(|path| path.to_string_lossy().contains(&thread))
                .filter_map(|path| std::fs::read_to_string(path).ok())
                .find(|rollout| rollout.contains("task_complete"))
        };
        sessions.until_holds_below(Instant::now() + Duration::from_secs(180), &mut || {
            found().is_some()
        });
        found()
    };
    let rollout =
        nexus.serving_launch_calls(&profile.launch_request_id.0, rollout_shows_turn_complete);
    nexus.close_launch_responder(&profile.launch_request_id.0);
    let rollout = rollout.expect("the first turn completes while the launch is active");
    let outputs = rollout
        .lines()
        .filter(|line| line.contains("tool_call_output") || line.contains("function_call_output"))
        .collect::<Vec<_>>();
    eprintln!("witness tool outputs {outputs:?}");
    assert!(
        outputs
            .iter()
            .any(|line| line.contains("Down.{ Mind flow Sol }")),
        "{outputs:?}"
    );
    let held = fixture.stored_at(&asleep_target());
    assert_eq!(held.state, State::Asleep);
    assert!(held.queue.0.is_empty());
    assert_eq!(super::waking::ReadsFreshWorld::claude_starts(&world), 0);
}

/// The first half of a restart witness against a scratch codex app-server:
/// a launch opens its thread as a Codex launch does, the thread recorded
/// as its own, and its first turn calls the send tool; once the rollout
/// shows the call, unanswered, the store is copied to
/// FLOW_INTERRUPTED_LAUNCH_STATE and this process exits at once, as a
/// Nexus that dies mid-launch. The second half harness_resets on that store.
#[test]
#[ignore = "needs the FLOW_SEND_TOOL_WITNESS variables and FLOW_INTERRUPTED_LAUNCH_STATE"]
fn witness_interrupted_launch_first_half_exits_with_its_call_pending() {
    use crate::codex::OpensCodexThread;
    use crate::composition::ComposesLaunch;
    use crate::composition::tests::{fixture_composer, fixture_profile};
    use crate::store::opened_thread::RecordsOpenedThreads;
    use crate::store::{RecordsNativeLaunchIntent, ReservesLaunchAttempt};
    use sha2::{Digest, Sha256};
    let client = std::env::var_os("FLOW_SEND_TOOL_WITNESS_CODEX").expect("codex client");
    let socket = std::env::var("FLOW_SEND_TOOL_WITNESS_SOCKET").expect("app-server socket");
    let home = PathBuf::from(std::env::var_os("FLOW_SEND_TOOL_WITNESS_HOME").expect("codex home"));
    let state =
        PathBuf::from(std::env::var_os("FLOW_INTERRUPTED_LAUNCH_STATE").expect("state directory"));
    let mut fixture = NexusFixture::new();
    fixture
        .nexus
        .codex_endpoints
        .edit()
        .legacy_mut(flow_ethos::CodexServer::Second)
        .client_path = PathBuf::from(client);
    fixture
        .nexus
        .codex_endpoints
        .edit()
        .legacy_mut(flow_ethos::CodexServer::Second)
        .socket = socket;
    fixture.nexus.codex_endpoints.edit().timeout = Duration::from_secs(60);
    let adapter = fixture
        .nexus
        .codex_endpoints
        .current()
        .adapter_for(&crate::codex::CodexPlacement::ByModel, "gpt-6-luna")
        .expect("gpt-6-luna selects the next endpoint");
    let mut profile = fixture_profile();
    profile.model_name = flow_ethos::ModelName("gpt-6-luna".into());
    profile.effort = signal_flow::Effort("low".into());
    let mut launch = fixture_composer()
        .compose(
            crate::composition::HarnessedProfile {
                remembered_flows: crate::generated::starter::RememberedFlows(Vec::new()),
                harness_kind: signal_flow::HarnessKind::Codex,
                launch_profile: profile.clone(),
            },
            vec![signal_flow::LeaveOut(flow_ethos::FeatureName(
                "AgentsMd".to_string(),
            ))],
        )
        .expect("launch composes");
    let instruction = "Call the send tool exactly once with target aspect Mind, topic flow, model Sol, kind Order and body interrupted-witness. Then reply with the exact text the tool returned, and end your turn.";
    let digest = format!("{:x}", Sha256::digest(instruction.as_bytes()));
    launch.first_prompt_payload.first_prompt_body =
        signal_flow::FirstPromptBody(instruction.into());
    launch.first_prompt_payload.prompt_sha256 = signal_flow::PromptSha256(digest.clone());
    launch.first_prompt_payload.prompt_part_vector = vec![signal_flow::PromptPart {
        prompt_part_text: signal_flow::PromptPartText(instruction.into()),
        prompt_sha256: signal_flow::PromptSha256(digest.clone()),
    }];
    launch.target_receipt_request.prompt_sha256 = signal_flow::PromptSha256(digest);
    fixture
        .nexus
        .store
        .reserve_launch_attempt(&launch, signal_flow::Origin::Unbound)
        .unwrap();
    assert!(
        fixture
            .nexus
            .store
            .record_native_launch_intent(signal_flow::NativeLaunchIntent {
                launch_request_id: profile.launch_request_id.clone(),
                prompt_sha256: launch.first_prompt_payload.prompt_sha256.clone(),
                harness_kind: signal_flow::HarnessKind::Codex,
                model_name: profile.model_name.clone(),
                effort: profile.effort.clone(),
                system_prompt_sha256: launch.system_prompt.system_prompt_sha256.clone(),
                prompt_sha256_vector: launch
                    .first_prompt_payload
                    .prompt_part_vector
                    .iter()
                    .map(|part| part.prompt_sha256.clone())
                    .collect(),
            })
            .unwrap()
    );
    fixture.asleep_at(asleep_target());
    let nexus = &fixture.nexus;
    let (thread, mut connection) = adapter
        .open_thread(&launch, &mut |thread| {
            assert!(
                nexus
                    .store
                    .record_opened_thread(&profile.launch_request_id.0, thread)
                    .unwrap()
            );
            Ok(launch
                .launch_profile
                .native_title(None, signal_flow::FlowId("a1a1a1".into()))
                .unwrap())
        })
        .expect("the thread opens and is named");
    start_first_turn(&mut connection, &launch, &thread);
    let sessions = home.join("sessions");
    let called = || {
        walk(&sessions)
            .into_iter()
            .filter(|path| path.to_string_lossy().contains(&thread))
            .filter_map(|path| std::fs::read_to_string(path).ok())
            .find(|rollout| rollout.contains("tools.send"))
    };
    {
        use crate::fixture_executable::AwaitsTree;
        sessions.until_holds_below(Instant::now() + Duration::from_secs(180), &mut || {
            called().is_some()
        });
    }
    let pending = called().expect("no send call appeared");
    assert!(
        !pending.contains("tool_call_output"),
        "the call is unanswered"
    );
    std::fs::copy(
        fixture.directory.path().join("flow.sema"),
        state.join("flow.sema"),
    )
    .expect("store copied");
    std::fs::write(state.join("thread"), &thread).unwrap();
    eprintln!("witness thread {thread} call pending; exiting");
    std::process::exit(0);
}

/// The second half: a Nexus started on the store the first half left
/// reconciles the interrupted launch: the replayed call is refused, the
/// thread archived, the launch settled refused, and nothing queued.
#[test]
#[ignore = "needs the FLOW_SEND_TOOL_WITNESS variables and FLOW_INTERRUPTED_LAUNCH_STATE"]
fn witness_interrupted_launch_second_half_is_reconciled_at_restart() {
    use crate::launching::ReconcilesInterruptedLaunches;
    use crate::store::RecordsLaunchOutcome;
    let client = std::env::var_os("FLOW_SEND_TOOL_WITNESS_CODEX").expect("codex client");
    let socket = std::env::var("FLOW_SEND_TOOL_WITNESS_SOCKET").expect("app-server socket");
    let home = PathBuf::from(std::env::var_os("FLOW_SEND_TOOL_WITNESS_HOME").expect("codex home"));
    let state =
        PathBuf::from(std::env::var_os("FLOW_INTERRUPTED_LAUNCH_STATE").expect("state directory"));
    let thread = std::fs::read_to_string(state.join("thread")).expect("thread");
    let mut fixture = NexusFixture::with_store(|store| {
        std::fs::copy(state.join("flow.sema"), store).expect("store restored");
    });
    fixture
        .nexus
        .codex_endpoints
        .edit()
        .legacy_mut(flow_ethos::CodexServer::Second)
        .client_path = PathBuf::from(client);
    fixture
        .nexus
        .codex_endpoints
        .edit()
        .legacy_mut(flow_ethos::CodexServer::Second)
        .socket = socket;
    fixture.nexus.codex_endpoints.edit().timeout = Duration::from_secs(60);

    fixture.nexus.reconcile_interrupted_launches();

    let outcome = fixture.nexus.store.launch_outcome("launch-42").unwrap();
    eprintln!("witness outcome {outcome:?}");
    assert!(matches!(
        outcome,
        Some(crate::store::LaunchOutcome::StartRejected(_))
    ));
    let target = fixture.stored_at(&asleep_target());
    eprintln!("witness target {:?} queue {:?}", target.state, target.queue);
    assert!(target.queue.0.is_empty());
    let found = || {
        walk(&home)
            .into_iter()
            .filter(|path| path.to_string_lossy().contains(&thread))
            .collect::<Vec<_>>()
    };
    let archived = || {
        found()
            .into_iter()
            .find(|path| path.to_string_lossy().contains("archived_sessions"))
    };
    {
        use crate::fixture_executable::AwaitsTree;
        home.until_holds_below(Instant::now() + Duration::from_secs(30), &mut || {
            archived().is_some()
        });
    }
    let rollout = match archived() {
        Some(path) => std::fs::read_to_string(path).unwrap(),
        None => panic!("the thread is not archived: {:?}", found()),
    };
    let outputs = rollout
        .lines()
        .filter(|line| line.contains("tool_call_output") || line.contains("function_call_output"))
        .collect::<Vec<_>>();
    eprintln!("witness archived; tool outputs {outputs:?}");
}

/// Every file under `root`, depth first.
fn walk(root: &Path) -> Vec<PathBuf> {
    let mut found = Vec::new();
    let mut pending = vec![root.to_path_buf()];
    while let Some(directory) = pending.pop() {
        let Ok(entries) = std::fs::read_dir(&directory) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                pending.push(path);
            } else {
                found.push(path);
            }
        }
    }
    found
}

/// A woken or drained flow receives its queue as one vector datom: each
/// request with its sender and priority, while private delivery identity and
/// the recipient are absent.
#[test]
fn a_queued_request_is_rendered_as_its_datom_in_one_vector() {
    let queue = [
        queue_entry(1, sent(sender_a(), "Carry on.")),
        QueueEntry {
            delivery_id: flow_ethos::DeliveryId(101),
            request_id: flow_ethos::RequestId("test".into()),
            sent_by: SentBy::Unknown,
            delivery: flow_ethos::Delivery::Queue,
            message: Message::Soft(Request::Notice("kept".into())),
        },
    ];
    let prompt = super::prompt_of(&queue);
    assert_eq!(
        prompt,
        "[ Order.{ { Mind alpha Luna } test «Carry on.» } Notice.{ Unknown test kept } ]"
    );
    assert!(!prompt.contains("{ Mind flow Sol }"));
}

/// The fixture's Codex seat 908786: its thread, and the Address its
/// metaflow is Awake at.
const SEAT_THREAD: &str = "01a0b22c-e24f-7452-9940-64490878680f";

fn seat_at() -> Address {
    address("flow", Model::Sol)
}

/// Who sends the seat its work: the core Secondary of Psyche.
fn core() -> Address {
    Address {
        aspect: Aspect::Psyche,
        topic: flow_ethos::Topic("core".into()),
        model: Model::Opus,
    }
}

fn core_primary() -> Address {
    Address {
        aspect: Aspect::Psyche,
        topic: flow_ethos::Topic("core".into()),
        model: Model::Fable,
    }
}

#[test]
fn tool_send_to_core_primary_accepts_only_the_core_secondary() {
    let fixture = NexusFixture::new();
    fixture.nexus.store.seed_metaflow(Metaflow {
        address: core_primary(),
        state: State::Asleep,
        past: flow_ethos::Past(vec![]),
        queue: flow_ethos::Queue(vec![]),
    });
    let key = |call: &str| ToolCallKey {
        thread_id: crate::generated::send_tool::ThreadId(THREAD_A.into()),
        turn_id: crate::generated::send_tool::TurnId(TURN.into()),
        call_id: crate::generated::send_tool::CallId(call.into()),
    };
    let authorized = fixture
        .nexus
        .store
        .accept_tool_send(
            &key("authorized"),
            "authorized-content",
            signal_flow::SentBy::Sender(core()),
            &crate::generated::send_tool::Target(core_primary()),
            Message::Soft(Request::Question("source".into())),
            0,
        )
        .unwrap();
    assert!(matches!(authorized, SendOutcome::Accepted(_)));

    let unauthorized_sender = address("not-core", Model::Sol);
    let unauthorized = fixture
        .nexus
        .store
        .accept_tool_send(
            &key("unauthorized"),
            "unauthorized-content",
            signal_flow::SentBy::Sender(unauthorized_sender),
            &crate::generated::send_tool::Target(core_primary()),
            Message::Soft(Request::Question("must not enter".into())),
            0,
        )
        .unwrap();
    assert!(matches!(unauthorized, SendOutcome::Accepted(_)));
    let queued = fixture
        .nexus
        .store
        .metaflow(&core_primary())
        .unwrap()
        .unwrap()
        .queue;
    assert_eq!(queued.0.len(), 2);
    assert_eq!(queued.0[0].sent_by, SentBy::Sender(core()));
    assert_eq!(
        queued.0[0].message,
        Message::Soft(Request::Question("source".into()))
    );
    assert_eq!(
        queued.0[1].message,
        Message::Soft(Request::Question("must not enter".into()))
    );
}

#[test]
fn tool_replay_after_archive_answers_archived_without_the_old_id() {
    let fixture = NexusFixture::new();
    fixture.nexus.store.seed_metaflow(Metaflow {
        address: core_primary(),
        state: State::Asleep,
        past: flow_ethos::Past(vec![]),
        queue: flow_ethos::Queue(vec![]),
    });
    let key = ToolCallKey {
        thread_id: crate::generated::send_tool::ThreadId(THREAD_A.into()),
        turn_id: crate::generated::send_tool::TurnId(TURN.into()),
        call_id: crate::generated::send_tool::CallId("archive-replay".into()),
    };
    let first = fixture
        .nexus
        .store
        .accept_tool_send(
            &key,
            "archive-content",
            signal_flow::SentBy::Sender(core()),
            &crate::generated::send_tool::Target(core_primary()),
            Message::Soft(Request::Notice("historical".into())),
            0,
        )
        .expect("tool Send admits");
    let SendOutcome::Accepted(accepted) = first else {
        panic!("tool Send accepted")
    };
    fixture
        .nexus
        .store
        .transition_logical_delivery(
            &accepted.send_acceptance.delivery_id,
            signal_flow::DeliveryState::Delivered(signal_flow::NativeReceipt {
                harness_kind: flow_ethos::HarnessKind::Codex,
                native_session_id: signal_flow::NativeSessionId("recipient-session".into()),
                native_prompt_id: signal_flow::NativePromptId("recipient-prompt".into()),
            }),
        )
        .expect("request ends");
    let pending_answer =
        crate::store::logical_delivery::HoldsAdmissionAnswers::hold_admission_answer(
            fixture.nexus.store.as_ref(),
            &accepted.send_acceptance.request_id,
        );
    assert_eq!(
        fixture
            .nexus
            .store
            .archive_request(&accepted.send_acceptance.request_id.0)
            .expect("archive checks the admitting call"),
        Err(signal_flow::ArchiveRejection::NotYet(
            signal_flow::ArchiveHold::AdmissionPending
        )),
        "an admission whose answer has not been written still holds its request"
    );
    drop(pending_answer);
    assert_eq!(
        fixture
            .nexus
            .store
            .archive_request(&accepted.send_acceptance.request_id.0)
            .expect("archive reads"),
        Ok(())
    );
    let replay = fixture
        .nexus
        .store
        .accept_tool_send(
            &key,
            "archive-content",
            signal_flow::SentBy::Sender(core()),
            &crate::generated::send_tool::Target(core_primary()),
            Message::Soft(Request::Notice("historical".into())),
            0,
        )
        .expect("tool replay reads");
    let SendOutcome::Archived(archived) = replay else {
        panic!("archived replay is explicit")
    };
    assert_eq!(archived.sent_by, signal_flow::SentBy::Sender(core()));
    assert_eq!(
        archived.target,
        crate::generated::send_tool::Target(core_primary())
    );
}

#[test]
fn archive_serializes_with_logical_delivery_admission_and_commits_after_the_gate_opens() {
    use crate::store::logical_delivery::{
        HoldsLogicalDeliveryGateForTest, RecordsLogicalDeliveries,
    };
    use crate::store::metaflow::SeedsMetaflow;
    use std::sync::mpsc::RecvTimeoutError;
    use std::time::Duration;

    let fixture = NexusFixture::new();
    fixture.nexus.store.seed_metaflow(Metaflow {
        address: core_primary(),
        state: State::Asleep,
        past: flow_ethos::Past(vec![]),
        queue: flow_ethos::Queue(vec![]),
    });
    let SendOutcome::Accepted(accepted) = fixture
        .nexus
        .store
        .accept_tool_send(
            &ToolCallKey {
                thread_id: crate::generated::send_tool::ThreadId(THREAD_A.into()),
                turn_id: crate::generated::send_tool::TurnId(TURN.into()),
                call_id: crate::generated::send_tool::CallId("archive-gate".into()),
            },
            "archive-gate-content",
            signal_flow::SentBy::Sender(core()),
            &crate::generated::send_tool::Target(core_primary()),
            Message::Soft(Request::Notice("archive through the gate".into())),
            0,
        )
        .expect("tool Send admits")
    else {
        panic!("tool Send accepted")
    };
    fixture
        .nexus
        .store
        .transition_logical_delivery(
            &accepted.send_acceptance.delivery_id,
            signal_flow::DeliveryState::Delivered(signal_flow::NativeReceipt {
                harness_kind: flow_ethos::HarnessKind::Codex,
                native_session_id: signal_flow::NativeSessionId("archive-gate-session".into()),
                native_prompt_id: signal_flow::NativePromptId("archive-gate-prompt".into()),
            }),
        )
        .expect("request ends");

    let store = fixture.nexus.store.clone();
    let request_id = accepted.send_acceptance.request_id;
    let (contended, contended_receiver) = std::sync::mpsc::channel();
    let (finished, finished_receiver) = std::sync::mpsc::channel();
    let join = store.with_logical_delivery_gate(|| {
        let store = store.clone();
        let join = std::thread::spawn(move || {
            assert!(
                store.logical_delivery_gate_would_block(),
                "the archive observes the held admission gate"
            );
            contended.send(()).expect("archive observes contention");
            let result = store.archive_request(&request_id.0).expect("archive reads");
            finished.send(()).expect("archive thread finishes");
            result
        });
        contended_receiver
            .recv()
            .expect("archive observes the held gate");
        assert_eq!(
            finished_receiver.recv_timeout(Duration::from_millis(50)),
            Err(RecvTimeoutError::Timeout),
            "archive cannot read and commit across an admission holding the gate"
        );
        join
    });
    assert_eq!(join.join().expect("archive thread joins"), Ok(()));
    finished_receiver
        .recv_timeout(Duration::from_secs(1))
        .expect("archive finishes after the gate opens");
}

#[test]
fn archive_is_sender_owned_waits_for_the_end_and_retracts_the_binding_atomically() {
    let fixture = NexusFixture::new();
    fixture.nexus.store.seed_metaflow(Metaflow {
        address: core_primary(),
        state: State::Asleep,
        past: flow_ethos::Past(vec![]),
        queue: flow_ethos::Queue(vec![]),
    });
    let key = ToolCallKey {
        thread_id: crate::generated::send_tool::ThreadId(THREAD_A.into()),
        turn_id: crate::generated::send_tool::TurnId(TURN.into()),
        call_id: crate::generated::send_tool::CallId("archive-contract".into()),
    };
    let SendOutcome::Accepted(accepted) = fixture
        .nexus
        .store
        .accept_tool_send(
            &key,
            "archive-contract-content",
            signal_flow::SentBy::Sender(core()),
            &crate::generated::send_tool::Target(core_primary()),
            Message::Soft(Request::Notice("archive me".into())),
            0,
        )
        .expect("tool Send admits")
    else {
        panic!("tool Send accepted")
    };
    let request_id = accepted.send_acceptance.request_id.clone();
    let logical_id = accepted.send_acceptance.delivery_id;
    assert_eq!(
        fixture
            .nexus
            .store
            .archive_request("none")
            .expect("unknown archive reads"),
        Err(signal_flow::ArchiveRejection::UnknownRequest)
    );
    assert_eq!(
        fixture
            .nexus
            .store
            .archive_request(&request_id.0)
            .expect("an archive by another reads"),
        Err(signal_flow::ArchiveRejection::NotYet(
            signal_flow::ArchiveHold::DeliveryNotEnded
        )),
        "an archive asked by another than its sender is answered by the request's state"
    );
    assert_eq!(
        fixture
            .nexus
            .store
            .archive_request(&request_id.0)
            .expect("early archive reads"),
        Err(signal_flow::ArchiveRejection::NotYet(
            signal_flow::ArchiveHold::DeliveryNotEnded
        ))
    );
    assert_eq!(
        fixture
            .nexus
            .store
            .request_binding(&request_id)
            .expect("binding reads")
            .expect("request stays held")
            .request_binding,
        crate::generated::memory::RequestBinding::Delivered(logical_id)
    );

    fixture
        .nexus
        .store
        .transition_logical_delivery(
            &logical_id,
            signal_flow::DeliveryState::Delivered(signal_flow::NativeReceipt {
                harness_kind: flow_ethos::HarnessKind::Codex,
                native_session_id: signal_flow::NativeSessionId("archive-contract-session".into()),
                native_prompt_id: signal_flow::NativePromptId("archive-contract-prompt".into()),
            }),
        )
        .expect("request ends");
    assert!(
        fixture
            .nexus
            .store
            .archive_request_with_injected_commit_failure(&request_id.0)
            .is_err(),
        "a fault in the archive commit is returned"
    );
    assert_eq!(
        fixture
            .nexus
            .store
            .request_binding(&request_id)
            .expect("binding reads after failed archive")
            .expect("failed archive keeps the binding")
            .request_binding,
        crate::generated::memory::RequestBinding::Delivered(logical_id)
    );
    assert!(
        fixture
            .nexus
            .store
            .read_logical_delivery_snapshots(&core(), Some(0))
            .expect("history reads after failed archive")
            .delivery_snapshot_vector
            .iter()
            .all(|snapshot| snapshot.delivery_state != signal_flow::DeliveryState::Archived),
        "the failed commit writes no Archived event"
    );
    assert_eq!(
        fixture
            .nexus
            .store
            .archive_request(&request_id.0)
            .expect("archive commits"),
        Ok(())
    );
    assert!(
        fixture
            .nexus
            .store
            .request_binding(&request_id)
            .expect("binding reads")
            .is_none(),
        "archive releases the id in its commit"
    );
    assert!(
        fixture
            .nexus
            .store
            .debug_delivery(&request_id)
            .expect("archived debug reads")
            .is_none(),
        "a private debug lookup resolves held ids only"
    );
    let opening = fixture
        .nexus
        .store
        .read_logical_delivery_snapshots(&core(), None)
        .expect("cursorless opening reads");
    assert!(
        opening
            .delivery_snapshot_vector
            .iter()
            .all(|snapshot| snapshot.delivery_id != logical_id),
        "cursorless opening lists held requests only"
    );
    let history = fixture
        .nexus
        .store
        .read_logical_delivery_snapshots(&core(), Some(0))
        .expect("history reads");
    let archived = history
        .delivery_snapshot_vector
        .iter()
        .filter(|snapshot| {
            snapshot.delivery_id == logical_id
                && snapshot.delivery_state == signal_flow::DeliveryState::Archived
        })
        .count();
    assert_eq!(archived, 1, "archive asserts one terminal history event");
}

fn from_core(request: Request) -> TestRequest {
    TestRequest {
        sent_by: SentBy::Sender(core()),
        request,
    }
}

/// The app-server's notification of a turn of `thread` starting or
/// completing.
fn turn_notice(method: &str, thread: &str, turn: &str) -> serde_json::Value {
    let status = if method == "turn/completed" {
        "completed"
    } else {
        "inProgress"
    };
    serde_json::json!({
        "method": method,
        "params": {
            "threadId": thread,
            "turn": { "id": turn, "items": [], "status": status, "error": null }
        }
    })
}

fn thread_status_notification(thread: &str, status: &str) -> serde_json::Value {
    serde_json::json!({"method":"thread/status/changed","params":{"threadId":thread,"status":{"type":status}}})
}

fn seat_rest_notification(thread: &str) -> serde_json::Value {
    thread_status_notification(thread, "idle")
}

/// A call the seat's thread makes to the Awake gamma target: once it is
/// answered, every frame sent before it has been read.
fn fence(request_id: u64) -> serde_json::Value {
    tool_call_request(
        request_id,
        SEAT_THREAD,
        &format!("fence-{request_id}"),
        "fence",
    )
}

trait SeatsAwakeCodexSeat {
    /// The fixture's confirmed Working Codex seat 908786. The pane is
    /// writable, its metaflow Awake as it at `seat_at`
    /// holding `queue`; gamma is confirmed working.
    fn awake_codex_seat(&self, queue: Vec<TestRequest>);
    fn seat_queue(&self) -> Vec<TestRequest>;
    /// How many times `request`, with its sender, was typed into the pane.
    fn typed_count(&self, request: &TestRequest) -> usize;
}

impl SeatsAwakeCodexSeat for NexusFixture {
    fn awake_codex_seat(&self, queue: Vec<TestRequest>) {
        use super::PromptFixture;
        self.accept_pane_operations(vec![self.settled_agent()], PromptFixture::Prompted("w1:p3"));
        let node = self.node();
        assert_eq!(node.flow_lifecycle, signal_flow::FlowLifecycle::Active);
        let (seat_flow, seat_thread) = (node.flow_id.clone(), node.session_id.clone());
        let HerdrRouteSelection::Available(seat_route) = node.herdr_route_selection.clone() else {
            panic!("the fixture seat has a pane route")
        };
        assert!(matches!(
            self.nexus.store.register_flow_in_role(
                node,
                CallerIdentity {
                    flow_id: flow_ethos::FlowId("908786".into()),
                    aspect: Aspect::Mind,
                    model_name: flow_ethos::ModelName("gpt-sol".into()),
                },
            ),
            Ok(crate::store::FlowRegistration::Registered(_))
        ));
        launched_as(self, &seat_flow.0, &seat_thread.0, &seat_at(), &seat_route);
        use crate::generated::memory::{SeatActivity, SeatStanding};
        use crate::store::current_seat::RecordsCurrentSeats;
        self.nexus
            .store
            .record_observation("908786", Some(SeatStanding::Alive(SeatActivity::Working)))
            .unwrap();
        self.nexus.store.seed_metaflow(Metaflow {
            address: seat_at(),
            state: State::Awake(flow_ethos::FlowId("908786".into())),
            past: flow_ethos::Past(vec![]),
            queue: flow_ethos::Queue(
                queue
                    .into_iter()
                    .enumerate()
                    .map(|(index, queued)| queue_entry(200 + index as i64, queued))
                    .collect(),
            ),
        });
        self.awake_target();
    }

    fn seat_queue(&self) -> Vec<TestRequest> {
        self.nexus
            .store
            .metaflow(&seat_at())
            .expect("seat readable")
            .expect("seat held")
            .queue
            .0
            .into_iter()
            .map(|entry| TestRequest {
                sent_by: entry.sent_by,
                request: match entry.message {
                    Message::HardAbrupt(request)
                    | Message::MiddleAbrupt(request)
                    | Message::Soft(request) => request,
                },
            })
            .collect()
    }

    fn typed_count(&self, request: &TestRequest) -> usize {
        let body = match &request.request {
            Request::Living(message) => &message.verbatim.0,
            Request::Order(body) | Request::Notice(body) => body,
            _ => panic!("unexpected fixture request"),
        };
        self.typed()
            .unwrap_or_default()
            .matches(body.as_str())
            .count()
    }
}

/// Runs a responder on the seat's thread whose one connection sends
/// `notices` and then the fence, and stops it once the fence is answered.
fn seat_responding(
    fixture: &mut NexusFixture,
    notices: Vec<serde_json::Value>,
    fence_id: u64,
) -> FakeAppServer {
    seat_responding_with_initial_family(fixture, notices, fence_id, None)
}

/// As `seat_responding`, with an exact authoritative family reply replacing
/// the fake's default initial family read.
fn seat_responding_with_initial_family(
    fixture: &mut NexusFixture,
    notices: Vec<serde_json::Value>,
    fence_id: u64,
    initial_family: Option<String>,
) -> FakeAppServer {
    // The seat was in the turn its first notice starts when the responder
    // subscribed: the cut shows that turn running.
    let running = notices
        .first()
        .filter(|notice| notice["method"] == "turn/started")
        .and_then(|notice| notice.pointer("/params/turn/id"))
        .and_then(serde_json::Value::as_str)
        .map(str::to_owned);
    // The initial family snapshot reads active independently of the cut.
    // A status broadcast causes another real read. An unrelated thread's
    // idle status leaves the seat working. Later connections read the pane
    // write's native history anchor, never a synthetic status.
    let family = notices
        .iter()
        .filter(|notice| notice["method"] == "thread/status/changed")
        .filter_map(|notice| {
            Some((
                notice.pointer("/params/threadId")?.as_str()?.to_owned(),
                notice.pointer("/params/status/type")?.as_str()?.to_owned(),
            ))
        })
        .collect::<Vec<_>>();
    assert!(
        family.len() <= 1,
        "each batch has at most one family reread before its pane write"
    );
    let mut requests = notices;
    requests.push(fence(fence_id));
    let fake = FakeAppServer::install_sessions(
        Some(SEAT_THREAD),
        vec![FakeConnection {
            requests,
            closes: false,
            running,
        }],
    );
    if let Some(initial_family) = initial_family {
        std::fs::write(fake.directory.path().join("frames-3"), initial_family).unwrap();
    }
    for (index, (changed_thread, status)) in family.iter().enumerate() {
        let reply = if changed_thread == SEAT_THREAD {
            native_family_reply(SEAT_THREAD, status)
        } else if changed_thread == CHILD_THREAD {
            native_family_with_child_reply(SEAT_THREAD, changed_thread, status)
        } else {
            // An unrelated thread's status is only a cue to reread this seat;
            // it is not silently adopted into the seat's family.
            native_family_reply(SEAT_THREAD, "active")
        };
        std::fs::write(
            fake.directory.path().join(format!("frames-{}", 4 + index)),
            reply,
        )
        .unwrap();
    }
    fake.accept_queued_turns(SEAT_THREAD, (4 + family.len() as u64)..=16);
    let adapter = fixture.adapter("gpt-sol", &fake);
    let answered = responding(fixture, SEAT_THREAD, &adapter, || {
        answer_to(&fake.written_on(2, |m| m["id"] == fence_id), fence_id)
    });
    assert!(answered.is_some(), "the fence was answered");
    for run in 3..4 + family.len() as u64 {
        let written = fake.written_on(run, |message| message["method"] == "thread/read");
        assert!(
            written
                .iter()
                .any(|message| message["method"] == "thread/read"
                    && message["params"]["threadId"] == SEAT_THREAD)
        );
    }
    fake
}

/// An idle root thread remains Working while its live app-server family has
/// an active child. Observe.Agent projects that committed family standing,
/// replacing a stale idle event, and becomes Idle only after the child rests.
#[test]
fn observe_agent_reads_working_while_an_idle_codex_parent_waits_on_its_child() {
    use crate::generated::memory::{SeatActivity, SeatStanding};
    use crate::store::current_seat::RecordsCurrentSeats;
    use signal_flow::{AgentObservation, AgentState, Input, ObserveSelection, Output};

    let mut fixture = NexusFixture::new();
    fixture.awake_codex_seat(vec![]);
    fixture
        .nexus
        .store
        .record_observation("908786", Some(SeatStanding::Alive(SeatActivity::Resting)))
        .unwrap();

    let active_family = native_family_with_child_reply(SEAT_THREAD, CHILD_THREAD, "active");
    let _active = seat_responding_with_initial_family(
        &mut fixture,
        vec![thread_status_notification(CHILD_THREAD, "active")],
        48,
        Some(active_family),
    );
    assert_eq!(
        fixture
            .nexus
            .dispatch(Input::Observe(ObserveSelection::Agent(flow_ethos::FlowId(
                "908786".into()
            ),))),
        Output::AgentObserved(AgentObservation {
            flow_id: flow_ethos::FlowId("908786".into()),
            agent_state: AgentState::Working,
        })
    );

    // A new subscription first sees the child still active; its following
    // child-idle notification forces another authoritative family read.
    let still_active = native_family_with_child_reply(SEAT_THREAD, CHILD_THREAD, "active");
    let _idle = seat_responding_with_initial_family(
        &mut fixture,
        vec![thread_status_notification(CHILD_THREAD, "idle")],
        49,
        Some(still_active),
    );
    assert_eq!(
        fixture
            .nexus
            .dispatch(Input::Observe(ObserveSelection::Agent(flow_ethos::FlowId(
                "908786".into()
            ),))),
        Output::AgentObserved(AgentObservation {
            flow_id: flow_ethos::FlowId("908786".into()),
            agent_state: AgentState::Idle,
        })
    );
}

/// A Codex native event advances the oldest queued cohort through its pane,
/// in order, without starting another native turn.
#[test]
fn a_codex_native_event_delivers_the_oldest_cohort_through_its_pane() {
    let mut fixture = NexusFixture::new();
    let psyche = from_core(Request::Living(flow_ethos::Living_Data {
        context: flow_ethos::Context("The living".into()),
        verbatim: flow_ethos::Verbatim("Make it so.".into()),
    }));
    let brief = from_core(Request::Order("Your brief.".into()));
    let notice = from_core(Request::Notice("Then report.".into()));
    fixture.awake_codex_seat(vec![psyche.clone(), brief.clone(), notice.clone()]);

    let fake = seat_responding(
        &mut fixture,
        vec![
            turn_notice("turn/started", SEAT_THREAD, "turn-first"),
            turn_notice("turn/completed", SEAT_THREAD, "turn-first"),
            seat_rest_notification(SEAT_THREAD),
            turn_notice("turn/started", SEAT_THREAD, "turn-psyche"),
            turn_notice("turn/completed", SEAT_THREAD, "turn-psyche"),
        ],
        40,
    );

    assert_eq!(fixture.typed_count(&psyche), 1);
    assert_eq!(fixture.typed_count(&brief), 1);
    assert_eq!(fixture.typed_count(&notice), 1);
    assert!(
        fake.queued_turn_texts().is_empty(),
        "pane delivery never starts a Codex turn"
    );
    let typed = fixture.typed().unwrap_or_default();
    assert!(
        typed.find("Make it so.") < typed.find("Your brief.")
            && typed.find("Your brief.") < typed.find("Then report."),
        "the whole Codex cohort is placed oldest first: {typed}"
    );
    assert!(typed.contains("{ Psyche core Opus }"));
    assert_eq!(fixture.seat_queue(), vec![]);
}

/// A completion read twice cannot deliver an already-drained cohort again.
#[test]
fn a_duplicated_turn_completed_delivers_nothing_twice() {
    let mut fixture = NexusFixture::new();
    let first = from_core(Request::Order("First.".into()));
    let second = from_core(Request::Order("Second.".into()));
    fixture.awake_codex_seat(vec![first.clone(), second.clone()]);

    let fake = seat_responding(
        &mut fixture,
        vec![
            turn_notice("turn/completed", SEAT_THREAD, "turn-first"),
            turn_notice("turn/completed", SEAT_THREAD, "turn-first"),
            serde_json::json!({
                "method": "thread/status/changed",
                "params": { "threadId": SEAT_THREAD, "status": { "type": "idle" } }
            }),
        ],
        41,
    );

    assert_eq!(fixture.typed_count(&first), 1);
    assert_eq!(fixture.typed_count(&second), 1, "in the same payload");
    assert_eq!(fixture.seat_queue(), vec![]);
    assert!(
        fake.queued_turn_texts().is_empty(),
        "pane delivery never starts a Codex turn"
    );
    let typed = fixture.typed().unwrap_or_default();
    assert!(typed.contains("First."), "{typed}");
    assert!(typed.contains("Second."), "{typed}");
}

/// Soft work queued while the seat is in a turn waits for the turn's
/// completion, the seat's idle event, and is then steered into its pane
/// once, without starting a turn.
#[test]
fn soft_work_queued_while_a_codex_turn_runs_waits_for_its_completion() {
    use crate::waking::SleepsAndWakesSeats;
    let mut fixture = NexusFixture::new();
    fixture.awake_codex_seat(vec![]);

    // The seat is in a turn. A send call is handed over at once (a call
    // names no priority), so the Soft work is the queue's own entry.
    let _first = seat_responding(
        &mut fixture,
        vec![turn_notice("turn/started", SEAT_THREAD, "turn-running")],
        43,
    );
    let queued = TestRequest {
        sent_by: SentBy::Sender(seat_at()),
        request: Request::Order("later".into()),
    };
    fixture.nexus.store.seed_metaflow(Metaflow {
        address: seat_at(),
        state: State::Awake(flow_ethos::FlowId("908786".into())),
        past: flow_ethos::Past(vec![]),
        queue: flow_ethos::Queue(vec![queue_entry(300, queued.clone())]),
    });
    fixture.nexus.wake_due(seat_at());
    assert_eq!(fixture.seat_queue(), vec![queued.clone()], "held");
    assert_eq!(fixture.typed_count(&queued), 0, "nothing typed in the turn");
    assert!(fixture.typed().is_none());

    let second = seat_responding(
        &mut fixture,
        vec![
            turn_notice("turn/completed", SEAT_THREAD, "turn-running"),
            seat_rest_notification(SEAT_THREAD),
        ],
        44,
    );
    assert_eq!(fixture.typed_count(&queued), 1, "typed at the completion");
    assert_eq!(fixture.seat_queue(), vec![]);
    let typed = fixture.typed().unwrap_or_default();
    assert!(typed.contains("later"), "{typed}");
    assert!(second.queued_turn_texts().is_empty());
}

/// A seat its app-server shows in a turn holds its Soft work: neither the
/// turn nor a later wake hands it over. The turn's completion hands the
/// whole queue into its pane, oldest first, without starting a native turn.
#[test]
fn a_working_codex_seat_holds_soft_work_until_its_turn_completes() {
    let mut fixture = NexusFixture::new();
    let psyche = from_core(Request::Living(flow_ethos::Living_Data {
        context: flow_ethos::Context("The living".into()),
        verbatim: flow_ethos::Verbatim("Words.".into()),
    }));
    let brief = from_core(Request::Order("Brief.".into()));
    fixture.awake_codex_seat(vec![psyche.clone(), brief.clone()]);

    let fake = seat_responding(
        &mut fixture,
        vec![turn_notice("turn/started", SEAT_THREAD, "turn-working")],
        45,
    );
    use crate::waking::SleepsAndWakesSeats;
    let at_stop = fixture.nexus.settle_stopped("908786");
    fixture.nexus.wake_due(seat_at());

    assert!(
        matches!(at_stop, crate::waking::AtStop::Kept(_)),
        "the working seat itself stays in its turn: {at_stop:?}"
    );
    assert_eq!(fixture.seat_queue(), vec![psyche.clone(), brief.clone()]);
    assert!(fixture.typed().is_none(), "nothing typed in the turn");
    assert!(fake.queued_turn_texts().is_empty());

    let completed = seat_responding(
        &mut fixture,
        vec![
            turn_notice("turn/completed", SEAT_THREAD, "turn-working"),
            seat_rest_notification(SEAT_THREAD),
        ],
        46,
    );
    assert_eq!(fixture.typed_count(&psyche), 1);
    assert_eq!(fixture.typed_count(&brief), 1);
    assert_eq!(fixture.seat_queue(), vec![]);
    assert!(completed.queued_turn_texts().is_empty());
    let typed = fixture.typed().unwrap_or_default();
    assert!(
        typed.find("Words.") < typed.find("Brief."),
        "oldest first: {typed}"
    );
}

/// A turn completion on another thread is not the seat's: nothing drains.
#[test]
fn a_completion_on_another_thread_drains_nothing() {
    let mut fixture = NexusFixture::new();
    let first = from_core(Request::Order("First.".into()));
    fixture.awake_codex_seat(vec![first.clone()]);
    seat_responding(
        &mut fixture,
        vec![
            turn_notice("turn/started", THREAD_B, "turn-elsewhere"),
            turn_notice("turn/completed", THREAD_B, "turn-elsewhere"),
            serde_json::json!({
                "method": "thread/status/changed",
                "params": { "threadId": THREAD_B, "status": { "type": "idle" } }
            }),
        ],
        47,
    );
    assert_eq!(fixture.typed_count(&first), 0);
    assert_eq!(fixture.seat_queue(), vec![first]);
}

/// An idle Awake Codex seat keeps its pane: an Order is handed to its live
/// thread once.
#[test]
fn a_request_to_an_idle_awake_codex_flow_is_delivered_into_its_pane() {
    use crate::waking::SleepsAndWakesSeats;
    let mut fixture = NexusFixture::new();
    fixture.awake_codex_seat(vec![]);
    let fake = FakeAppServer::install(vec![]);
    fixture.adapter("gpt-sol", &fake);
    fake.accept_queued_turns(SEAT_THREAD, 1..=2);
    use crate::generated::memory::{SeatActivity, SeatStanding};
    use crate::store::current_seat::RecordsCurrentSeats;
    fixture
        .nexus
        .store
        .record_observation("908786", Some(SeatStanding::Alive(SeatActivity::Resting)))
        .unwrap();
    fixture.nexus.wake_due(seat_at());
    assert!(
        fake.queued_turn_texts().is_empty(),
        "nothing to hand while idle"
    );

    let order = from_core(Request::Order("Read the new ruling.".into()));
    fixture.nexus.store.seed_metaflow(Metaflow {
        address: seat_at(),
        state: State::Awake(flow_ethos::FlowId("908786".into())),
        past: flow_ethos::Past(vec![]),
        queue: flow_ethos::Queue(vec![QueueEntry {
            delivery_id: flow_ethos::DeliveryId(102),
            request_id: flow_ethos::RequestId("test".into()),
            sent_by: order.sent_by,
            delivery: flow_ethos::Delivery::Wake,
            message: Message::Soft(order.request),
        }]),
    });
    fixture.nexus.wake_due(seat_at());
    fixture.nexus.wake_due(seat_at());

    assert!(fake.queued_turn_texts().is_empty());
    let typed = fixture.typed().unwrap_or_default();
    assert!(typed.contains("Read the new ruling."), "{typed}");
    assert_eq!(fixture.seat_queue(), vec![]);
    let seat = fixture.nexus.store.metaflow(&seat_at()).unwrap().unwrap();
    assert_eq!(
        seat.state,
        State::Awake(flow_ethos::FlowId("908786".into()))
    );
}

/// The dynamic tool resolves public Results against the same request kind,
/// binding and delivery evidence as the ordinary CLI. Refusals are durable
/// call outcomes and replay cannot turn a refused Order answer into work.
#[test]
fn dynamic_results_refuse_orders_and_only_answer_delivered_questions() {
    for sent_by in [SentBy::Sender(sender_b()), SentBy::Unbound] {
        for request in [
            Request::Order("Act without an answer.".into()),
            Request::Question("Which revision?".into()),
            Request::Task(flow_ethos::AnswerableTask {
                minutes: flow_ethos::Minutes(240),
                string: "Build it.".into(),
            }),
        ] {
            let fixture = NexusFixture::new();
            fixture.codex_seat("a1a1a1", THREAD_A, "w1:p5", "gpt-sol", sender_a());
            fixture.awake_target();
            fixture.codex_seat("b2b2b2", THREAD_B, "w1:p6", "gpt-6-sol", sender_b());
            let signal_flow::PrivateSendResponse::SendAccepted(admitted) = fixture
                .nexus
                .store
                .accept_logical_delivery(
                    &target(),
                    sent_by.clone(),
                    flow_ethos::Delivery::Queue,
                    Message::Soft(request.clone()),
                    None,
                )
                .unwrap()
            else {
                panic!("request admitted")
            };
            fixture
                .nexus
                .store
                .transition_logical_delivery(
                    &admitted.delivery_id,
                    signal_flow::DeliveryState::Delivered(signal_flow::NativeReceipt {
                        harness_kind: signal_flow::HarnessKind::Codex,
                        native_session_id: signal_flow::NativeSessionId("reply-session".into()),
                        native_prompt_id: signal_flow::NativePromptId("reply-prompt".into()),
                    }),
                )
                .unwrap();
            let mut call = tool_call(THREAD_A, "answer-kind", "Reviewed.");
            let mut arguments: serde_json::Value = serde_json::from_str(&call.arguments.0).unwrap();
            arguments["kind"] = serde_json::json!("Result");
            arguments["request"] = serde_json::json!(admitted.request_id.0);
            call.arguments = crate::generated::send_tool::Arguments(arguments.to_string());
            let outcome = fixture.nexus.handle_send_call(call.clone());
            if matches!(request, Request::Question(_)) {
                match &sent_by {
                    SentBy::Unbound => {
                        assert!(matches!(outcome, SendOutcome::Kept(_)), "{outcome:?}")
                    }
                    _ => assert!(
                        matches!(&outcome, SendOutcome::Accepted(value) if value.target.0 == sender_b()),
                        "{outcome:?}"
                    ),
                }
                let mut duplicate = call.clone();
                duplicate.tool_call_key.call_id.0.push_str("-duplicate");
                assert_eq!(
                    fixture.nexus.handle_send_call(duplicate),
                    SendOutcome::Refused(SendRefusal::Unresolved)
                );
            } else {
                // An Order takes no answer and a Task takes a Done: the
                // refusal names the kind the Result named.
                let request_kind = match &request {
                    Request::Order(_) => signal_flow::RequestKind::Order,
                    _ => signal_flow::RequestKind::Task,
                };
                assert_eq!(
                    outcome,
                    SendOutcome::Refused(SendRefusal::WrongAnswer(
                        crate::generated::send_tool::WrongAnswer_Data {
                            request_id: admitted.request_id.clone(),
                            request_kind,
                        }
                    ))
                );
            }
            assert_eq!(
                fixture.nexus.handle_send_call(call),
                outcome,
                "exact replay keeps its result"
            );
        }
    }
}

#[test]
fn dynamic_result_keeps_a_caller_only_answer_with_no_local_seat() {
    use super::queue_operations::delivered;
    use crate::store::caller_only::RecognizesCallerOnly;
    use crate::store::kept_answer::RoutesAnswers;
    use crate::store::logical_delivery::LogicalDeliveryTransition;
    let fixture = NexusFixture::new();
    fixture.codex_seat("a1a1a1", THREAD_A, "w1:p5", "gpt-sol", sender_a());
    fixture.awake_target();
    let nexus = &fixture.nexus;
    let caller = meta_signal_flow::CallerOnlyIdentity {
        flow_id: signal_flow::FlowId("ca11e0".into()),
        address: sender_b(),
    };
    nexus.store.admit_caller_only(&caller).unwrap();
    let signal_flow::PrivateSendResponse::SendAccepted(admitted) = nexus
        .store
        .accept_logical_delivery_for_with_transition(
            &target(),
            SentBy::Sender(caller.address.clone()),
            flow_ethos::Delivery::Queue,
            Message::Soft(Request::Question("Which revision?".into())),
            None,
            LogicalDeliveryTransition {
                purpose: crate::heartbeat::DeliveryPurpose::Ordinary,
                handover_reminder: None,
                deliver_call: None,
                context_warning: None,
                caller_only: Some(caller.clone()),
            },
        )
        .unwrap()
    else {
        panic!("request admitted");
    };
    delivered(&fixture, &target(), &admitted);
    nexus.store.remove_caller_only(&caller.flow_id).unwrap();
    let mut call = tool_call(THREAD_A, "external-answer", "Known.");
    let mut arguments: serde_json::Value = serde_json::from_str(&call.arguments.0).unwrap();
    arguments["kind"] = serde_json::json!("Result");
    arguments["request"] = serde_json::json!(admitted.request_id.0);
    arguments["target"] = serde_json::json!({"aspect": "Mind", "topic": "beta", "model": "Luna"});
    // Use the tool's existing target grammar, but name the external
    // Address, which has no local (or configured) seat.
    call.arguments = crate::generated::send_tool::Arguments(arguments.to_string());
    let result = nexus.handle_send_call(call.clone());
    assert_eq!(
        result,
        SendOutcome::Kept(crate::generated::send_tool::Kept_Data {
            sent_by: SentBy::Sender(sender_a()),
            request_id: admitted.request_id.clone(),
        })
    );
    assert_eq!(nexus.handle_send_call(call), result);
    assert!(
        nexus
            .store
            .kept_answer(&admitted.request_id)
            .unwrap()
            .is_some()
    );
    assert!(nexus.store.metaflow(&caller.address).unwrap().is_none());
}

#[test]
fn dynamic_result_with_an_unknown_request_is_unresolved_and_replayable() {
    let fixture = NexusFixture::new();
    fixture.codex_seat("a1a1a1", THREAD_A, "w1:p5", "gpt-sol", sender_a());
    fixture.awake_target();
    let mut call = tool_call(THREAD_A, "unknown-answer", "Reviewed.");
    let mut arguments: serde_json::Value = serde_json::from_str(&call.arguments.0).unwrap();
    arguments["kind"] = serde_json::json!("Result");
    arguments["request"] = serde_json::json!("zzzz");
    call.arguments = crate::generated::send_tool::Arguments(arguments.to_string());
    for _ in 0..2 {
        assert_eq!(
            fixture.nexus.handle_send_call(call.clone()),
            SendOutcome::Refused(SendRefusal::Unresolved)
        );
    }
    assert!(fixture.stored_at(&target()).queue.0.is_empty());
}
