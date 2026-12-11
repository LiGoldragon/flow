//! A Start is admitted by its own faculty alone: no model ranks above
//! another, so no Start waits for another model's seat and nothing starts
//! first.

use super::model::{configure, seat};
use super::waking::declare_launched;
use super::{NexusFixture, pane_unopened};
use crate::Dispatches;
use crate::store::faculty_fixture::NamesFixtureFaculty;
use signal_flow::{Input, Model, Output, StartRejection};
use std::fs;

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
        maintain(&fixture, at.clone(), Model::Sol);
        if materialized {
            assert!(fixture.nexus.store.prepare_declared_metaflow(&at).unwrap());
        }
        let before = fixture.nexus.store.metaflow(&at).unwrap();
        assert_eq!(
            before.as_ref().map(|row| row.state.clone()),
            materialized.then_some(flow_ethos::State::Asleep)
        );
        let mut profile = seat("Mind", Model::Sol, "claude-fixture", "public-start");
        profile.faculty = at.clone();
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
    let secondary = seat("Mind", Model::Sol, "gpt-6-sol", "secondary-request");
    declare_launched(&fixture, &secondary, Model::Sol);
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
    let mut astra = seat("Mind", Model::Astra, "gpt-6-sol", "astra-request");
    astra.faculty = "topicsMindAstra".fixture_faculty();
    declare_launched(&fixture, &astra, Model::Astra);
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
            .metaflow(&"topicsMindSol".fixture_faculty())
            .unwrap(),
        None,
        "no other model's metaflow is made for the Start"
    );
}

#[test]
fn an_explicit_claude_catalog_is_refused_publicly_before_any_native_effect() {
    use super::ControlsHerdrSnapshot;
    use signal_flow::{
        DeclaredTools, FixedTools, HarnessKind, ToolCatalogObservation, ToolCatalogRefusal, ToolSet,
    };

    let fixture = NexusFixture::new();
    fixture.claims_flow_ids();
    let _ = fs::remove_file(&fixture.snapshot_program);
    // Intentionally synthetic Sol -> Claude fixture state: this isolates
    // catalog enforcement; configure() writes only fixture state, not meta.
    configure(&fixture, &[(Model::Sol, "claude-sonnet-4")]);

    let mut explicit = seat("Mind", Model::Sol, "claude-sonnet-4", "explicit-catalog");
    let declared = vec!["Bash".into(), "Read".into()];
    explicit.tool_set = ToolSet::Explicit(declared.clone());
    declare_launched(&fixture, &explicit, Model::Sol);
    assert_eq!(
        fixture.nexus.dispatch(Input::StartProfile(explicit)),
        Output::StartRejected(StartRejection::ToolCatalogRefused(ToolCatalogRefusal {
            harness_kind: HarnessKind::Claude,
            tool_catalog_observation: ToolCatalogObservation {
                declared_tools: DeclaredTools(declared),
                fixed_tools: FixedTools(vec![]),
                observed_tools_option: None,
            },
        }))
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
    let default = seat("Mind", Model::Sol, "claude-sonnet-4", "default-catalog");
    declare_launched(&fixture, &default, Model::Sol);
    assert_eq!(
        fixture.nexus.dispatch(Input::StartProfile(default)),
        Output::StartRejected(pane_unopened())
    );
}
