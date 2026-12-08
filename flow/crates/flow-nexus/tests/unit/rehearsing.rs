use super::NexusFixture;
use crate::Dispatches;
use crate::emission::WritesHerdrCommandLine;
use crate::harness_command::{
    ClaudeCommandTitle, HarnessCommandResources, ParsesHarnessFlags, RehearsesHarnessResources,
    RendersShellCommand,
};
use crate::herdr::HerdrCli;
use crate::herdr::launch::ConstructsHarnessCommand;
use crate::store::faculty_fixture::{NamesFixtureFaculty, RegistersFixtureNames};
use crate::store::{ManagesMetaflowState, ReadsFlowRows, ReadsLaunchAttempt};
use crate::title::TitlesFlow;
use signal_flow::{
    Address, Aspect, ComposedLaunch, FirstPromptPayload, HarnessFlagsRefusal, HarnessKind,
    LaunchProfile, Model, Remembering, SystemPrompt, TargetReceiptRequest, ToolSet,
};

trait RehearsalFixture {
    fn launch(harness: HarnessKind) -> ComposedLaunch;
    fn actual_resources(harness: &HarnessKind) -> HarnessCommandResources;
    fn substitute(words: Vec<String>, harness: &HarnessKind) -> Vec<String>;
}

struct Fixture;

impl RehearsalFixture for Fixture {
    fn launch(harness: HarnessKind) -> ComposedLaunch {
        let model = match harness {
            HarnessKind::Claude => "claude-opus-5-5",
            HarnessKind::Codex => "gpt-6.2-sol",
        };
        let profile = LaunchProfile {
            launch_request_id: signal_flow::LaunchRequestId("request-fixture".into()),
            system_modules: signal_flow::SystemModules(vec![signal_flow::ModuleIdentity(
                "spirit:core:0".into(),
            )]),
            prompt_modules: signal_flow::PromptModules(vec![]),
            remembering: Remembering::Predecessors(signal_flow::RememberingDepth(0)),
            address: Address {
                aspect: Aspect::Mind,
                topic: flow_ethos::Topic("core".into()),
                model: Model::Sol,
            },
            model_name: flow_ethos::ModelName(model.into()),
            effort: signal_flow::Effort("medium".into()),
            flow_id_option: None,
            herdr_session_name: signal_flow::HerdrSessionName("actual-session".into()),
            leave_outs_option: None,
            flow_kind: signal_flow::FlowKind::Regular,
            tool_set: ToolSet::Default,
            instruction_prompt: signal_flow::InstructionPrompt("Begin.".into()),
        };
        ComposedLaunch {
            launch_profile: profile,
            harness_kind: harness,
            system_prompt: SystemPrompt {
                system_prompt_text: signal_flow::SystemPromptText("system".into()),
                system_prompt_sha256: signal_flow::SystemPromptSha256("system-sha".into()),
            },
            first_prompt_payload: FirstPromptPayload {
                first_prompt_body: signal_flow::FirstPromptBody("Begin.".into()),
                prompt_sha256: signal_flow::PromptSha256("prompt-sha".into()),
                prompt_part_vector: vec![],
            },
            target_receipt_request: TargetReceiptRequest {
                launch_request_id: signal_flow::LaunchRequestId("request-fixture".into()),
                prompt_sha256: signal_flow::PromptSha256("prompt-sha".into()),
            },
            leave_outs: signal_flow::LeaveOuts(vec![]),
        }
    }

    fn actual_resources(harness: &HarnessKind) -> HarnessCommandResources {
        HarnessCommandResources {
            herdr_session: "actual-session".into(),
            agent: "actual-agent".into(),
            pane: "actual-pane".into(),
            program: match harness {
                HarnessKind::Claude => "claude".into(),
                HarnessKind::Codex => "/nix/store/codex/bin/codex".into(),
            },
            codex_socket: (harness == &HarnessKind::Codex).then(|| "/run/codex.sock".into()),
            claude_settings: (harness == &HarnessKind::Claude)
                .then(|| "{\"permissions\":{}}".into()),
            claude_title: (harness == &HarnessKind::Claude).then(|| {
                ClaudeCommandTitle::Native(
                    Self::launch(harness.clone())
                        .launch_profile
                        .native_title(None, signal_flow::FlowId("abc123".into()))
                        .unwrap(),
                )
            }),
            prompt_fd: (harness == &HarnessKind::Claude).then(|| "/proc/self/fd/17".into()),
            claude_session: (harness == &HarnessKind::Claude).then(|| "claude-session".into()),
            claude_resume: None,
            thread: (harness == &HarnessKind::Codex).then(|| "codex-thread".into()),
            composed_effects: crate::generated::starter::ComposedEffects(Vec::new()),
        }
    }

    fn substitute(mut words: Vec<String>, harness: &HarnessKind) -> Vec<String> {
        let actual = Self::actual_resources(harness);
        for word in &mut words {
            *word = match word.as_str() {
                "<session>" => actual.herdr_session.clone(),
                "<agent>" => actual.agent.clone(),
                "<pane>" => actual.pane.clone(),
                "<codex-client>" => actual.program.clone(),
                "unix://<codex-socket>" => {
                    format!("unix://{}", actual.codex_socket.as_ref().unwrap())
                }
                "<settings>" => actual.claude_settings.clone().unwrap(),
                "<flow-id>" => "{ Mind core Sol abc123 }".into(),
                "<prompt-fd>" => actual.prompt_fd.clone().unwrap(),
                "<claude-session>" => actual.claude_session.clone().unwrap(),
                "<thread>" => actual.thread.clone().unwrap(),
                other => other.to_owned(),
            };
        }
        words
    }
}

#[test]
fn configured_flags_follow_the_exact_non_expanding_grammar() {
    for (source, expected) in [
        ("", vec![]),
        (" \t\n ", vec![]),
        ("a b", vec!["a", "b"]),
        ("'' \"\"", vec!["", ""]),
        ("' a $ ` \\ ' tail", vec![" a $ ` \\ ", "tail"]),
        ("\"a b\"", vec!["a b"]),
        ("\"\\$ \\` \\\" \\\\\"", vec!["$ ` \" \\"]),
        ("\"\\q\"", vec!["\\q"]),
        ("one\\ two", vec!["one two"]),
        ("one\\\ntwo", vec!["onetwo"]),
        ("\"one\\\ntwo\"", vec!["onetwo"]),
        ("# ; | > Artifact*", vec!["#", ";", "|", ">", "Artifact*"]),
    ] {
        assert_eq!(
            source.harness_arguments().unwrap(),
            expected.into_iter().map(str::to_owned).collect::<Vec<_>>(),
            "{source:?}"
        );
    }
    for (source, refusal) in [
        ("'open", HarnessFlagsRefusal::UnclosedSingleQuote),
        ("\"open", HarnessFlagsRefusal::UnclosedDoubleQuote),
        ("tail\\", HarnessFlagsRefusal::TrailingEscape),
        ("\"tail\\", HarnessFlagsRefusal::TrailingEscape),
    ] {
        assert_eq!(source.harness_arguments(), Err(refusal));
    }
}

#[test]
fn one_constructor_gives_actual_and_rehearsal_the_same_argv_shape() {
    let herdr = HerdrCli::default();
    let tail = "--disallowedTools 'Artifact*' ''"
        .harness_arguments()
        .unwrap();
    for harness in [HarnessKind::Claude, HarnessKind::Codex] {
        let launch = Fixture::launch(harness.clone());
        let actual = herdr
            .command_line(
                &herdr
                    .harness_command(&launch, Fixture::actual_resources(&harness), &tail)
                    .unwrap(),
            )
            .expect("fixture Herdr command");
        let rehearsed = herdr
            .command_line(
                &herdr
                    .harness_command(&launch, HarnessCommandResources::rehearsal(&harness), &tail)
                    .unwrap(),
            )
            .expect("fixture Herdr command");
        assert_eq!(Fixture::substitute(rehearsed, &harness), actual);
        let tail_at = actual
            .windows(tail.len())
            .position(|window| window == tail)
            .expect("configured tail remains whole");
        assert!(
            tail_at
                > actual
                    .iter()
                    .position(|word| word == "medium" || word.ends_with("=medium"))
                    .unwrap()
        );
        if harness == HarnessKind::Codex {
            assert_eq!(&actual[tail_at + tail.len()..][..1], ["resume"]);
        } else {
            assert_eq!(tail_at + tail.len(), actual.len());
        }
    }
}

#[test]
fn shell_render_quotes_every_word_and_round_trips_through_posix_parsing() {
    let words = vec![
        "herdr".to_owned(),
        "<pane>".to_owned(),
        "".to_owned(),
        "a b".to_owned(),
        "single'quote".to_owned(),
        "$HOME;|>Artifact*`x`".to_owned(),
    ];
    let rendered = words.shell_command();
    assert_eq!(
        rendered,
        "'herdr' '<pane>' '' 'a b' 'single'\\''quote' '$HOME;|>Artifact*`x`'"
    );
    let script = format!("set -- {rendered}; printf '%s\\0' \"$@\"");
    let output = std::process::Command::new("sh")
        .args(["-c", &script])
        .output()
        .expect("controlled POSIX parser runs");
    assert!(output.status.success());
    let mut fields = output.stdout.split(|byte| *byte == 0).collect::<Vec<_>>();
    assert_eq!(fields.pop(), Some([].as_slice()));
    let parsed = fields
        .into_iter()
        .map(|word| String::from_utf8(word.to_vec()).unwrap())
        .collect::<Vec<_>>();
    assert_eq!(parsed, words);
}

#[test]
fn production_rehearse_success_and_refusal_create_nothing() {
    let fixture = NexusFixture::new();
    let address = Address {
        aspect: Aspect::Field,
        topic: flow_ethos::Topic("rehearseTest".into()),
        model: Model::Sol,
    };
    let declaration = meta_signal_flow::ConfigureMetaflow {
        faculty: address.fixture_faculty(),
        effort: meta_signal_flow::Effort::Default,
        address: address.clone(),
        leave_outs: signal_flow::LeaveOuts(Vec::new()),
        root_option: None,
        system_modules: signal_flow::SystemModules(vec![signal_flow::ModuleIdentity(
            "spirit:core:0".into(),
        )]),
        prompt_modules: signal_flow::PromptModules(vec![signal_flow::ModuleIdentity(
            "knowledge:main-flow:0".into(),
        )]),
        flow_kind: signal_flow::FlowKind::Regular,
        tool_set: ToolSet::Default,
        continuity: meta_signal_flow::Continuity::OneShot,
        refresh_mode: meta_signal_flow::RefreshMode::Automatic,
        purpose: meta_signal_flow::Purpose(String::new()),
        records: meta_signal_flow::Records(vec![]),
    };
    fixture
        .nexus
        .store
        .configure_change(std::slice::from_ref(&declaration).fixture_domains())
        .unwrap();
    for change in [
        meta_signal_flow::ConfigurationChange::Metaflows(vec![declaration]),
        meta_signal_flow::ConfigurationChange::Models(vec![meta_signal_flow::ConfigureModel {
            model: Model::Sol,
            native: meta_signal_flow::Native("fixture-model".into()),
        }]),
        meta_signal_flow::ConfigurationChange::HarnessFlags(vec![
            meta_signal_flow::ConfigureHarnessFlags {
                address: address.clone(),
                harness_flag_text: meta_signal_flow::HarnessFlagText(
                    "--literal 'Artifact*'".into(),
                ),
            },
        ]),
    ] {
        fixture.nexus.store.configure_change(change).unwrap();
    }
    let request = signal_flow::LaunchRequest {
        address: address.clone(),
        remembering: Remembering::Predecessors(signal_flow::RememberingDepth(0)),
        instruction_prompt: signal_flow::InstructionPrompt("Rehearse only.".into()),
    };
    let before_configuration = fixture.nexus.store.configuration_snapshot().unwrap();
    let before_flows = fixture.nexus.store.flow_nodes().unwrap();
    let call_log = fixture.directory.path().join("rehearse-herdr-calls");
    std::fs::write(
        &fixture.snapshot_program,
        format!(
            "#!/bin/sh\nprintf '%s\\n' \"$*\" >> '{}'\nexit 97\n",
            call_log.display()
        ),
    )
    .unwrap();
    use std::os::unix::fs::PermissionsExt;
    std::fs::set_permissions(
        &fixture.snapshot_program,
        std::fs::Permissions::from_mode(0o755),
    )
    .unwrap();

    let signal_flow::Output::Rehearsed(command) = fixture
        .nexus
        .dispatch(signal_flow::Input::Rehearse(request.clone()))
    else {
        panic!("valid rehearsal answers its command")
    };
    assert!(command.0.contains("'<pane>'"));
    assert!(command.0.contains("'<thread>'"));
    assert!(command.0.ends_with("'resume' '<thread>'"));
    assert!(command.0.contains("'--literal' 'Artifact*'"));
    assert_eq!(
        command.0.matches("model_reasoning_effort=medium").count(),
        1
    );
    fixture
        .nexus
        .store
        .configure_change(meta_signal_flow::ConfigurationChange::ModelEffort(
            meta_signal_flow::ModelEffort {
                model: Model::Sol,
                effort: meta_signal_flow::Effort::Sol(meta_signal_flow::SolEffort::ExtraHigh),
            },
        ))
        .unwrap();
    let signal_flow::Output::Rehearsed(extra_high) = fixture
        .nexus
        .dispatch(signal_flow::Input::Rehearse(request.clone()))
    else {
        panic!("ExtraHigh rehearsal answers its command")
    };
    assert_eq!(
        extra_high.0,
        command.0.replace(
            "model_reasoning_effort=medium",
            "model_reasoning_effort=xhigh"
        )
    );
    fixture
        .nexus
        .store
        .configure_change(meta_signal_flow::ConfigurationChange::ModelEffort(
            meta_signal_flow::ModelEffort {
                model: Model::Sol,
                effort: meta_signal_flow::Effort::Sol(meta_signal_flow::SolEffort::Medium),
            },
        ))
        .unwrap();
    assert_eq!(
        fixture.nexus.store.configuration_snapshot().unwrap(),
        before_configuration
    );
    assert_eq!(fixture.nexus.store.flow_nodes().unwrap(), before_flows);
    assert!(
        fixture
            .nexus
            .store
            .launch_attempt("rehearse-launch")
            .unwrap()
            .is_none()
    );
    assert!(
        fixture
            .nexus
            .herdr
            .held_system_prompts
            .lock()
            .unwrap()
            .is_empty()
    );
    assert!(!call_log.exists(), "rehearsal made no Herdr/native call");

    fixture
        .nexus
        .store
        .configure_change(meta_signal_flow::ConfigurationChange::HarnessFlags(vec![
            meta_signal_flow::ConfigureHarnessFlags {
                address,
                harness_flag_text: meta_signal_flow::HarnessFlagText("'unfinished".into()),
            },
        ]))
        .unwrap();
    let malformed_baseline = fixture.nexus.store.configuration_snapshot().unwrap();
    assert_eq!(
        fixture
            .nexus
            .dispatch(signal_flow::Input::Rehearse(request)),
        signal_flow::Output::RehearseRejected(signal_flow::StartRejection::MalformedHarnessFlags(
            HarnessFlagsRefusal::UnclosedSingleQuote
        ))
    );
    assert_eq!(
        fixture.nexus.store.configuration_snapshot().unwrap(),
        malformed_baseline
    );
    assert_eq!(fixture.nexus.store.flow_nodes().unwrap(), before_flows);
    assert!(!call_log.exists(), "refusal made no Herdr/native call");
}

#[test]
fn all_model_efforts_render_once_and_harness_default_is_omitted() {
    use crate::store::effort_configuration::NativeEffort;
    use meta_signal_flow::{
        AstraEffort, Effort, FableEffort, HaikuEffort, LunaEffort, OpusEffort, SolEffort,
        SonnetEffort, TerraEffort,
    };
    let herdr = HerdrCli::default();
    let efforts = [
        (Effort::Default, ""),
        (Effort::Fable(FableEffort::Low), "low"),
        (Effort::Fable(FableEffort::Medium), "medium"),
        (Effort::Fable(FableEffort::High), "high"),
        (Effort::Fable(FableEffort::ExtraHigh), "xhigh"),
        (Effort::Fable(FableEffort::Max), "max"),
        (Effort::Opus(OpusEffort::Low), "low"),
        (Effort::Opus(OpusEffort::Medium), "medium"),
        (Effort::Opus(OpusEffort::High), "high"),
        (Effort::Opus(OpusEffort::ExtraHigh), "xhigh"),
        (Effort::Opus(OpusEffort::Max), "max"),
        (Effort::Sonnet(SonnetEffort::Low), "low"),
        (Effort::Sonnet(SonnetEffort::Medium), "medium"),
        (Effort::Sonnet(SonnetEffort::High), "high"),
        (Effort::Sonnet(SonnetEffort::ExtraHigh), "xhigh"),
        (Effort::Sonnet(SonnetEffort::Max), "max"),
        (Effort::Haiku(HaikuEffort::Low), "low"),
        (Effort::Haiku(HaikuEffort::Medium), "medium"),
        (Effort::Haiku(HaikuEffort::High), "high"),
        (Effort::Haiku(HaikuEffort::ExtraHigh), "xhigh"),
        (Effort::Haiku(HaikuEffort::Max), "max"),
        (Effort::Astra(AstraEffort::Low), "low"),
        (Effort::Astra(AstraEffort::Medium), "medium"),
        (Effort::Astra(AstraEffort::High), "high"),
        (Effort::Astra(AstraEffort::ExtraHigh), "xhigh"),
        (Effort::Astra(AstraEffort::Max), "max"),
        (Effort::Astra(AstraEffort::Ultra), "ultra"),
        (Effort::Sol(SolEffort::Low), "low"),
        (Effort::Sol(SolEffort::Medium), "medium"),
        (Effort::Sol(SolEffort::High), "high"),
        (Effort::Sol(SolEffort::ExtraHigh), "xhigh"),
        (Effort::Sol(SolEffort::Max), "max"),
        (Effort::Sol(SolEffort::Ultra), "ultra"),
        (Effort::Luna(LunaEffort::Low), "low"),
        (Effort::Luna(LunaEffort::Medium), "medium"),
        (Effort::Luna(LunaEffort::High), "high"),
        (Effort::Luna(LunaEffort::ExtraHigh), "xhigh"),
        (Effort::Luna(LunaEffort::Max), "max"),
        (Effort::Terra(TerraEffort::Low), "low"),
        (Effort::Terra(TerraEffort::Medium), "medium"),
        (Effort::Terra(TerraEffort::High), "high"),
        (Effort::Terra(TerraEffort::ExtraHigh), "xhigh"),
        (Effort::Terra(TerraEffort::Max), "max"),
        (Effort::Terra(TerraEffort::Ultra), "ultra"),
    ];
    for harness in [HarnessKind::Claude, HarnessKind::Codex] {
        for (effort, expected) in efforts.clone() {
            let mut launch = Fixture::launch(harness.clone());
            launch.launch_profile.effort = signal_flow::Effort(effort.native_effort().into());
            let command = herdr
                .harness_command(
                    &launch,
                    HarnessCommandResources::rehearsal(&harness),
                    &Vec::new(),
                )
                .unwrap();
            let words = herdr.command_line(&command).expect("fixture Herdr command");
            let settings: Vec<_> = words
                .iter()
                .enumerate()
                .filter_map(|(index, word)| {
                    if word == "--effort" {
                        Some(words[index + 1].as_str())
                    } else {
                        word.strip_prefix("model_reasoning_effort=")
                    }
                })
                .collect();
            if expected.is_empty() {
                assert!(settings.is_empty());
            } else {
                assert_eq!(settings, [expected]);
            }
        }
    }
}

/// A fixture nexus whose Herdr is placed under the one configured session,
/// as a running Nexus has it, and one declared address to rehearse.
trait PlacesRehearsedSession {
    fn place_named_herdr(&self) -> signal_flow::HerdrSessionName;
    fn declare_rehearsed(&self, address: &Address, native: &str);
}

impl PlacesRehearsedSession for NexusFixture {
    fn place_named_herdr(&self) -> signal_flow::HerdrSessionName {
        use crate::herdr::{HerdrTarget, NamedHerdr, PlacesHerdr};
        use crate::launching::NamesLaunchSession;
        let session = self.nexus.launch_session().unwrap();
        let root = self.directory.path().join("dedicated");
        self.nexus.herdr.place_herdr(HerdrTarget::Named(NamedHerdr {
            socket: root
                .join("herdr/sessions")
                .join(&session.0)
                .join("herdr.sock"),
            root,
            session: session.0.clone(),
        }));
        session
    }

    fn declare_rehearsed(&self, address: &Address, native: &str) {
        let declaration = meta_signal_flow::ConfigureMetaflow {
            faculty: address.fixture_faculty(),
            effort: meta_signal_flow::Effort::Default,
            address: address.clone(),
            leave_outs: signal_flow::LeaveOuts(Vec::new()),
            root_option: None,
            system_modules: signal_flow::SystemModules(vec![signal_flow::ModuleIdentity(
                "spirit:core:0".into(),
            )]),
            prompt_modules: signal_flow::PromptModules(vec![signal_flow::ModuleIdentity(
                "knowledge:main-flow:0".into(),
            )]),
            flow_kind: signal_flow::FlowKind::Regular,
            tool_set: ToolSet::Default,
            continuity: meta_signal_flow::Continuity::OneShot,
            refresh_mode: meta_signal_flow::RefreshMode::Automatic,
            purpose: meta_signal_flow::Purpose(String::new()),
            records: meta_signal_flow::Records(vec![]),
        };
        let store = &self.nexus.store;
        store
            .configure_change(std::slice::from_ref(&declaration).fixture_domains())
            .unwrap();
        for change in [
            meta_signal_flow::ConfigurationChange::Metaflows(vec![declaration]),
            meta_signal_flow::ConfigurationChange::Models(vec![meta_signal_flow::ConfigureModel {
                model: address.model.clone(),
                native: meta_signal_flow::Native(native.into()),
            }]),
        ] {
            store.configure_change(change).unwrap();
        }
    }
}

/// Every launch opens in the one configured session, so a rehearsal names
/// that session, and its command line passes the Named Herdr's own check,
/// which refuses a command naming any other session.
#[test]
fn a_rehearsal_names_the_configured_herdr_session_under_a_named_herdr() {
    for (model, native) in [
        (Model::Opus, "claude-opus-5-5"),
        (Model::Sol, "fixture-model"),
    ] {
        let fixture = NexusFixture::new();
        let session = fixture.place_named_herdr();
        assert_ne!(session.0, "<session>");
        let address = Address {
            aspect: Aspect::Field,
            topic: flow_ethos::Topic("rehearseNamed".into()),
            model: model.clone(),
        };
        fixture.declare_rehearsed(&address, native);
        let request = signal_flow::LaunchRequest {
            address,
            remembering: Remembering::Predecessors(signal_flow::RememberingDepth(0)),
            instruction_prompt: signal_flow::InstructionPrompt("Rehearse only.".into()),
        };
        let signal_flow::Output::Rehearsed(command) = fixture
            .nexus
            .dispatch(signal_flow::Input::Rehearse(request))
        else {
            panic!("{model:?} rehearsal under a Named Herdr answers its command")
        };
        assert!(
            command.0.contains(&format!("'--session' '{}'", session.0)),
            "{model:?}: {}",
            command.0
        );
        assert!(!command.0.contains("<session>"), "{model:?}: {}", command.0);
    }
}

/// The Agent start wait a Rehearse renders is the configured one, read at
/// each use: a Configure.Wait takes effect for the next rehearsal.
#[test]
fn a_configured_agent_start_wait_is_rendered_by_the_next_rehearsal() {
    let fixture = NexusFixture::new();
    let address = Address {
        aspect: Aspect::Field,
        topic: flow_ethos::Topic("rehearseWait".into()),
        model: Model::Sol,
    };
    let declaration = meta_signal_flow::ConfigureMetaflow {
        faculty: address.fixture_faculty(),
        effort: meta_signal_flow::Effort::Default,
        address: address.clone(),
        leave_outs: signal_flow::LeaveOuts(Vec::new()),
        root_option: None,
        system_modules: signal_flow::SystemModules(vec![signal_flow::ModuleIdentity(
            "spirit:core:0".into(),
        )]),
        prompt_modules: signal_flow::PromptModules(vec![signal_flow::ModuleIdentity(
            "knowledge:main-flow:0".into(),
        )]),
        flow_kind: signal_flow::FlowKind::Regular,
        tool_set: ToolSet::Default,
        continuity: meta_signal_flow::Continuity::OneShot,
        refresh_mode: meta_signal_flow::RefreshMode::Automatic,
        purpose: meta_signal_flow::Purpose(String::new()),
        records: meta_signal_flow::Records(vec![]),
    };
    fixture
        .nexus
        .store
        .configure_change(std::slice::from_ref(&declaration).fixture_domains())
        .unwrap();
    for change in [
        meta_signal_flow::ConfigurationChange::Metaflows(vec![declaration]),
        meta_signal_flow::ConfigurationChange::Models(vec![meta_signal_flow::ConfigureModel {
            model: Model::Sol,
            native: meta_signal_flow::Native("fixture-model".into()),
        }]),
    ] {
        fixture.nexus.store.configure_change(change).unwrap();
    }
    let request = signal_flow::LaunchRequest {
        address,
        remembering: Remembering::Predecessors(signal_flow::RememberingDepth(0)),
        instruction_prompt: signal_flow::InstructionPrompt("Rehearse only.".into()),
    };
    let rehearsed = |fixture: &NexusFixture| {
        let signal_flow::Output::Rehearsed(command) = fixture
            .nexus
            .dispatch(signal_flow::Input::Rehearse(request.clone()))
        else {
            panic!("a valid rehearsal answers its command")
        };
        command.0
    };
    let seeded = rehearsed(&fixture);
    assert!(seeded.contains("'--timeout' '30000'"), "{seeded}");
    let wait = meta_signal_flow::ConfigurationChange::Wait(meta_signal_flow::StepWait {
        wait_name: meta_signal_flow::WaitName::AgentStart,
        duration: meta_signal_flow::Duration(45_000),
    });
    assert_eq!(
        fixture
            .nexus
            .dispatch_meta(meta_signal_flow::Input::Configure(wait.clone())),
        meta_signal_flow::Output::Configured(wait)
    );
    assert_eq!(
        rehearsed(&fixture),
        seeded.replace("'--timeout' '30000'", "'--timeout' '45000'")
    );
}
