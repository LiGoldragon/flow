//! A Start is admitted by its own Address alone: no model ranks above
//! another, so no Start waits for another model's seat and nothing starts
//! first. A topic is an uncapitalized camelCase identifier, refused by type
//! when it is not.

use super::model::{configure, seat};
use super::{NexusFixture, pane_unopened};
use crate::Dispatches;
use signal_flow::{Aspect, Input, Model, Output, StartRejection};
use std::fs;
use crate::store::faculty_fixture::NamesFixtureFaculty;

#[test]
fn public_start_profile_does_not_start_an_initial_or_ordinary_asleep_address() {
    use super::waking::{ReadsFreshWorld, WakesFreshClaude, address, maintain};
    use crate::DispatchesSerially;
    use crate::store::ReadsLaunchAttempt;
    use crate::store::metaflow::{PreparesDeclaredMetaflow, SleepsMetaflows};
    use signal_flow::Origin;

    for materialized in [false, true] {
        let mut fixture = NexusFixture::new();
        let world = fixture.fresh_claude_world();
        let at = address(Model::Sol);
        maintain(&fixture, at.clone());
        if materialized {
            assert!(fixture.nexus.store.prepare_declared_metaflow(&at).unwrap());
        }
        let before = fixture.nexus.store.metaflow(&at).unwrap();
        assert_eq!(
            before.as_ref().map(|row| row.state.clone()),
            materialized.then_some(flow_ethos::State::Asleep)
        );
        let mut profile = seat(Aspect::Mind, Model::Sol, "claude-fixture", "public-start");
        profile.address = at.clone();
        profile.instruction_prompt.0 = "This caller text must not start the seat".into();
        let calls = world.calls();
        assert_eq!(
            fixture
                .nexus
                .dispatch_serially(Input::StartProfile(profile), Origin::Unbound),
            Output::StartRejected(StartRejection::StartRequired)
        );
        assert_eq!(fixture.nexus.store.metaflow(&at).unwrap(), before);
        assert!(
            fixture
                .nexus
                .store
                .launch_attempt("public-start")
                .unwrap()
                .is_none()
        );
        assert_eq!(world.calls(), calls, "a refused profile reached Herdr");

        let answer = fixture
            .nexus
            .dispatch_serially(Input::Start(at.clone()), Origin::Unbound);
        let Output::Started(started) = answer else {
            panic!("address Start must succeed: {answer:?}\n{}", world.calls());
        };
        assert_eq!(
            fixture.nexus.store.metaflow(&at).unwrap().unwrap().state,
            flow_ethos::State::Awake(started.flow_id.clone())
        );
        assert_eq!(world.claude_starts(), 1);
        assert_eq!(world.user_turns(&fixture).len(), 1);

        // The archived request still reads its exact settled profile, but is
        // neither fresh authority nor a way to change that profile.
        let request = fixture
            .nexus
            .store
            .launch_requests_bound_to(&started.flow_id.0)
            .unwrap()
            .pop()
            .expect("the exact launch request");
        let mut exact = fixture
            .nexus
            .store
            .launch_attempt(&request)
            .unwrap()
            .unwrap()
            .launch_profile;
        let calls = world.calls();
        assert_eq!(
            fixture
                .nexus
                .dispatch_serially(Input::StartProfile(exact.clone()), Origin::Unbound),
            Output::Started(started)
        );
        exact.instruction_prompt.0.push_str("rival");
        assert_eq!(
            fixture
                .nexus
                .dispatch_serially(Input::StartProfile(exact), Origin::Unbound),
            Output::StartRejected(StartRejection::LaunchRequestConflict)
        );
        assert_eq!(world.calls(), calls);
    }
}

#[test]
fn a_sol_start_needs_no_other_seat() {
    let fixture = NexusFixture::new();
    fixture.claims_flow_ids();
    let _ = fs::remove_file(&fixture.snapshot_program);
    configure(&fixture, &[(Model::Sol, "gpt-6-sol")]);
    let secondary = seat(Aspect::Mind, Model::Sol, "gpt-6-sol", "secondary-request");
    assert_eq!(
        fixture.nexus.dispatch(Input::StartProfile(secondary)),
        Output::StartRejected(pane_unopened())
    );
}

/// A Start of { Mind topics Astra } waits for no other model's seat: with
/// no { Mind topics Sol } metaflow at all it goes on to launch, its attempt
/// reserved, and no Sol metaflow is made or started for it.
#[test]
fn a_start_waits_for_no_other_models_seat() {
    use crate::store::ReadsLaunchAttempt;
    use crate::store::metaflow::SleepsMetaflows;
    let fixture = NexusFixture::new();
    fixture.claims_flow_ids();
    let _ = fs::remove_file(&fixture.snapshot_program);
    // This independent-address fixture routes Astra through the known
    // Codex test endpoint; production meta Configure enforces Astra's exact id.
    configure(&fixture, &[(Model::Astra, "gpt-6-sol")]);
    let mut astra = seat(Aspect::Mind, Model::Astra, "gpt-6-sol", "astra-request");
    astra.address.topic = flow_ethos::Topic("topics".into());
    assert_eq!(
        fixture.nexus.dispatch(Input::StartProfile(astra.clone())),
        Output::StartRejected(pane_unopened())
    );
    assert!(
        fixture
            .nexus
            .store
            .launch_attempt("astra-request")
            .unwrap()
            .is_some(),
        "the admitted Start reserved its attempt"
    );
    assert_eq!(
        fixture
            .nexus
            .store
            .metaflow(&signal_flow::Address {
                aspect: Aspect::Mind,
                topic: flow_ethos::Topic("topics".into()),
                model: Model::Sol,
            })
            .unwrap(),
        None,
        "no other model's metaflow is made for the Start"
    );
}

/// A topic that is not an uncapitalized camelCase identifier is refused by
/// type, carrying the topic as written, at Start and at Configure, before
/// anything is written; one that is, capitals within, is kept as written.
#[test]
fn a_topic_that_is_not_camel_case_is_refused_at_start_and_configure() {
    use crate::Dispatches;
    use crate::store::ReadsLaunchAttempt;
    let fixture = NexusFixture::new();
    fixture.claims_flow_ids();
    let _ = fs::remove_file(&fixture.snapshot_program);
    configure(&fixture, &[(Model::Sol, "gpt-6-sol")]);
    for topic in [
        "PrimaryCommitting",
        "primary-committing",
        "primary_committing",
        "",
        "9lives",
    ] {
        let mut start = seat(Aspect::Mind, Model::Sol, "gpt-6-sol", "topic-request");
        start.address.topic = flow_ethos::Topic(topic.into());
        assert_eq!(
            fixture.nexus.dispatch(Input::StartProfile(start)),
            Output::StartRejected(StartRejection::TopicRefused(flow_ethos::Topic(
                topic.into()
            ))),
            "{topic:?}"
        );
        assert_eq!(
            fixture.nexus.store.launch_attempt("topic-request").unwrap(),
            None
        );
        let declared = meta_signal_flow::ConfigureMetaflow {
            // The topic here is not a name, so no fixture name is spelled from
            // it: the role is the fixture name of a valid Address.
            role: signal_flow::Address {
                aspect: Aspect::Mind,
                topic: flow_ethos::Topic("topicRefused".into()),
                model: Model::Sol,
            }
            .fixture_role(),
            effort: meta_signal_flow::Effort::Default,
            leave_outs: signal_flow::LeaveOuts(Vec::new()),
            root_option: None,
            address: signal_flow::Address {
                aspect: Aspect::Mind,
                topic: flow_ethos::Topic(topic.into()),
                model: Model::Sol,
            },
            system_modules: signal_flow::SystemModules(vec![signal_flow::ModuleIdentity(
                "spirit:core:0".into(),
            )]),
            prompt_modules: signal_flow::PromptModules(vec![]),
            flow_kind: signal_flow::FlowKind::Regular,
            tool_set: signal_flow::ToolSet::Default,
            continuity: meta_signal_flow::Continuity::OneShot,
            refresh_mode: meta_signal_flow::RefreshMode::Automatic,
            purpose: meta_signal_flow::Purpose(String::new()),
            records: meta_signal_flow::Records(vec![]),
        };
        assert_eq!(
            fixture
                .nexus
                .dispatch_meta(meta_signal_flow::Input::Configure(
                    meta_signal_flow::ConfigurationChange::Metaflows(vec![declared])
                )),
            meta_signal_flow::Output::ConfigureRefused(
                meta_signal_flow::ConfigureRefusal::TopicRefused(flow_ethos::Topic(topic.into()))
            ),
            "{topic:?}"
        );
    }
    let mut kept = seat(Aspect::Mind, Model::Sol, "gpt-6-sol", "kept-request");
    kept.address.topic = flow_ethos::Topic("primaryCommitting".into());
    assert_eq!(
        fixture.nexus.dispatch(Input::StartProfile(kept)),
        Output::StartRejected(pane_unopened())
    );
    let attempt = fixture
        .nexus
        .store
        .launch_attempt("kept-request")
        .unwrap()
        .expect("a camelCase topic is admitted");
    assert_eq!(
        attempt.launch_profile.address.topic,
        flow_ethos::Topic("primaryCommitting".into())
    );
}

/// A Send whose recipient Address has a topic that is not camelCase is
/// refused TopicRefused, carrying the topic as written, before anything is
/// queued; an abrupt one fails with that refusal.
#[test]
fn a_send_to_a_bad_topic_is_topic_refused() {
    use crate::sending::SendsRequests;
    use crate::store::metaflow::SleepsMetaflows;
    use signal_flow::{Address, SendRequest};
    let fixture = NexusFixture::new();
    for topic in ["PrimaryCommitting", "primary-committing", "", "9lives"] {
        let recipient = Address {
            aspect: Aspect::Mind,
            topic: flow_ethos::Topic(topic.into()),
            model: Model::Sol,
        };
        let sent = fixture.nexus.send_request(
            SendRequest {
                address: recipient.clone(),
                sendable_message: signal_flow::SendableMessage::Soft(
                    signal_flow::SendableRequest::Order("Never queued.".into()),
                ),
            },
            None,
        );
        assert_eq!(
            sent.response,
            Output::SendRefused(signal_flow::VisibleRefusal::TopicRefused(
                flow_ethos::Topic(topic.into())
            )),
            "{topic:?}"
        );
        assert!(sent.pending.is_none());
        assert_eq!(fixture.nexus.store.metaflow(&recipient).unwrap(), None);
        let abrupt = fixture.nexus.send_request(
            SendRequest {
                address: recipient,
                sendable_message: signal_flow::SendableMessage::HardAbrupt(
                    signal_flow::SendableRequest::Order("Never typed.".into()),
                ),
            },
            None,
        );
        assert_eq!(
            abrupt.response,
            Output::Failed(signal_flow::VisibleSendFailure::Unadmitted(
                signal_flow::VisibleSendFailureReason::Refused(
                    signal_flow::VisibleRefusal::TopicRefused(flow_ethos::Topic(topic.into()))
                )
            )),
            "{topic:?}"
        );
    }
}

/// A Launch naming a topic that is not camelCase is refused TopicRefused,
/// as Start and Configure refuse it.
#[test]
fn launch_with_a_bad_topic_is_topic_refused() {
    use crate::Dispatches;
    use signal_flow::{Address, LaunchRequest, Remembering};
    let fixture = NexusFixture::new();
    fixture.claims_flow_ids();
    let _ = fs::remove_file(&fixture.snapshot_program);
    configure(&fixture, &[(Model::Sol, "gpt-6-sol")]);
    let response = fixture.nexus.dispatch(Input::Launch(LaunchRequest {
        address: Address {
            aspect: Aspect::Mind,
            topic: flow_ethos::Topic("PrimaryCommitting".into()),
            model: Model::Sol,
        },
        remembering: Remembering::Predecessors(signal_flow::RememberingDepth(0)),
        instruction_prompt: signal_flow::InstructionPrompt(String::new()),
    }));
    assert_eq!(
        response,
        Output::StartRejected(StartRejection::TopicRefused(flow_ethos::Topic(
            "PrimaryCommitting".into()
        ))),
    );
}

#[test]
fn an_explicit_claude_catalog_is_refused_publicly_before_any_native_effect() {
    use super::ControlsHerdrSnapshot;
    use signal_flow::{
        DeclaredTools, FixedTools, HarnessKind, ToolCatalogObservation, ToolCatalogRefusal,
        ToolSet, Unenforceable_Data,
    };

    let fixture = NexusFixture::new();
    fixture.claims_flow_ids();
    let _ = fs::remove_file(&fixture.snapshot_program);
    // Intentionally synthetic Sol -> Claude fixture state: this isolates
    // catalog enforcement; configure() writes only fixture state, not meta.
    configure(&fixture, &[(Model::Sol, "claude-sonnet-4")]);

    let mut explicit = seat(
        Aspect::Mind,
        Model::Sol,
        "claude-sonnet-4",
        "explicit-catalog",
    );
    let declared = vec!["Bash".into(), "Read".into()];
    explicit.tool_set = ToolSet::Explicit(declared.clone());
    assert_eq!(
        fixture.nexus.dispatch(Input::StartProfile(explicit)),
        Output::StartRejected(StartRejection::ToolCatalogRefused(
            ToolCatalogRefusal::Unenforceable(Unenforceable_Data {
                harness_kind: HarnessKind::Claude,
                tool_catalog_observation: ToolCatalogObservation {
                    declared_tools: DeclaredTools(declared),
                    fixed_tools: FixedTools(vec![]),
                    observed_tools_option: None,
                },
            })
        ))
    );
    assert!(fixture.typed().is_none(), "no prompt reached a native pane");
    assert!(
        !fixture
            .directory
            .path()
            .join("herdr-operations.log")
            .exists(),
        "no pane or provider command was attempted"
    );

    // Default Claude catalogs retain their previous path and reach Herdr.
    let default = seat(
        Aspect::Mind,
        Model::Sol,
        "claude-sonnet-4",
        "default-catalog",
    );
    assert_eq!(
        fixture.nexus.dispatch(Input::StartProfile(default)),
        Output::StartRejected(pane_unopened())
    );
}
