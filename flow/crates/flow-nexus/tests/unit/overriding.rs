//! The override panel at the root of the meta Signal: each override does what it names
//! and records its transition, the cause Overridden; Hold stands the
//! Nexus's clocks, deliveries and launches while every query still answers,
//! and Resume takes up what is owed.

use super::refreshing::refreshable_with_successor;
use super::waking::{
    CLAUDE_SEAT, ReadsFreshWorld, WORKING_CODEX_THREAD, WakesFreshClaude, address,
    append_main_rows, claude_agent, claude_seat, codex_seat_in_fresh_world, end_turn, ended_claude,
    maintain, metaflow, stored,
};
use super::{ControlsHerdrSnapshot, NexusFixture, PromptFixture};
use crate::Dispatches;
use crate::generated::memory::{Cause, Transition};
use crate::generated::overriding::{Holding, RemembersOverrides};
use crate::reminding::RemindsCallers;
use crate::store::delivery_record_key::KeysDeliveryRecord;
use crate::store::faculty_fixture::{NamesFixtureFaculty, RegistersFixtureNames};
use crate::store::logical_delivery::RecordsLogicalDeliveries;
use crate::store::metaflow::{SeedsMetaflow, SleepsMetaflows};
use crate::store::reminder::RecordsReminders;
use crate::store::{ManagesMetaflowState, ReadsFlowRows};
use crate::waking::{AtStop, SleepsAndWakesSeats};
use flow_ethos::Metaflow;
use flow_ethos::State;
use meta_signal_flow as meta;
use signal_flow::{FlowLifecycle, Message, Model, PrivateSendResponse, Request, SentBy};

/// One override, an input at the root of the meta Signal, and its answer.
fn overridden(fixture: &NexusFixture, input: meta::Input) -> meta::Output {
    fixture.nexus.dispatch_meta(input)
}

fn decide(
    fixture: &NexusFixture,
    at: &signal_flow::Address,
    disposition: meta::ParkedLaunchDisposition,
    ids: Vec<signal_flow::LaunchRequestId>,
) -> meta::Output {
    overridden(
        fixture,
        meta::Input::ReleaseParkedLaunches(meta::ParkedLaunchRelease {
            address: at.clone(),
            parked_launch_disposition: disposition,
            launch_request_id_vector: ids,
        }),
    )
}

fn seat_id() -> flow_ethos::FlowId {
    flow_ethos::FlowId(CLAUDE_SEAT.into())
}

/// The override transitions Flow's Memory holds for `flow_id`, oldest
/// first: those with the cause Overridden.
fn transitions(fixture: &NexusFixture, flow_id: &str) -> Vec<Transition> {
    fixture
        .nexus
        .store
        .transitions()
        .unwrap()
        .into_iter()
        .find(|flow| flow.flow_id.0 == flow_id)
        .map(|flow| flow.transition_vector)
        .unwrap_or_default()
        .into_iter()
        .filter(|transition| transition.cause == Cause::Overridden)
        .collect()
}

/// The last transition held for `flow_id` is the override's, into `state`,
/// at the seat's Sol Address.
fn overridden_into(fixture: &NexusFixture, flow_id: &str, state: meta::State) {
    let held = transitions(fixture, flow_id);
    let last = held.last().expect("the override's transition is recorded");
    assert_eq!(last.state, state, "{held:?}");
    assert_eq!(last.cause, Cause::Overridden, "{held:?}");
    assert!(last.moment.0 > 0, "the moment is taken: {held:?}");
    let flow = fixture
        .nexus
        .store
        .transitions()
        .unwrap()
        .into_iter()
        .find(|flow| flow.flow_id.0 == flow_id)
        .unwrap();
    assert_eq!(flow.address, address(Model::Sol));
}

/// The Claude seat Awake at the Sol Address, resting in its live pane, its
/// last report its rest, its metaflow Maintained.
fn resting_seat(fixture: &NexusFixture) {
    fixture.accept_pane_operations(
        vec![claude_agent(fixture)],
        PromptFixture::Prompted("w1:p3"),
    );
    claude_seat(fixture, 40_000);
    append_main_rows(fixture, &[end_turn("idle-turn")]);
    fixture.nexus.store.seed_metaflow(metaflow(
        Model::Sol,
        State::Awake(seat_id()),
        vec![],
        vec![],
    ));
    maintain(fixture, address(Model::Sol));
    use crate::generated::transitions::{ReportedEvent, ReportsEvents};
    fixture.nexus.report_event(ReportedEvent {
        flow_id: seat_id(),
        event: crate::generated::memory::Event::Idle(signal_flow::Tokens(40_000)),
    });
}

/// An Order queued for the seat, from Flow, and the id it was admitted under.
fn queue_order(fixture: &NexusFixture, text: &str) -> flow_ethos::RequestId {
    let PrivateSendResponse::SendAccepted(accepted) = fixture
        .nexus
        .store
        .accept_logical_delivery(
            &address(Model::Sol),
            SentBy::Flow,
            flow_ethos::Delivery::Wake,
            Message::MiddleAbrupt(Request::Order(text.into())),
            None,
        )
        .expect("the store answers the order")
    else {
        panic!("the order must be admitted");
    };
    accepted.request_id
}

#[test]
fn set_state_corrects_the_state_held_and_records_its_transition() {
    let fixture = NexusFixture::new();
    resting_seat(&fixture);

    assert_eq!(
        overridden(
            &fixture,
            meta::Input::SetState(meta::SetState_Data {
                flow_id: seat_id(),
                state: meta::State::Crystallizing,
            })
        ),
        meta::Output::StateSet(meta::StateSet_Data {
            flow_id: seat_id(),
            state: meta::State::Crystallizing,
        })
    );
    overridden_into(&fixture, CLAUDE_SEAT, meta::State::Crystallizing);

    let unknown = flow_ethos::FlowId("0000ff".into());
    assert_eq!(
        overridden(
            &fixture,
            meta::Input::SetState(meta::SetState_Data {
                flow_id: unknown.clone(),
                state: meta::State::Resting,
            })
        ),
        meta::Output::Refused(meta::Refused_Data::UnknownFlow(unknown))
    );
    assert_eq!(transitions(&fixture, CLAUDE_SEAT).len(), 1);
}

#[test]
fn crystallize_now_asks_the_flow_for_its_handover_and_records_crystallizing() {
    let fixture = NexusFixture::new();
    resting_seat(&fixture);
    super::refresh_and_compaction::seat_warned_at(&fixture, 100, "keep the current handover");
    // Held, so the ask stays queued where it can be read.
    assert_eq!(overridden(&fixture, meta::Input::Hold), meta::Output::Held);

    assert_eq!(
        overridden(&fixture, meta::Input::CrystallizeNow(seat_id())),
        meta::Output::Asked(seat_id())
    );
    overridden_into(&fixture, CLAUDE_SEAT, meta::State::Crystallizing);
    let queued = stored(&fixture, Model::Sol).queue.0;
    assert!(
        queued.iter().any(|entry| entry.sent_by == SentBy::Flow
            && matches!(
                &entry.message,
                Message::MiddleAbrupt(Request::Notice(text))
                    if text == "keep the current handover"
            )),
        "the flow is sent its handover warning: {queued:?}"
    );
    assert!(fixture.typed().is_none(), "a held Nexus types nothing");

    // A flow with no harness has nobody to ask.
    fixture
        .nexus
        .store
        .sleep_metaflow(&address(Model::Sol), CLAUDE_SEAT)
        .unwrap();
    assert_eq!(
        overridden(&fixture, meta::Input::CrystallizeNow(seat_id())),
        meta::Output::Refused(meta::Refused_Data::Unharnessed(seat_id()))
    );
}

#[test]
fn renew_starts_a_fresh_flow_and_closes_the_old_one() {
    let (fixture, _) = refreshable_with_successor(
        meta_signal_flow::Continuity::OneShot,
        flow_ethos::Delivery::Queue,
    );

    assert_eq!(
        overridden(&fixture, meta::Input::Renew(address(Model::Sol))),
        meta::Output::Renewed(flow_ethos::FlowId("908786".into()))
    );
    super::reaping::finish_reaps(&fixture);
    let renewed = stored(&fixture, Model::Sol);
    assert_eq!(
        renewed.state,
        State::Awake(flow_ethos::FlowId("908786".into()))
    );
    assert_eq!(renewed.past, flow_ethos::Past(vec![seat_id()]));
    assert_eq!(
        fixture
            .nexus
            .store
            .flow_node(CLAUDE_SEAT)
            .unwrap()
            .unwrap()
            .flow_lifecycle,
        FlowLifecycle::Stopped
    );
    overridden_into(&fixture, CLAUDE_SEAT, meta::State::Asleep);
    // The old flow rested: no key went into its pane, which is closed.
    let calls = std::fs::read_to_string(fixture.directory.path().join("herdr-calls.log"))
        .unwrap_or_default();
    assert!(!calls.contains("send-keys"), "{calls}");
    assert!(calls.contains("pane close w1:p3"), "{calls}");

    assert_eq!(
        overridden(&fixture, meta::Input::Renew(address(Model::Haiku))),
        meta::Output::Refused(meta::Refused_Data::UnknownAddress(address(Model::Haiku)))
    );
}

/// Renew answers its fresh flow's Started: the old Claude flow, seen
/// Working, is pressed its harness's interrupt keys, and then its pane is
/// closed, so no turn of it runs on against tool calls refused FlowEnded.
#[test]
fn renew_interrupts_a_working_claude_flow_and_then_closes_its_pane() {
    let (fixture, _) = refreshable_with_successor(
        meta_signal_flow::Continuity::OneShot,
        flow_ethos::Delivery::Queue,
    );
    let mut working = claude_agent(&fixture);
    working["agent_status"] = serde_json::Value::String("working".into());
    super::waking::claude_prompt_taken(&fixture);
    let calls = fixture.herdr_for_replacement_taking_keys(vec![working]);

    assert_eq!(
        overridden(&fixture, meta::Input::Renew(address(Model::Sol))),
        meta::Output::Renewed(flow_ethos::FlowId("908786".into()))
    );
    let calls = std::fs::read_to_string(calls).unwrap_or_default();
    let lines = calls.lines().collect::<Vec<_>>();
    let pressed = lines
        .iter()
        .position(|call| call.contains("pane send-keys w1:p3"))
        .unwrap_or_else(|| panic!("the old flow's turn is interrupted: {calls}"));
    let closed = lines
        .iter()
        .position(|call| call.contains("pane close w1:p3"))
        .unwrap_or_else(|| panic!("the old flow's pane is closed: {calls}"));
    assert!(pressed < closed, "interrupted, then closed: {calls}");
    assert!(
        !lines
            .iter()
            .any(|call| call.contains("send-keys") && call.contains("w1:p1")),
        "the fresh flow is pressed nothing: {calls}"
    );
    super::reaping::finish_reaps(&fixture);
    assert_eq!(
        stored(&fixture, Model::Sol).state,
        State::Awake(flow_ethos::FlowId("908786".into()))
    );
    overridden_into(&fixture, CLAUDE_SEAT, meta::State::Asleep);
}

/// Renew answers its fresh flow's Started: the old Codex flow's running
/// turn, which goes on in its app-server whatever its pane, is interrupted
/// there (turn/interrupt), and then its pane is closed.
#[test]
fn renew_interrupts_a_codex_flow_s_running_turn_in_its_app_server_and_closes_its_pane() {
    use super::send_tool::{RunsFakeAppServer, accepting_codex_endpoint, serve_running_turn};
    use crate::store::RegistersFlowIdentity;
    let mut fixture = NexusFixture::new();
    let world = codex_seat_in_fresh_world(&mut fixture);
    super::refresh_and_compaction::kept_for_refresh(
        &fixture,
        &address(Model::Sol),
        "abc123",
        "fixture",
    );

    let seat = fixture
        .nexus
        .store
        .flow_node("abc123")
        .unwrap()
        .expect("the Codex seat is held");
    assert!(matches!(
        fixture.nexus.store.register_flow_in_role(
            seat,
            signal_flow::CallerIdentity {
                flow_id: flow_ethos::FlowId("abc123".into()),
                aspect: flow_ethos::Aspect::Mind,
                model_name: flow_ethos::ModelName("gpt-sol".into()),
            },
        ),
        Ok(crate::store::FlowRegistration::Registered(_))
    ));
    let fake = accepting_codex_endpoint(&mut fixture, "gpt-sol", WORKING_CODEX_THREAD);
    serve_running_turn(&fake, 1..=4, "turn-running");

    let renewed = overridden(&fixture, meta::Input::Renew(address(Model::Sol)));
    let meta::Output::Renewed(successor) = &renewed else {
        panic!("{renewed:?}; Herdr calls: {}", world.calls());
    };
    assert_ne!(successor.0, "abc123");
    assert_eq!(world.claude_starts(), 1, "{}", world.calls());
    let interrupts = (1..=fake.runs())
        .flat_map(|run| fake.written_on(run, |_| true))
        .filter(|message| message["method"] == "turn/interrupt")
        .collect::<Vec<_>>();
    assert_eq!(interrupts.len(), 1, "{interrupts:?}");
    assert_eq!(interrupts[0]["params"]["threadId"], WORKING_CODEX_THREAD);
    assert_eq!(interrupts[0]["params"]["turnId"], "turn-running");
    assert!(
        world.calls().contains("pane close w1:p3"),
        "the old flow's pane is closed: {}",
        world.calls()
    );
    assert!(
        !world.calls().contains("send-keys"),
        "a Codex turn is interrupted in its app-server, not its pane: {}",
        world.calls()
    );
}

#[test]
fn close_closes_the_flow_s_harness_and_records_it_asleep() {
    let fixture = NexusFixture::new();
    resting_seat(&fixture);

    assert_eq!(
        overridden(&fixture, meta::Input::Close(seat_id())),
        meta::Output::Closed(seat_id())
    );
    assert_eq!(
        fixture
            .nexus
            .store
            .flow_node(CLAUDE_SEAT)
            .unwrap()
            .unwrap()
            .flow_lifecycle,
        FlowLifecycle::Retired
    );
    overridden_into(&fixture, CLAUDE_SEAT, meta::State::Asleep);
}

#[test]
fn deliver_hands_the_permaflow_its_queue_now_and_records_its_transition() {
    let fixture = NexusFixture::new();
    resting_seat(&fixture);
    let mut idle = stored(&fixture, Model::Sol);
    idle.queue = metaflow(
        Model::Sol,
        State::Awake(seat_id()),
        vec![],
        vec![Request::Notice("Read the new ruling.".into())],
    )
    .queue;
    fixture.nexus.store.seed_metaflow(idle);

    assert_eq!(
        overridden(&fixture, meta::Input::DeliverAtAddress(address(Model::Sol))),
        meta::Output::DeliveredAtAddress(address(Model::Sol))
    );
    let typed = fixture
        .typed()
        .expect("the queue is typed into the live pane");
    assert!(typed.contains("Read the new ruling."), "{typed}");
    assert_eq!(transitions(&fixture, CLAUDE_SEAT).len(), 1);
    assert_eq!(
        transitions(&fixture, CLAUDE_SEAT)[0].cause,
        Cause::Overridden
    );

    assert_eq!(
        overridden(
            &fixture,
            meta::Input::DeliverAtAddress(address(Model::Haiku))
        ),
        meta::Output::Refused(meta::Refused_Data::UnknownAddress(address(Model::Haiku)))
    );
}

#[test]
fn vzip2_named_deliver_selects_the_existing_seat_and_preserves_refusals() {
    use flow_ethos::{Domain, Faculty, Role};
    let fixture = NexusFixture::new();
    resting_seat(&fixture);
    let address = address(Model::Sol);
    let original = address.fixture_faculty();
    let current = Faculty {
        role: Role::Code,
        domain: Domain::System,
    };
    let rename = meta::ConfigurationChange::Amend(meta::Amend_Data {
        faculty: original.clone(),
        change: meta::Change::Name(current.clone()),
    });
    assert_eq!(
        overridden(&fixture, meta::Input::Configure(rename.clone())),
        meta::Output::Configured(rename)
    );

    let unknown = Faculty {
        role: Role::Audit,
        domain: Domain::System,
    };
    assert_eq!(
        overridden(&fixture, meta::Input::Deliver(unknown.clone())),
        meta::Output::DeliveryFacultyUnknown(unknown)
    );
    let mut idle = stored(&fixture, Model::Sol);
    idle.queue = metaflow(
        Model::Sol,
        State::Awake(seat_id()),
        vec![],
        vec![Request::Notice(
            "The existing seat receives its queue.".into(),
        )],
    )
    .queue;
    fixture.nexus.store.seed_metaflow(idle);
    assert_eq!(
        overridden(&fixture, meta::Input::Deliver(original)),
        meta::Output::Delivered(current.clone())
    );
    assert!(
        fixture
            .typed()
            .unwrap()
            .contains("The existing seat receives its queue.")
    );
    assert_eq!(transitions(&fixture, CLAUDE_SEAT).len(), 1);

    fixture
        .nexus
        .store
        .seed_metaflow(metaflow(Model::Sol, State::Asleep, vec![], vec![]));
    assert_eq!(
        overridden(&fixture, meta::Input::Deliver(current)),
        meta::Output::OrdinaryRefused(signal_flow::Refusal::Asleep)
    );
}

#[test]
fn unlock_releases_the_permaflow_s_lock_and_records_its_transition() {
    use crate::store::metaflow::MutatesMetaflows;
    let fixture = NexusFixture::new();
    resting_seat(&fixture);
    fixture
        .nexus
        .store
        .seed_metaflow(metaflow(Model::Astra, State::Asleep, vec![], vec![]));
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs() as i64;
    assert!(matches!(
        fixture
            .nexus
            .store
            .lock_metaflow(
                signal_flow::Lock_Data {
                    first_address: address(Model::Astra),
                    second_address: address(Model::Sol),
                },
                now,
            )
            .unwrap(),
        signal_flow::Output::Locked(_)
    ));

    assert_eq!(
        overridden(&fixture, meta::Input::Unlock(address(Model::Sol))),
        meta::Output::Unlocked(address(Model::Sol))
    );
    assert!(
        fixture
            .nexus
            .store
            .stored_metaflow_lock(&address(Model::Sol))
            .unwrap()
            .is_none(),
        "the lock is released"
    );
    let held = transitions(&fixture, CLAUDE_SEAT);
    assert_eq!(held.len(), 1);
    assert_eq!(held[0].cause, Cause::Overridden);
    assert_eq!(held[0].state, meta::State::Resting, "the seat rests");
}

#[test]
fn forget_protects_current_handover_owner_with_no_pending_handover() {
    use crate::store::handover::HoldsHandovers;
    use crate::store::pending_handover::RecordsPendingHandovers;

    let fixture = NexusFixture::new();
    resting_seat(&fixture);
    let store = &fixture.nexus.store;
    let at = address(Model::Sol);
    let kept = store.ensure_live_handover(&at, CLAUDE_SEAT).unwrap();
    assert!(store.pending_handover(&at).unwrap().is_none());

    // The awake Forget parks a native binding, but still retracts its flow.
    assert_eq!(
        overridden(&fixture, meta::Input::Forget(seat_id())),
        meta::Output::ForgetHandoverOwner(seat_id()),
    );
    assert_eq!(stored(&fixture, Model::Sol).state, State::Awake(seat_id()));
    assert!(store.flow_node(CLAUDE_SEAT).unwrap().is_some());
    assert!(transitions(&fixture, CLAUDE_SEAT).is_empty());
    assert_eq!(store.handover_memory(&at).unwrap(), Some(kept.clone()));

    assert_eq!(
        overridden(&fixture, meta::Input::Close(seat_id())),
        meta::Output::Closed(seat_id())
    );
    store.sleep_metaflow(&at, CLAUDE_SEAT).ok();
    assert!(stored(&fixture, Model::Sol).past.0.contains(&seat_id()));

    // The detached Forget would create Owner.Missing on the next Start.
    assert_eq!(
        overridden(&fixture, meta::Input::Forget(seat_id())),
        meta::Output::ForgetHandoverOwner(seat_id()),
    );
    assert!(store.flow_node(CLAUDE_SEAT).unwrap().is_some());
    assert!(stored(&fixture, Model::Sol).past.0.contains(&seat_id()));
    assert_eq!(transitions(&fixture, CLAUDE_SEAT).len(), 1);
    assert_eq!(store.handover_memory(&at).unwrap(), Some(kept));

    // A completed transfer now leaves this flow in the closed archive only.
    store
        .close_handover_for_successor(&at, CLAUDE_SEAT, "f1f2f3")
        .unwrap();
    let after = store.handover_memory(&at).unwrap();
    assert_eq!(
        overridden(&fixture, meta::Input::Forget(seat_id())),
        meta::Output::Forgotten(seat_id()),
    );
    assert!(store.flow_node(CLAUDE_SEAT).unwrap().is_none());
    assert_eq!(store.handover_memory(&at).unwrap(), after);
}

#[test]
fn forget_removes_a_historical_detached_flow_and_records_it() {
    let fixture = NexusFixture::new();
    resting_seat(&fixture);

    assert_eq!(
        overridden(&fixture, meta::Input::Close(seat_id())),
        meta::Output::Closed(seat_id())
    );
    fixture
        .nexus
        .store
        .sleep_metaflow(&address(Model::Sol), CLAUDE_SEAT)
        .ok();

    assert_eq!(
        overridden(&fixture, meta::Input::Forget(seat_id())),
        meta::Output::Forgotten(seat_id())
    );
    assert!(
        fixture
            .nexus
            .store
            .flow_node(CLAUDE_SEAT)
            .unwrap()
            .is_none()
    );
    assert!(
        !stored(&fixture, Model::Sol).past.0.contains(&seat_id()),
        "it leaves its metaflow's Past"
    );
    let held = transitions(&fixture, CLAUDE_SEAT);
    assert_eq!(held.len(), 2, "Close's transition, then Forget's: {held:?}");
    assert_eq!(held[1].state, meta::State::Asleep);
    assert_eq!(held[1].cause, Cause::Overridden);

    assert_eq!(
        overridden(&fixture, meta::Input::Forget(seat_id())),
        meta::Output::Refused(meta::Refused_Data::UnknownFlow(seat_id()))
    );
}

/// While held, a seat at its rest is handed nothing, a queued request is
/// typed nowhere and a Send is queued, not typed; Inspect, Queues and
/// Configuration still answer. Each switch records every live seat's
/// transition. Resume hands the seat what queued.
#[test]
fn hold_stops_deliveries_while_queries_answer_and_resume_hands_them_over() {
    use super::GreetsOrdinarySocket;
    use crate::{CarriesSignalFrames, Connection, ServesConnection};
    use flow_ethos::{MessageSender, Target};
    use signal_flow::{FacultyQueue, Reading, Reading_Order_Data};
    use std::os::unix::net::UnixStream;

    let fixture = NexusFixture::new();
    resting_seat(&fixture);

    assert_eq!(overridden(&fixture, meta::Input::Hold), meta::Output::Held);
    assert!(matches!(
        fixture.nexus.store.holding().unwrap(),
        Holding::Held(_)
    ));
    assert_eq!(transitions(&fixture, CLAUDE_SEAT).len(), 1);
    let held_text = "Held back.";
    let request_id = queue_order(&fixture, held_text);
    assert_eq!(fixture.nexus.settle_stopped(CLAUDE_SEAT), AtStop::Idle);
    fixture.nexus.drain_awake(&address(Model::Sol));
    fixture.nexus.wake_due(address(Model::Sol));
    assert!(fixture.typed().is_none(), "a held Nexus types nothing");
    assert_eq!(stored(&fixture, Model::Sol).queue.0.len(), 1);

    assert!(matches!(
        fixture
            .nexus
            .dispatch_meta(meta_signal_flow::Input::Inspect(address(Model::Sol))),
        meta_signal_flow::Output::Inspected(_)
    ));
    let (peer, mut client) = UnixStream::pair().unwrap();
    let queues = std::thread::scope(|scope| {
        let server = scope.spawn(|| {
            Connection::accepted(peer)
                .unwrap()
                .serve_ordinary(&fixture.nexus)
        });
        client.greet_ordinary();
        client.write_query(&signal_flow::Input::Queues).unwrap();
        let reply = client.read_response().unwrap();
        server.join().unwrap().unwrap();
        reply
    });
    assert_eq!(
        queues,
        signal_flow::Output::Queues(vec![FacultyQueue {
            target: Target::Named(address(Model::Sol).fixture_faculty()),
            reading_vector: vec![Reading::Order(Reading_Order_Data {
                message_sender: MessageSender::Flow,
                request_id,
                string: held_text.into(),
            })],
        }])
    );
    assert!(matches!(
        fixture
            .nexus
            .dispatch_meta(meta_signal_flow::Input::Configuration),
        meta_signal_flow::Output::Configuration(_)
    ));

    assert_eq!(
        overridden(&fixture, meta::Input::Resume),
        meta::Output::Resumed
    );
    assert_eq!(fixture.nexus.store.holding().unwrap(), Holding::Acting);
    let held = transitions(&fixture, CLAUDE_SEAT);
    assert_eq!(held.len(), 2, "Hold's and Resume's transitions: {held:?}");
    assert!(
        held.iter()
            .all(|transition| transition.cause == Cause::Overridden)
    );
    let typed = fixture.typed().expect("Resume hands the seat what queued");
    assert!(typed.contains(held_text), "{typed}");
}

/// While held, an Asleep metaflow holding an Order is not woken: nothing is
/// launched. Resume wakes it.
#[test]
fn hold_and_resume_do_not_start_down_seats_with_legacy_queue() {
    let mut fixture = NexusFixture::new();
    let _seat = ended_claude(&fixture);
    let at = address(Model::Astra);
    fixture
        .nexus
        .store
        .seed_metaflow(metaflow(Model::Sol, State::Asleep, vec!["5ec0d0"], vec![]));
    fixture.nexus.store.seed_metaflow(metaflow(
        Model::Astra,
        State::Asleep,
        vec!["abc123"],
        vec![Request::Order("Carry the design on.".into())],
    ));
    super::waking::declare_on_demand(&fixture, at.clone());
    let world = fixture.fresh_claude_world();
    fixture
        .nexus
        .store
        .configure_change(meta_signal_flow::ConfigurationChange::Models(vec![
            meta_signal_flow::ConfigureModel {
                model: Model::Astra,
                native: meta_signal_flow::Native("claude-fixture".into()),
            },
        ]))
        .expect("the Primary's model configured");

    assert_eq!(overridden(&fixture, meta::Input::Hold), meta::Output::Held);
    fixture.nexus.wake_due(at.clone());
    fixture.nexus.recover_wakes();
    assert_eq!(stored(&fixture, Model::Astra).state, State::Asleep);
    assert_eq!(
        world.claude_starts(),
        0,
        "nothing is launched: {}",
        world.calls()
    );

    assert_eq!(
        overridden(&fixture, meta::Input::Resume),
        meta::Output::Resumed
    );
    assert_eq!(stored(&fixture, Model::Astra).state, State::Asleep);
    assert_eq!(world.claude_starts(), 0, "{}", world.calls());
}

/// While held, a reminder that falls due is not sent; Resume lets the
/// clock run, and the next pass sends it.
#[test]
fn hold_stands_the_clocks_and_resume_lets_them_run() {
    let fixture = NexusFixture::new();
    let sender = flow_ethos::Address {
        aspect: flow_ethos::Aspect::Psyche,
        topic: flow_ethos::Topic("reminded".into()),
        model: Model::Haiku,
    };
    let recipient = flow_ethos::Address {
        aspect: flow_ethos::Aspect::Mind,
        topic: flow_ethos::Topic("remindedWork".into()),
        model: Model::Sol,
    };
    for address in [&sender, &recipient] {
        fixture.nexus.store.seed_metaflow(Metaflow {
            address: address.clone(),
            state: State::Asleep,
            past: flow_ethos::Past(vec![]),
            queue: flow_ethos::Queue(vec![]),
        });
    }
    let PrivateSendResponse::SendAccepted(acceptance) = fixture
        .nexus
        .store
        .accept_logical_delivery(
            &recipient,
            SentBy::Sender(sender.clone()),
            flow_ethos::Delivery::Queue,
            Message::Soft(Request::Task(flow_ethos::AnswerableTask {
                minutes: flow_ethos::Minutes(10),
                string: "Review the fix".into(),
            })),
            None,
        )
        .unwrap()
    else {
        panic!("the task is admitted")
    };
    let mut reminder = fixture
        .nexus
        .store
        .reminder(&acceptance.delivery_id.record_key())
        .unwrap()
        .expect("the task holds its reminder");
    reminder.due_option = Some(crate::generated::memory::Due(0));
    fixture.nexus.store.hold_reminder(reminder).unwrap();

    assert_eq!(overridden(&fixture, meta::Input::Hold), meta::Output::Held);
    fixture.nexus.send_due_reminders();
    assert!(
        fixture
            .nexus
            .store
            .metaflow(&sender)
            .unwrap()
            .unwrap()
            .queue
            .0
            .is_empty(),
        "a held clock sends nothing"
    );

    assert_eq!(
        overridden(&fixture, meta::Input::Resume),
        meta::Output::Resumed
    );
    fixture.nexus.send_due_reminders();
    assert_eq!(
        fixture
            .nexus
            .store
            .metaflow(&sender)
            .unwrap()
            .unwrap()
            .queue
            .0
            .len(),
        1,
        "the reminder is sent once the clock runs"
    );
}

#[test]
fn permaflow_hold_queues_every_priority_and_release_drains_oldest_first_once() {
    use crate::generated::overriding::HeedsOverrides;
    let fixture = NexusFixture::new();
    resting_seat(&fixture);
    let at = address(Model::Sol);
    let before = fixture.nexus.store.flow_node(CLAUDE_SEAT).unwrap();
    assert_eq!(
        overridden(&fixture, meta::Input::HoldPermaflow(at.clone())),
        meta::Output::PermaflowHeld(at.clone())
    );
    for message in [
        Message::Soft(Request::Notice("first-held-notice".into())),
        Message::MiddleAbrupt(Request::Order("second-held-order".into())),
        Message::HardAbrupt(Request::Order("third-held-order".into())),
    ] {
        assert!(matches!(
            fixture.nexus.store.accept_logical_delivery(
                &at,
                SentBy::Flow,
                flow_ethos::Delivery::Wake,
                message,
                None
            ),
            Ok(PrivateSendResponse::SendAccepted(_))
        ));
        fixture.nexus.wake_due(at.clone());
        fixture.nexus.drain_awake(&at);
        assert_eq!(fixture.nexus.settle_stopped(CLAUDE_SEAT), AtStop::Idle);
    }
    assert!(fixture.nexus.permaflow_held(at.clone()));
    assert_eq!(fixture.nexus.store.flow_node(CLAUDE_SEAT).unwrap(), before);
    assert!(fixture.typed().is_none());
    let queued = stored(&fixture, Model::Sol).queue.0;
    assert_eq!(queued.len(), 3);
    assert!(
        matches!(overridden(&fixture, meta::Input::Inspect(at.clone())),
        meta::Output::Inspected(snapshot) if snapshot.permaflow_hold == meta::PermaflowHold::Held)
    );
    assert_eq!(
        overridden(&fixture, meta::Input::ReleasePermaflow(at.clone())),
        meta::Output::PermaflowReleased(at.clone())
    );
    let typed = fixture.typed().expect("release delivers held work");
    let first = typed.find("first-held-notice").unwrap();
    let second = typed.find("second-held-order").unwrap();
    let third = typed.find("third-held-order").unwrap();
    assert!(first < second && second < third, "{typed}");
    assert_eq!(
        overridden(&fixture, meta::Input::ReleasePermaflow(at.clone())),
        meta::Output::PermaflowReleased(at)
    );
    assert_eq!(
        fixture.typed().unwrap(),
        typed,
        "idempotent release repeats no delivery"
    );
    assert!(!fixture.nexus.permaflow_held(address(Model::Sol)));
}

#[test]
fn permaflow_hold_survives_a_nexus_restart_with_its_queue_and_pane_unchanged() {
    use crate::generated::overriding::HeedsOverrides;
    let mut fixture = NexusFixture::new();
    resting_seat(&fixture);
    let at = address(Model::Sol);
    overridden(&fixture, meta::Input::HoldPermaflow(at.clone()));
    queue_order(&fixture, "retained-across-restart");
    let before = stored(&fixture, Model::Sol);
    fixture.restarted();
    fixture.nexus.recover_wakes();
    assert!(fixture.nexus.permaflow_held(at.clone()));
    assert_eq!(stored(&fixture, Model::Sol), before);
    assert!(fixture.typed().is_none());
    assert_eq!(
        overridden(&fixture, meta::Input::ReleasePermaflow(at.clone())),
        meta::Output::PermaflowReleased(at)
    );
    assert!(fixture.typed().unwrap().contains("retained-across-restart"));
}

#[test]
fn held_permaflow_refuses_direct_controls_without_touching_the_seat() {
    use crate::generated::overriding::{AdmitsPermaflowControl, Subject};
    let fixture = NexusFixture::new();
    resting_seat(&fixture);
    let at = address(Model::Sol);
    overridden(&fixture, meta::Input::HoldPermaflow(at.clone()));
    let before = fixture.nexus.store.flow_node(CLAUDE_SEAT).unwrap();
    for input in [
        meta::Input::Close(seat_id()),
        meta::Input::Renew(at.clone()),
        meta::Input::HarnessReset(at.fixture_faculty()),
        meta::Input::DeliverAtAddress(at.clone()),
    ] {
        assert_eq!(
            overridden(&fixture, input),
            meta::Output::Refused(meta::Refused_Data::PermaflowHeld(at.clone()))
        );
    }
    assert!(
        matches!(fixture.nexus.ordinary_control(Subject::Named(seat_id())),
        Err(signal_flow::Output::Refused(signal_flow::Refusal::PermaflowHeld(held))) if held == at)
    );
    assert_eq!(fixture.nexus.store.flow_node(CLAUDE_SEAT).unwrap(), before);
    assert!(fixture.typed().is_none());
}

#[test]
fn releasing_one_permaflow_while_global_hold_stands_keeps_its_work_queued() {
    let fixture = NexusFixture::new();
    resting_seat(&fixture);
    let at = address(Model::Sol);
    overridden(&fixture, meta::Input::HoldPermaflow(at.clone()));
    queue_order(&fixture, "held-by-global-switch");
    overridden(&fixture, meta::Input::Hold);
    overridden(&fixture, meta::Input::ReleasePermaflow(at));
    assert!(fixture.typed().is_none());
    assert_eq!(stored(&fixture, Model::Sol).queue.0.len(), 1);
    overridden(&fixture, meta::Input::Resume);
    assert!(fixture.typed().unwrap().contains("held-by-global-switch"));
}

#[test]
fn permaflow_hold_and_release_start_neither_down_address() {
    use crate::generated::memory::SeatStanding;
    use crate::store::current_seat::RecordsCurrentSeats;
    let fixture = NexusFixture::new();
    for (model, last) in [(Model::Sol, "a1b2c3"), (Model::Astra, "d4e5f6")] {
        fixture
            .nexus
            .store
            .record_observation(last, Some(SeatStanding::Ended))
            .unwrap();
        fixture.nexus.store.seed_metaflow(metaflow(
            model.clone(),
            State::Asleep,
            vec![last],
            vec![Request::Order("address work".into())],
        ));
        assert_eq!(stored(&fixture, model).state, State::Asleep);
    }
    overridden(&fixture, meta::Input::HoldPermaflow(address(Model::Sol)));
    for model in [Model::Sol, Model::Astra] {
        fixture.nexus.wake_due(address(model.clone()));
        assert_eq!(stored(&fixture, model).state, State::Asleep);
    }
}

#[test]
fn repeated_hold_keeps_the_same_queue_and_inspect_exposes_release() {
    let fixture = NexusFixture::new();
    resting_seat(&fixture);
    let at = address(Model::Sol);
    overridden(&fixture, meta::Input::HoldPermaflow(at.clone()));
    queue_order(&fixture, "held-once");
    let before = stored(&fixture, Model::Sol);
    overridden(&fixture, meta::Input::HoldPermaflow(at.clone()));
    assert_eq!(stored(&fixture, Model::Sol), before);
    overridden(&fixture, meta::Input::ReleasePermaflow(at.clone()));
    assert!(matches!(overridden(&fixture, meta::Input::Inspect(at)),
        meta::Output::Inspected(snapshot) if snapshot.permaflow_hold == meta::PermaflowHold::Released));
}

#[test]
fn sends_at_all_priorities_are_admitted_but_never_typed_while_permaflow_held() {
    let fixture = NexusFixture::new();
    resting_seat(&fixture);
    let at = address(Model::Sol);
    overridden(&fixture, meta::Input::HoldPermaflow(at.clone()));
    for message in [
        signal_flow::SendableMessage::Soft(signal_flow::SendableRequest::Notice("soft".into())),
        signal_flow::SendableMessage::MiddleAbrupt(signal_flow::SendableRequest::Order(
            "middle".into(),
        )),
        signal_flow::SendableMessage::HardAbrupt(signal_flow::SendableRequest::Order(
            "hard".into(),
        )),
    ] {
        let answer = fixture.nexus.dispatch(super::send_input(&at, message));
        assert!(
            matches!(answer, signal_flow::Output::SendAccepted(_)),
            "{answer:?}"
        );
        assert!(fixture.typed().is_none());
    }
    assert_eq!(stored(&fixture, Model::Sol).queue.0.len(), 3);
}

#[test]
fn hold_acknowledgment_waits_for_the_admitted_effect_to_end() {
    use crate::generated::overriding::{
        HeedsOverrides, SerializesPermaflowEffects, SerializesPermaflowHolds,
    };
    use crate::store::AnnouncesLaunchChanges;
    let fixture = NexusFixture::new();
    resting_seat(&fixture);
    let at = address(Model::Sol);
    let effect = fixture.nexus.waking.effect(at.clone());
    let changes = fixture.nexus.store.launch_changes.clone();
    let seen = changes.current();
    let (sent, received) = std::sync::mpsc::channel();
    std::thread::scope(|scope| {
        scope.spawn(|| {
            let result = fixture.nexus.establish_permaflow_hold(at.clone());
            sent.send(result).unwrap();
        });
        let changed = changes.until(
            seen,
            std::time::Instant::now() + std::time::Duration::from_secs(5),
        );
        let held = fixture.nexus.permaflow_held(at.clone());
        let waiting = matches!(
            received.try_recv(),
            Err(std::sync::mpsc::TryRecvError::Empty)
        );
        drop(effect);
        let answer = received.recv_timeout(std::time::Duration::from_secs(5));
        assert!(
            changed && held && waiting,
            "durable Hold precedes its acknowledgment"
        );
        assert!(matches!(answer, Ok(Ok(true))), "{answer:?}");
    });
}

#[test]
fn held_maintained_seat_stays_down_through_release_and_harness_reset() {
    use crate::store::successor::{OwesSuccessors, SuccessionCause, SuccessorIntent};
    let mut fixture = NexusFixture::new();
    let _seat = ended_claude(&fixture);
    let at = address(Model::Sol);
    fixture
        .nexus
        .store
        .seed_metaflow(metaflow(Model::Sol, State::Asleep, vec!["abc123"], vec![]));
    maintain(&fixture, at.clone());
    fixture
        .nexus
        .store
        .owe_successor(SuccessorIntent {
            address: at.clone(),
            predecessor: crate::generated::memory::Predecessor("abc123".into()),
            launch_request_id: signal_flow::LaunchRequestId("held-exit-successor".into()),
            succession_cause: SuccessionCause::Exit,
        })
        .unwrap();
    let world = fixture.fresh_claude_world();
    overridden(&fixture, meta::Input::HoldPermaflow(at.clone()));
    fixture.nexus.wake_due(at.clone());
    fixture.restarted();
    fixture.nexus.recover_wakes();
    assert_eq!(world.claude_starts(), 0, "{}", world.calls());
    assert_eq!(stored(&fixture, Model::Sol).state, State::Asleep);
    overridden(&fixture, meta::Input::ReleasePermaflow(at));
    assert_eq!(world.claude_starts(), 0, "{}", world.calls());
    assert_eq!(stored(&fixture, Model::Sol).state, State::Asleep);
}

#[test]
fn explicit_launch_is_parked_atomically_and_resumed_once_by_release() {
    use crate::generated::overriding::ParksHeldLaunches;
    use crate::launching::LaunchesFlows;
    use crate::store::ReadsLaunchAttempt;
    let mut fixture = NexusFixture::new();
    let seat = ended_claude(&fixture);
    let at = address(Model::Sol);
    fixture
        .nexus
        .store
        .seed_metaflow(metaflow(Model::Sol, State::Asleep, vec!["abc123"], vec![]));
    let world = fixture.fresh_claude_world();
    let mut profile = seat.profile;
    profile.launch_request_id = signal_flow::LaunchRequestId("held-explicit-launch".into());
    overridden(&fixture, meta::Input::HoldPermaflow(at.clone()));
    let pending = fixture
        .nexus
        .start(profile.clone(), signal_flow::Origin::Unbound);
    assert!(
        matches!(pending, signal_flow::Output::LaunchPending(_)),
        "{pending:?}"
    );
    let attempt = fixture
        .nexus
        .store
        .launch_attempt(&profile.launch_request_id.0)
        .unwrap()
        .unwrap();
    assert_eq!(
        attempt.launch_attempt_phase,
        signal_flow::LaunchAttemptPhase::Reserved
    );
    assert!(attempt.native_launch_intent_option.is_none());
    assert!(
        fixture
            .nexus
            .store
            .marked_held_launch(profile.launch_request_id.clone())
            .unwrap()
    );
    assert_eq!(world.claude_starts(), 0, "{}", world.calls());
    let replay = fixture
        .nexus
        .start(profile.clone(), signal_flow::Origin::Unbound);
    assert!(matches!(replay, signal_flow::Output::LaunchPending(_)));
    assert_eq!(fixture.nexus.store.held_launches().unwrap().len(), 1);
    let mut conflicting = profile.clone();
    conflicting.instruction_prompt.0.push_str(" changed");
    assert_eq!(
        fixture
            .nexus
            .start(conflicting, signal_flow::Origin::Unbound),
        signal_flow::Output::StartRejected(signal_flow::StartRejection::LaunchRequestConflict)
    );
    fixture.restarted();
    fixture.nexus.recover_wakes();
    assert_eq!(world.claude_starts(), 0);
    let refused =
        meta::Output::ParkedLaunchReleaseRejected(meta::ParkedLaunchReleaseRejected_Data {
            address: at.clone(),
            launch_request_id_vector: vec![profile.launch_request_id.clone()],
        });
    assert_eq!(
        overridden(&fixture, meta::Input::ReleasePermaflow(at.clone())),
        refused
    );
    assert_eq!(
        decide(
            &fixture,
            &at,
            meta::ParkedLaunchDisposition::Start,
            vec![signal_flow::LaunchRequestId("another-id".into())]
        ),
        refused
    );
    assert_eq!(world.claude_starts(), 0);
    // Simulate the crash immediately after the transaction commits but
    // before resume_permaflow can start the authorized request.
    use crate::store::overriding::DecidesParkedLaunches;
    use crate::store::unbegun_launch::TracksUnbegunLaunches;
    let release = meta::ParkedLaunchRelease {
        address: at.clone(),
        parked_launch_disposition: meta::ParkedLaunchDisposition::Start,
        launch_request_id_vector: vec![profile.launch_request_id.clone()],
    };
    assert_eq!(
        fixture
            .nexus
            .store
            .decide_launch_release(&at, Some(&release))
            .unwrap(),
        Ok(())
    );
    assert!(
        fixture
            .nexus
            .store
            .start_origin_proven(&profile.launch_request_id)
            .unwrap()
    );
    assert_eq!(world.claude_starts(), 0);
    fixture.restarted();
    fixture.nexus.recover_wakes();
    assert_eq!(world.claude_starts(), 1, "{}", world.calls());
    assert!(
        !fixture
            .nexus
            .store
            .marked_held_launch(profile.launch_request_id)
            .unwrap()
    );
    overridden(&fixture, meta::Input::ReleasePermaflow(at));
    assert_eq!(world.claude_starts(), 1, "{}", world.calls());
}

/// An old permit does not establish that its Claude helper had not
/// already run. None of the entry points may decide that uncertainty.
fn legacy_claude_permit_survives_recovery(
    fixture: &mut NexusFixture,
    profile: &signal_flow::LaunchProfile,
    world: &impl ReadsFreshWorld,
) {
    use crate::store::launch_reservation_owner::{
        KeepsLaunchReservationOwners, TracksLaunchClaims,
    };
    use crate::store::overriding::DecidesParkedLaunches;
    use crate::store::{ReadsLaunchAttempt, RecordsLaunchOutcome};

    let at = &profile.address;
    let id = &profile.launch_request_id;
    let attempt = fixture.nexus.store.launch_attempt(&id.0).unwrap().unwrap();
    assert_eq!(
        attempt.launch_attempt_phase,
        signal_flow::LaunchAttemptPhase::Reserved
    );
    assert!(attempt.native_launch_intent_option.is_none());
    let helper_log = fixture.directory.path().join("flow-id-calls");
    let before = std::fs::read_to_string(&helper_log).unwrap_or_default();
    fixture.restarted();
    let still_fenced = |fixture: &NexusFixture| {
        let store = &fixture.nexus.store;
        assert_eq!(
            store.launch_attempt(&id.0).unwrap().as_ref(),
            Some(&attempt)
        );
        assert!(store.launch_outcome(&id.0).unwrap().is_none());
        assert!(store.launch_claim(id).unwrap().is_none());
        assert!(store.reservation_for_launch(id).unwrap().is_none());
        assert!(store.start_permitted(id).unwrap());
        assert_eq!(
            std::fs::read_to_string(&helper_log).unwrap_or_default(),
            before
        );
        let calls = world.calls();
        assert!(
            !calls.lines().any(|line| {
                [
                    "workspace create",
                    "agent start",
                    "agent prompt",
                    "pane close",
                ]
                .iter()
                .any(|effect| line.contains(effect))
            }),
            "{calls}"
        );
    };
    fixture.nexus.recover_wakes();
    still_fenced(fixture);
    assert_eq!(
        fixture
            .nexus
            .dispatch(signal_flow::Input::StartProfile(profile.clone())),
        signal_flow::Output::LaunchPending(attempt.clone())
    );
    still_fenced(fixture);
    overridden(fixture, meta::Input::Hold);
    assert_eq!(
        overridden(fixture, meta::Input::Resume),
        meta::Output::Resumed
    );
    still_fenced(fixture);
    overridden(fixture, meta::Input::ReleasePermaflow(at.clone()));
    still_fenced(fixture);
    for disposition in [
        meta::ParkedLaunchDisposition::Start,
        meta::ParkedLaunchDisposition::Drop,
    ] {
        assert!(matches!(
            decide(fixture, at, disposition, vec![id.clone()]),
            meta::Output::ParkedLaunchReleaseRejected(_)
        ));
        still_fenced(fixture);
    }
}

#[test]
fn legacy_permitted_held_claude_reservation_stays_fenced() {
    use crate::generated::operation::{Operation, Outcome};
    use crate::generated::overriding::ParksHeldLaunches;
    use crate::herdr::reservation::CapturesFlowIdentity;
    use crate::launching::LaunchesFlows;
    use crate::performing::Performs;
    use crate::store::overriding::DecidesParkedLaunches;
    use crate::store::unbegun_launch::TracksUnbegunLaunches;

    let mut fixture = NexusFixture::new();
    let mut profile = ended_claude(&fixture).profile;
    let at = profile.address.clone();
    fixture
        .nexus
        .store
        .seed_metaflow(metaflow(Model::Sol, State::Asleep, vec!["abc123"], vec![]));
    let world = fixture.fresh_claude_world();
    profile.launch_request_id = signal_flow::LaunchRequestId("legacy-permitted-held".into());
    let id = &profile.launch_request_id;
    overridden(&fixture, meta::Input::HoldPermaflow(at.clone()));
    assert!(matches!(
        fixture
            .nexus
            .start(profile.clone(), signal_flow::Origin::Unbound),
        signal_flow::Output::LaunchPending(_)
    ));
    let store = &fixture.nexus.store;
    let release = meta::ParkedLaunchRelease {
        address: at,
        parked_launch_disposition: meta::ParkedLaunchDisposition::Start,
        launch_request_id_vector: vec![id.clone()],
    };
    assert_eq!(
        store
            .decide_launch_release(&release.address, Some(&release))
            .unwrap(),
        Ok(())
    );
    store.forget_unbegun_launch_for_fixture(id).unwrap();

    // An old helper really could complete before recording a Memory
    // owner. Leave its exact external marker and lane in that cut.
    let Outcome::Composed(launch) = fixture.nexus.perform(Operation::Compose(profile.clone()))
    else {
        panic!("the parked Claude launch must compose");
    };
    let prepared = fixture
        .nexus
        .herdr
        .prepare_flow_identity(&launch)
        .unwrap()
        .unwrap();
    let Ok(claim) = fixture.nexus.herdr.claim_prepared_flow_identity(&prepared) else {
        panic!("the fixture helper must create the exact legacy claim");
    };
    let root = std::path::Path::new(&claim.flows_root);
    let marker = root.join(format!(".{}.flow-id", claim.flow_id));
    let lane = root.join(&claim.flow_id);
    let marker_bytes = std::fs::read(&marker).unwrap();
    assert!(lane.is_dir());
    assert_eq!(
        std::fs::read_to_string(fixture.directory.path().join("flow-id-calls"))
            .unwrap()
            .lines()
            .count(),
        1,
        "the legacy helper actually claimed once"
    );
    legacy_claude_permit_survives_recovery(&mut fixture, &profile, &world);
    assert!(fixture.nexus.store.marked_held_launch(id.clone()).unwrap());
    assert_eq!(std::fs::read(&marker).unwrap(), marker_bytes);
    assert!(lane.is_dir());
}

#[test]
fn legacy_permitted_ordered_claude_reservation_stays_fenced() {
    use crate::generated::memory::{OrderedLaunch, OrderedReplacement, Predecessor, PromptSha256};
    use crate::generated::operation::{Operation, Outcome};
    use crate::performing::Performs;
    use crate::store::ReservesLaunchAttempt;
    use crate::store::ordered_replacement::{OrdersReplacements, ReplacementOrder};
    use crate::store::overriding::DecidesParkedLaunches;
    use crate::store::unbegun_launch::TracksUnbegunLaunches;

    let mut fixture = NexusFixture::new();
    let mut profile = ended_claude(&fixture).profile;
    resting_seat(&fixture);
    let world = fixture.fresh_claude_world();
    profile.launch_request_id = signal_flow::LaunchRequestId("legacy-permitted-order".into());
    profile.flow_id_option = Some(signal_flow::FlowId(CLAUDE_SEAT.into()));
    let origin = signal_flow::Origin::Unbound;
    let Outcome::Composed(launch) = fixture.nexus.perform(Operation::Compose(profile.clone()))
    else {
        panic!("the ordered Claude launch must compose");
    };
    let order = OrderedReplacement {
        address: profile.address.clone(),
        predecessor: Predecessor(CLAUDE_SEAT.into()),
        replacement_order: ReplacementOrder::Launch(Box::new(OrderedLaunch {
            launch_profile: profile.clone(),
            origin: origin.clone(),
            prompt_sha256: PromptSha256(launch.first_prompt_payload.prompt_sha256.0.clone()),
        })),
    };
    let store = &fixture.nexus.store;
    store.order_replacement(order.clone()).unwrap();
    assert!(matches!(
        store.reserve_launch_attempt(&launch, origin).unwrap(),
        signal_flow::LaunchAttemptReservation::Reserved(_)
    ));
    store
        .forget_unbegun_launch_for_fixture(&profile.launch_request_id)
        .unwrap();
    assert!(store.start_permitted(&profile.launch_request_id).unwrap());
    assert!(
        !store
            .ordered_launch_admitted(&profile.launch_request_id)
            .unwrap()
    );

    legacy_claude_permit_survives_recovery(&mut fixture, &profile, &world);
    assert_eq!(
        fixture
            .nexus
            .store
            .ordered_replacement(&profile.address)
            .unwrap(),
        Some(order.clone())
    );
    // Neither a generic cleanup nor an overwrite may reinterpret this
    // proof-less Reserved row as a current untouched order.
    fixture
        .nexus
        .store
        .forget_ordered_replacement(&order)
        .unwrap();
    let mut replacement_profile = profile.clone();
    replacement_profile.launch_request_id =
        signal_flow::LaunchRequestId("replacement-of-legacy-order".into());
    assert!(
        fixture
            .nexus
            .store
            .order_replacement(OrderedReplacement {
                address: replacement_profile.address.clone(),
                predecessor: Predecessor(CLAUDE_SEAT.into()),
                replacement_order: ReplacementOrder::Launch(Box::new(OrderedLaunch {
                    launch_profile: replacement_profile,
                    origin: signal_flow::Origin::Unbound,
                    prompt_sha256: PromptSha256(String::new()),
                })),
            })
            .is_err()
    );
    assert_eq!(
        fixture
            .nexus
            .store
            .ordered_replacement(&profile.address)
            .unwrap(),
        Some(order)
    );
    assert!(
        fixture
            .nexus
            .store
            .start_permitted(&profile.launch_request_id)
            .unwrap()
    );
}

#[test]
fn current_untouched_order_retirement_is_exact_and_atomic() {
    use crate::generated::memory::{
        OrderedLaunch, OrderedReplacement, Predecessor, PromptSha256, SuccessionCause,
        SuccessorIntent,
    };
    use crate::store::ordered_replacement::{OrdersReplacements, ReplacementOrder};
    use crate::store::overriding::DecidesParkedLaunches;
    use crate::store::successor::OwesSuccessors;
    use crate::store::unbegun_launch::TracksUnbegunLaunches;

    let fixture = NexusFixture::new();
    resting_seat(&fixture);
    let mut first_profile = ended_claude(&fixture).profile;
    first_profile.launch_request_id = signal_flow::LaunchRequestId("ordered-retired-a".into());
    first_profile.flow_id_option = Some(signal_flow::FlowId(CLAUDE_SEAT.into()));
    let ordered = |profile: signal_flow::LaunchProfile| OrderedReplacement {
        address: profile.address.clone(),
        predecessor: Predecessor(CLAUDE_SEAT.into()),
        replacement_order: ReplacementOrder::Launch(Box::new(OrderedLaunch {
            launch_profile: profile,
            origin: signal_flow::Origin::Unbound,
            prompt_sha256: PromptSha256(String::new()),
        })),
    };
    let first = ordered(first_profile.clone());
    let store = &fixture.nexus.store;
    store.order_replacement(first.clone()).unwrap();
    assert!(
        store
            .start_origin_proven(&first_profile.launch_request_id)
            .unwrap()
    );
    assert!(
        store
            .start_permitted(&first_profile.launch_request_id)
            .unwrap()
    );
    store
        .owe_successor(SuccessorIntent {
            address: first_profile.address.clone(),
            predecessor: Predecessor(CLAUDE_SEAT.into()),
            succession_cause: SuccessionCause::Replace,
            launch_request_id: first_profile.launch_request_id.clone(),
        })
        .unwrap();

    let mut second_profile = first_profile.clone();
    second_profile.launch_request_id = signal_flow::LaunchRequestId("ordered-retired-b".into());
    let second = ordered(second_profile.clone());
    store.order_replacement(second.clone()).unwrap();
    store.forget_ordered_replacement(&first).unwrap();
    assert!(
        store
            .unbegun_launch(&first_profile.launch_request_id)
            .unwrap()
            .is_none()
    );
    assert!(
        !store
            .start_permitted(&first_profile.launch_request_id)
            .unwrap()
    );
    assert!(
        store
            .successor_intent(&first_profile.address)
            .unwrap()
            .is_none()
    );
    assert_eq!(
        store.ordered_replacement(&second_profile.address).unwrap(),
        Some(second.clone())
    );
    assert!(
        store
            .start_origin_proven(&second_profile.launch_request_id)
            .unwrap()
    );
    assert!(
        store
            .start_permitted(&second_profile.launch_request_id)
            .unwrap()
    );

    let other_request = signal_flow::LaunchRequestId("other-successor-custody".into());
    store
        .owe_successor(SuccessorIntent {
            address: second_profile.address.clone(),
            predecessor: Predecessor(CLAUDE_SEAT.into()),
            succession_cause: SuccessionCause::Replace,
            launch_request_id: other_request.clone(),
        })
        .unwrap();
    store.forget_ordered_replacement(&second).unwrap();
    assert!(
        store
            .ordered_replacement(&second_profile.address)
            .unwrap()
            .is_none()
    );
    assert!(
        store
            .unbegun_launch(&second_profile.launch_request_id)
            .unwrap()
            .is_none()
    );
    assert!(
        !store
            .start_permitted(&second_profile.launch_request_id)
            .unwrap()
    );
    assert_eq!(
        store
            .successor_intent(&second_profile.address)
            .unwrap()
            .map(|intent| intent.launch_request_id),
        Some(other_request)
    );
}

#[test]
fn begun_order_retires_without_retiring_launch_custody() {
    use crate::generated::memory::{
        OrderedLaunch, OrderedReplacement, Predecessor, PromptSha256, SuccessionCause,
        SuccessorIntent,
    };
    use crate::generated::operation::{Operation, Outcome};
    use crate::performing::Performs;
    use crate::store::ordered_replacement::{OrdersReplacements, ReplacementOrder};
    use crate::store::overriding::DecidesParkedLaunches;
    use crate::store::successor::OwesSuccessors;
    use crate::store::unbegun_launch::TracksUnbegunLaunches;
    use crate::store::{RecordsNativeLaunchIntent, ReservesLaunchAttempt};

    let fixture = NexusFixture::new();
    resting_seat(&fixture);
    let mut profile = ended_claude(&fixture).profile;
    profile.launch_request_id = signal_flow::LaunchRequestId("begun-ordered-launch".into());
    profile.flow_id_option = Some(signal_flow::FlowId(CLAUDE_SEAT.into()));
    let origin = signal_flow::Origin::Unbound;
    let Outcome::Composed(composed) = fixture.nexus.perform(Operation::Compose(profile.clone()))
    else {
        panic!("the ordered launch must compose");
    };
    let order = OrderedReplacement {
        address: profile.address.clone(),
        predecessor: Predecessor(CLAUDE_SEAT.into()),
        replacement_order: ReplacementOrder::Launch(Box::new(OrderedLaunch {
            launch_profile: profile.clone(),
            origin: origin.clone(),
            prompt_sha256: PromptSha256(composed.first_prompt_payload.prompt_sha256.0.clone()),
        })),
    };
    let store = &fixture.nexus.store;
    store.order_replacement(order.clone()).unwrap();
    store.reserve_launch_attempt(&composed, origin).unwrap();
    assert!(
        store
            .record_native_launch_intent(signal_flow::NativeLaunchIntent {
                launch_request_id: profile.launch_request_id.clone(),
                prompt_sha256: composed.first_prompt_payload.prompt_sha256.clone(),
                harness_kind: signal_flow::HarnessKind::Claude,
                model_name: profile.model_name.clone(),
                effort: profile.effort.clone(),
                system_prompt_sha256: composed.system_prompt.system_prompt_sha256.clone(),
                prompt_sha256_vector: composed
                    .first_prompt_payload
                    .prompt_part_vector
                    .iter()
                    .map(|part| part.prompt_sha256.clone())
                    .collect(),
            })
            .unwrap()
    );
    store.restore_ordered_unbegun_for_fixture(&order).unwrap();
    assert!(
        store
            .unbegun_launch(&profile.launch_request_id)
            .unwrap()
            .is_some(),
        "the historical Codex cut retains its exact Ordered proof"
    );
    store
        .owe_successor(SuccessorIntent {
            address: profile.address.clone(),
            predecessor: Predecessor(CLAUDE_SEAT.into()),
            succession_cause: SuccessionCause::Replace,
            launch_request_id: profile.launch_request_id.clone(),
        })
        .unwrap();

    store.forget_ordered_replacement(&order).unwrap();
    assert!(
        store
            .ordered_replacement(&profile.address)
            .unwrap()
            .is_none()
    );
    assert!(
        store
            .unbegun_launch(&profile.launch_request_id)
            .unwrap()
            .is_some(),
        "begun launch custody is preserved"
    );
    assert!(store.start_permitted(&profile.launch_request_id).unwrap());
    assert_eq!(
        store
            .successor_intent(&profile.address)
            .unwrap()
            .map(|intent| intent.launch_request_id),
        Some(profile.launch_request_id)
    );
}

#[test]
fn lost_predecessor_settles_only_an_exact_plain_ordered_reservation() {
    use crate::generated::memory::{
        LaunchOutcome, OrderedLaunch, OrderedReplacement, Predecessor, PromptSha256,
        SuccessionCause, SuccessorIntent,
    };
    use crate::generated::operation::{Operation, Outcome};
    use crate::performing::Performs;
    use crate::send_tool::KeepsLaunchEffects;
    use crate::store::ordered_replacement::{OrdersReplacements, ReplacementOrder};
    use crate::store::overriding::DecidesParkedLaunches;
    use crate::store::successor::OwesSuccessors;
    use crate::store::unbegun_launch::TracksUnbegunLaunches;
    use crate::store::{ReadsLaunchAttempt, RecordsLaunchOutcome, ReservesLaunchAttempt};
    use crate::waking::{HoldsWakingMetaflows, WaitsForRestToReplace};

    for other_successor in [false, true] {
        let mut fixture = NexusFixture::new();
        resting_seat(&fixture);
        let world = fixture.fresh_claude_world();
        let mut profile = ended_claude(&fixture).profile;
        profile.launch_request_id = signal_flow::LaunchRequestId(format!(
            "lost-predecessor-ordered-{}",
            if other_successor { "other" } else { "exact" }
        ));
        profile.flow_id_option = Some(signal_flow::FlowId(CLAUDE_SEAT.into()));
        let origin = signal_flow::Origin::Unbound;
        let Outcome::Composed(composed) =
            fixture.nexus.perform(Operation::Compose(profile.clone()))
        else {
            panic!("the ordered launch must compose");
        };
        let order = OrderedReplacement {
            address: profile.address.clone(),
            predecessor: Predecessor(CLAUDE_SEAT.into()),
            replacement_order: ReplacementOrder::Launch(Box::new(OrderedLaunch {
                launch_profile: profile.clone(),
                origin: origin.clone(),
                prompt_sha256: PromptSha256(composed.first_prompt_payload.prompt_sha256.0.clone()),
            })),
        };
        let store = &fixture.nexus.store;
        store.order_replacement(order.clone()).unwrap();
        assert!(matches!(
            store.reserve_launch_attempt(&composed, origin).unwrap(),
            signal_flow::LaunchAttemptReservation::Reserved(_)
        ));
        let successor_request = if other_successor {
            signal_flow::LaunchRequestId("other-request-still-owed".into())
        } else {
            profile.launch_request_id.clone()
        };
        store
            .owe_successor(SuccessorIntent {
                address: profile.address.clone(),
                predecessor: Predecessor(CLAUDE_SEAT.into()),
                succession_cause: SuccessionCause::Replace,
                launch_request_id: successor_request.clone(),
            })
            .unwrap();
        store.seed_metaflow(metaflow(
            Model::Sol,
            State::Asleep,
            vec![CLAUDE_SEAT],
            vec![],
        ));

        fixture.restarted();
        let wake_lease =
            (!other_successor).then(|| fixture.nexus.waking.hold(&profile.address).unwrap());
        let effect_lease = other_successor.then(|| {
            fixture
                .nexus
                .launch_calls
                .try_effect(&profile.launch_request_id.0)
                .unwrap()
        });
        fixture.nexus.recover_ordered_replacements();
        assert_eq!(
            fixture
                .nexus
                .store
                .ordered_replacement(&profile.address)
                .unwrap(),
            Some(order.clone()),
            "either live gate blocks predecessor-loss settlement"
        );
        assert!(
            fixture
                .nexus
                .store
                .launch_outcome(&profile.launch_request_id.0)
                .unwrap()
                .is_none()
        );
        drop(wake_lease);
        drop(effect_lease);
        fixture.nexus.recover_ordered_replacements();
        fixture.nexus.recover_ordered_replacements();

        let store = &fixture.nexus.store;
        assert_eq!(world.claude_starts(), 0, "{}", world.calls());
        assert_eq!(store.ordered_replacement(&profile.address).unwrap(), None);
        assert!(
            store
                .unbegun_launch(&profile.launch_request_id)
                .unwrap()
                .is_none()
        );
        assert!(!store.start_permitted(&profile.launch_request_id).unwrap());
        let attempt = store
            .launch_attempt(&profile.launch_request_id.0)
            .unwrap()
            .expect("the Reserved attempt remains as terminal history");
        assert_eq!(
            attempt.launch_attempt_phase,
            signal_flow::LaunchAttemptPhase::Reserved
        );
        assert_eq!(attempt.launch_profile, profile);
        assert_eq!(
            store.launch_outcome(&attempt.launch_request_id.0).unwrap(),
            Some(LaunchOutcome::StartRejected(
                signal_flow::StartRejection::StartRequired
            ))
        );
        assert_eq!(
            store
                .successor_intent(&attempt.launch_profile.address)
                .unwrap()
                .map(|intent| intent.launch_request_id),
            other_successor.then_some(successor_request)
        );
    }
}

#[test]
fn lost_predecessor_keeps_a_held_ordered_reservation_whole() {
    use crate::generated::memory::{
        OrderedLaunch, OrderedReplacement, Predecessor, PromptSha256, SuccessionCause,
        SuccessorIntent,
    };
    use crate::generated::operation::{LaunchReservation, Operation, Outcome};
    use crate::generated::overriding::ParksHeldLaunches;
    use crate::performing::Performs;
    use crate::store::RecordsLaunchOutcome;
    use crate::store::ordered_replacement::{OrdersReplacements, ReplacementOrder};
    use crate::store::overriding::DecidesParkedLaunches;
    use crate::store::successor::OwesSuccessors;
    use crate::store::unbegun_launch::TracksUnbegunLaunches;
    use crate::waking::WaitsForRestToReplace;

    let mut fixture = NexusFixture::new();
    resting_seat(&fixture);
    let world = fixture.fresh_claude_world();
    let mut profile = ended_claude(&fixture).profile;
    profile.launch_request_id = signal_flow::LaunchRequestId("lost-predecessor-held-order".into());
    profile.flow_id_option = Some(signal_flow::FlowId(CLAUDE_SEAT.into()));
    let origin = signal_flow::Origin::Unbound;
    let Outcome::Composed(composed) = fixture.nexus.perform(Operation::Compose(profile.clone()))
    else {
        panic!("the ordered launch must compose");
    };
    let order = OrderedReplacement {
        address: profile.address.clone(),
        predecessor: Predecessor(CLAUDE_SEAT.into()),
        replacement_order: ReplacementOrder::Launch(Box::new(OrderedLaunch {
            launch_profile: profile.clone(),
            origin: origin.clone(),
            prompt_sha256: PromptSha256(composed.first_prompt_payload.prompt_sha256.0.clone()),
        })),
    };
    let store = &fixture.nexus.store;
    store.order_replacement(order.clone()).unwrap();
    assert!(matches!(
        store
            .park_held_launch(LaunchReservation {
                composed_launch: composed,
                origin,
            })
            .unwrap(),
        signal_flow::LaunchAttemptReservation::Reserved(_)
    ));
    store
        .owe_successor(SuccessorIntent {
            address: profile.address.clone(),
            predecessor: Predecessor(CLAUDE_SEAT.into()),
            succession_cause: SuccessionCause::Replace,
            launch_request_id: profile.launch_request_id.clone(),
        })
        .unwrap();
    store.seed_metaflow(metaflow(
        Model::Sol,
        State::Asleep,
        vec![CLAUDE_SEAT],
        vec![],
    ));

    fixture.restarted();
    fixture.nexus.recover_ordered_replacements();
    fixture.nexus.recover_ordered_replacements();

    let store = &fixture.nexus.store;
    assert_eq!(world.claude_starts(), 0, "{}", world.calls());
    assert_eq!(
        store.ordered_replacement(&profile.address).unwrap(),
        Some(order)
    );
    assert!(
        store
            .unbegun_launch(&profile.launch_request_id)
            .unwrap()
            .is_some()
    );
    assert!(store.start_permitted(&profile.launch_request_id).unwrap());
    assert!(
        store
            .marked_held_launch(profile.launch_request_id.clone())
            .unwrap()
    );
    assert!(
        store
            .launch_outcome(&profile.launch_request_id.0)
            .unwrap()
            .is_none()
    );
    assert_eq!(
        store
            .successor_intent(&profile.address)
            .unwrap()
            .map(|intent| intent.launch_request_id),
        Some(profile.launch_request_id)
    );
}

#[test]
fn an_exact_live_ordered_admission_blocks_generic_retirement() {
    use crate::generated::memory::{OrderedLaunch, OrderedReplacement, Predecessor, PromptSha256};
    use crate::generated::operation::{Operation, Outcome};
    use crate::performing::Performs;
    use crate::store::ReservesLaunchAttempt;
    use crate::store::launch_reservation_owner::TracksLaunchClaims;
    use crate::store::ordered_replacement::{OrdersReplacements, ReplacementOrder};
    use crate::store::overriding::DecidesParkedLaunches;
    use crate::store::unbegun_launch::TracksUnbegunLaunches;

    let fixture = NexusFixture::new();
    resting_seat(&fixture);
    let mut profile = ended_claude(&fixture).profile;
    profile.launch_request_id = signal_flow::LaunchRequestId("live-ordered-admission".into());
    profile.flow_id_option = Some(signal_flow::FlowId(CLAUDE_SEAT.into()));
    let origin = signal_flow::Origin::Unbound;
    let Outcome::Composed(composed) = fixture.nexus.perform(Operation::Compose(profile.clone()))
    else {
        panic!("the ordered launch must compose");
    };
    let order = OrderedReplacement {
        address: profile.address.clone(),
        predecessor: Predecessor(CLAUDE_SEAT.into()),
        replacement_order: ReplacementOrder::Launch(Box::new(OrderedLaunch {
            launch_profile: profile.clone(),
            origin: origin.clone(),
            prompt_sha256: PromptSha256(composed.first_prompt_payload.prompt_sha256.0.clone()),
        })),
    };
    let store = &fixture.nexus.store;
    store.order_replacement(order.clone()).unwrap();
    assert!(matches!(
        store.reserve_launch_attempt(&composed, origin).unwrap(),
        signal_flow::LaunchAttemptReservation::Reserved(_)
    ));
    store.forget_ordered_replacement(&order).unwrap();
    assert_eq!(
        store.ordered_replacement(&profile.address).unwrap(),
        Some(order.clone())
    );
    assert!(
        store
            .unbegun_launch(&profile.launch_request_id)
            .unwrap()
            .is_some()
    );
    assert!(store.start_permitted(&profile.launch_request_id).unwrap());

    store
        .begin_launch_claim(
            &profile.launch_request_id,
            &signal_flow::NativeSessionId("live-ordered-session".into()),
            "/tmp/live-ordered-root",
        )
        .unwrap();
    store.forget_ordered_replacement(&order).unwrap();
    assert_eq!(
        store.ordered_replacement(&profile.address).unwrap(),
        Some(order)
    );
    assert!(
        store
            .launch_claim(&profile.launch_request_id)
            .unwrap()
            .is_some()
    );
    assert!(store.start_permitted(&profile.launch_request_id).unwrap());
}

#[test]
fn a_retired_order_grants_no_stale_reserve_begin_or_intent_authority() {
    use crate::generated::memory::{
        OrderedLaunch, OrderedReplacement, Predecessor, PromptSha256, SuccessionCause,
        SuccessorIntent,
    };
    use crate::generated::operation::{LaunchReservation, Operation, Outcome};
    use crate::performing::{Performs, PerformsInParts};
    use crate::store::ReadsLaunchAttempt;
    use crate::store::ordered_replacement::{OrdersReplacements, ReplacementOrder};
    use crate::store::successor::OwesSuccessors;
    use crate::store::unbegun_launch::TracksUnbegunLaunches;
    use crate::waking::WaitsForRestToReplace;

    let mut fixture = NexusFixture::new();
    resting_seat(&fixture);
    let world = fixture.fresh_claude_world();
    let mut profile = ended_claude(&fixture).profile;
    profile.launch_request_id = signal_flow::LaunchRequestId("retired-ordered-authority".into());
    profile.flow_id_option = Some(signal_flow::FlowId(CLAUDE_SEAT.into()));
    let origin = signal_flow::Origin::Unbound;
    let Outcome::Composed(composed) = fixture.nexus.perform(Operation::Compose(profile.clone()))
    else {
        panic!("the ordered launch must compose");
    };
    let order = OrderedReplacement {
        address: profile.address.clone(),
        predecessor: Predecessor(CLAUDE_SEAT.into()),
        replacement_order: ReplacementOrder::Launch(Box::new(OrderedLaunch {
            launch_profile: profile.clone(),
            origin: origin.clone(),
            prompt_sha256: PromptSha256(composed.first_prompt_payload.prompt_sha256.0.clone()),
        })),
    };
    let store = &fixture.nexus.store;
    store.order_replacement(order.clone()).unwrap();
    store.forget_ordered_replacement(&order).unwrap();
    assert_eq!(store.ordered_replacement(&profile.address).unwrap(), None);
    let other_request = signal_flow::LaunchRequestId("stale-order-other-successor".into());
    store
        .owe_successor(SuccessorIntent {
            address: profile.address.clone(),
            predecessor: Predecessor("other-predecessor".into()),
            succession_cause: SuccessionCause::Replace,
            launch_request_id: other_request.clone(),
        })
        .unwrap();
    assert_eq!(
        fixture
            .nexus
            .replace_owed_with_order(profile.clone(), origin.clone(), Some(&order)),
        signal_flow::Output::ReplaceRejected(signal_flow::ReplaceRejection::LaunchRefused(
            signal_flow::StartRejection::LaunchRequestConflict
        ))
    );
    assert_eq!(
        store
            .successor_intent(&profile.address)
            .unwrap()
            .map(|intent| intent.launch_request_id),
        Some(other_request)
    );

    let Outcome::Reserved(reserved) = PerformsInParts::reserve(
        &fixture.nexus,
        LaunchReservation {
            composed_launch: composed.clone(),
            origin: origin.clone(),
        },
        Some(&order),
    ) else {
        panic!("the stale ordered Reserve must return its typed conflict");
    };
    assert_eq!(
        reserved.launch_attempt_reservation,
        signal_flow::LaunchAttemptReservation::Conflict
    );
    store.restore_ordered_unbegun_for_fixture(&order).unwrap();
    let Outcome::Reserved(implicit) = PerformsInParts::reserve(
        &fixture.nexus,
        LaunchReservation {
            composed_launch: composed.clone(),
            origin,
        },
        None,
    ) else {
        panic!("a stale implicit Ordered proof must return its typed conflict");
    };
    assert_eq!(
        implicit.launch_attempt_reservation,
        signal_flow::LaunchAttemptReservation::Conflict
    );
    assert!(
        PerformsInParts::begin_claim_with_order(
            &fixture.nexus,
            &profile.launch_request_id,
            &signal_flow::NativeSessionId("stale-ordered-session".into()),
            "/tmp/stale-ordered-root",
            None,
        )
        .is_err()
    );
    assert!(matches!(
        PerformsInParts::record_intent_with_order(
            &fixture.nexus,
            signal_flow::NativeLaunchIntent {
                launch_request_id: profile.launch_request_id.clone(),
                prompt_sha256: composed.first_prompt_payload.prompt_sha256.clone(),
                harness_kind: signal_flow::HarnessKind::Claude,
                model_name: profile.model_name.clone(),
                effort: profile.effort.clone(),
                system_prompt_sha256: composed.system_prompt.system_prompt_sha256.clone(),
                prompt_sha256_vector: composed
                    .first_prompt_payload
                    .prompt_part_vector
                    .iter()
                    .map(|part| part.prompt_sha256.clone())
                    .collect(),
            },
            None,
        ),
        Outcome::Failed(_)
    ));
    assert!(
        store
            .launch_attempt(&profile.launch_request_id.0)
            .unwrap()
            .is_none()
    );
    assert_eq!(world.claude_starts(), 0, "{}", world.calls());
}

#[test]
fn ended_current_predecessor_blocks_explicit_and_implicit_ordered_reserve_and_park() {
    use crate::generated::memory::{OrderedLaunch, OrderedReplacement, Predecessor, PromptSha256};
    use crate::generated::operation::{LaunchReservation, Operation, Outcome};
    use crate::performing::{Performs, PerformsInParts};
    use crate::store::ReadsLaunchAttempt;
    use crate::store::current_seat::RecordsCurrentSeats;
    use crate::store::ordered_replacement::{OrdersReplacements, ReplacementOrder};
    use crate::store::unbegun_launch::TracksUnbegunLaunches;

    let profile_fixture = NexusFixture::new();
    let mut profile = ended_claude(&profile_fixture).profile;
    profile.launch_request_id = signal_flow::LaunchRequestId("ended-before-ordered-reserve".into());
    profile.flow_id_option = Some(signal_flow::FlowId(CLAUDE_SEAT.into()));

    let fixture = NexusFixture::new();
    fixture.declare_launch_session("fixture-session");
    resting_seat(&fixture);
    let origin = signal_flow::Origin::Unbound;
    let Outcome::Composed(composed) = fixture.nexus.perform(Operation::Compose(profile.clone()))
    else {
        panic!("the ordered launch must compose");
    };
    let order = OrderedReplacement {
        address: profile.address.clone(),
        predecessor: Predecessor(CLAUDE_SEAT.into()),
        replacement_order: ReplacementOrder::Launch(Box::new(OrderedLaunch {
            launch_profile: profile.clone(),
            origin: origin.clone(),
            prompt_sha256: PromptSha256(composed.first_prompt_payload.prompt_sha256.0.clone()),
        })),
    };
    let store = &fixture.nexus.store;
    store.order_replacement(order.clone()).unwrap();
    store
        .record_observation(
            CLAUDE_SEAT,
            Some(crate::generated::memory::SeatStanding::Ended),
        )
        .unwrap();
    assert!(matches!(
        stored(&fixture, Model::Sol).state,
        State::Awake(ref id) if id.0 == CLAUDE_SEAT
    ));
    assert_eq!(
        store
            .flow_node(CLAUDE_SEAT)
            .unwrap()
            .unwrap()
            .flow_lifecycle,
        signal_flow::FlowLifecycle::Active
    );

    for supplied in [Some(&order), None] {
        for parked in [false, true] {
            let reservation = LaunchReservation {
                composed_launch: composed.clone(),
                origin: origin.clone(),
            };
            let outcome = if parked {
                PerformsInParts::park_with_order(&fixture.nexus, reservation, supplied)
            } else {
                PerformsInParts::reserve(&fixture.nexus, reservation, supplied)
            };
            let Outcome::Reserved(reserved) = outcome else {
                panic!("Ended authority must return a typed reservation conflict: {outcome:?}");
            };
            assert_eq!(
                reserved.launch_attempt_reservation,
                signal_flow::LaunchAttemptReservation::Conflict
            );
        }
    }
    assert!(
        store
            .launch_attempt(&profile.launch_request_id.0)
            .unwrap()
            .is_none()
    );
    assert_eq!(
        store.ordered_replacement(&profile.address).unwrap(),
        Some(order)
    );
    assert!(
        store
            .unbegun_launch(&profile.launch_request_id)
            .unwrap()
            .is_some()
    );
}

#[test]
fn ended_after_ordered_reserve_blocks_begin_and_intent_but_live_controls_cross_once() {
    use crate::generated::memory::{OrderedLaunch, OrderedReplacement, Predecessor, PromptSha256};
    use crate::generated::operation::{LaunchReservation, Operation, Outcome};
    use crate::herdr::reservation::CapturesFlowIdentity;
    use crate::performing::{Performs, PerformsInParts};
    use crate::store::current_seat::RecordsCurrentSeats;
    use crate::store::launch_reservation_owner::{
        ClaimAttemptPhase, KeepsLaunchReservationOwners, TracksLaunchClaims,
    };
    use crate::store::ordered_replacement::{OrdersReplacements, ReplacementOrder};
    use crate::store::unbegun_launch::TracksUnbegunLaunches;
    use crate::store::{ReadsLaunchAttempt, ReservesLaunchAttempt};

    use signal_flow::HarnessKind::{Claude, Codex};

    for (ended, explicit) in [(true, true), (true, false), (false, true), (false, false)] {
        for (step, intent_harness) in [
            ("begin", None),
            ("codex-intent", Some(Codex)),
            ("held-claude-intent", Some(Claude)),
        ] {
            let profile_fixture = NexusFixture::new();
            let mut profile = ended_claude(&profile_fixture).profile;
            profile.launch_request_id = signal_flow::LaunchRequestId(format!(
                "ordered-{}-{}-{}",
                if ended { "ended" } else { "live" },
                step,
                if explicit { "explicit" } else { "implicit" }
            ));
            profile.flow_id_option = Some(signal_flow::FlowId(CLAUDE_SEAT.into()));

            let fixture = NexusFixture::new();
            fixture.declare_launch_session("fixture-session");
            resting_seat(&fixture);
            if matches!(intent_harness, Some(Codex)) {
                profile.model_name = flow_ethos::ModelName("fixture-model".into());
            }
            fixture.configure_model_of(&profile);
            let origin = signal_flow::Origin::Unbound;
            let Outcome::Composed(composed) =
                fixture.nexus.perform(Operation::Compose(profile.clone()))
            else {
                panic!("the ordered launch must compose");
            };
            let is_begin = intent_harness.is_none();
            assert_eq!(
                &composed.harness_kind,
                intent_harness.as_ref().unwrap_or(&Claude)
            );
            let order = OrderedReplacement {
                address: profile.address.clone(),
                predecessor: Predecessor(CLAUDE_SEAT.into()),
                replacement_order: ReplacementOrder::Launch(Box::new(OrderedLaunch {
                    launch_profile: profile.clone(),
                    origin: origin.clone(),
                    prompt_sha256: PromptSha256(
                        composed.first_prompt_payload.prompt_sha256.0.clone(),
                    ),
                })),
            };
            let store = &fixture.nexus.store;
            store.order_replacement(order.clone()).unwrap();
            assert!(matches!(
                store
                    .reserve_launch_attempt(&composed, origin.clone())
                    .unwrap(),
                signal_flow::LaunchAttemptReservation::Reserved(_)
            ));
            let supplied = explicit.then_some(&order);
            let replay = (!explicit).then_some(&order);
            let held = if matches!(intent_harness, Some(Claude)) {
                fixture.claims_flow_ids();
                let Outcome::Reserved(reserved) = PerformsInParts::reserve(
                    &fixture.nexus,
                    LaunchReservation {
                        composed_launch: composed.clone(),
                        origin,
                    },
                    supplied,
                ) else {
                    panic!("the live ordered Claude claim must be admitted");
                };
                let held = reserved
                    .flow_id_option
                    .expect("the fixture FlowId was claimed");
                assert!(matches!(
                    store.launch_claim(&profile.launch_request_id).unwrap(),
                    Some(claim) if claim.phase == ClaimAttemptPhase::Held(held.clone())
                ));
                Some(held)
            } else {
                None
            };
            if ended {
                store
                    .record_observation(
                        CLAUDE_SEAT,
                        Some(crate::generated::memory::SeatStanding::Ended),
                    )
                    .unwrap();
            }

            if let Some(harness_kind) = intent_harness {
                let intent = signal_flow::NativeLaunchIntent {
                    launch_request_id: profile.launch_request_id.clone(),
                    prompt_sha256: composed.first_prompt_payload.prompt_sha256.clone(),
                    harness_kind,
                    model_name: profile.model_name.clone(),
                    effort: profile.effort.clone(),
                    system_prompt_sha256: composed.system_prompt.system_prompt_sha256.clone(),
                    prompt_sha256_vector: composed
                        .first_prompt_payload
                        .prompt_part_vector
                        .iter()
                        .map(|part| part.prompt_sha256.clone())
                        .collect(),
                };
                let outcome = PerformsInParts::record_intent_with_order(
                    &fixture.nexus,
                    intent.clone(),
                    supplied,
                );
                assert_eq!(outcome == Outcome::Recorded, !ended, "{outcome:?}");
                let repeated = PerformsInParts::record_intent_with_order(
                    &fixture.nexus,
                    intent.clone(),
                    replay,
                );
                assert_ne!(repeated, Outcome::Recorded);
                assert_eq!(
                    store
                        .launch_attempt(&profile.launch_request_id.0)
                        .unwrap()
                        .unwrap()
                        .native_launch_intent_option,
                    (!ended).then_some(intent)
                );
            } else {
                let prepared = fixture
                    .nexus
                    .herdr
                    .prepare_flow_identity(&composed)
                    .unwrap()
                    .expect("the Claude reservation has an exact prepared identity");
                let session = signal_flow::NativeSessionId(prepared.native_session_id);
                let begun = PerformsInParts::begin_claim_with_order(
                    &fixture.nexus,
                    &profile.launch_request_id,
                    &session,
                    &prepared.flows_root,
                    supplied,
                );
                assert_eq!(begun.is_ok(), !ended, "{begun:?}");
                let repeated = PerformsInParts::begin_claim_with_order(
                    &fixture.nexus,
                    &profile.launch_request_id,
                    &session,
                    &prepared.flows_root,
                    replay,
                );
                assert!(repeated.is_err(), "{repeated:?}");
                let claim = store.launch_claim(&profile.launch_request_id).unwrap();
                if ended {
                    assert!(claim.is_none(), "{claim:?}");
                } else {
                    let claim = claim.expect("one surviving claim");
                    assert_eq!(claim.phase, ClaimAttemptPhase::Begun);
                    assert_eq!(claim.native_session_id, session);
                }
            }
            if let Some(held) = held {
                assert!(matches!(
                    store.launch_claim(&profile.launch_request_id).unwrap(),
                    Some(claim) if claim.phase == ClaimAttemptPhase::Held(held.clone())
                ));
                assert_eq!(
                    store
                        .reservation_for_launch(&profile.launch_request_id)
                        .unwrap()
                        .expect("Intent cannot dissolve held Claude custody")
                        .flow_id,
                    held
                );
            }
            assert_eq!(
                store
                    .unbegun_launch(&profile.launch_request_id)
                    .unwrap()
                    .is_some(),
                ended || is_begin,
                "Begin retains ordered origin; Intent consumes it"
            );
        }
    }
}

#[test]
fn held_refresh_records_the_order_without_replacing_the_resting_flow() {
    use crate::generated::memory::RefreshCaller;
    use crate::store::ordered_replacement::{OrdersReplacements, ReplacementOrder};
    use crate::waking::RefreshesMetaflows;
    let fixture = NexusFixture::new();
    resting_seat(&fixture);
    let at = address(Model::Sol);
    super::refresh_and_compaction::kept_for_refresh(&fixture, &at, CLAUDE_SEAT, "fixture");

    overridden(&fixture, meta::Input::HoldPermaflow(at.clone()));
    let caller = RefreshCaller::Elsewhere(signal_flow::Origin::Unbound);
    let response = fixture.nexus.refresh(&at, &caller);
    assert!(
        matches!(response, signal_flow::Output::RefreshQueued(_)),
        "{response:?}"
    );
    let order = fixture
        .nexus
        .store
        .ordered_replacement(&at)
        .unwrap()
        .unwrap();
    assert_eq!(order.replacement_order, ReplacementOrder::Refresh(caller));
    assert_eq!(stored(&fixture, Model::Sol).state, State::Awake(seat_id()));
    assert!(fixture.typed().is_none());
}

#[test]
fn a_held_refresh_cannot_execute_after_its_keep_is_dropped() {
    use crate::generated::memory::RefreshCaller;
    use crate::waking::RefreshesMetaflows;
    let (fixture, world) = super::open_requests::resting_seat();
    let at = address(Model::Sol);
    overridden(&fixture, meta::Input::HoldPermaflow(at.clone()));
    let caller = RefreshCaller::Elsewhere(signal_flow::Origin::Unbound);
    let ordered = fixture.nexus.refresh(&at, &caller);
    assert!(
        matches!(ordered, signal_flow::Output::RefreshQueued(_)),
        "{ordered:?}"
    );
    let dropped = crate::Dispatches::dispatch(
        &fixture.nexus,
        signal_flow::Input::Drop(signal_flow::Drop_Data {
            address: at.clone(),
            title: signal_flow::Title("Handover".into()),
        }),
    );
    assert!(
        matches!(dropped, signal_flow::Output::Dropped(_)),
        "{dropped:?}"
    );
    overridden(&fixture, meta::Input::ReleasePermaflow(at));
    assert_eq!(world.claude_starts(), 0, "{}", world.calls());
    assert_eq!(
        stored(&fixture, Model::Sol).state,
        State::Awake(flow_ethos::FlowId(
            super::open_requests::RESTING_SEAT.into()
        ))
    );
}

#[test]
fn held_scheduled_reminder_queues_once_across_harness_reset_and_release_delivers_it() {
    use crate::store::scheduled_reminder::SchedulesReminders;
    let mut fixture = NexusFixture::new();
    resting_seat(&fixture);
    let at = address(Model::Sol);
    overridden(&fixture, meta::Input::HoldPermaflow(at.clone()));
    let request = fixture
        .nexus
        .store
        .schedule_reminder(at.clone(), SentBy::Flow, 0, "held-clock-request".into())
        .unwrap()
        .unwrap();
    fixture.nexus.send_due_reminders();
    assert!(fixture.typed().is_none());
    assert_eq!(stored(&fixture, Model::Sol).state, State::Awake(seat_id()));
    assert_eq!(stored(&fixture, Model::Sol).queue.0.len(), 1);
    assert!(
        fixture
            .nexus
            .store
            .scheduled_reminder(&request)
            .unwrap()
            .is_none()
    );
    let queued = stored(&fixture, Model::Sol).queue;
    fixture.restarted();
    fixture.nexus.send_due_reminders();
    fixture.nexus.recover_wakes();
    assert!(fixture.typed().is_none());
    assert_eq!(stored(&fixture, Model::Sol).queue, queued);
    overridden(&fixture, meta::Input::ReleasePermaflow(at));
    let typed = fixture
        .typed()
        .expect("release delivers the scheduled reminder");
    assert!(typed.contains("held-clock-request"), "{typed}");
    assert_eq!(typed.matches("held-clock-request").count(), 1, "{typed}");
}

#[test]
fn held_task_sender_keeps_due_task_reminder_queued_until_its_next_hand_over() {
    let fixture = NexusFixture::new();
    resting_seat(&fixture);
    let sender = address(Model::Sol);
    let recipient = address(Model::Astra);
    fixture
        .nexus
        .store
        .seed_metaflow(metaflow(Model::Astra, State::Asleep, vec![], vec![]));
    let PrivateSendResponse::SendAccepted(accepted) = fixture
        .nexus
        .store
        .accept_logical_delivery(
            &recipient,
            SentBy::Sender(sender.clone()),
            flow_ethos::Delivery::Queue,
            Message::Soft(Request::Task(flow_ethos::AnswerableTask {
                minutes: flow_ethos::Minutes(10),
                string: "held-task-reminder".into(),
            })),
            None,
        )
        .unwrap()
    else {
        panic!("the task is admitted")
    };
    let mut reminder = fixture
        .nexus
        .store
        .reminder(&accepted.delivery_id.record_key())
        .unwrap()
        .unwrap();
    reminder.due_option = Some(crate::generated::memory::Due(0));
    fixture.nexus.store.hold_reminder(reminder).unwrap();
    overridden(&fixture, meta::Input::HoldPermaflow(sender.clone()));
    fixture.nexus.send_due_reminders();
    assert!(fixture.typed().is_none());
    let queued = stored(&fixture, Model::Sol).queue;
    assert_eq!(queued.0.len(), 1);
    fixture.nexus.send_due_reminders();
    assert_eq!(stored(&fixture, Model::Sol).queue, queued);
    overridden(&fixture, meta::Input::ReleasePermaflow(sender.clone()));
    // A Task's reminder from Flow is no waking request: released, it waits
    // in the queue for its sender's next hand-over.
    assert!(fixture.typed().is_none());
    assert_eq!(stored(&fixture, Model::Sol).queue, queued);
    assert!(matches!(
        fixture.nexus.store.accept_logical_delivery(
            &sender,
            SentBy::Flow,
            flow_ethos::Delivery::Wake,
            Message::Soft(Request::Order("Carry on.".into())),
            None,
        ),
        Ok(PrivateSendResponse::SendAccepted(_))
    ));
    fixture.nexus.wake_due(sender);
    let typed = fixture
        .typed()
        .expect("the next hand-over carries the due task reminder");
    assert!(
        typed.contains(&format!("Reminder.{{ {} ", accepted.request_id.0)),
        "the reminder names the task by its id: {typed}"
    );
    assert!(
        !typed.contains("held-task-reminder"),
        "the reminder does not repeat the task's text: {typed}"
    );
}

#[test]
fn handover_warning_uses_the_held_queue_and_release_preserves_its_once_only_witness() {
    use crate::handover_reminding::RemindsHandoverCallers;
    use crate::store::SeedsRole;
    use crate::store::context::RecordsContextSize;
    use crate::store::handover::HoldsHandovers;
    use crate::store::handover_reminders::SchedulesHandoverReminders;
    let fixture = NexusFixture::new();
    resting_seat(&fixture);
    let at = address(Model::Sol);
    fixture.nexus.store.seed_role(signal_flow::CallerIdentity {
        flow_id: seat_id(),
        aspect: signal_flow::Aspect::Mind,
        model_name: signal_flow::ModelName("held-warning-model".into()),
    });
    fixture
        .nexus
        .store
        .configure_change(meta::ConfigurationChange::Thresholds(vec![
            meta::ConfigureThreshold {
                model_name: signal_flow::ModelName("held-warning-model".into()),
                refresh_threshold: meta::RefreshThreshold(101),
            },
        ]))
        .unwrap();
    fixture
        .nexus
        .store
        .configure_change(meta::ConfigurationChange::HandoverPolicies(vec![
            meta::HandoverPolicy {
                model_name: signal_flow::ModelName("held-warning-model".into()),
                warning_share_left: meta::WarningShareLeft(15),
                reminder_text: meta::ReminderText("held-handover-warning".into()),
                every_minutes: meta::EveryMinutes(5),
            },
        ]))
        .unwrap();
    let handover = fixture
        .nexus
        .store
        .ensure_live_handover(&at, CLAUDE_SEAT)
        .unwrap();
    fixture
        .nexus
        .store
        .record_context_size(CLAUDE_SEAT, 86)
        .unwrap();
    overridden(&fixture, meta::Input::HoldPermaflow(at.clone()));
    fixture.nexus.send_due_handover_reminders(10);
    assert!(fixture.typed().is_none());
    let queued = stored(&fixture, Model::Sol).queue;
    assert_eq!(queued.0.len(), 1);
    fixture.nexus.send_due_handover_reminders(1210);
    assert_eq!(stored(&fixture, Model::Sol).queue, queued);
    overridden(&fixture, meta::Input::ReleasePermaflow(at.clone()));
    let typed = fixture
        .typed()
        .expect("release delivers the handover warning");
    assert!(typed.contains("held-handover-warning"), "{typed}");
    fixture.nexus.send_due_handover_reminders(2410);
    assert_eq!(fixture.typed().unwrap(), typed);
    assert_eq!(
        fixture
            .nexus
            .store
            .handover_reminder(&at, handover.handover_generation.0)
            .unwrap()
            .unwrap()
            .sent,
        crate::generated::memory::Sent(1)
    );
}

#[test]
fn refused_parked_launch_is_terminal_and_never_reexecuted_after_release_or_restart() {
    use crate::generated::overriding::ParksHeldLaunches;
    use crate::launching::LaunchesFlows;
    use crate::store::metaflow_declaration::ReadsMetaflowDeclarations;
    use crate::store::{NamesConfiguredModel, RecordsLaunchOutcome};
    for change_model in [false, true] {
        let mut fixture = NexusFixture::new();
        let seat = ended_claude(&fixture);
        let at = address(Model::Sol);
        fixture.nexus.store.seed_metaflow(metaflow(
            Model::Sol,
            State::Asleep,
            vec!["abc123"],
            vec![],
        ));
        let world = fixture.fresh_claude_world();
        let mut profile = seat.profile;
        profile.launch_request_id = signal_flow::LaunchRequestId("refused-parked-launch".into());
        let declarations = vec![meta::ConfigureMetaflow {
            faculty: at.fixture_faculty(),
            effort: meta_signal_flow::Effort::Default,
            address: at.clone(),
            root_option: None,
            leave_outs: signal_flow::LeaveOuts(vec![]),
            system_modules: profile.system_modules.clone(),
            prompt_modules: profile.prompt_modules.clone(),
            flow_kind: profile.flow_kind.clone(),
            tool_set: profile.tool_set.clone(),
            continuity: meta::Continuity::OneShot,
            refresh_mode: meta_signal_flow::RefreshMode::Automatic,
            purpose: meta::Purpose(String::new()),
            records: meta::Records(vec![]),
        }];
        fixture
            .nexus
            .store
            .configure_change(declarations.fixture_domains())
            .unwrap();
        fixture
            .nexus
            .store
            .configure_change(meta::ConfigurationChange::Metaflows(declarations))
            .unwrap();
        overridden(&fixture, meta::Input::HoldPermaflow(at.clone()));
        assert!(matches!(
            fixture
                .nexus
                .start(profile.clone(), signal_flow::Origin::Unbound),
            signal_flow::Output::LaunchPending(_)
        ));
        let original_model = fixture.nexus.store.configured_model(&at).unwrap().unwrap();
        let original_declaration = fixture
            .nexus
            .store
            .metaflow_declaration(&at)
            .unwrap()
            .unwrap();
        if change_model {
            fixture
                .nexus
                .store
                .configure_change(meta::ConfigurationChange::Models(vec![
                    meta::ConfigureModel {
                        model: Model::Sol,
                        native: meta::Native("changed-model".into()),
                    },
                ]))
                .unwrap();
        } else {
            let mut declaration = original_declaration.clone();
            declaration.root_option = Some(meta::Root(
                fixture
                    .directory
                    .path()
                    .join("absent-launch-root")
                    .to_string_lossy()
                    .into_owned(),
            ));
            fixture
                .nexus
                .store
                .configure_change(meta::ConfigurationChange::Metaflows(vec![declaration]))
                .unwrap();
        }
        assert!(matches!(
            decide(
                &fixture,
                &at,
                meta::ParkedLaunchDisposition::Start,
                vec![profile.launch_request_id.clone()]
            ),
            meta::Output::ParkedLaunchesReleased(_)
        ));
        let outcome = fixture
            .nexus
            .store
            .launch_outcome(&profile.launch_request_id.0)
            .unwrap()
            .expect("a resumed refusal settles the parked request");
        if change_model {
            assert_eq!(
                outcome,
                crate::store::LaunchOutcome::StartRejected(
                    signal_flow::StartRejection::LaunchRequestConflict
                )
            );
        } else {
            assert_eq!(
                outcome,
                crate::store::LaunchOutcome::StartRejected(
                    signal_flow::StartRejection::CompositionRefused(
                        signal_flow::CompositionRefusal::Unconfigured
                    )
                )
            );
        }
        assert!(
            !fixture
                .nexus
                .store
                .marked_held_launch(profile.launch_request_id.clone())
                .unwrap()
        );
        assert_eq!(world.claude_starts(), 0, "{}", world.calls());
        // Restore a launchable configuration: a terminal request stays terminal.
        fixture
            .nexus
            .store
            .configure_change(meta::ConfigurationChange::Models(vec![
                meta::ConfigureModel {
                    model: Model::Sol,
                    native: meta::Native(original_model),
                },
            ]))
            .unwrap();
        fixture
            .nexus
            .store
            .configure_change(meta::ConfigurationChange::Metaflows(vec![
                original_declaration,
            ]))
            .unwrap();
        overridden(&fixture, meta::Input::ReleasePermaflow(at.clone()));
        fixture.restarted();
        fixture.nexus.recover_wakes();
        overridden(&fixture, meta::Input::ReleasePermaflow(at));
        assert_eq!(
            fixture
                .nexus
                .store
                .launch_outcome(&profile.launch_request_id.0)
                .unwrap(),
            Some(outcome)
        );
        assert_eq!(world.claude_starts(), 0, "{}", world.calls());
    }
}

#[test]
fn release_cannot_turn_an_orphaned_replacement_into_start() {
    use crate::generated::memory::{OrderedLaunch, OrderedReplacement, Predecessor, PromptSha256};
    use crate::store::ordered_replacement::{OrdersReplacements, ReplacementOrder};
    let mut fixture = NexusFixture::new();
    let seat = ended_claude(&fixture);
    let at = address(Model::Sol);
    fixture
        .nexus
        .store
        .seed_metaflow(metaflow(Model::Sol, State::Asleep, vec!["abc123"], vec![]));
    let world = fixture.fresh_claude_world();
    let mut profile = seat.profile;
    profile.launch_request_id = signal_flow::LaunchRequestId("held-orphaned-launch".into());
    profile.flow_id_option = Some(signal_flow::FlowId("abc123".into()));
    overridden(&fixture, meta::Input::HoldPermaflow(at.clone()));
    let order = OrderedReplacement {
        address: at.clone(),
        predecessor: Predecessor("abc123".into()),
        replacement_order: ReplacementOrder::Launch(Box::new(OrderedLaunch {
            launch_profile: profile,
            origin: signal_flow::Origin::Unbound,
            prompt_sha256: PromptSha256(String::new()),
        })),
    };
    fixture
        .nexus
        .store
        .order_replacement(order.clone())
        .unwrap();
    fixture.nexus.recover_wakes();
    assert_eq!(world.claude_starts(), 0, "{}", world.calls());
    assert_eq!(
        fixture.nexus.store.ordered_replacement(&at).unwrap(),
        Some(order)
    );
    assert!(matches!(
        decide(
            &fixture,
            &at,
            meta::ParkedLaunchDisposition::Start,
            vec![signal_flow::LaunchRequestId("held-orphaned-launch".into())]
        ),
        meta::Output::ParkedLaunchesReleased(_)
    ));
    assert_eq!(world.claude_starts(), 0, "{}", world.calls());
    assert_eq!(stored(&fixture, Model::Sol).state, State::Asleep);
    overridden(&fixture, meta::Input::ReleasePermaflow(at));
    assert_eq!(world.claude_starts(), 0, "{}", world.calls());
}

#[test]
fn a_retained_settled_marker_is_removed_without_executing_its_launch() {
    use crate::generated::operation::{LaunchReservation, Operation, Outcome};
    use crate::generated::overriding::ParksHeldLaunches;
    use crate::launching::LaunchesFlows;
    use crate::performing::Performs;
    use crate::store::overriding::RestoresHeldMarkerForFixture;
    use crate::store::{LaunchOutcome, RecordsLaunchOutcome};
    let mut fixture = NexusFixture::new();
    let seat = ended_claude(&fixture);
    let at = address(Model::Sol);
    fixture
        .nexus
        .store
        .seed_metaflow(metaflow(Model::Sol, State::Asleep, vec!["abc123"], vec![]));
    let world = fixture.fresh_claude_world();
    let mut profile = seat.profile;
    profile.launch_request_id = signal_flow::LaunchRequestId("settled-held-marker".into());
    overridden(&fixture, meta::Input::HoldPermaflow(at.clone()));
    let Outcome::Composed(launch) = fixture.nexus.perform(Operation::Compose(profile.clone()))
    else {
        panic!("the retained launch composes");
    };
    let outcome =
        LaunchOutcome::StartRejected(signal_flow::StartRejection::LaunchPersistenceRefused);
    // The current writer removes the park and its provenance atomically.
    // Restore only the marker an older writer could leave after settlement.
    assert!(matches!(
        fixture
            .nexus
            .store
            .park_held_launch(LaunchReservation {
                composed_launch: launch,
                origin: signal_flow::Origin::Unbound,
            })
            .unwrap(),
        signal_flow::LaunchAttemptReservation::Reserved(_)
    ));
    fixture
        .nexus
        .store
        .record_launch_outcome(&profile.launch_request_id.0, outcome.clone())
        .unwrap();
    fixture
        .nexus
        .store
        .restore_held_marker_for_fixture(&profile.launch_request_id)
        .unwrap();
    fixture.restarted();
    overridden(&fixture, meta::Input::ReleasePermaflow(at.clone()));
    assert_eq!(world.claude_starts(), 0, "{}", world.calls());
    assert!(
        !fixture
            .nexus
            .store
            .marked_held_launch(profile.launch_request_id.clone())
            .unwrap()
    );
    assert_eq!(
        fixture
            .nexus
            .store
            .launch_outcome(&profile.launch_request_id.0)
            .unwrap(),
        Some(outcome)
    );
    assert_eq!(
        fixture.nexus.start(profile, signal_flow::Origin::Unbound),
        signal_flow::Output::StartRejected(signal_flow::StartRejection::LaunchPersistenceRefused)
    );
    overridden(&fixture, meta::Input::ReleasePermaflow(at));
    assert_eq!(world.claude_starts(), 0, "{}", world.calls());
}

#[test]
fn a_parked_prompt_fingerprint_conflict_is_terminal_without_a_profile_conflict() {
    use crate::generated::operation::{LaunchReservation, Operation, Outcome};
    use crate::generated::overriding::ParksHeldLaunches;
    use crate::launching::{LaunchesFlows, NamesLaunchSession};
    use crate::performing::Performs;
    use crate::store::{
        LaunchOutcome, NamesConfiguredModel, ReadsLaunchAttempt, RecordsLaunchOutcome,
    };
    let mut fixture = NexusFixture::new();
    let seat = ended_claude(&fixture);
    let at = address(Model::Sol);
    fixture
        .nexus
        .store
        .seed_metaflow(metaflow(Model::Sol, State::Asleep, vec!["abc123"], vec![]));
    let world = fixture.fresh_claude_world();
    let mut profile = seat.profile;
    profile.launch_request_id = signal_flow::LaunchRequestId("changed-parked-prompt".into());
    profile.herdr_session_name = fixture.nexus.launch_session().unwrap();
    profile.model_name =
        signal_flow::ModelName(fixture.nexus.store.configured_model(&at).unwrap().unwrap());
    overridden(&fixture, meta::Input::HoldPermaflow(at.clone()));
    let Outcome::Composed(mut launch) = fixture.nexus.perform(Operation::Compose(profile.clone()))
    else {
        panic!("the parked launch composes");
    };
    let current_fingerprint = launch.first_prompt_payload.prompt_sha256.clone();
    // Preserve the exact profile, with the fingerprint of earlier prompt content.
    launch.first_prompt_payload.prompt_sha256 = signal_flow::PromptSha256("0".repeat(64));
    assert_ne!(
        launch.first_prompt_payload.prompt_sha256,
        current_fingerprint
    );
    fixture
        .nexus
        .store
        .park_held_launch(LaunchReservation {
            composed_launch: launch,
            origin: signal_flow::Origin::Unbound,
        })
        .unwrap();
    assert_eq!(
        fixture
            .nexus
            .store
            .launch_attempt(&profile.launch_request_id.0)
            .unwrap()
            .unwrap()
            .launch_profile,
        profile
    );
    assert!(matches!(
        decide(
            &fixture,
            &at,
            meta::ParkedLaunchDisposition::Start,
            vec![profile.launch_request_id.clone()]
        ),
        meta::Output::ParkedLaunchesReleased(_)
    ));
    assert_eq!(
        fixture
            .nexus
            .store
            .launch_outcome(&profile.launch_request_id.0)
            .unwrap(),
        Some(LaunchOutcome::StartRejected(
            signal_flow::StartRejection::LaunchRequestConflict
        ))
    );
    assert!(
        !fixture
            .nexus
            .store
            .marked_held_launch(profile.launch_request_id.clone())
            .unwrap()
    );
    assert_eq!(world.claude_starts(), 0, "{}", world.calls());
    fixture.restarted();
    overridden(&fixture, meta::Input::ReleasePermaflow(at));
    assert_eq!(
        fixture.nexus.start(profile, signal_flow::Origin::Unbound),
        signal_flow::Output::StartRejected(signal_flow::StartRejection::LaunchRequestConflict)
    );
    assert_eq!(world.claude_starts(), 0, "{}", world.calls());
}

#[test]
fn rebind_cannot_move_a_pane_while_its_confirmed_owner_command_writes() {
    use crate::DispatchesSerially;
    use crate::event_wait::AwaitsPath;
    use crate::fixture_executable::{FixtureExecutable, HoldsLatch, InstallsScript, Latch};
    use std::fs;
    use std::time::{Duration, Instant};

    let fixture = NexusFixture::new();
    resting_seat(&fixture);
    super::waking::claude_prompt_taken(&fixture);
    let mut old = claude_agent(&fixture);
    old["agent_status"] = "working".into();
    let mut alternate = old.clone();
    alternate["pane_id"] = "w1:p9".into();
    alternate["terminal_id"] = "term_moved".into();
    alternate["name"] = "mind-flow-moved".into();
    let log =
        fixture.accept_pane_operations(vec![old, alternate], PromptFixture::Prompted("w1:p3"));
    let started = fixture.directory.path().join("owner-command-before-key");
    let release = Latch::closed(fixture.directory.path().join("owner-command-key-release"));
    let script = fs::read_to_string(&fixture.snapshot_program).unwrap();
    assert!(script.contains("\"agent read\") "));
    FixtureExecutable {
        path: fixture.snapshot_program.clone(),
    }
    .install(&script.replacen(
        "\"agent read\") ",
        &format!(
            "\"agent read\") : > '{}'; : < '{}'; ",
            started.display(),
            release.path.display()
        ),
        1,
    ));
    let rebind = || {
        fixture.nexus.dispatch_meta_serially(
            meta::Input::Rebind(meta::Rebind_Data {
                address: address(Model::Sol),
                rebinding: meta::Rebinding::Pane(signal_flow::HerdrPaneId("w1:p9".into())),
            }),
            None,
        )
    };
    std::thread::scope(|scope| {
        let command = scope.spawn(|| {
            fixture.nexus.dispatch_meta_serially(
                meta::Input::Command(meta::CommandRequest {
                    flow_id: seat_id(),
                    harness_command_kind: meta::HarnessCommandKind::Interrupt,
                }),
                None,
            )
        });
        if !started.appeared_by(Instant::now() + Duration::from_secs(15)) {
            release.release();
            panic!("the confirmed owner command did not reach its pane read");
        }
        let concurrent = rebind();
        let before = fs::read_to_string(&log).unwrap_or_default();
        release.release();
        let command = command.join().unwrap();
        assert!(
            matches!(
                concurrent,
                meta::Output::Refused(meta::Refused_Data::StoreRefused(_))
            ),
            "{concurrent:?}"
        );
        assert!(!before.contains("send-keys"));
        assert!(matches!(command, meta::Output::Commanded(_)), "{command:?}");
    });
    assert_eq!(rebind(), meta::Output::Rebound(address(Model::Sol)));
    let after = fs::read_to_string(&log).unwrap();
    assert_eq!(
        after
            .lines()
            .filter(|line| line.contains("send-keys w1:p3"))
            .count(),
        1,
        "{after}"
    );
    assert!(!after.contains("send-keys w1:p9"));
}

#[test]
fn ordinary_send_replies_before_its_own_barred_herdr_prompt() {
    use super::GreetsOrdinarySocket;
    use crate::event_wait::AwaitsPath;
    use crate::fixture_executable::{FixtureExecutable, HoldsLatch, InstallsScript, Latch};
    use crate::{CarriesSignalFrames, Connection, ServesConnection};
    use std::os::unix::net::UnixStream;
    use std::time::{Duration, Instant};

    let fixture = NexusFixture::new();
    resting_seat(&fixture);
    let recipient = address(Model::Sol);
    let reaches = fixture.directory.path().join("own-prompt-reached");
    let release = Latch::closed(fixture.directory.path().join("own-prompt-release"));
    let script = std::fs::read_to_string(&fixture.snapshot_program).unwrap();
    let arm = "\"agent prompt\") ";
    assert!(script.contains(arm));
    FixtureExecutable {
        path: fixture.snapshot_program.clone(),
    }
    .install(&script.replacen(
        arm,
        &format!(
            "{arm} if [ ! -e '{}' ]; then : > '{}'; : < '{}'; fi; ",
            reaches.display(),
            reaches.display(),
            release.path.display()
        ),
        1,
    ));

    let (peer, mut client) = UnixStream::pair().unwrap();
    client
        .set_read_timeout(Some(Duration::from_secs(5)))
        .unwrap();
    std::thread::scope(|scope| {
        let fixture = &fixture;
        let server = scope.spawn(move || {
            Connection::accepted(peer)
                .unwrap()
                .serve_ordinary(&fixture.nexus)
        });
        client.greet_ordinary();
        client
            .write_query(&super::send_input(
                &recipient,
                super::sendable_message(Message::MiddleAbrupt(Request::Order(
                    "reply before own prompt".into(),
                ))),
            ))
            .unwrap();
        let reached = reaches.appeared_by(Instant::now() + Duration::from_secs(15));
        let reply = if reached {
            Some(client.read_response())
        } else {
            None
        };
        release.release();
        let Some(Ok(signal_flow::Output::SendAccepted(accepted))) = reply else {
            panic!("no durable admission before the Herdr barrier released: {reply:?}");
        };
        assert_eq!(
            accepted.visible_delivery_state,
            signal_flow::VisibleDeliveryState::Queued
        );
        assert!(server.join().unwrap().is_ok());
        let prompts = super::prompts(&fixture.directory.path().join("herdr-operations.log"));
        assert!(prompts[0].contains(&accepted.request_id.0));
        assert_eq!(
            prompts
                .iter()
                .filter(|prompt| prompt.contains(&accepted.request_id.0))
                .count(),
            1
        );
    });
}

#[test]
fn a_reply_left_unwritten_fences_only_its_recipient_and_reopens_in_order() {
    use crate::sending::SendsRequests;
    use crate::store::logical_delivery::HoldsAdmissionAnswers;
    use signal_flow::SendRequest;

    let mut fixture = NexusFixture::new();
    resting_seat(&fixture);
    let recipient = address(Model::Sol);
    let unrelated = address(Model::Astra);
    fixture
        .nexus
        .store
        .seed_metaflow(metaflow(Model::Astra, State::Asleep, vec![], vec![]));

    let older = fixture.nexus.admit_ordinary_send(
        SendRequest {
            address: recipient.clone(),
            sendable_message: super::sendable_message(Message::MiddleAbrupt(Request::Order(
                "oldest, reply unwritten".into(),
            ))),
        },
        None,
    );
    let signal_flow::Output::SendAccepted(oldest) = &older.response else {
        panic!("expected durable admission before writing its reply");
    };
    let oldest_id = oldest.request_id.clone();
    assert!(fixture.nexus.store.pane_input_waits_for_reply(&oldest_id));

    // Retain the first connection's post-reply work without running it. A
    // following reply has completed and its wake is now allowed to run.
    let newer = fixture.nexus.admit_ordinary_send(
        SendRequest {
            address: recipient.clone(),
            sendable_message: super::sendable_message(Message::MiddleAbrupt(Request::Order(
                "second, behind first".into(),
            ))),
        },
        None,
    );
    let signal_flow::Output::SendAccepted(following) = &newer.response else {
        panic!("the second reply should not wait for the first");
    };
    let following_id = following.request_id.clone();
    drop(newer);
    fixture.nexus.wake_due(recipient.clone());
    assert!(fixture.typed().is_none());

    let independent = fixture.nexus.admit_ordinary_send(
        SendRequest {
            address: unrelated,
            sendable_message: super::sendable_message(Message::Soft(Request::Notice(
                "independent recipient".into(),
            ))),
        },
        None,
    );
    assert_eq!(
        independent.response,
        signal_flow::Output::Down(address(Model::Astra))
    );
    drop(independent);
    let ids = |fixture: &NexusFixture| {
        stored(fixture, Model::Sol)
            .queue
            .0
            .into_iter()
            .map(|entry| entry.request_id)
            .collect::<Vec<_>>()
    };
    assert_eq!(ids(&fixture), [oldest_id.clone(), following_id.clone()]);

    // Drop the Nexus's in-memory store while the old adapter still hasn't
    // written a reply or executed post-reply work.
    fixture.restarted();
    assert!(!fixture.nexus.store.pane_input_waits_for_reply(&oldest_id));
    assert_eq!(ids(&fixture), [oldest_id.clone(), following_id.clone()]);
    fixture.nexus.recover_wakes();
    drop(older);
    let prompts = super::prompts(&fixture.directory.path().join("herdr-operations.log"));
    assert_eq!(prompts.len(), 1, "{prompts:?}");
    let first = prompts[0].find(&oldest_id.0).expect("oldest recovered");
    let second = prompts[0]
        .find(&following_id.0)
        .expect("following recovered");
    assert!(first < second);
}

#[test]
fn grouped_ordinary_admission_retains_order_and_waits_for_the_reply() {
    use crate::sending::{
        AdmitsOrdinarySend, CompletesAdmittedSends, MessageCaller, SendCompletion,
    };
    use crate::store::logical_delivery::HoldsAdmissionAnswers;
    use signal_flow::{Output, SendRequest};

    let fixture = NexusFixture::new();
    resting_seat(&fixture);
    let receiving = address(Model::Sol);
    let down = address(Model::Astra);
    let mut invalid = receiving.clone();
    invalid.topic.0 = "BadTopic".into();
    let request = |address, words: &str| SendRequest {
        address,
        sendable_message: super::sendable_message(Message::MiddleAbrupt(Request::Order(
            words.into(),
        ))),
    };

    let answers = fixture.nexus.admit_sends_from(
        [
            request(receiving.clone(), "one to the receiver"),
            request(down.clone(), "independent Down"),
            request(invalid, "independent refusal"),
            request(receiving.clone(), "two to the receiver"),
        ],
        MessageCaller::Process(None),
    );
    assert_eq!(answers.len(), 4);
    assert_eq!(answers[1].response, Output::Down(down));
    assert!(matches!(
        &answers[2].private_response,
        signal_flow::PrivateSendResponse::Failed(signal_flow::SendFailure::Unadmitted(
            signal_flow::SendFailureReason::Refused(signal_flow::Refusal::TopicRefused(_))
        ))
    ));
    let id = |index: usize| match &answers[index].response {
        Output::SendAccepted(accepted) => accepted.request_id.clone(),
        reply => panic!("expected admitted request {index}: {reply:?}"),
    };
    let first = id(0);
    let second = id(3);
    assert_ne!(first, second);
    for id in [&first, &second] {
        assert!(fixture.nexus.store.pane_input_waits_for_reply(id));
    }
    fixture.nexus.wake_due(receiving);
    assert!(fixture.typed().is_none());

    fixture
        .nexus
        .complete_sends(answers.into_iter().filter_map(|answer| {
            answer.pending.map(|pending| SendCompletion {
                pending,
                pending_answer: answer._pending_answer,
            })
        }));
    let prompts = super::prompts(&fixture.directory.path().join("herdr-operations.log"));
    assert_eq!(prompts.len(), 1, "{prompts:?}");
    assert!(prompts[0].find(&first.0).unwrap() < prompts[0].find(&second.0).unwrap());
}

#[test]
fn send_several_socket_flattens_in_order_and_types_one_prompt() {
    use super::GreetsOrdinarySocket;
    use crate::{CarriesSignalFrames, Connection, ServesConnection};
    use signal_flow::{
        Input, Output, Reached, Sending, Target, TargetedRequest, ToSeveral_Data, VisibleRefusal,
    };
    use std::os::unix::net::UnixStream;
    use std::time::Duration;

    let fixture = NexusFixture::new();
    resting_seat(&fixture);
    let receiving = address(Model::Sol);
    let down = address(Model::Astra);
    let mut invalid = receiving.clone();
    invalid.topic.0 = "BadTopic".into();
    let sendable = |text: &str| signal_flow::SendableRequest::Order(text.into());
    let (peer, mut client) = UnixStream::pair().unwrap();
    client
        .set_read_timeout(Some(Duration::from_secs(5)))
        .unwrap();
    let reached = std::thread::scope(|scope| {
        let server = scope.spawn(|| {
            Connection::accepted(peer)
                .unwrap()
                .serve_ordinary(&fixture.nexus)
        });
        client.greet_ordinary();
        client
            .write_query(&Input::SendSeveral(vec![
                Sending::ToOne(TargetedRequest {
                    target: Target::Addressed(receiving.clone()),
                    sendable_request: sendable("first"),
                }),
                Sending::ToSeveral(ToSeveral_Data {
                    target_vector: vec![
                        Target::Addressed(down.clone()),
                        Target::Addressed(receiving.clone()),
                        Target::Addressed(invalid.clone()),
                    ],
                    sendable_request: sendable("second"),
                }),
            ]))
            .unwrap();
        let Output::SentSeveral(reached) = client.read_response().unwrap() else {
            panic!("expected the ordinary batch reply");
        };
        drop(client);
        assert!(server.join().unwrap().is_ok());
        reached
    });
    let [
        Reached::Sent(first),
        Reached::Down(absent),
        Reached::Sent(second),
        Reached::Refused(VisibleRefusal::TopicRefused(topic)),
    ] = reached.as_slice()
    else {
        panic!("wrong written order or outcome: {reached:?}");
    };
    assert_eq!(absent, &down);
    assert_eq!(&invalid.topic, topic);
    assert_ne!(first, second);
    let prompts = super::prompts(&fixture.directory.path().join("herdr-operations.log"));
    assert_eq!(prompts.len(), 1, "{prompts:?}");
    assert!(prompts[0].find(&first.0).unwrap() < prompts[0].find(&second.0).unwrap());
}

#[test]
fn held_socket_admissions_survive_disconnect_and_reopen_with_the_same_receipt_ids() {
    use super::GreetsOrdinarySocket;
    use crate::{CarriesSignalFrames, Connection, ServesConnection};
    use signal_flow::{Input, Output, VisibleDeliveryState};
    use std::os::unix::net::UnixStream;
    use std::time::Duration;

    let mut fixture = NexusFixture::new();
    resting_seat(&fixture);
    fixture.accept_pane_operations(
        vec![claude_agent(&fixture)],
        PromptFixture::PromptedUnrecorded("w1:p3"),
    );
    let address = address(Model::Sol);
    assert_eq!(
        overridden(&fixture, meta::Input::HoldPermaflow(address.clone())),
        meta::Output::PermaflowHeld(address.clone())
    );

    let send = |message: Message, read_reply: bool| {
        let (peer, mut client) = UnixStream::pair().unwrap();
        client
            .set_read_timeout(Some(Duration::from_secs(5)))
            .unwrap();
        std::thread::scope(|scope| {
            let fixture = &fixture;
            let server = scope.spawn(move || {
                Connection::accepted(peer)
                    .unwrap()
                    .serve_ordinary(&fixture.nexus)
            });
            client.greet_ordinary();
            client
                .write_query(&super::send_input(
                    &address,
                    super::sendable_message(message),
                ))
                .unwrap();
            let response = read_reply.then(|| client.read_response().unwrap());
            drop(client);
            let _ = server.join().unwrap();
            response
        })
    };

    let Some(Output::SendAccepted(first)) = send(
        Message::MiddleAbrupt(Request::Order("retained first socket input".into())),
        true,
    ) else {
        panic!("held send must answer admission");
    };
    assert_eq!(first.visible_delivery_state, VisibleDeliveryState::Queued);
    send(
        Message::MiddleAbrupt(Request::Order("retained disconnected socket input".into())),
        false,
    );
    let before = stored(&fixture, Model::Sol);
    assert_eq!(before.queue.0.len(), 2);
    assert_eq!(before.queue.0[0].request_id, first.request_id);
    assert!(fixture.typed().is_none());
    fixture.restarted();
    fixture.nexus.recover_wakes();
    assert_eq!(stored(&fixture, Model::Sol), before);

    assert_eq!(
        overridden(&fixture, meta::Input::ReleasePermaflow(address.clone())),
        meta::Output::PermaflowReleased(address.clone())
    );

    let (peer, mut observer) = UnixStream::pair().unwrap();
    observer
        .set_read_timeout(Some(Duration::from_secs(5)))
        .unwrap();
    std::thread::scope(|scope| {
        let server = scope.spawn(|| {
            Connection::accepted(peer)
                .unwrap()
                .serve_ordinary(&fixture.nexus)
        });
        observer.greet_ordinary();
        observer.write_query(&Input::ObserveSends(None)).unwrap();
        let Output::SendsObserved(observed) = observer.read_response().unwrap() else {
            panic!("expected observer snapshot")
        };
        for entry in &before.queue.0 {
            let matching = observed
                .faculty_delivery_snapshot_vector
                .iter()
                .filter(|item| item.request_id == entry.request_id)
                .collect::<Vec<_>>();
            assert_eq!(matching.len(), 1, "{matching:?}");
            assert!(
                matches!(
                    matching[0].visible_delivery_state,
                    VisibleDeliveryState::Delivered
                ),
                "{matching:?}"
            );
            assert!(matching[0].delivery_cursor.0 > first.delivery_id.0);
        }
        drop(observer);
        // Closing the live observation can race its next socket write.
        let _ = server.join().unwrap();
    });
    fixture.nexus.recover_wakes();
    let prompts = super::prompts(&fixture.directory.path().join("herdr-operations.log"));
    assert_eq!(prompts.len(), 1, "{prompts:?}");
    assert!(
        before
            .queue
            .0
            .iter()
            .all(|entry| prompts[0].contains(&entry.request_id.0))
    );
}

#[test]
fn socket_admission_stays_accepted_when_herdr_refuses_before_input() {
    use super::GreetsOrdinarySocket;
    use crate::{CarriesSignalFrames, Connection, ServesConnection};
    use signal_flow::{DeliveryState, Output, VisibleDeliveryState};
    use std::os::unix::net::UnixStream;
    use std::time::Duration;

    let fixture = NexusFixture::new();
    resting_seat(&fixture);
    fixture.accept_pane_operations(
        vec![claude_agent(&fixture)],
        PromptFixture::RefusedBeforeInput("agent_not_found"),
    );
    let (peer, mut client) = UnixStream::pair().unwrap();
    client
        .set_read_timeout(Some(Duration::from_secs(5)))
        .unwrap();
    let acceptance = std::thread::scope(|scope| {
        let server = scope.spawn(|| {
            Connection::accepted(peer)
                .unwrap()
                .serve_ordinary(&fixture.nexus)
        });
        client.greet_ordinary();
        client
            .write_query(&super::send_input(
                &address(Model::Sol),
                super::sendable_message(Message::MiddleAbrupt(Request::Order(
                    "do not lose this ID".into(),
                ))),
            ))
            .unwrap();
        let Output::SendAccepted(accepted) = client.read_response().unwrap() else {
            panic!("expected durable acceptance")
        };
        assert!(server.join().unwrap().is_ok());
        accepted
    });
    assert_eq!(
        acceptance.visible_delivery_state,
        VisibleDeliveryState::Queued
    );
    let queued = stored(&fixture, Model::Sol).queue.0;
    assert_eq!(queued.len(), 1);
    assert_eq!(queued[0].request_id, acceptance.request_id);
    let state = fixture
        .nexus
        .store
        .logical_delivery_snapshot(&queued[0].delivery_id)
        .unwrap()
        .unwrap();
    // A write refused before any key leaves the request queued as it was
    // admitted.
    assert_eq!(state.delivery_state, DeliveryState::Queued);
    assert!(fixture.typed().is_none());
}

#[test]
fn parked_launch_drop_checks_the_whole_cohort_then_settles_every_id_across_restart() {
    use crate::launching::LaunchesFlows;
    use crate::store::{LaunchOutcome, RecordsLaunchOutcome};
    let mut fixture = NexusFixture::new();
    let seat = ended_claude(&fixture);
    let at = address(Model::Sol);
    fixture
        .nexus
        .store
        .seed_metaflow(metaflow(Model::Sol, State::Asleep, vec!["abc123"], vec![]));
    let world = fixture.fresh_claude_world();
    overridden(&fixture, meta::Input::HoldPermaflow(at.clone()));
    use crate::generated::memory::{OrderedLaunch, OrderedReplacement, Predecessor, PromptSha256};
    use crate::store::ordered_replacement::{OrdersReplacements, ReplacementOrder};
    let mut first = seat.profile;
    first.launch_request_id = signal_flow::LaunchRequestId("parked-a".into());
    let response = fixture
        .nexus
        .start(first.clone(), signal_flow::Origin::Unbound);
    let signal_flow::Output::LaunchPending(attempt) = response else {
        panic!("first launch was not parked: {response:?}");
    };
    let previous = vec![first.launch_request_id.clone()];
    assert_eq!(
        overridden(&fixture, meta::Input::ReleasePermaflow(at.clone())),
        meta::Output::ParkedLaunchReleaseRejected(meta::ParkedLaunchReleaseRejected_Data {
            address: at.clone(),
            launch_request_id_vector: previous,
        })
    );
    // A second fresh attempt cannot take the same Address. A held explicit
    // replacement order, however, is independent of the parked fresh row.
    let mut second = attempt.launch_profile;
    second.launch_request_id = signal_flow::LaunchRequestId("parked-b".into());
    second.flow_id_option = Some(signal_flow::FlowId("abc123".into()));
    fixture
        .nexus
        .store
        .order_replacement(OrderedReplacement {
            address: at.clone(),
            predecessor: Predecessor("abc123".into()),
            replacement_order: ReplacementOrder::Launch(Box::new(OrderedLaunch {
                launch_profile: second.clone(),
                origin: signal_flow::Origin::Unbound,
                prompt_sha256: PromptSha256(String::new()),
            })),
        })
        .unwrap();
    let ids = vec![
        first.launch_request_id.clone(),
        second.launch_request_id.clone(),
    ];
    let profiles = [first, second];
    let refused =
        meta::Output::ParkedLaunchReleaseRejected(meta::ParkedLaunchReleaseRejected_Data {
            address: at.clone(),
            launch_request_id_vector: ids.clone(),
        });
    for stale in [vec![ids[0].clone()], vec![ids[0].clone(), ids[0].clone()]] {
        assert_eq!(
            decide(&fixture, &at, meta::ParkedLaunchDisposition::Drop, stale),
            refused
        );
    }
    fixture.restarted();
    fixture.nexus.recover_wakes();
    assert_eq!(
        overridden(&fixture, meta::Input::ReleasePermaflow(at.clone())),
        refused
    );
    assert_eq!(
        decide(
            &fixture,
            &at,
            meta::ParkedLaunchDisposition::Drop,
            ids.clone()
        ),
        meta::Output::ParkedLaunchesReleased(meta::ParkedLaunchRelease {
            address: at.clone(),
            parked_launch_disposition: meta::ParkedLaunchDisposition::Drop,
            launch_request_id_vector: ids.clone()
        })
    );
    fixture.restarted();
    fixture.nexus.recover_wakes();
    assert_eq!(world.claude_starts(), 0);
    for profile in profiles {
        assert_eq!(
            fixture
                .nexus
                .store
                .launch_outcome(&profile.launch_request_id.0)
                .unwrap(),
            Some(LaunchOutcome::StartRejected(
                signal_flow::StartRejection::ParkedLaunchDropped
            ))
        );
        assert_eq!(
            fixture.nexus.start(profile, signal_flow::Origin::Unbound),
            signal_flow::Output::StartRejected(signal_flow::StartRejection::ParkedLaunchDropped)
        );
    }
    assert_eq!(
        decide(&fixture, &at, meta::ParkedLaunchDisposition::Start, ids),
        meta::Output::ParkedLaunchReleaseRejected(meta::ParkedLaunchReleaseRejected_Data {
            address: at,
            launch_request_id_vector: vec![]
        })
    );
    assert_eq!(world.claude_starts(), 0);
}

#[test]
fn inherited_unheld_parked_row_needs_explicit_authority_after_reopen() {
    use crate::generated::operation::{LaunchReservation, Operation, Outcome};
    use crate::generated::overriding::ParksHeldLaunches;
    use crate::launching::{LaunchesFlows, NamesLaunchSession};
    use crate::performing::Performs;
    use crate::store::NamesConfiguredModel;
    let mut fixture = NexusFixture::new();
    let seat = ended_claude(&fixture);
    let at = address(Model::Sol);
    let world = fixture.fresh_claude_world();
    fixture
        .nexus
        .store
        .seed_metaflow(metaflow(Model::Sol, State::Asleep, vec!["abc123"], vec![]));
    let mut profile = seat.profile;
    profile.launch_request_id = signal_flow::LaunchRequestId("legacy-parked".into());
    profile.herdr_session_name = fixture.nexus.launch_session().unwrap();
    profile.model_name =
        signal_flow::ModelName(fixture.nexus.store.configured_model(&at).unwrap().unwrap());
    let Outcome::Composed(launch) = fixture.nexus.perform(Operation::Compose(profile.clone()))
    else {
        panic!("the old attempt composes");
    };
    // Current-format parked birth, no hold row, no operator authorization.
    fixture
        .nexus
        .store
        .park_held_launch(LaunchReservation {
            composed_launch: launch,
            origin: signal_flow::Origin::Unbound,
        })
        .unwrap();
    fixture.restarted();
    fixture.nexus.recover_wakes();
    assert!(matches!(
        fixture
            .nexus
            .start(profile.clone(), signal_flow::Origin::Unbound),
        signal_flow::Output::LaunchPending(_)
    ));
    let ids = vec![profile.launch_request_id.clone()];
    assert_eq!(
        overridden(&fixture, meta::Input::ReleasePermaflow(at.clone())),
        meta::Output::ParkedLaunchReleaseRejected(meta::ParkedLaunchReleaseRejected_Data {
            address: at.clone(),
            launch_request_id_vector: ids.clone()
        })
    );
    assert_eq!(world.claude_starts(), 0);
    assert!(matches!(
        decide(&fixture, &at, meta::ParkedLaunchDisposition::Start, ids),
        meta::Output::ParkedLaunchesReleased(_)
    ));
    assert_eq!(world.claude_starts(), 1);
    fixture.restarted();
    fixture.nexus.recover_wakes();
    assert_eq!(world.claude_starts(), 1);
}
