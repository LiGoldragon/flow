//! Deliver, Vet, Command and Observe.Agent against a fixture Herdr that
//! logs every call. The fixture's answers are Herdr 0.8.2's witnessed
//! shapes; what each test expects is written out by hand.

use super::{
    ControlsHerdrSnapshot, NexusFixture, PromptFixture, Sent, adoption_resolver, existing_binding,
    flow_container, middle_abrupt, prompts, rendered, with_bound_world,
};
use crate::Dispatches;
use crate::fixture_executable::{FixtureExecutable, InstallsScript};
use crate::live::HoldsLiveValue;
use meta_signal_flow::{
    BodyRefusal, CommandGrade, CommandOutcome, CommandRejection, CommandRequest, Content, Delivery,
    DeliveryGrade, DeliveryRejection, DeliveryRequest, HarnessCommandKind, Input as MetaQuery,
    InterruptWitness, Letter, Message, Output as MetaResponse,
};
use signal_flow::{AgentObservation, AgentState, FlowLifecycle, Input, ObserveSelection, Output};
use std::fs;

fn letter(text: &str) -> Letter {
    Letter {
        visible_sender: signal_flow::VisibleSender::Notification,
        content: Content::Text(text.into()),
    }
}

impl NexusFixture {
    fn deliver(&self, delivery_id: &str, message: Message) -> MetaResponse {
        self.deliver_to("908786", delivery_id, message)
    }

    fn deliver_to(&self, flow_id: &str, delivery_id: &str, message: Message) -> MetaResponse {
        self.nexus
            .dispatch_meta(MetaQuery::TypeMessage(DeliveryRequest {
                delivery_id: meta_signal_flow::DeliveryId(delivery_id.into()),
                flow_id: flow_ethos::FlowId(flow_id.into()),
                message,
            }))
    }

    fn blocked_agent(&self) -> serde_json::Value {
        let mut agent = self.current_agent();
        agent["agent_status"] = serde_json::Value::String("blocked".into());
        agent
    }

    /// Rewrites the fixture's composer line: what `agent read` shows.
    fn show_composer(&self, line: &str) {
        let body = fs::read_to_string(&self.snapshot_program).expect("Herdr fixture");
        let body = body.replacen("'❯ ' '› '", &format!("'{line}'"), 1);
        FixtureExecutable {
            path: self.snapshot_program.clone(),
        }
        .install(&body);
    }

    /// Makes the fixture's `agent wait` time out `misses` times before the
    /// agent is seen leaving Working; `None` never shows it leaving.
    fn leave_working_after(&self, misses: Option<usize>) {
        let log = self.directory.path().join("herdr-operations.log");
        let count = self.directory.path().join("agent-waits");
        let leaves = match misses {
            Some(misses) => format!("[ \"$n\" -ge {misses} ]"),
            None => "exit 1".to_owned(),
        };
        let body = fs::read_to_string(&self.snapshot_program).expect("Herdr fixture");
        let body = body
            .replacen("|\"agent wait\") printf", ") printf", 1)
            .replacen(
                "  *) exit 64 ;;",
                &format!(
                    "  \"agent wait\") printf '%s\\n' \"$*\" >> '{}'; n=$(cat '{}' 2>/dev/null || echo 0); echo $((n+1)) > '{}'; {leaves} ;;\n  *) exit 64 ;;",
                    log.display(),
                    count.display(),
                    count.display(),
                ),
                1,
            );
        FixtureExecutable {
            path: self.snapshot_program.clone(),
        }
        .install(&body);
    }

    fn operations(&self) -> String {
        fs::read_to_string(self.directory.path().join("herdr-operations.log")).unwrap_or_default()
    }

    /// The fixture flow Awake as { Psyche flow Opus }, running
    /// claude-opus-5-5, whose refresh threshold is `refresh` tokens.
    fn at_secondary_refreshing_at(&self, refresh: i64) {
        use crate::store::ManagesMetaflowState as _;
        use crate::store::SeedsRole as _;
        use crate::store::metaflow::SeedsMetaflow as _;
        self.nexus.store.seed_role(signal_flow::CallerIdentity {
            flow_id: flow_ethos::FlowId("908786".into()),
            aspect: signal_flow::Aspect::Psyche,
            model_name: flow_ethos::ModelName("claude-opus-5-5".into()),
        });
        self.nexus.store.seed_metaflow(signal_flow::Metaflow {
            address: signal_flow::Address {
                aspect: signal_flow::Aspect::Psyche,
                topic: flow_ethos::Topic("flow".into()),
                model: signal_flow::Model::Opus,
            },
            state: flow_ethos::State::Awake(flow_ethos::FlowId("908786".into())),
            past: flow_ethos::Past(vec![]),
            queue: flow_ethos::Queue(vec![]),
        });
        self.nexus
            .store
            .configure_change(meta_signal_flow::ConfigurationChange::Thresholds(vec![
                meta_signal_flow::ConfigureThreshold {
                    model_name: flow_ethos::ModelName("claude-opus-5-5".into()),
                    refresh_threshold: meta_signal_flow::RefreshThreshold(refresh),
                },
            ]))
            .expect("threshold configured");
    }

    fn command(&self, harness_command: HarnessCommandKind) -> MetaResponse {
        self.nexus.dispatch_meta(MetaQuery::Command(CommandRequest {
            flow_id: flow_ethos::FlowId("908786".into()),
            harness_command_kind: harness_command,
        }))
    }
}

/// A working Codex delivery target whose app-server is a fixture executable.
/// This is the same store, routing and delivery path an ordinary Send uses.
fn working_codex_recipient(
    fixture: &mut NexusFixture,
    client: &std::path::Path,
) -> signal_flow::Address {
    use crate::generated::memory::{SeatActivity, SeatStanding};
    use crate::store::RegistersFlowIdentity as _;
    use crate::store::current_seat::RecordsCurrentSeats as _;
    use crate::store::metaflow::SeedsMetaflow as _;
    use signal_flow::{Address, Aspect, CallerIdentity, Metaflow, Model};

    let address = Address {
        aspect: Aspect::Mind,
        topic: flow_ethos::Topic("workingReceipt".into()),
        model: Model::Sol,
    };
    super::model::configure(fixture, &[(Model::Sol, "gpt-sol")]);
    fixture.nexus.codex_endpoints.edit().stable.client_path = client.to_owned();
    fixture.nexus.codex_endpoints.edit().timeout = std::time::Duration::from_millis(100);
    let node = fixture.node();
    fixture
        .nexus
        .store
        .register_flow_in_role(
            node.clone(),
            CallerIdentity {
                flow_id: node.flow_id.clone(),
                aspect: Aspect::Mind,
                model_name: flow_ethos::ModelName("gpt-sol".into()),
            },
        )
        .expect("working Codex target registered");
    fixture
        .nexus
        .store
        .record_observation(
            &node.flow_id.0,
            Some(SeatStanding::Alive(SeatActivity::Working)),
        )
        .expect("working Codex standing recorded");
    fixture.nexus.store.seed_metaflow(Metaflow {
        address: address.clone(),
        state: flow_ethos::State::Awake(node.flow_id),
        past: flow_ethos::Past(vec![]),
        queue: flow_ethos::Queue(vec![]),
    });
    fixture.accept_pane_operations(
        vec![fixture.current_agent()],
        PromptFixture::Prompted("w1:p3"),
    );
    address
}

fn codex_subscription_frames(
    thread: &str,
    prior_items: Vec<serde_json::Value>,
    notification: Option<(&str, serde_json::Value)>,
    apps_enabled: bool,
) -> String {
    use super::send_tool::frame;
    let mut frames = vec![
        frame(&serde_json::json!({"id": 1, "result": {}})),
        frame(&serde_json::json!({"id": 2, "result": {
            "thread": {"id": thread},
            "initialTurnsPage": {"data": [{
                "id": "turn-working",
                "status": "inProgress",
                "items": prior_items
            }]}
        }})),
        frame(&serde_json::json!({"id": 101, "result": {
            "data": [
                {"name": "apps", "enabled": apps_enabled},
                {"name": "plugins", "enabled": false},
                {"name": "remote_plugin", "enabled": false},
                {"name": "tool_suggest", "enabled": false},
            ],
            "nextCursor": null,
        }})),
    ];
    if let Some((method, item)) = notification {
        frames.push(frame(&serde_json::json!({
            "method": method,
            "params": {
                "threadId": thread,
                "turnId": "turn-working",
                "item": item
            }
        })));
    }
    frames.concat()
}

impl NexusFixture {
    fn audited_catalog_server(
        &self,
        model: signal_flow::Model,
        native_model: &str,
        runs: u64,
    ) -> super::send_tool::FakeAppServer {
        use super::send_tool::{FakeAppServer, RunsFakeAppServer as _};
        let fake = FakeAppServer::install(vec![]);
        let frames = codex_subscription_frames(&self.node().session_id.0, vec![], None, false);
        for run in 1..=runs {
            fs::write(fake.directory.path().join(format!("frames-{run}")), &frames).unwrap();
        }
        super::model::configure(self, &[(model, native_model)]);
        let mut endpoints = (*self.nexus.codex_endpoints.current()).clone();
        endpoints.stable.client_path = fake.executable.clone();
        endpoints.stable.model_names.insert(native_model.to_owned());
        endpoints.timeout = std::time::Duration::from_millis(250);
        self.nexus.codex_endpoints.replace(endpoints);
        fake
    }

    /// Tests that need pane input bind an actual address and provide a
    /// successful policy audit. Bare registered Codex IDs cannot be typed.
    fn register_audited_codex(
        &self,
        lifecycle: FlowLifecycle,
        runs: u64,
    ) -> super::send_tool::FakeAppServer {
        use signal_flow::{Address, Aspect, Model};
        self.register_with(lifecycle);
        self.seed_audited_codex_address(Address {
            aspect: Aspect::Mind,
            topic: flow_ethos::Topic("deliveryFixture".into()),
            model: Model::Sol,
        });
        self.audited_catalog_server(Model::Sol, "gpt-sol", runs)
    }

    fn seed_audited_codex_address(&self, address: signal_flow::Address) {
        use crate::store::SeedsRole as _;
        use crate::store::metaflow::SeedsMetaflow as _;
        use signal_flow::CallerIdentity;
        let node = self.node();
        self.nexus.store.seed_role(CallerIdentity {
            flow_id: node.flow_id.clone(),
            aspect: address.aspect.clone(),
            model_name: flow_ethos::ModelName("gpt-sol".into()),
        });
        self.nexus.store.seed_metaflow(signal_flow::Metaflow {
            address,
            state: flow_ethos::State::Awake(node.flow_id),
            past: flow_ethos::Past(vec![]),
            queue: flow_ethos::Queue(vec![]),
        });
    }
}

fn user_item(id: &str, text: &str) -> serde_json::Value {
    serde_json::json!({
        "type": "userMessage",
        "id": id,
        "content": [{"type": "text", "text": text}]
    })
}

#[derive(Clone, Copy)]
enum NativeReceiptFixture {
    Fresh,
    Stale,
}

/// Sends one ordinary MiddleAbrupt request through admission, the queue and
/// the pane writer. The fake app-server subscribes to the bound thread
/// before the single Herdr placement.
fn ordinary_send_to_working_codex(
    after: NativeReceiptFixture,
) -> (
    signal_flow::VisibleDeliveryState,
    String,
    Vec<serde_json::Value>,
) {
    use super::send_tool::{FakeAppServer, ReadsClientFrames as _, RunsFakeAppServer as _};
    use crate::delivery::body::{RendersPaneText as _, ShowsPaneText as _};
    use crate::message_projection::ProjectsQueueEntry as _;
    use crate::sending::SendsRequests as _;
    use crate::store::metaflow::SleepsMetaflows as _;
    use crate::waking::{HoldsWakingMetaflows as _, SleepsAndWakesSeats as _};
    use signal_flow::{Input, Message as SignalMessage, Output, Request, SendRequest};

    let fake = FakeAppServer::install(vec![]);
    let mut fixture = NexusFixture::new();
    let address = working_codex_recipient(&mut fixture, &fake.executable);
    let thread = fixture.node().session_id.0;
    let lease = fixture
        .nexus
        .waking
        .hold(&address)
        .expect("test holds delivery until its native replies are staged");
    let answer = fixture.nexus.send_request(
        SendRequest {
            address: address.clone(),
            sendable_message: super::sendable_message(SignalMessage::MiddleAbrupt(Request::Order(
                "receipt-backed working delivery".into(),
            ))),
        },
        None,
    );
    let Output::SendAccepted(accepted) = answer.response else {
        panic!("ordinary Send admitted: {:?}", answer.response)
    };
    let metaflow = fixture
        .nexus
        .store
        .metaflow(&address)
        .unwrap()
        .expect("recipient metaflow");
    let cohort = metaflow.queue.0;
    assert_eq!(cohort.len(), 1);
    let visible_sender = cohort[0].visible_input(&address).visible_sender;
    let text = meta_signal_flow::Message::MiddleAbrupt(meta_signal_flow::Letter {
        visible_sender,
        content: Content::Waking(
            cohort
                .iter()
                .map(|entry| entry.visible_input(&address))
                .collect(),
        ),
    })
    .pane_text()
    .as_str()
    .to_owned();
    let notification = match after {
        NativeReceiptFixture::Fresh => Some(("item/started", user_item("item-fresh", &text))),
        // A completion after the subscription cut can belong to the exact
        // same-text item already present at the cut. It is not fresh.
        NativeReceiptFixture::Stale => Some(("item/completed", user_item("item-old", &text))),
    };
    fs::write(
        fake.directory.path().join("frames-1"),
        codex_subscription_frames(
            &thread,
            vec![user_item("item-old", &text)],
            notification,
            false,
        ),
    )
    .unwrap();
    drop(lease);
    fixture.nexus.wake_due(address.clone());

    let Output::SendsObserved(observed) = fixture.nexus.dispatch(Input::ObserveSends(None)) else {
        panic!("ordinary send outcome is observable")
    };
    let state = observed
        .visible_delivery_snapshot_vector
        .iter()
        .find(|snapshot| snapshot.request_id == accepted.request_id)
        .expect("admitted request has a durable outcome")
        .visible_delivery_state
        .clone();
    let operations = fixture.operations();
    let native = (1..=fake.runs())
        .flat_map(|run| {
            fake.directory
                .path()
                .join(format!("record-{run}"))
                .client_messages()
        })
        .collect();
    (state, operations, native)
}

#[test]
fn a_working_codex_send_is_delivered_from_its_fresh_native_item_without_retransmission() {
    let (state, operations, native) = ordinary_send_to_working_codex(NativeReceiptFixture::Fresh);
    assert_eq!(state, signal_flow::VisibleDeliveryState::Delivered);
    assert_eq!(
        operations
            .lines()
            .filter(|line| line.contains(" agent prompt "))
            .count(),
        1,
        "one pane placement: {operations}"
    );
    assert!(
        native
            .iter()
            .all(|request| request["method"] != "turn/start"),
        "receipt reads never submit or retry: {native:?}"
    );
    assert_eq!(
        native
            .iter()
            .filter(|request| request["method"] == "thread/resume")
            .count(),
        1,
        "one subscription before placement"
    );
    assert!(
        native.iter().all(|request| {
            request["method"] != "thread/read" && request["method"] != "thread/turns/list"
        }),
        "receipt waits on the native event without polling: {native:?}"
    );
}

#[test]
fn a_stale_working_codex_item_remains_uncertain_without_retransmission() {
    let (state, operations, native) = ordinary_send_to_working_codex(NativeReceiptFixture::Stale);
    assert_eq!(state, signal_flow::VisibleDeliveryState::Uncertain);
    assert_eq!(
        operations
            .lines()
            .filter(|line| line.contains(" agent prompt "))
            .count(),
        1,
        "one pane placement: {operations}"
    );
    assert!(
        native
            .iter()
            .all(|request| request["method"] != "turn/start"),
        "an absent receipt never causes retransmission: {native:?}"
    );
}

#[test]
fn an_unavailable_working_codex_policy_refuses_without_falling_back_to_transport() {
    use super::send_tool::{FakeAppServer, RunsFakeAppServer as _};
    let fake = FakeAppServer::install(vec![]);
    let mut fixture = NexusFixture::new();
    working_codex_recipient(&mut fixture, &fake.executable);

    assert_eq!(
        fixture.deliver(
            "unavailable-native-policy",
            middle_abrupt("policy unavailable")
        ),
        MetaResponse::DeliveryRejected(DeliveryRejection::NotDelivered)
    );
    let operations = fixture.operations();
    assert!(
        !operations.contains("agent prompt") && !operations.contains("send-keys"),
        "no input without a policy audit: {operations}"
    );
}

#[test]
fn an_unbound_codex_flow_cannot_receive_a_direct_pane_write() {
    let fixture = NexusFixture::new();
    fixture.accept_pane_operations(
        vec![fixture.settled_agent()],
        PromptFixture::Prompted("w1:p3"),
    );
    fixture.register_with(FlowLifecycle::Active);

    assert_eq!(
        fixture.deliver("unbound", middle_abrupt("no audited address")),
        MetaResponse::DeliveryRejected(DeliveryRejection::RouteUnavailable)
    );
    let operations = fixture.operations();
    assert!(!operations.contains("agent prompt") && !operations.contains("send-keys"));
}

#[test]
fn every_routed_codex_priority_refuses_stale_loaded_catalog_before_pane_input() {
    use super::send_tool::{FakeAppServer, RunsFakeAppServer as _};
    use crate::generated::memory::SeatActivity;
    use crate::sending::SendsRequests as _;
    use crate::store::metaflow::SleepsMetaflows as _;
    use crate::waking::{HoldsWakingMetaflows as _, SleepsAndWakesSeats as _};
    use signal_flow::{Message as SignalMessage, Request, SendRequest, VisibleDeliveryState};

    for (message, rest) in [
        (
            SignalMessage::HardAbrupt(Request::Order("hard stale grant".into())),
            false,
        ),
        (
            SignalMessage::MiddleAbrupt(Request::Order("middle stale grant".into())),
            false,
        ),
        (
            SignalMessage::Soft(Request::Order("soft stale grant".into())),
            true,
        ),
    ] {
        let fake = FakeAppServer::install(vec![]);
        let mut fixture = NexusFixture::new();
        let address = working_codex_recipient(&mut fixture, &fake.executable);
        let node = fixture.node();
        if rest {
            fixture.native_activity(&node.flow_id.0, SeatActivity::Resting);
            fixture.accept_pane_operations(
                vec![fixture.settled_agent()],
                PromptFixture::Prompted("w1:p3"),
            );
        }
        fs::write(
            fake.directory.path().join("frames-1"),
            codex_subscription_frames(&node.session_id.0, vec![], None, true),
        )
        .unwrap();
        let lease = fixture.nexus.waking.hold(&address).unwrap();
        let sent = fixture.nexus.send_request(
            SendRequest {
                address: address.clone(),
                sendable_message: super::sendable_message(message.clone()),
            },
            None,
        );
        let Output::SendAccepted(accepted) = sent.response else {
            panic!("ordinary Send was not accepted: {:?}", sent.response);
        };
        drop(lease);
        fixture.nexus.wake_due(address.clone());

        let attempts = fake.written_on(1, |frame| frame["method"] == "experimentalFeature/list");
        assert!(
            attempts
                .iter()
                .any(|frame| frame["method"] == "experimentalFeature/list"
                    && frame["params"]["threadId"].as_str() == Some(&node.session_id.0)),
            "{message:?} did not audit the exact thread: {attempts:?}"
        );
        assert!(attempts.iter().all(|frame| frame["method"] != "turn/start"));
        let operations = fixture.operations();
        assert!(
            !operations.contains("agent prompt") && !operations.contains("send-keys"),
            "{message:?} reached Herdr despite a stale loaded catalog: {operations}"
        );
        let Output::SendsObserved(observed) = fixture.nexus.dispatch(Input::ObserveSends(None))
        else {
            panic!("ordinary send outcome is observable");
        };
        let recorded = observed
            .visible_delivery_snapshot_vector
            .iter()
            .find(|entry| entry.request_id == accepted.request_id)
            .expect("accepted request remains observable");
        assert_eq!(
            recorded.visible_delivery_state,
            VisibleDeliveryState::Queued
        );
        let queue = fixture
            .nexus
            .store
            .metaflow(&address)
            .unwrap()
            .unwrap()
            .queue;
        assert_eq!(queue.0.len(), 1);
        assert_eq!(queue.0[0].request_id, accepted.request_id);
        assert_eq!(queue.0[0].message, message);
    }
}

/// A Soft Send waits for an idle recipient. To a seat in its turn nothing
/// is typed and the request stays queued, accepted; a seat whose turn has
/// ended has had its idle event, and the same Send is typed at once, without
/// an interrupt.
#[test]
fn soft_waits_for_an_idle_recipient() {
    use super::waking::{send_soft, soft_recipient, stored};
    let fixture = NexusFixture::new();
    let (_caller, peer) = soft_recipient(&fixture, false);
    let response = send_soft(&fixture, &peer, "when you rest");
    assert!(matches!(response, Output::SendAccepted(_)), "{response:?}");
    assert!(prompts(&fixture.directory.path().join("herdr-operations.log")).is_empty());
    assert_eq!(fixture.typed(), None);
    assert_eq!(
        stored(&fixture, signal_flow::Model::Sol).queue.0.len(),
        1,
        "held for the idle event"
    );
    assert_eq!(
        stored(&fixture, signal_flow::Model::Sol).queue.0[0].message,
        signal_flow::Message::Soft(signal_flow::Request::Order("when you rest".into()))
    );

    let fixture = NexusFixture::new();
    let (_caller, peer) = soft_recipient(&fixture, true);
    send_soft(&fixture, &peer, "when you rest");
    let typed = fixture.typed().expect("typed into the resting seat");
    assert!(typed.contains("when you rest"), "{typed}");
    assert!(
        !fixture.operations().contains("send-keys"),
        "no interrupt: {}",
        fixture.operations()
    );
    assert!(stored(&fixture, signal_flow::Model::Sol).queue.0.is_empty());
}

/// Both native harnesses use one pane delivery path at every priority and
/// seat state. Hard alone interrupts a Working recipient; every other case
/// places the prompt without an interrupt.
#[test]
fn both_harnesses_deliver_every_priority_and_only_hard_interrupts_working() {
    for harness_kind in [
        signal_flow::HarnessKind::Claude,
        signal_flow::HarnessKind::Codex,
    ] {
        for working in [false, true] {
            for (priority, message) in [
                ("hard", Message::HardAbrupt(letter("hard"))),
                ("middle", Message::MiddleAbrupt(letter("middle"))),
                ("soft", Message::Soft(letter("soft"))),
            ] {
                let fixture = NexusFixture::new();
                let (flow_id, mut agent, _audit) =
                    if harness_kind == signal_flow::HarnessKind::Claude {
                        super::waking::claude_seat(&fixture, 40_000);
                        (
                            super::waking::CLAUDE_SEAT,
                            super::waking::claude_agent(&fixture),
                            None,
                        )
                    } else {
                        let agent = fixture.current_agent();
                        fixture.accept_pane_operations(
                            vec![agent.clone()],
                            PromptFixture::Prompted("w1:p3"),
                        );
                        let audit = fixture.register_audited_codex(FlowLifecycle::Active, 1);
                        ("908786", agent, Some(audit))
                    };
                agent["agent_status"] =
                    serde_json::Value::String(if working { "working" } else { "idle" }.into());
                let harness_name = match harness_kind {
                    signal_flow::HarnessKind::Claude => "claude",
                    signal_flow::HarnessKind::Codex => "codex",
                };
                fixture.accept_pane_operations(vec![agent], PromptFixture::Prompted("w1:p3"));
                use crate::generated::memory::SeatActivity::{Resting, Working};
                fixture.native_activity(flow_id, if working { Working } else { Resting });

                let response = fixture.deliver_to(
                    flow_id,
                    &format!("{harness_name}-{working}-{priority}"),
                    message,
                );
                let MetaResponse::MessageTyped(delivery) = response else {
                    panic!("{harness_name} {working} {priority}: {response:?}")
                };
                let expected = if working && priority == "hard" {
                    InterruptWitness::Observed
                } else {
                    InterruptWitness::NotRequested
                };
                assert_eq!(
                    delivery.interrupt_witness, expected,
                    "{harness_name} {working} {priority}"
                );
                assert!(
                    fixture
                        .typed()
                        .is_some_and(|typed| typed.contains(priority)),
                    "{harness_name} {working} {priority}"
                );
            }
        }
    }
}

#[test]
fn a_blocked_recipient_is_refused_at_every_tier() {
    for message in [
        Message::HardAbrupt(letter("stop")),
        Message::MiddleAbrupt(letter("note")),
        Message::Soft(letter("later")),
    ] {
        let fixture = NexusFixture::new();
        let log = fixture.accept_pane_operations(
            vec![fixture.blocked_agent()],
            PromptFixture::Prompted("w1:p3"),
        );
        fixture.register_with(FlowLifecycle::Active);
        assert_eq!(
            fixture.deliver("blocked", message),
            MetaResponse::DeliveryRejected(DeliveryRejection::RecipientBlocked)
        );
        assert!(fixture.operations().is_empty(), "no key and no text");
        assert!(prompts(&log).is_empty());
    }
}

#[test]
fn a_draft_in_the_composer_is_never_appended_to() {
    let fixture = NexusFixture::new();
    fixture.accept_pane_operations(
        vec![fixture.settled_agent()],
        PromptFixture::Prompted("w1:p3"),
    );
    fixture.show_composer("\u{1b}[1m›\u{1b}[0m half a thought");
    fixture.register_with(FlowLifecycle::Active);
    assert_eq!(
        fixture.send("a note"),
        Sent::Refused(DeliveryRejection::ComposerOccupied)
    );
    assert_eq!(fixture.typed(), None);
}

/// A draft in a working recipient's composer refuses a HardAbrupt before
/// any key: an interrupt would only cancel the turn the recipient is in
/// (Psyche core Secondary cdbe86, 2026-10-23: each queued HardAbrupt
/// cancelled the living's newest prompt and was refused all the same).
#[test]
fn hard_abrupt_refuses_an_occupied_composer_before_any_key() {
    let fixture = NexusFixture::new();
    fixture.accept_pane_operations(
        vec![fixture.current_agent()],
        PromptFixture::Prompted("w1:p3"),
    );
    fixture.show_composer("\u{1b}[1m›\u{1b}[0m half a thought");
    fixture.register_with(FlowLifecycle::Active);
    assert_eq!(
        fixture.deliver("hard-draft", Message::HardAbrupt(letter("stop now"))),
        MetaResponse::DeliveryRejected(DeliveryRejection::ComposerOccupied)
    );
    let operations = fixture.operations();
    assert!(
        !operations.contains("send-keys"),
        "no interrupt: {operations}"
    );
    assert!(
        !operations.contains("agent prompt"),
        "draft preserved: {operations}"
    );
}

#[test]
fn hard_abrupt_interrupts_a_working_recipient_before_typing() {
    let fixture = NexusFixture::new();
    fixture.accept_pane_operations(
        vec![fixture.current_agent()],
        PromptFixture::Prompted("w1:p3"),
    );
    let _audit = fixture.register_audited_codex(FlowLifecycle::Active, 1);
    assert_eq!(
        fixture.deliver("hard-1", Message::HardAbrupt(letter("stop the build"))),
        MetaResponse::MessageTyped(meta_signal_flow::VisibleDelivery {
            interrupt_witness: InterruptWitness::Observed,
            delivery_grade: DeliveryGrade::Transported,
        })
    );
    let operations: Vec<String> = fixture.operations().lines().map(str::to_owned).collect();
    // Codex's profile: one Escape, then the text, which `agent prompt`
    // submits itself.
    assert_eq!(
        operations,
        vec![
            "--session messaging-build pane send-keys w1:p3 esc".to_owned(),
            "--session messaging-build agent wait w1:p3 --until idle --until done --until blocked --timeout 3000".to_owned(),
            "--session messaging-build agent prompt w1:p3 HardAbrupt.{ Notification Text.«stop the build» }".to_owned(),
        ]
    );
}

/// e167d8 sandbox: Claude Code ignored `esc esc` pressed as its turn began
/// (Haiku 4.5, 2.1.280), stayed Working, and the letter queued behind a
/// 90 s command. Pressed again while it still works, it stops.
#[test]
fn hard_abrupt_presses_the_interrupt_again_while_the_recipient_still_works() {
    let fixture = NexusFixture::new();
    fixture.accept_pane_operations(
        vec![fixture.current_agent()],
        PromptFixture::Prompted("w1:p3"),
    );
    fixture.leave_working_after(Some(1));
    let _audit = fixture.register_audited_codex(FlowLifecycle::Active, 1);
    let MetaResponse::MessageTyped(delivery) =
        fixture.deliver("hard-again", Message::HardAbrupt(letter("stop now")))
    else {
        panic!("the letter is typed after the interrupt")
    };
    assert_eq!(delivery.interrupt_witness, InterruptWitness::Observed);
    let wait = "--session messaging-build agent wait w1:p3 --until idle --until done --until blocked --timeout 3000";
    let press = "--session messaging-build pane send-keys w1:p3 esc";
    assert_eq!(
        fixture.operations().lines().collect::<Vec<_>>(),
        vec![
            press,
            wait,
            press,
            wait,
            "--session messaging-build agent prompt w1:p3 HardAbrupt.{ Notification Text.«stop now» }",
        ]
    );
}

#[test]
fn an_interrupt_that_never_shows_is_pressed_a_bounded_number_of_times() {
    let fixture = NexusFixture::new();
    fixture.accept_pane_operations(
        vec![fixture.current_agent()],
        PromptFixture::Prompted("w1:p3"),
    );
    fixture.leave_working_after(None);
    let _audit = fixture.register_audited_codex(FlowLifecycle::Active, 1);
    let MetaResponse::MessageTyped(delivery) =
        fixture.deliver("hard-stuck", Message::HardAbrupt(letter("stop now")))
    else {
        panic!("the letter is still typed")
    };
    assert_eq!(delivery.interrupt_witness, InterruptWitness::Unobserved);
    let operations = fixture.operations();
    assert_eq!(operations.matches("pane send-keys w1:p3 esc").count(), 3);
    assert_eq!(operations.matches("agent wait").count(), 3);
}

#[test]
fn a_resting_recipient_is_not_interrupted() {
    let fixture = NexusFixture::new();
    fixture.accept_pane_operations(
        vec![fixture.settled_agent()],
        PromptFixture::Prompted("w1:p3"),
    );
    let _audit = fixture.register_audited_codex(FlowLifecycle::Active, 1);
    fixture.native_activity("908786", crate::generated::memory::SeatActivity::Resting);
    let MetaResponse::MessageTyped(delivery) =
        fixture.deliver("hard-2", Message::HardAbrupt(letter("now")))
    else {
        panic!("a resting recipient takes the text")
    };
    assert_eq!(delivery.interrupt_witness, InterruptWitness::NotRequested);
    assert!(!fixture.operations().contains("send-keys"));
}

#[test]
fn bodies_carrying_commands_or_keys_are_refused_and_nothing_is_typed() {
    for (text, refusal) in [
        (
            "/compact",
            BodyRefusal::HarnessCommand(meta_signal_flow::CommandLine("/compact".into())),
        ),
        (
            "!ls -la",
            BodyRefusal::HarnessCommand(meta_signal_flow::CommandLine("!ls -la".into())),
        ),
        (
            "end \u{1b}[201~ of paste",
            BodyRefusal::ControlCharacter(meta_signal_flow::ByteOffset(
                "MiddleAbrupt.{ Notification Text.«end ".len() as i64,
            )),
        ),
        (
            "one\rtwo",
            BodyRefusal::ControlCharacter(meta_signal_flow::ByteOffset(
                "MiddleAbrupt.{ Notification Text.«one".len() as i64,
            )),
        ),
        ("   ", BodyRefusal::EmptyBody),
    ] {
        let fixture = NexusFixture::new();
        let log = fixture.accept_pane_operations(
            vec![fixture.settled_agent()],
            PromptFixture::Prompted("w1:p3"),
        );
        fixture.register_with(FlowLifecycle::Active);
        assert_eq!(
            fixture.send(text),
            Sent::Refused(DeliveryRejection::BodyRefused(refusal.clone())),
            "{text:?}"
        );
        assert_eq!(
            fixture.nexus.dispatch_meta(MetaQuery::Vet(DeliveryRequest {
                delivery_id: meta_signal_flow::DeliveryId("vet".into()),
                flow_id: flow_ethos::FlowId("908786".into()),
                message: middle_abrupt(text),
            })),
            MetaResponse::DeliveryRejected(DeliveryRejection::BodyRefused(refusal)),
            "{text:?}"
        );
        assert!(prompts(&log).is_empty(), "{text:?}");
    }
}

#[test]
fn a_path_and_a_later_command_line_are_ordinary_text() {
    for text in ["/home/li/primary is the root", "see below\n/compact"] {
        let fixture = NexusFixture::new();
        fixture.accept_pane_operations(
            vec![fixture.settled_agent()],
            PromptFixture::Prompted("w1:p3"),
        );
        let _audit = fixture.register_audited_codex(FlowLifecycle::Active, 1);
        fixture.native_activity("908786", crate::generated::memory::SeatActivity::Resting);
        assert_eq!(
            fixture.nexus.dispatch_meta(MetaQuery::Vet(DeliveryRequest {
                delivery_id: meta_signal_flow::DeliveryId("vet".into()),
                flow_id: flow_ethos::FlowId("908786".into()),
                message: middle_abrupt(text),
            })),
            MetaResponse::Vetted
        );
        assert_eq!(
            fixture.send(text),
            Sent::Graded(DeliveryGrade::Presented),
            "{text:?}"
        );
        assert_eq!(fixture.typed(), Some(rendered(text)));
    }
}

#[test]
fn a_repeated_delivery_answers_its_outcome_and_types_nothing_more() {
    let fixture = NexusFixture::new();
    let log = fixture.accept_pane_operations(
        vec![fixture.settled_agent()],
        PromptFixture::Prompted("w1:p3"),
    );
    let _audit = fixture.register_audited_codex(FlowLifecycle::Active, 1);
    let first = fixture.deliver("once", middle_abrupt("only once"));
    let second = fixture.deliver("once", middle_abrupt("only once"));
    assert!(matches!(first, MetaResponse::MessageTyped(_)));
    assert_eq!(first, second);
    assert_eq!(prompts(&log).len(), 1);
}

#[test]
fn a_recorded_delivery_answers_while_refresh_custody_is_held_without_input() {
    use crate::waking::HoldsWakingMetaflows;
    use signal_flow::{Address, Aspect, Model};
    let fixture = NexusFixture::new();
    let log = fixture.accept_pane_operations(
        vec![fixture.settled_agent()],
        PromptFixture::Prompted("w1:p3"),
    );
    fixture.register_with(FlowLifecycle::Active);
    fixture.at_secondary_refreshing_at(200_000);
    let _audit = fixture.audited_catalog_server(signal_flow::Model::Opus, "claude-opus-5-5", 1);
    let first = fixture.deliver("refresh-receipt", middle_abrupt("only once"));
    assert!(matches!(first, MetaResponse::MessageTyped(_)));
    let address = Address {
        aspect: Aspect::Psyche,
        topic: flow_ethos::Topic("flow".into()),
        model: Model::Opus,
    };
    let lease = fixture
        .nexus
        .waking
        .hold(&address)
        .expect("refresh owns the address");
    let second = fixture.deliver("refresh-receipt", middle_abrupt("only once"));
    assert_eq!(first, second);
    drop(lease);
    assert_eq!(prompts(&log).len(), 1);
}

#[test]
fn a_delivery_a_crash_left_under_its_lease_settles_uncertain_and_is_never_retried() {
    use crate::store::delivery::{LeaseStep, PaneLease, RecordsDeliveries};
    use crate::store::{FlowStore, OpensFlowStore};
    let directory = tempfile::tempdir().expect("store directory");
    let path = directory.path().join("flow.sema");
    {
        let store = FlowStore::open(&path).expect("store");
        store
            .record_lease_step(PaneLease {
                delivery_id: meta_signal_flow::DeliveryId("crashed".into()),
                flow_id: flow_ethos::FlowId("908786".into()),
                herdr_pane_id: signal_flow::HerdrPaneId("w1:p3".into()),
                lease_step: LeaseStep::Placed,
            })
            .expect("lease row");
    }
    let store = FlowStore::open(&path).expect("reopened store");
    assert_eq!(
        store.delivery("crashed").expect("delivery read"),
        Some(Delivery {
            delivery_id: meta_signal_flow::DeliveryId("crashed".into()),
            flow_id: flow_ethos::FlowId("908786".into()),
            interrupt_witness: InterruptWitness::Unobserved,
            delivery_grade: DeliveryGrade::Uncertain,
        })
    );
    assert!(
        store
            .settle_interrupted_deliveries()
            .expect("no rows left")
            .is_empty()
    );
}

#[test]
fn two_deliveries_to_one_pane_never_interleave() {
    let fixture: &'static NexusFixture = Box::leak(Box::new(NexusFixture::new()));
    // Exercise the pane lease itself, without an Address's own wake
    // custody; use Claude since an unbound Codex seat cannot be written.
    super::waking::claude_seat(fixture, 40_000);
    fixture.accept_pane_operations(
        vec![super::waking::claude_agent(fixture)],
        PromptFixture::Prompted("w1:p3"),
    );
    // Each prompt writes begin, pauses, writes end.
    let journal = fixture.directory.path().join("journal");
    let body = fs::read_to_string(&fixture.snapshot_program).expect("Herdr fixture");
    let body = body.replacen(
        "\"agent prompt\") ",
        &format!(
            "\"agent prompt\") printf 'begin %s\\n' \"$6\" >> '{0}'; sleep 0.2; printf 'end %s\\n' \"$6\" >> '{0}'; ",
            journal.display()
        ),
        1,
    );
    FixtureExecutable {
        path: fixture.snapshot_program.clone(),
    }
    .install(&body);
    let writers: Vec<_> = ["first", "second", "third"]
        .into_iter()
        .map(|text| std::thread::spawn(move || fixture.send_to(super::waking::CLAUDE_SEAT, text)))
        .collect();
    for writer in writers {
        assert!(matches!(writer.join().unwrap(), Sent::Graded(_)));
    }
    let lines: Vec<String> = fs::read_to_string(journal)
        .unwrap()
        .lines()
        .map(str::to_owned)
        .collect();
    assert_eq!(lines.len(), 6);
    for pair in lines.chunks(2) {
        assert!(pair[0].starts_with("begin "), "{lines:?}");
        assert_eq!(pair[1], pair[0].replacen("begin", "end", 1), "{lines:?}");
    }
}

#[test]
fn a_pending_flow_seen_reacting_to_a_delivery_is_active() {
    let fixture = NexusFixture::new();
    fixture.accept_pane_operations(
        vec![fixture.settled_agent()],
        PromptFixture::Prompted("w1:p3"),
    );
    let _audit = fixture.register_audited_codex(FlowLifecycle::Pending, 1);
    fixture.native_activity("908786", crate::generated::memory::SeatActivity::Resting);
    assert_eq!(
        fixture.send("hello"),
        Sent::Graded(DeliveryGrade::Presented)
    );
    assert_eq!(fixture.stored_lifecycle(), FlowLifecycle::Active);
}

#[test]
fn commands_interrupt_a_working_agent_and_compact_through_the_writer() {
    let fixture = NexusFixture::new();
    let log = fixture.accept_pane_operations(
        vec![fixture.current_agent()],
        PromptFixture::Prompted("w1:p3"),
    );
    fixture.register_with(FlowLifecycle::Active);
    fixture.at_secondary_refreshing_at(200_000);
    {
        use crate::store::context::RecordsContextSize as _;
        fixture
            .nexus
            .store
            .record_context_size("908786", 230_000)
            .expect("context size recorded");
    }
    assert_eq!(
        fixture
            .nexus
            .dispatch_meta(MetaQuery::Command(CommandRequest {
                flow_id: flow_ethos::FlowId("908786".into()),
                harness_command_kind: HarnessCommandKind::Interrupt,
            })),
        MetaResponse::Commanded(CommandOutcome {
            flow_id: flow_ethos::FlowId("908786".into()),
            harness_command_kind: HarnessCommandKind::Interrupt,
            command_grade: CommandGrade::Observed,
        })
    );
    assert_eq!(
        fixture
            .nexus
            .dispatch_meta(MetaQuery::Command(CommandRequest {
                flow_id: flow_ethos::FlowId("908786".into()),
                harness_command_kind: HarnessCommandKind::Compact,
            })),
        MetaResponse::Commanded(CommandOutcome {
            flow_id: flow_ethos::FlowId("908786".into()),
            harness_command_kind: HarnessCommandKind::Compact,
            command_grade: CommandGrade::Transported,
        })
    );
    assert_eq!(
        prompts(&log),
        vec!["--session messaging-build agent prompt w1:p3 /compact".to_owned()]
    );

    let resting = NexusFixture::new();
    resting.accept_pane_operations(
        vec![resting.settled_agent()],
        PromptFixture::Prompted("w1:p3"),
    );
    resting.register_with(FlowLifecycle::Active);
    resting.native_activity("908786", crate::generated::memory::SeatActivity::Resting);
    assert_eq!(
        resting
            .nexus
            .dispatch_meta(MetaQuery::Command(CommandRequest {
                flow_id: flow_ethos::FlowId("908786".into()),
                harness_command_kind: HarnessCommandKind::Interrupt,
            })),
        MetaResponse::CommandRejected(CommandRejection::NotDelivered),
        "nothing to interrupt, and no Escape into a resting agent"
    );
    assert!(!resting.operations().contains("send-keys"));
}

/// Compaction is an emergency measure: a Compact is refused, before any
/// key reaches the pane, until the flow's last measured context reaches the
/// refresh threshold of its model; at the threshold it is placed.
#[test]
fn compact_is_refused_below_the_refresh_threshold_and_placed_at_it() {
    use crate::store::context::RecordsContextSize as _;
    use meta_signal_flow::{CompactionRefusal, ContextBelowThreshold};
    let fixture = NexusFixture::new();
    let log = fixture.accept_pane_operations(
        vec![fixture.settled_agent()],
        PromptFixture::Prompted("w1:p3"),
    );
    fixture.register_with(FlowLifecycle::Active);
    fixture.native_activity("908786", crate::generated::memory::SeatActivity::Resting);
    let refused =
        |refusal| MetaResponse::CommandRejected(CommandRejection::CompactionRefused(refusal));

    // Flow knows no model for the flow.
    assert_eq!(
        fixture.command(HarnessCommandKind::Compact),
        refused(CompactionRefusal::NoThreshold)
    );
    fixture.at_secondary_refreshing_at(200_000);
    assert_eq!(
        fixture.command(HarnessCommandKind::Compact),
        refused(CompactionRefusal::Unmeasured),
        "no Stop has recorded the flow's context"
    );
    fixture
        .nexus
        .store
        .record_context_size("908786", 199_999)
        .expect("context size recorded");
    assert_eq!(
        fixture.command(HarnessCommandKind::Compact),
        refused(CompactionRefusal::BelowThreshold(ContextBelowThreshold {
            context_tokens: meta_signal_flow::ContextTokens(199_999),
            refresh_tokens: meta_signal_flow::RefreshTokens(200_000),
        }))
    );
    assert!(prompts(&log).is_empty(), "nothing reached the pane");
    assert!(!fixture.operations().contains("send-keys"));

    fixture
        .nexus
        .store
        .record_context_size("908786", 200_000)
        .expect("context size recorded");
    assert_eq!(
        fixture.command(HarnessCommandKind::Compact),
        MetaResponse::Commanded(CommandOutcome {
            flow_id: flow_ethos::FlowId("908786".into()),
            harness_command_kind: HarnessCommandKind::Compact,
            command_grade: CommandGrade::Observed,
        })
    );
    assert_eq!(
        prompts(&log),
        vec![
            "--session messaging-build agent prompt w1:p3 /compact --wait --until working --until idle --until done --until blocked --timeout 10000"
                .to_owned()
        ]
    );
}

#[test]
fn observe_agent_reads_native_standing_unknown_without_a_record() {
    let fixture = NexusFixture::new();
    fixture.accept_pane_operations(
        vec![fixture.settled_agent()],
        PromptFixture::Prompted("w1:p3"),
    );
    fixture.register_with(FlowLifecycle::Active);
    assert_eq!(
        fixture
            .nexus
            .dispatch(Input::Observe(ObserveSelection::Agent(flow_ethos::FlowId(
                "908786".into()
            )))),
        Output::AgentObserved(AgentObservation {
            flow_id: flow_ethos::FlowId("908786".into()),
            agent_state: AgentState::Working,
        })
    );
    assert_eq!(
        fixture
            .nexus
            .dispatch(Input::Observe(ObserveSelection::Agent(flow_ethos::FlowId(
                "unheld".into()
            )))),
        Output::AgentObserved(AgentObservation {
            flow_id: flow_ethos::FlowId("unheld".into()),
            agent_state: AgentState::Unknown,
        })
    );
}

/// The meta socket answers every peer alike: a Mind flow, a flow whose role
/// Flow does not know, the owner at a shell and a peer that cannot be read
/// are each given the same answer. The peer is read only for who asked.
#[test]
fn every_meta_peer_is_answered_alike() {
    use crate::peer::NamesMetaPeer;
    let fixture = NexusFixture::new();
    super::bind_existing_caller(&fixture, "a001", "pane-1");
    fixture.set_agents(vec![super::codex_agent_in("pane-1", "terminal-pane-1")]);
    let mind_flow = PanePeer::spawn("pane-1");
    let mind = fixture
        .nexus
        .meta_resolver(Some(crate::caller::CallerProcess {
            process_id: mind_flow.0.id(),
        }));
    let owner = fixture
        .nexus
        .meta_resolver(Some(crate::caller::CallerProcess {
            process_id: std::process::id(),
        }));
    let unread = fixture.nexus.meta_resolver(None);
    assert_eq!(unread.process_identity.process_id.0, 0);
    assert_eq!(unread.flow_id_option, None);
    let asked = meta_signal_flow::Input::Configuration;
    let answer = fixture.nexus.dispatch_meta(asked.clone());
    for resolver in [mind, owner, unread] {
        assert_eq!(
            fixture
                .nexus
                .dispatch_meta_from(asked.clone(), Some(resolver)),
            answer
        );
    }
}

/// A process marked as running in a pane of the fixture session, in Herdr's
/// default-session shape: `HERDR_PANE_ID` alone, under the test process
/// standing as the Herdr server. `sleep` is spawned directly rather than
/// through a shell that execs it, and is a peer once the kernel reports its
/// exec complete (see SpawnsMarkedPeer).
struct PanePeer(std::process::Child);

impl PanePeer {
    fn spawn(pane: &str) -> Self {
        use super::SpawnsMarkedPeer;
        Self(
            std::process::Command::new("sleep")
                .arg("30")
                .spawn_marked(pane),
        )
    }
}

impl Drop for PanePeer {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

/// A flow past its model's refresh threshold continues receiving ordinary
/// delivery until an actual refresh is in motion.
#[test]
fn a_deliver_into_a_flow_past_its_threshold_reaches_the_pane() {
    use crate::store::context::RecordsContextSize as _;
    let fixture = NexusFixture::new();
    let log = fixture.accept_pane_operations(
        vec![fixture.settled_agent()],
        PromptFixture::Prompted("w1:p3"),
    );
    fixture.register_with(FlowLifecycle::Active);
    fixture.at_secondary_refreshing_at(200_000);
    let _audit = fixture.audited_catalog_server(signal_flow::Model::Opus, "claude-opus-5-5", 2);
    fixture
        .nexus
        .store
        .record_context_size("908786", 200_000)
        .expect("context size recorded");
    assert!(matches!(
        fixture
            .nexus
            .dispatch_meta(MetaQuery::TypeMessage(meta_signal_flow::DeliveryRequest {
                delivery_id: meta_signal_flow::DeliveryId("delivery-past".into()),
                flow_id: flow_ethos::FlowId("908786".into()),
                message: middle_abrupt("one more thing"),
            })),
        MetaResponse::MessageTyped(_)
    ));
    assert!(!prompts(&log).is_empty(), "payload reached the pane");
    assert!(matches!(
        fixture
            .nexus
            .dispatch_meta(MetaQuery::TypeMessage(meta_signal_flow::DeliveryRequest {
                delivery_id: meta_signal_flow::DeliveryId("warning-past".into()),
                flow_id: flow_ethos::FlowId("908786".into()),
                message: Message::HardAbrupt(letter("warning")),
            })),
        MetaResponse::MessageTyped(_)
    ));
    assert!(
        prompts(&log)
            .iter()
            .any(|prompt| prompt.contains("warning"))
    );
}

#[test]
fn direct_delivery_is_refused_while_refresh_owns_address() {
    use crate::waking::HoldsWakingMetaflows;
    use signal_flow::{Address, Aspect, Model};
    let fixture = NexusFixture::new();
    let log = fixture.accept_pane_operations(
        vec![fixture.settled_agent()],
        PromptFixture::Prompted("w1:p3"),
    );
    fixture.register_with(FlowLifecycle::Active);
    fixture.at_secondary_refreshing_at(200_000);
    let _audit = fixture.audited_catalog_server(signal_flow::Model::Opus, "claude-opus-5-5", 1);
    let address = Address {
        aspect: Aspect::Psyche,
        topic: flow_ethos::Topic("flow".into()),
        model: Model::Opus,
    };
    let lease = fixture
        .nexus
        .waking
        .hold(&address)
        .expect("refresh custody");
    assert!(matches!(
        fixture.deliver("held-ordinary", middle_abrupt("held")),
        MetaResponse::DeliveryRejected(DeliveryRejection::RouteUnavailable)
    ));
    assert!(matches!(
        fixture.deliver("held-warning", Message::HardAbrupt(letter("warning"))),
        MetaResponse::DeliveryRejected(DeliveryRejection::RouteUnavailable)
    ));
    assert!(prompts(&log).is_empty());
    drop(lease);
    assert!(matches!(
        fixture.deliver("released", middle_abrupt("released")),
        MetaResponse::MessageTyped(_)
    ));
    assert_eq!(prompts(&log).len(), 1);
}

/// Direct Deliver owns the address before it enters Herdr.  A concurrent
/// refresh therefore observes Locked while the pane operation is blocked,
/// rather than closing the predecessor beneath an in-flight delivery.
#[test]
fn direct_delivery_custody_blocks_refresh_until_pane_input_finishes() {
    use crate::DispatchesSerially;
    use crate::event_wait::AwaitsPath;
    use crate::fixture_executable::{FixtureExecutable, HoldsLatch, InstallsScript, Latch};
    use signal_flow::{Input, Origin, RefreshRejection};
    use std::time::{Duration, Instant};

    let fixture: &'static NexusFixture = Box::leak(Box::new(NexusFixture::new()));
    fixture.accept_pane_operations(
        vec![fixture.settled_agent()],
        PromptFixture::Prompted("w1:p3"),
    );
    fixture.register_with(FlowLifecycle::Active);
    fixture.at_secondary_refreshing_at(200_000);
    let _audit = fixture.audited_catalog_server(signal_flow::Model::Opus, "claude-opus-5-5", 1);
    let reached = fixture.directory.path().join("direct-prompt-reached");
    let release = Latch::closed(fixture.directory.path().join("direct-prompt-release"));
    let body = fs::read_to_string(&fixture.snapshot_program).expect("Herdr fixture");
    let pattern = "\"agent prompt\") ";
    assert!(body.contains(pattern), "{body}");
    FixtureExecutable {
        path: fixture.snapshot_program.clone(),
    }
    .install(&body.replacen(
        pattern,
        &format!(
            "\"agent prompt\") : > '{}'; : < '{}'; ",
            reached.display(),
            release.path.display(),
        ),
        1,
    ));

    let address = signal_flow::Address {
        aspect: signal_flow::Aspect::Psyche,
        topic: flow_ethos::Topic("flow".into()),
        model: signal_flow::Model::Opus,
    };
    let (delivery, refresh) = std::thread::scope(|scope| {
        let delivery =
            scope.spawn(|| fixture.deliver("custody-race", middle_abrupt("custody race")));
        assert!(
            reached.appeared_by(Instant::now() + Duration::from_secs(20)),
            "direct input never started"
        );
        let refresh = fixture
            .nexus
            .dispatch_serially(Input::Refresh(address.clone()), Origin::Unbound);
        assert_eq!(
            refresh,
            signal_flow::Output::RefreshRejected(RefreshRejection::Locked)
        );
        release.release();
        (delivery.join().expect("direct delivery"), refresh)
    });
    assert!(matches!(
        delivery,
        meta_signal_flow::Output::MessageTyped(_)
    ));
    assert_eq!(
        refresh,
        signal_flow::Output::RefreshRejected(RefreshRejection::Locked)
    );
    assert_eq!(
        fixture.typed(),
        Some("MiddleAbrupt.{ Notification Text.«custody race» }".into())
    );
    let after = fixture
        .nexus
        .dispatch_serially(Input::Refresh(address), Origin::Unbound);
    assert!(!matches!(
        after,
        signal_flow::Output::RefreshRejected(RefreshRejection::Locked)
    ));
}

/// The public meta dispatcher serializes a direct Deliver and a real
/// MetaBindExisting. When the seat has an audited address, a verified
/// repeat binding cannot take custody while pane input is in flight.
#[test]
fn public_direct_delivery_finishes_before_a_concurrent_existing_bind() {
    use crate::DispatchesSerially;
    use crate::event_wait::AwaitsPath;
    use crate::fixture_executable::{FixtureExecutable, HoldsLatch, InstallsScript, Latch};
    use std::os::unix::net::UnixListener;
    use std::time::{Duration, Instant};

    let fixture: &'static NexusFixture = Box::leak(Box::new(NexusFixture::new()));
    let mut binding = existing_binding("908786", "w1:p3");
    binding.native_session_id =
        signal_flow::NativeSessionId("01a0b22c-e24f-7452-9940-64490878680f".into());
    binding.herdr_workspace_id = signal_flow::HerdrWorkspaceId("w1".into());
    binding.herdr_tab_id = meta_signal_flow::HerdrTabId("w1:t1".into());
    binding.herdr_terminal_id = signal_flow::HerdrTerminalId("term_65bb7f87270cb3".into());
    binding.herdr_agent_name = signal_flow::HerdrAgentName("psyche-mind-astra".into());
    let socket_path = fixture.directory.path().join("serial-bind.sock");
    let _listener = UnixListener::bind(&socket_path).expect("live fixture container");
    let reached = fixture.directory.path().join("serial-deliver-reached");
    let release = Latch::closed(fixture.directory.path().join("serial-deliver-release"));

    /// Releases the latch whatever the test came to, so the scope joins.
    struct ReleasesPublicDelivery<'latch>(&'latch Latch);

    impl Drop for ReleasesPublicDelivery<'_> {
        fn drop(&mut self) {
            self.0.release();
        }
    }

    let _audit = fixture.audited_catalog_server(signal_flow::Model::Sol, "gpt-sol", 1);
    let address = signal_flow::Address {
        aspect: signal_flow::Aspect::Mind,
        topic: flow_ethos::Topic("core".into()),
        model: signal_flow::Model::Sol,
    };
    let (delivered, bound) = with_bound_world(fixture, &[&binding], || {
        // Registration validates the native claim and live pane supplied by
        // this world; doing it before the world exists is truthfully refused.
        fixture.register_with(FlowLifecycle::Active);
        fixture.seed_audited_codex_address(address.clone());
        let body = fs::read_to_string(&fixture.snapshot_program).expect("bound Herdr world");
        let pattern = "  *) exit 64 ;;";
        assert!(body.contains(pattern), "{body}");
        FixtureExecutable {
            path: fixture.snapshot_program.clone(),
        }
        .install(&body.replacen(
            pattern,
            &format!(
                "  \"agent read\") printf '%s\\n' '› ' ;;\n  \"agent prompt\") : > '{reached}'; : < '{release}'; printf '%s' \"$6\" > '{typed}'; printf '%s\\n' '{{\"id\":\"cli:agent:prompt\",\"result\":{{\"type\":\"agent_prompted\",\"agent\":{{\"pane_id\":\"w1:p3\"}}}}}}' ;;\n{pattern}",
                reached = reached.display(),
                release = release.path.display(),
                typed = fixture.directory.path().join("pane-typed.txt").display(),
            ),
            1,
        ));
        std::thread::scope(|scope| {
            let _release_before_join = ReleasesPublicDelivery(&release);
            let (delivery_answered, observe_delivery_answer) = std::sync::mpsc::channel();
            let delivery_fixture: &'static NexusFixture = fixture;
            let delivering = scope.spawn(move || {
                let response = delivery_fixture.nexus.dispatch_meta_serially(
                    MetaQuery::TypeMessage(DeliveryRequest {
                        delivery_id: meta_signal_flow::DeliveryId("public-serial-delivery".into()),
                        flow_id: flow_ethos::FlowId("908786".into()),
                        message: middle_abrupt("serialized delivery"),
                    }),
                    None,
                );
                delivery_answered
                    .send(format!("{response:?}"))
                    .expect("Deliver response observed");
                response
            });
            let entered = reached.appeared_by(Instant::now() + Duration::from_secs(20));
            if let Ok(response) = observe_delivery_answer.try_recv() {
                panic!("public Deliver answered before Herdr input: {response}");
            }
            assert!(entered, "public Deliver never entered Herdr");
            assert!(fixture.nexus.dispatch_gate.try_lock().is_err());
            let binding_for_thread = binding.clone();
            let socket_for_thread = socket_path.clone();
            let (attempted, observe_attempt) = std::sync::mpsc::channel();
            let binding_attempt = scope.spawn(move || {
                attempted.send(()).expect("Bind attempt observed");
                fixture.nexus.dispatch_meta_serially(
                    MetaQuery::MetaBindExisting(meta_signal_flow::MetaBindExisting {
                        flow_container: flow_container(&socket_for_thread),
                        address,
                        flow_binding: binding_for_thread,
                    }),
                    Some(adoption_resolver()),
                )
            });
            observe_attempt
                .recv_timeout(Duration::from_secs(2))
                .expect("Bind reached public dispatcher");
            assert!(fixture.nexus.dispatch_gate.try_lock().is_err());
            release.release();
            (
                delivering.join().expect("Deliver answered"),
                binding_attempt.join().expect("Bind answered"),
            )
        })
    });
    assert!(
        matches!(delivered, MetaResponse::MessageTyped(_)),
        "{delivered:?}"
    );
    assert!(
        matches!(bound, MetaResponse::BoundExisting(ref answer)
            if matches!(answer.flow_binding_result, meta_signal_flow::FlowBindingResult::Bound(_))),
        "{bound:?}"
    );
    assert_eq!(
        fixture.typed(),
        Some("MiddleAbrupt.{ Notification Text.«serialized delivery» }".into())
    );
}
