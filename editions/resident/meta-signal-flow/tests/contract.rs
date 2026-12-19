#![cfg(feature = "datom")]

use datom_codec::{Actualizing, Budget, Datomizable, Potential};
use meta_signal_flow::{Input, Output};
use protos::{Compactable, Protosizable, ReaderBudget};

fn budget() -> Budget {
    Budget {
        remaining: 4096,
        reader: ReaderBudget::try_from(4096).unwrap(),
        depth: 0,
        maximum_depth: 1024,
    }
}

#[test]
fn nexus_switch_round_trips_over_datom_and_signal() {
    use meta_signal_flow::{MatrixPath, SocketPath, SwitchRefused_Data};

    for (text, expected) in [
        (
            "Seal./run/flow-b/ordinary.sock",
            Input::Seal(SocketPath("/run/flow-b/ordinary.sock".into())),
        ),
        ("Unseal", Input::Unseal),
        (
            "Take./var/lib/flow-a/matrix",
            Input::Take(MatrixPath("/var/lib/flow-a/matrix".into())),
        ),
    ] {
        let input = Potential::<Input>::from(text)
            .actualize(&mut budget())
            .unwrap();
        assert_eq!(input, expected);
        assert_eq!(input.datomize(vec![]).protosize().compact(), text);
        let archive = rkyv::to_bytes::<rkyv::rancor::Error>(&input).unwrap();
        assert_eq!(
            rkyv::from_bytes::<Input, rkyv::rancor::Error>(&archive).unwrap(),
            input
        );
    }
    for (text, expected) in [
        (
            "Sealed./var/lib/flow-a/matrix",
            Output::Sealed(MatrixPath("/var/lib/flow-a/matrix".into())),
        ),
        ("Unsealed", Output::Unsealed),
        ("Taken", Output::Taken),
        (
            "Moved./run/flow-b/ordinary.sock",
            Output::Moved(SocketPath("/run/flow-b/ordinary.sock".into())),
        ),
        (
            "SwitchRefused.NotSealed",
            Output::SwitchRefused(SwitchRefused_Data::NotSealed),
        ),
        (
            "SwitchRefused.TakenAlready",
            Output::SwitchRefused(SwitchRefused_Data::TakenAlready),
        ),
        (
            "SwitchRefused.TakeUncertain",
            Output::SwitchRefused(SwitchRefused_Data::TakeUncertain),
        ),
        (
            "SwitchRefused.LinksUnmoved",
            Output::SwitchRefused(SwitchRefused_Data::LinksUnmoved),
        ),
    ] {
        let reply = Potential::<Output>::from(text)
            .actualize(&mut budget())
            .unwrap();
        assert_eq!(reply, expected);
        assert_eq!(reply.datomize(vec![]).protosize().compact(), text);
        let archive = rkyv::to_bytes::<rkyv::rancor::Error>(&reply).unwrap();
        assert_eq!(
            rkyv::from_bytes::<Output, rkyv::rancor::Error>(&archive).unwrap(),
            reply
        );
    }
}

#[test]
fn database_export_wire_round_trips() {
    let request = Input::ExportDatabase(meta_signal_flow::generated::signal::Path(
        "/var/tmp/flow-export.sema".to_owned(),
    ));
    let archive = rkyv::to_bytes::<rkyv::rancor::Error>(&request).unwrap();
    assert_eq!(
        rkyv::from_bytes::<Input, rkyv::rancor::Error>(&archive).unwrap(),
        request
    );

    let response = Output::DatabaseExported(meta_signal_flow::DatabaseExported_Data {
        destination: meta_signal_flow::Destination(meta_signal_flow::generated::signal::Path(
            "/var/tmp/flow-export.sema".to_owned(),
        )),
        snapshot: meta_signal_flow::Snapshot(17),
    });
    let archive = rkyv::to_bytes::<rkyv::rancor::Error>(&response).unwrap();
    assert_eq!(
        rkyv::from_bytes::<Output, rkyv::rancor::Error>(&archive).unwrap(),
        response
    );
}

#[test]
fn privileged_requests_have_concrete_datoms() {
    for text in [
        "Configure.Nexus.{ /home/li/primary { /etc/profiles/per-user/li/bin/codex-stable-flow-client /home/li/.codex /home/li/.codex/app-server-control/app-server-control.sock [ gpt-5.6-terra gpt-5.6-sol gpt-5.6-luna ] } { /etc/profiles/per-user/li/bin/codex-next-flow-client /home/li/.codex-next /home/li/.codex-next/app-server-control/app-server-control.sock [ gpt-6-sol gpt-6-luna gpt-6-astra ] } [ { Claude [ / ! # ] [ esc esc ] [ enter ] } { Codex [ / ! ] [ esc ] [] } ] [ Psyche ] Some./run/user/1001/message-nexus.sock None /run/user/1001/curriculum/curriculum.sock 60 None main /srv/herdr-config }",
        "Configuration",
        "Configure.SuccessorRecoveryText.«Recover the predecessor transcript.»",
        "Configure.EndedTurnRetention.64",
        "ConsumeReset.{ attempt-1 Next }",
        "ConsumeReset.{ attempt-2 Specific.credit-7 }",
        "RegisterFlow.{ da1e3f claude-session Claude Unavailable Unavailable Unbound Pending }",
        "MetaBindExisting.{ { messaging-build /run/user/1001/herdr.sock { 4100 1001 server-token } owner-flow } { Mind message Astra } { mind-flow Mind gpt-6 Codex mind-native workspace w12:p1 w12:t1 mind-terminal mind-agent { 4300 1001 mind-token } /home/li/primary } }",
    ] {
        let query = Potential::<Input>::from(text)
            .actualize(&mut budget())
            .unwrap_or_else(|_| panic!("not an Input Datom: {text}"));
        if text == "Configuration" {
            assert_eq!(query, Input::Configuration, "wrong unit query variant");
        }
        assert_eq!(
            query.datomize(vec![]).protosize().compact(),
            text,
            "Input Datom did not round-trip: {text}"
        );
    }
}

/// A binding names its flow's aspect and model and no power: a model
/// ranks above no other.
#[test]
fn a_flow_binding_carries_no_power() {
    let powered = "MetaBindExisting.{ { messaging-build /run/user/1001/herdr.sock { 4100 1001 server-token } owner-flow } { Mind message Astra } { mind-flow Mind High gpt-6 Codex mind-native workspace w12:p1 w12:t1 mind-terminal mind-agent { 4300 1001 mind-token } /home/li/primary } }";
    assert!(
        Potential::<Input>::from(powered)
            .actualize(&mut budget())
            .is_err(),
        "a binding carrying a power is refused"
    );
    assert!(
        Potential::<Output>::from("PeerResolved.{ e167d8 Psyche High claude-opus-5-5 }")
            .actualize(&mut budget())
            .is_err(),
        "a resolved peer carries no power"
    );
}

#[test]
fn bind_existing_result_preserves_each_explicit_outcome() {
    let text = "BoundExisting.{ { messaging-build /run/user/1001/herdr.sock { 4100 1001 server-token } owner-flow } Bound.{ psyche-flow RegisteredUnconfirmed } }";
    let response = Potential::<Output>::from(text)
        .actualize(&mut budget())
        .unwrap();
    assert_eq!(response.datomize(vec![]).protosize().compact(), text);
}

#[test]
fn reset_outcome_round_trips_over_signal_and_datom() {
    let reply = Output::ResetConsumed(meta_signal_flow::ResetOutcome::Reset);
    let archive = rkyv::to_bytes::<rkyv::rancor::Error>(&reply).unwrap();
    assert_eq!(
        rkyv::from_bytes::<Output, rkyv::rancor::Error>(&archive).unwrap(),
        reply
    );
    let text = reply.datomize(vec![]).protosize().compact();
    let restored = Potential::<Output>::from(text)
        .actualize(&mut budget())
        .unwrap();
    assert_eq!(restored, reply);
}

#[test]
// These are Signal wire round-trips, not claims about configured store state.
fn configure_ack_echoes_its_change_and_configuration_read_carries_the_snapshot() {
    for (text, expected) in [
        (
            "Configured.Amend.{ { Design System } Add.PromptModule.vision:energy-nexus:1 }",
            Output::Configured(meta_signal_flow::ConfigurationChange::Amend(
                meta_signal_flow::Amend_Data {
                    faculty: flow_ethos::Faculty {
                        role: flow_ethos::Role::Design,
                        domain: flow_ethos::Domain::System,
                    },
                    change: meta_signal_flow::Change::Add(meta_signal_flow::Element::PromptModule(
                        signal_flow::ModuleIdentity("vision:energy-nexus:1".to_string()),
                    )),
                },
            )),
        ),
        (
            "Configured.DefaultMinutes.30",
            Output::Configured(meta_signal_flow::ConfigurationChange::DefaultMinutes(
                flow_ethos::Minutes(30),
            )),
        ),
        (
            "Removed.HarnessProfile.Codex",
            Output::Removed(meta_signal_flow::Removal::HarnessProfile(
                meta_signal_flow::HarnessKind::Codex,
            )),
        ),
        (
            "Removed.Harness.Claude",
            Output::Removed(meta_signal_flow::Removal::Harness(flow_ethos::HarnessName(
                "Claude".to_string(),
            ))),
        ),
    ] {
        let configured = Potential::<Output>::from(text)
            .actualize(&mut budget())
            .unwrap();
        assert_eq!(configured, expected);
        assert_eq!(configured.datomize(vec![]).protosize().compact(), text);
        let archive = rkyv::to_bytes::<rkyv::rancor::Error>(&configured).unwrap();
        assert_eq!(
            rkyv::from_bytes::<Output, rkyv::rancor::Error>(&archive).unwrap(),
            configured
        );
    }

    let text = "Configuration.{ { /srv/source { codex-stable-flow-client /home/someone/.codex /home/someone/.codex/app-server-control/app-server-control.sock [ gpt-5.6-terra ] } { codex-next-flow-client /home/someone/.codex-next /home/someone/.codex-next/app-server-control/app-server-control.sock [ gpt-6.1 ] } [ { Claude [ / ! # ] [ esc esc ] [ enter ] } ] [ Psyche Mind ] Some./srv/message-nexus.sock Some./usr/bin/message-nexus /srv/curriculum/curriculum.sock 60 None main /srv/herdr-config } [ { Opus claude-opus } { Sol gpt-6.1 } ] [ { claude-opus-5-5 200000 } ] Unconfigured Unconfigured Unconfigured 60000 [ { /nix/store/codex/bin/codex /nix/store/send/bin/flow-send-mcp } ] [ { { Mind core Sol } { Code System } Some./srv/core [ AgentsMd SkillListing ] [ spirit:core ] [ vision:flow ] Regular Default Maintained Automatic «Keeps Flow running.» [ flows/a68420/vision/flow.md ] Default } ] [ { { Mind core Sol } «--disallowedTools 'Artifact*'» } ] Some.{ Psyche compaction Sonnet } 30 None [] { 1 3 1 } 64 3 Configured./home/someone/.local/bin/flow-hook [] [] recovery-guidance 64 [] [] 64 50 task-reminder [] [] None }";

    let response = Potential::<Output>::from(text)
        .actualize(&mut budget())
        .unwrap();
    let Output::Configuration(configuration) = &response else {
        panic!("expected Configuration snapshot");
    };
    let nexus = &configuration.configured_nexus.0;
    assert_eq!(nexus.source_root.0, "/srv/source");
    assert_eq!(
        nexus.first_codex_endpoint.client_path.0,
        "codex-stable-flow-client"
    );
    assert_eq!(nexus.first_codex_endpoint.home.0, "/home/someone/.codex");
    assert_eq!(
        nexus.first_codex_endpoint.control_socket_path.0,
        "/home/someone/.codex/app-server-control/app-server-control.sock"
    );
    assert_eq!(
        nexus.first_codex_endpoint.model_name_vector,
        vec![meta_signal_flow::ModelName("gpt-5.6-terra".to_owned())]
    );
    assert_eq!(
        nexus.second_codex_endpoint.model_name_vector,
        vec![meta_signal_flow::ModelName("gpt-6.1".to_owned())]
    );
    assert_eq!(nexus.harness_profiles.0.len(), 1);
    assert_eq!(
        nexus.harness_profiles.0[0].harness_kind,
        meta_signal_flow::HarnessKind::Claude
    );
    assert_eq!(
        nexus.harness_profiles.0[0].command_sigil_vector,
        vec![
            meta_signal_flow::CommandSigil("/".to_owned()),
            meta_signal_flow::CommandSigil("!".to_owned()),
            meta_signal_flow::CommandSigil("#".to_owned())
        ]
    );
    assert_eq!(
        nexus.harness_profiles.0[0].interrupt_keys,
        meta_signal_flow::InterruptKeys(vec![
            meta_signal_flow::KeyName("esc".to_owned()),
            meta_signal_flow::KeyName("esc".to_owned())
        ])
    );
    assert_eq!(
        nexus.harness_profiles.0[0].submit_keys,
        meta_signal_flow::SubmitKeys(vec![meta_signal_flow::KeyName("enter".to_owned())])
    );
    assert_eq!(
        nexus.meta_aspects.0.as_slice(),
        &[signal_flow::Aspect::Psyche, signal_flow::Aspect::Mind]
    );
    assert_eq!(
        nexus.message_nexus_path_option,
        Some(meta_signal_flow::MessageNexusPath(
            "/srv/message-nexus.sock".to_owned()
        ))
    );
    assert_eq!(
        nexus.message_nexus_binary_option,
        Some(meta_signal_flow::MessageNexusBinary(
            "/usr/bin/message-nexus".to_owned()
        ))
    );
    assert_eq!(
        nexus.curriculum_nexus_path.0,
        "/srv/curriculum/curriculum.sock"
    );
    assert_eq!(nexus.lease.0, 60);
    assert_eq!(nexus.presentation_prompt_option, None);
    assert_eq!(nexus.herdr_session_name.0, "main");
    assert_eq!(
        nexus.herdr_config_root,
        meta_signal_flow::HerdrConfigRoot("/srv/herdr-config".to_owned())
    );
    // The snapshot's last field is the text a Task's sender is reminded with.
    assert_eq!(configuration.task_reminder_text.0, "task-reminder");
    // Each model holds its one native model.
    assert_eq!(
        configuration.configured_models.0,
        vec![
            meta_signal_flow::ConfigureModel {
                model: meta_signal_flow::Model::Opus,
                native: meta_signal_flow::Native("claude-opus".to_string()),
            },
            meta_signal_flow::ConfigureModel {
                model: meta_signal_flow::Model::Sol,
                native: meta_signal_flow::Native("gpt-6.1".to_string()),
            },
        ]
    );
    // A layer and an aspect no longer name a model.
    assert!(
        Potential::<Input>::from("Configure.Models.[ { Secondary Psyche claude-opus-5-5 } ]")
            .actualize(&mut budget())
            .is_err()
    );
    assert_eq!(configuration.configured_thresholds.0.len(), 1);
    assert_eq!(
        configuration.configured_thresholds.0[0].model_name.0,
        "claude-opus-5-5"
    );
    assert_eq!(
        configuration.configured_thresholds.0[0].refresh_threshold,
        meta_signal_flow::RefreshThreshold(200000)
    );
    assert_eq!(
        configuration
            .configured_investigation
            .0
            .as_ref()
            .map(|address| address.topic.0.as_str()),
        Some("compaction")
    );
    assert_eq!(configuration.configured_default_minutes.0.0, 30);
    assert_eq!(
        configuration.configured_harness_hook.0,
        meta_signal_flow::HarnessHookConfiguration::Configured(
            meta_signal_flow::generated::signal::Path(
                "/home/someone/.local/bin/flow-hook".to_string()
            )
        )
    );
    // A store that has allocated nothing names the first id of each family.
    assert_eq!(
        configuration.configured_counters.0,
        meta_signal_flow::ConfigureCounters {
            logical_delivery: meta_signal_flow::LogicalDelivery(1),
            queue_attempt: meta_signal_flow::QueueAttempt(3),
            send_outcome: meta_signal_flow::SendOutcome(1),
        }
    );
    assert_eq!(
        configuration.configured_send_servers.0,
        vec![meta_signal_flow::ConfigureSendServer {
            codex_app_server_binary: meta_signal_flow::CodexAppServerBinary(
                "/nix/store/codex/bin/codex".to_string()
            ),
            mcp_send_server_binary: meta_signal_flow::McpSendServerBinary(
                "/nix/store/send/bin/flow-send-mcp".to_string()
            ),
        }]
    );
    assert_eq!(
        configuration.configured_metaflows.0,
        vec![meta_signal_flow::ConfigureMetaflow {
            faculty: flow_ethos::Faculty {
                role: flow_ethos::Role::Code,
                domain: flow_ethos::Domain::System,
            },
            effort: meta_signal_flow::Effort::Default,
            address: signal_flow::Address {
                aspect: meta_signal_flow::Aspect::Mind,
                topic: meta_signal_flow::Topic("core".to_string()),
                model: meta_signal_flow::Model::Sol,
            },
            root_option: Some(meta_signal_flow::Root("/srv/core".to_string())),
            // A permaflow carries its own leave-outs, of the harness its
            // Model runs on.
            leave_outs: signal_flow::LeaveOuts(vec![
                signal_flow::LeaveOut(flow_ethos::FeatureName("AgentsMd".to_string())),
                signal_flow::LeaveOut(flow_ethos::FeatureName("SkillListing".to_string())),
            ]),
            system_modules: signal_flow::SystemModules(vec![signal_flow::ModuleIdentity(
                "spirit:core".to_string()
            )]),
            prompt_modules: signal_flow::PromptModules(vec![signal_flow::ModuleIdentity(
                "vision:flow".to_string()
            )]),
            flow_kind: signal_flow::FlowKind::Regular,
            tool_set: signal_flow::ToolSet::Default,
            continuity: meta_signal_flow::Continuity::Maintained,
            refresh_mode: meta_signal_flow::RefreshMode::Automatic,
            purpose: meta_signal_flow::Purpose("Keeps Flow running.".to_string()),
            records: meta_signal_flow::Records(vec![meta_signal_flow::RecordPath(
                "flows/a68420/vision/flow.md".to_string()
            )]),
        }]
    );
    assert_eq!(
        configuration.configured_harness_flags.0,
        vec![meta_signal_flow::ConfigureHarnessFlags {
            address: signal_flow::Address {
                aspect: meta_signal_flow::Aspect::Mind,
                topic: meta_signal_flow::Topic("core".to_string()),
                model: meta_signal_flow::Model::Sol,
            },
            harness_flag_text: meta_signal_flow::HarnessFlagText(
                "--disallowedTools 'Artifact*'".to_string()
            ),
        }]
    );
    let archive = rkyv::to_bytes::<rkyv::rancor::Error>(&response).unwrap();
    assert_eq!(
        rkyv::from_bytes::<Output, rkyv::rancor::Error>(&archive).unwrap(),
        response
    );
    assert_eq!(response.datomize(vec![]).protosize().compact(), text);

    let unconfigured = Potential::<Output>::from("Unconfigured")
        .actualize(&mut budget())
        .unwrap();
    assert_eq!(unconfigured, Output::Unconfigured);
    assert_eq!(
        unconfigured.datomize(vec![]).protosize().compact(),
        "Unconfigured"
    );
    let archive = rkyv::to_bytes::<rkyv::rancor::Error>(&unconfigured).unwrap();
    assert_eq!(
        rkyv::from_bytes::<Output, rkyv::rancor::Error>(&archive).unwrap(),
        unconfigured
    );
}

#[test]
fn presentation_prompt_round_trip_preserves_multiline_boundary_whitespace() {
    let prompt = "  Begin with the reviewed proposal.\nKeep each figure beside its ruling.  ";
    let text = format!(
        "Configure.Nexus.{{ /srv/source {{ stable-client /home/someone/.codex /home/someone/.codex/control.sock [ gpt-5.6-terra ] }} {{ next-client /home/someone/.codex-next /home/someone/.codex-next/control.sock [] }} [] [ Psyche ] None None /srv/curriculum/curriculum.sock 60 Some.«{prompt}» main /srv/herdr-config }}"
    );
    let query = Potential::<Input>::from(text.as_str())
        .actualize(&mut budget())
        .unwrap();
    let Input::Configure(meta_signal_flow::ConfigurationChange::Nexus(nexus)) = &query else {
        panic!("expected Nexus configuration");
    };
    assert_eq!(
        nexus
            .presentation_prompt_option
            .as_ref()
            .map(|p| p.0.as_str()),
        Some(prompt)
    );

    let encoded = query.datomize(vec![]).protosize().compact();
    let restored = Potential::<Input>::from(encoded.as_str())
        .actualize(&mut budget())
        .unwrap();
    assert_eq!(restored, query);
    let Input::Configure(meta_signal_flow::ConfigurationChange::Nexus(restored_nexus)) = restored
    else {
        panic!("expected restored Nexus configuration");
    };
    assert_eq!(
        restored_nexus
            .presentation_prompt_option
            .as_ref()
            .map(|p| p.0.as_str()),
        Some(prompt)
    );

    let archive = rkyv::to_bytes::<rkyv::rancor::Error>(&query).unwrap();
    assert_eq!(
        rkyv::from_bytes::<Input, rkyv::rancor::Error>(&archive).unwrap(),
        query
    );
}

#[test]
fn configure_missing_a_required_nexus_field_is_refused_by_the_reader() {
    let text = "Configure.Nexus.{ /srv/source { stable-client /home/someone/.codex /home/someone/.codex/control.sock [ gpt-5.6-terra ] } { next-client /home/someone/.codex-next /home/someone/.codex-next/control.sock [] } [] [ Psyche ] Some./srv/message-nexus.sock Some./usr/bin/message-nexus /srv/curriculum/curriculum.sock }";
    assert!(
        Potential::<Input>::from(text)
            .actualize(&mut budget())
            .is_err()
    );
}

#[test]
fn configure_nexus_without_its_herdr_session_is_refused_by_the_reader() {
    let text = "Configure.Nexus.{ /srv/source { stable-client /home/someone/.codex /home/someone/.codex/control.sock [ gpt-5.6-terra ] } { next-client /home/someone/.codex-next /home/someone/.codex-next/control.sock [] } [] [ Psyche ] None None /srv/curriculum/curriculum.sock 60 None }";
    assert!(
        Potential::<Input>::from(text)
            .actualize(&mut budget())
            .is_err()
    );
}

#[test]
fn configure_nexus_without_its_herdr_config_root_is_refused_by_the_reader() {
    let old = "Configure.Nexus.{ /srv/source { stable-client /home/someone/.codex /home/someone/.codex/control.sock [ gpt-5.6-terra ] } { next-client /home/someone/.codex-next /home/someone/.codex-next/control.sock [] } [] [ Psyche ] None None /srv/curriculum/curriculum.sock 60 None main }";
    assert!(
        Potential::<Input>::from(old)
            .actualize(&mut budget())
            .is_err()
    );
    let current = old.replace("main }", "main /srv/herdr-config }");
    let query = Potential::<Input>::from(current.as_str())
        .actualize(&mut budget())
        .unwrap();
    let Input::Configure(meta_signal_flow::ConfigurationChange::Nexus(nexus)) = &query else {
        panic!("expected Nexus configuration");
    };
    assert_eq!(nexus.herdr_session_name.0, "main");
    assert_eq!(nexus.herdr_config_root.0, "/srv/herdr-config");
    let archive = rkyv::to_bytes::<rkyv::rancor::Error>(&query).unwrap();
    assert_eq!(
        rkyv::from_bytes::<Input, rkyv::rancor::Error>(&archive).unwrap(),
        query
    );
}

#[test]
fn store_refusal_preserves_its_error_text() {
    let text = "Refused.StoreRefused.«database rejected configuration»";
    let response = Potential::<Output>::from(text)
        .actualize(&mut budget())
        .unwrap();
    assert_eq!(response.datomize(vec![]).protosize().compact(), text);

    let archive = rkyv::to_bytes::<rkyv::rancor::Error>(&response).unwrap();
    assert_eq!(
        rkyv::from_bytes::<Output, rkyv::rancor::Error>(&archive).unwrap(),
        response
    );
}

/// An enum of one variant is that variant: a refusal that can say one thing
/// is that thing, bare, and one that carries one value is that value.
#[test]
fn a_refusal_of_one_variant_is_that_variant() {
    for text in [
        "ReadSendOutcomesRejected",
        "InspectRejected",
        "ObserveLegacyArchiveRejected.«archive unreadable»",
    ] {
        let response = Potential::<Output>::from(text)
            .actualize(&mut budget())
            .unwrap();
        assert_eq!(response.datomize(vec![]).protosize().compact(), text);

        let archive = rkyv::to_bytes::<rkyv::rancor::Error>(&response).unwrap();
        assert_eq!(
            rkyv::from_bytes::<Output, rkyv::rancor::Error>(&archive).unwrap(),
            response
        );
    }
    assert_eq!(
        Potential::<Output>::from("Refused.StoreRefused.«no space»")
            .actualize(&mut budget())
            .unwrap(),
        Output::Refused(meta_signal_flow::Refused_Data::StoreRefused(
            meta_signal_flow::StoreFailure("no space".into())
        ))
    );
}

/// The override panel stands at the root of the meta Signal, each input
/// answered at its own position: SetState, CrystallizeNow, Renew, Close,
/// Deliver, Unlock, Forget, Hold and Resume, answered StateSet, Asked,
/// Renewed, Closed, Delivered, Unlocked, Forgotten, Held and Resumed. The
/// Override wrapper is gone, as are Retire and Refresh.
#[test]
fn every_override_stands_at_the_root_and_its_answer_round_trips() {
    let flow = || signal_flow::FlowId("d8df70".into());
    let sol = || signal_flow::Address {
        aspect: meta_signal_flow::Aspect::Mind,
        topic: meta_signal_flow::Topic("core".into()),
        model: meta_signal_flow::Model::Sol,
    };
    for (text, expected) in [
        (
            "SetState.{ d8df70 Resting }",
            Input::SetState(meta_signal_flow::SetState_Data {
                flow_id: flow(),
                state: meta_signal_flow::State::Resting,
            }),
        ),
        ("CrystallizeNow.d8df70", Input::CrystallizeNow(flow())),
        ("Renew.{ Mind core Sol }", Input::Renew(sol())),
        ("Close.d8df70", Input::Close(flow())),
        (
            "Deliver.{ Code System }",
            Input::Deliver(flow_ethos::Faculty {
                role: flow_ethos::Role::Code,
                domain: flow_ethos::Domain::System,
            }),
        ),
        (
            "DeliverAtAddress.{ Mind core Sol }",
            Input::DeliverAtAddress(sol()),
        ),
        ("Unlock.{ Mind core Sol }", Input::Unlock(sol())),
        ("Forget.d8df70", Input::Forget(flow())),
        ("Hold", Input::Hold),
        ("Resume", Input::Resume),
    ] {
        let query = Potential::<Input>::from(text)
            .actualize(&mut budget())
            .unwrap_or_else(|error| panic!("{text}: {error:?}"));
        assert_eq!(query, expected, "{text}");
        assert_eq!(query.datomize(vec![]).protosize().compact(), text);
        let archive = rkyv::to_bytes::<rkyv::rancor::Error>(&query).unwrap();
        assert_eq!(
            rkyv::from_bytes::<Input, rkyv::rancor::Error>(&archive).unwrap(),
            query
        );
    }
    for (text, expected) in [
        (
            "StateSet.{ d8df70 Crystallizing }",
            Output::StateSet(meta_signal_flow::StateSet_Data {
                flow_id: flow(),
                state: meta_signal_flow::State::Crystallizing,
            }),
        ),
        ("Asked.d8df70", Output::Asked(flow())),
        (
            "Renewed.c1a0de",
            Output::Renewed(signal_flow::FlowId("c1a0de".into())),
        ),
        ("Closed.d8df70", Output::Closed(flow())),
        (
            "Delivered.{ Code System }",
            Output::Delivered(flow_ethos::Faculty {
                role: flow_ethos::Role::Code,
                domain: flow_ethos::Domain::System,
            }),
        ),
        (
            "DeliveredAtAddress.{ Mind core Sol }",
            Output::DeliveredAtAddress(sol()),
        ),
        ("Unlocked.{ Mind core Sol }", Output::Unlocked(sol())),
        ("Forgotten.d8df70", Output::Forgotten(flow())),
        ("Held", Output::Held),
        ("Resumed", Output::Resumed),
    ] {
        let response = Potential::<Output>::from(text)
            .actualize(&mut budget())
            .unwrap_or_else(|error| panic!("{text}: {error:?}"));
        assert_eq!(response, expected, "{text}");
        assert_eq!(response.datomize(vec![]).protosize().compact(), text);
        let archive = rkyv::to_bytes::<rkyv::rancor::Error>(&response).unwrap();
        assert_eq!(
            rkyv::from_bytes::<Output, rkyv::rancor::Error>(&archive).unwrap(),
            response
        );
    }
    for gone in [
        "Override.Hold",
        "Override.Close.d8df70",
        "Retire.d8df70",
        "Refresh.{ Psyche core Fable }",
    ] {
        assert!(
            Potential::<Input>::from(gone)
                .actualize(&mut budget())
                .is_err(),
            "{gone} is no meta input; the panel stands at the root"
        );
    }
    assert!(
        Potential::<Output>::from("Overridden.Held")
            .actualize(&mut budget())
            .is_err(),
        "Overridden is no meta output"
    );
}

/// Refused is one enum on the meta Signal: the panel's refusals and the
/// store's, merged. HerdrRefused is CapsuleRefused, and the store's
/// refusal carries Memory's words.
#[test]
fn refused_is_one_enum_carrying_every_refusal() {
    use meta_signal_flow::Refused_Data;
    let flow = || signal_flow::FlowId("d8df70".into());
    for (text, expected) in [
        (
            "Refused.UnknownFlow.d8df70",
            Refused_Data::UnknownFlow(flow()),
        ),
        (
            "Refused.UnknownAddress.{ Mind core Sol }",
            Refused_Data::UnknownAddress(signal_flow::Address {
                aspect: meta_signal_flow::Aspect::Mind,
                topic: meta_signal_flow::Topic("core".into()),
                model: meta_signal_flow::Model::Sol,
            }),
        ),
        ("Refused.Harnessed.d8df70", Refused_Data::Harnessed(flow())),
        (
            "Refused.Unharnessed.d8df70",
            Refused_Data::Unharnessed(flow()),
        ),
        (
            "Refused.HarnessResetting.d8df70",
            Refused_Data::HarnessResetting(flow()),
        ),
        (
            "Refused.CapsuleRefused.d8df70",
            Refused_Data::CapsuleRefused(flow()),
        ),
        (
            "Refused.Unrenewed.NotAwake",
            Refused_Data::Unrenewed(signal_flow::RefreshRejection::NotAwake),
        ),
        (
            "Refused.StoreRefused.«no space»",
            Refused_Data::StoreRefused(meta_signal_flow::StoreFailure("no space".into())),
        ),
    ] {
        let response = Potential::<Output>::from(text)
            .actualize(&mut budget())
            .unwrap_or_else(|error| panic!("{text}: {error:?}"));
        assert_eq!(response, Output::Refused(expected), "{text}");
        assert_eq!(response.datomize(vec![]).protosize().compact(), text);
        let archive = rkyv::to_bytes::<rkyv::rancor::Error>(&response).unwrap();
        assert_eq!(
            rkyv::from_bytes::<Output, rkyv::rancor::Error>(&archive).unwrap(),
            response
        );
    }
    for gone in ["Refused.HerdrRefused.d8df70", "Refused.«no space»"] {
        assert!(
            Potential::<Output>::from(gone)
                .actualize(&mut budget())
                .is_err(),
            "{gone} is no refusal of this Signal"
        );
    }
}

/// The old meta Deliver, which types one Message into a flow's pane, is
/// TypeMessage, answered MessageTyped: Deliver now hands a permaflow its
/// queue.
#[test]
fn typing_a_message_into_a_pane_is_type_message() {
    let text = "TypeMessage.{ m-7f3a2c:7d41e0:0 7d41e0 Soft.{ Sender.{ Psyche flow Opus } Text.«Stage 1 is deployed.» } }";
    let query = Potential::<Input>::from(text)
        .actualize(&mut budget())
        .unwrap();
    assert!(matches!(query, Input::TypeMessage(_)), "{query:?}");
    assert!(
        Potential::<Input>::from(
            "Deliver.{ m-7f3a2c:7d41e0:0 7d41e0 Soft.{ Sender.{ Psyche flow Opus } Text.«Stage 1 is deployed.» } }"
        )
        .actualize(&mut budget())
        .is_err(),
        "Deliver takes an Address now"
    );
    // Delivered names the faculty whose queue it handed over: a struct of
    // two words is that name, and the old typing reply's bare outcome is not.
    assert!(
        matches!(
            Potential::<Output>::from("Delivered.{ Design System }")
                .actualize(&mut budget())
                .unwrap(),
            Output::Delivered(flow_ethos::Faculty {
                role: flow_ethos::Role::Design,
                domain: flow_ethos::Domain::System,
            })
        ),
        "Delivered names a faculty now"
    );
    assert!(
        Potential::<Output>::from("Delivered.Presented")
            .actualize(&mut budget())
            .is_err(),
        "Delivered names a faculty now"
    );
}

#[test]
fn delivery_requests_have_concrete_datoms() {
    for text in [
        "TypeMessage.{ m-7f3a2c:7d41e0:0 7d41e0 Soft.{ Sender.{ Psyche flow Opus } Text.«Stage 1 is deployed; run the tier tests.» } }",
        "TypeMessage.{ m-81b0e4:7d41e0:0 7d41e0 HardAbrupt.{ Notification Text.«Stop the ouranos build now.» } }",
        "TypeMessage.{ m-90c1aa:7d41e0:0 7d41e0 MiddleAbrupt.{ Sender.{ Field core Astra } Living.{ «on build hosts» «Prometheus should be doing the builds.» } } }",
        "Vet.{ m-a2d913:7d41e0:0 7d41e0 Soft.{ Sender.{ Psyche flow Opus } Text./compact } }",
        "Command.{ 7d41e0 Compact }",
        "Command.{ 7d41e0 Interrupt }",
        "ResolvePeer.{ 48211 1001 8841220 }",
    ] {
        let query = Potential::<Input>::from(text)
            .actualize(&mut budget())
            .unwrap();
        assert_eq!(query.datomize(vec![]).protosize().compact(), text);
    }
}

#[test]
fn delivery_replies_have_concrete_datoms() {
    for text in [
        "MessageTyped.{ NotRequested Presented }",
        "MessageTyped.{ Observed Transported }",
        "MessageTyped.{ Unobserved Uncertain }",
        "DeliveryRejected.RecipientBlocked",
        "DeliveryRejected.RecipientWorking",
        "DeliveryRejected.ComposerOccupied",
        "DeliveryRejected.FlowStopped",
        "DeliveryRejected.FlowRetired",
        "DeliveryRejected.FlowExited",
        "DeliveryRejected.PastThreshold",
        "DeliveryRejected.BodyRefused.EmptyBody",
        "DeliveryRejected.BodyRefused.HarnessCommand./compact",
        "DeliveryRejected.BodyRefused.ControlCharacter.14",
        "DeliveryRejected.Superseded.908786",
        "DeliveryRejected.Unconfirmed",
        "Vetted",
        "Commanded.{ 7d41e0 Compact Transported }",
        "CommandRejected.UnsupportedForHarness",
        "CommandRejected.FlowRetired",
        "CommandRejected.FlowExited",
        "CommandRejected.CompactionRefused.BelowThreshold.{ 120000 200000 }",
        "CommandRejected.CompactionRefused.Unmeasured",
        "CommandRejected.CompactionRefused.NoThreshold",
        "CommandRejected.Superseded.908786",
        "CommandRejected.Unconfirmed",
        "PeerResolved.{ e167d8 Psyche claude-opus-5-5 }",
        "PeerResolutionRejected.CallerUnknown",
    ] {
        let response = Potential::<Output>::from(text)
            .actualize(&mut budget())
            .unwrap();
        let archive = rkyv::to_bytes::<rkyv::rancor::Error>(&response).unwrap();
        assert_eq!(
            rkyv::from_bytes::<Output, rkyv::rancor::Error>(&archive).unwrap(),
            response
        );
        assert_eq!(response.datomize(vec![]).protosize().compact(), text);
    }
}

#[test]
fn a_message_textualizes_with_its_priority_head_first() {
    let message = meta_signal_flow::Message::Soft(meta_signal_flow::Letter {
        visible_sender: signal_flow::VisibleSender::Sender(signal_flow::Address {
            aspect: signal_flow::Aspect::Psyche,
            topic: meta_signal_flow::Topic("flow".to_string()),
            model: signal_flow::Model::Opus,
        }),
        content: meta_signal_flow::Content::Text("Stage 1 is deployed; run the tier tests.".into()),
    });
    assert_eq!(
        message.datomize(vec![]).protosize().compact(),
        "Soft.{ Sender.{ Psyche flow Opus } Text.«Stage 1 is deployed; run the tier tests.» }"
    );
}

#[test]
fn configure_declares_one_whole_family() {
    for text in [
        "Configure.Models.[ { Haiku claude-haiku-5-5 } { Opus claude-opus-5-5 } { Sol gpt-6-sol } { Luna gpt-6-luna } ]",
        "Configure.Thresholds.[ { claude-opus-5-5 200000 } { gpt-6.1-sol 150000 } ]",
        "Configure.Investigation.{ Psyche compaction Sonnet }",
        "Configure.HarnessHook./home/li/.local/bin/flow-hook",
        "ObserveConfiguration",
    ] {
        let query = Potential::<Input>::from(text)
            .actualize(&mut budget())
            .unwrap_or_else(|_| panic!("not an Input Datom: {text}"));
        assert_eq!(query.datomize(vec![]).protosize().compact(), text);
        let archive = rkyv::to_bytes::<rkyv::rancor::Error>(&query).unwrap();
        assert_eq!(
            rkyv::from_bytes::<Input, rkyv::rancor::Error>(&archive).unwrap(),
            query
        );
    }
    let Input::Configure(meta_signal_flow::Configuration::Models(models)) =
        Potential::<Input>::from("Configure.Models.[ { Haiku claude-haiku-5-5 } ]")
            .actualize(&mut budget())
            .unwrap()
    else {
        panic!("not a Models declaration")
    };
    assert_eq!(models.len(), 1);
    // One entry is not a family: a declaration is always the whole vector.
    assert!(
        Potential::<Input>::from("Configure.Models.{ Haiku claude-haiku-5-5 }")
            .actualize(&mut budget())
            .is_err()
    );
    // A threshold belongs to a native model, never to a Model, and has no handover.
    assert!(
        Potential::<Input>::from("Configure.Thresholds.[ { Fable 600000 700000 } ]")
            .actualize(&mut budget())
            .is_err()
    );
    // Configure.Nexus is the one way to set or replace the Nexus.
    assert!(
        Potential::<Input>::from("Reconfigure.{ /srv }")
            .actualize(&mut budget())
            .is_err()
    );
    for reply in [
        "ConfigureRefused.DuplicateEntry",
        "ConfigureRefused.CodexModelsOverlap",
        "ConfigureRefused.StoreRefused",
    ] {
        let response = Potential::<Output>::from(reply)
            .actualize(&mut budget())
            .unwrap_or_else(|_| panic!("not an Output Datom: {reply}"));
        assert_eq!(response.datomize(vec![]).protosize().compact(), reply);
        let archive = rkyv::to_bytes::<rkyv::rancor::Error>(&response).unwrap();
        assert_eq!(
            rkyv::from_bytes::<Output, rkyv::rancor::Error>(&archive).unwrap(),
            response
        );
    }
}

/// A send-servers declaration pairs each Codex app-server executable with
/// the MCP send-server executable its child must run.
#[test]
fn configure_send_servers_has_a_concrete_datom() {
    let text = "Configure.SendServers.[ { /nix/store/codex/bin/codex /nix/store/send/bin/flow-send-mcp } ]";
    let query = Potential::<meta_signal_flow::Input>::from(text)
        .actualize(&mut budget())
        .unwrap();
    assert_eq!(
        query,
        meta_signal_flow::Input::Configure(meta_signal_flow::ConfigurationChange::SendServers(
            vec![meta_signal_flow::ConfigureSendServer {
                codex_app_server_binary: meta_signal_flow::CodexAppServerBinary(
                    "/nix/store/codex/bin/codex".to_string()
                ),
                mcp_send_server_binary: meta_signal_flow::McpSendServerBinary(
                    "/nix/store/send/bin/flow-send-mcp".to_string()
                ),
            }]
        ))
    );
    assert_eq!(query.datomize(vec![]).protosize().compact(), text);
}

/// A metaflow declaration names the modules a Launch of its Address composes.
#[test]
fn configure_metaflows_has_a_concrete_datom() {
    let text = "Configure.Metaflows.[ { { Psyche core Opus } { Design System } None [ ClaudeMd GitInstructions ] [ spirit:core:0 intent:psyche:0 ] [ compensation:truth:0 ] Regular Default OneShot Automatic «» [] Default } ]";
    let query = Potential::<meta_signal_flow::Input>::from(text)
        .actualize(&mut budget())
        .unwrap();
    assert!(matches!(
        &query,
        meta_signal_flow::Input::Configure(meta_signal_flow::ConfigurationChange::Metaflows(declared))
            if declared.len() == 1 && declared[0].system_modules.0.len() == 2
    ));
    assert_eq!(query.datomize(vec![]).protosize().compact(), text);
}

/// One declaration is added, replaced or removed alone, keyed by its name:
/// a permaflow by its Address, a harness profile by its harness, a model's
/// refresh by its model name.
#[test]
fn one_declaration_is_configured_and_removed_alone() {
    for text in [
        "Configure.Permaflow.{ { Design System } Haiku Some./home/li/book [ ClaudeMd ] [ spirit:core:0 ] [] Regular Default OneShot Manual «» [] Default }",
        "Configure.HarnessProfile.{ Claude [ / ] [ Escape Escape ] [ Enter ] }",
        r#"Configure.Harness.{ Claude [ { SkillTool [ Flag.--disable-slash-commands Flag.«--disallowedTools Skill» ] } { WorkflowTool [ Environment.{ CLAUDE_CODE_DISABLE_WORKFLOWS 1 } Flag.«--disallowedTools Workflow» ] } { AttributionReminder [ Setting.{ attribution «{"commit":"","pr":""}» } ] } ] }"#,
        "Configure.Refresh.{ claude-fable-5-2 280000 }",
        "Remove.Permaflow.{ Design System }",
        "Remove.HarnessProfile.Codex",
        "Remove.Harness.Claude",
        "Remove.Refresh.claude-fable-5-2",
    ] {
        let query = Potential::<meta_signal_flow::Input>::from(text)
            .actualize(&mut budget())
            .unwrap_or_else(|error| panic!("{text}: {error:?}"));
        assert_eq!(query.datomize(vec![]).protosize().compact(), text);
        let archive = rkyv::to_bytes::<rkyv::rancor::Error>(&query).unwrap();
        assert_eq!(
            rkyv::from_bytes::<meta_signal_flow::Input, rkyv::rancor::Error>(&archive).unwrap(),
            query
        );
    }
}

#[test]
fn configure_harness_flags_has_a_concrete_datom() {
    let text =
        "Configure.HarnessFlags.[ { { Psyche core Fable } «--disallowedTools 'Artifact*'» } ]";
    let query = Potential::<meta_signal_flow::Input>::from(text)
        .actualize(&mut budget())
        .unwrap();
    assert!(matches!(
        &query,
        meta_signal_flow::Input::Configure(meta_signal_flow::ConfigurationChange::HarnessFlags(flags))
            if flags.len() == 1 && flags[0].harness_flag_text.0 == "--disallowedTools 'Artifact*'"
    ));
    assert_eq!(query.datomize(vec![]).protosize().compact(), text);
}

/// The leave-out family is gone: a permaflow carries its leave-outs, and
/// a leave-out of another harness than its Model runs on is refused
/// UnknownFeature, naming it.
#[test]
fn leave_outs_are_the_permaflow_s_and_a_foreign_one_is_an_unknown_feature() {
    assert!(
        Potential::<Input>::from(
            "Configure.LeaveOuts.[ { { Psyche flow Opus } Claude [ SkillTool ClaudeMd ] } ]"
        )
        .actualize(&mut budget())
        .is_err()
    );
    // A permaflow without its leave-outs is no longer a ConfigureMetaflow.
    assert!(
        Potential::<Input>::from(
            "Configure.PermaflowAtAddress.{ { Psyche book Haiku } { Design System } None [ spirit:core:0 ] [] Regular Default OneShot Automatic «» [] Default }"
        )
        .actualize(&mut budget())
        .is_err()
    );
    let text = "ConfigureRefused.UnknownFeature.AgentsMd";
    let response = Potential::<Output>::from(text)
        .actualize(&mut budget())
        .unwrap();
    assert_eq!(
        response,
        Output::ConfigureRefused(meta_signal_flow::ConfigureRefusal::UnknownFeature(
            flow_ethos::FeatureName("AgentsMd".to_string())
        ))
    );
    assert_eq!(response.datomize(vec![]).protosize().compact(), text);
    let archive = rkyv::to_bytes::<rkyv::rancor::Error>(&response).unwrap();
    assert_eq!(
        rkyv::from_bytes::<Output, rkyv::rancor::Error>(&archive).unwrap(),
        response
    );
}

/// One value of one permaflow is changed alone: a single value replaced,
/// or one element added to or removed from its list.
#[test]
fn amend_changes_one_value_of_one_permaflow() {
    for text in [
        "Configure.Amend.{ { Code FlowZero } Purpose.«Alpha after» }",
        "Configure.Amend.{ { Design System } Workspace.Some./home/li/book }",
        "Configure.Amend.{ { Design System } Workspace.None }",
        "Configure.Amend.{ { Design System } Kind.Simplified }",
        "Configure.Amend.{ { Design System } Continuity.Maintained }",
        "Configure.Amend.{ { Design System } RefreshMode.Manual }",
        "Configure.Amend.{ { Design System } RefreshMode.Automatic }",
        "Configure.Amend.{ { Design System } Name.{ Audit System } }",
        "Configure.Amend.{ { Design System } Model.Sol }",
        "Configure.Amend.{ { Direction System } Add.PromptModule.vision:energy-nexus:1 }",
        "Configure.Amend.{ { Direction System } Add.SystemModule.spirit:core:0 }",
        "Configure.Amend.{ { Direction System } Remove.PromptModule.vision:energy-nexus:1 }",
        "Configure.Amend.{ { Direction System } Add.LeaveOut.ClaudeMd }",
        "Configure.Amend.{ { Direction System } Remove.LeaveOut.ClaudeMd }",
    ] {
        let query = Potential::<Input>::from(text)
            .actualize(&mut budget())
            .unwrap_or_else(|error| panic!("{text}: {error:?}"));
        assert!(matches!(
            &query,
            Input::Configure(meta_signal_flow::ConfigurationChange::Amend(_))
        ));
        assert_eq!(query.datomize(vec![]).protosize().compact(), text);
        let archive = rkyv::to_bytes::<rkyv::rancor::Error>(&query).unwrap();
        assert_eq!(
            rkyv::from_bytes::<Input, rkyv::rancor::Error>(&archive).unwrap(),
            query
        );
    }
    let Input::Configure(meta_signal_flow::ConfigurationChange::Amend(amend)) =
        Potential::<Input>::from(
            "Configure.Amend.{ { Direction System } Add.PromptModule.vision:energy-nexus:1 }",
        )
        .actualize(&mut budget())
        .unwrap()
    else {
        panic!("an Amend");
    };
    assert_eq!(
        amend.faculty,
        flow_ethos::Faculty {
            role: flow_ethos::Role::Direction,
            domain: flow_ethos::Domain::System,
        }
    );
    assert_eq!(
        amend.change,
        meta_signal_flow::Change::Add(meta_signal_flow::Element::PromptModule(
            signal_flow::ModuleIdentity("vision:energy-nexus:1".to_string())
        ))
    );
    for (text, rejection) in [
        (
            "ConfigureRefused.UnknownPermaflow.{ Audit System }",
            meta_signal_flow::ConfigureRefusal::UnknownPermaflow(flow_ethos::Faculty {
                role: flow_ethos::Role::Audit,
                domain: flow_ethos::Domain::System,
            }),
        ),
        (
            "ConfigureRefused.UnknownModule.vision:absent:0",
            meta_signal_flow::ConfigureRefusal::UnknownModule(signal_flow::ModuleIdentity(
                "vision:absent:0".to_string(),
            )),
        ),
        (
            "ConfigureRefused.CurriculumUnavailable",
            meta_signal_flow::ConfigureRefusal::CurriculumUnavailable,
        ),
    ] {
        let response = Potential::<Output>::from(text)
            .actualize(&mut budget())
            .unwrap_or_else(|error| panic!("{text}: {error:?}"));
        assert_eq!(response, Output::ConfigureRefused(rejection));
        assert_eq!(response.datomize(vec![]).protosize().compact(), text);
    }
}

/// A configuration entry whose topic is not camelCase is refused by type,
/// carrying the topic as written.
#[test]
fn configure_topic_refusal_round_trips() {
    let text = "ConfigureRefused.TopicRefused.Flow_Repair";
    let response = Potential::<Output>::from(text)
        .actualize(&mut budget())
        .unwrap();
    assert_eq!(
        response,
        Output::ConfigureRefused(meta_signal_flow::ConfigureRefusal::TopicRefused(
            meta_signal_flow::Topic("Flow_Repair".to_string())
        ))
    );
    assert_eq!(response.datomize(vec![]).protosize().compact(), text);
}

/// The default Minutes is a configuration family of its own: one whole
/// number of minutes, declared whole over Configure and read back as the
/// snapshot's last field. A declaration the Minutes rule refuses answers
/// ConfigureRefused.MinutesRefused and changes nothing.
#[test]
fn configure_declares_the_default_minutes_and_the_snapshot_carries_it() {
    let text = "Configure.DefaultMinutes.45";
    let query = Potential::<Input>::from(text)
        .actualize(&mut budget())
        .unwrap_or_else(|error| panic!("{text}: {error:?}"));
    assert_eq!(query.datomize(vec![]).protosize().compact(), text);
    let archive = rkyv::to_bytes::<rkyv::rancor::Error>(&query).unwrap();
    assert_eq!(
        rkyv::from_bytes::<Input, rkyv::rancor::Error>(&archive).unwrap(),
        query
    );
    for reply in [
        "ConfigureRefused.MinutesRefused.Zero",
        "ConfigureRefused.MinutesRefused.Negative",
        "ConfigureRefused.MinutesRefused.Unreachable",
        "Configuration.{ { /srv/source { codex-stable-flow-client /home/someone/.codex /home/someone/.codex/control.sock [ gpt-5.6-terra ] } { codex-next-flow-client /home/someone/.codex-next /home/someone/.codex-next/control.sock [ gpt-6.1 ] } [] [ Psyche ] Some./srv/message-nexus.sock Some./usr/bin/message-nexus /srv/curriculum/curriculum.sock 60 None main /srv/herdr-config } [] [] Unconfigured Unconfigured Unconfigured 60000 [] [] [] None 45 None [] { 1 3 1 } 64 3 Unconfigured [] [] recovery-guidance 64 [] [] 64 50 task-reminder [] [] None }",
    ] {
        let response = Potential::<Output>::from(reply)
            .actualize(&mut budget())
            .unwrap_or_else(|error| panic!("{reply}: {error:?}"));
        assert_eq!(response.datomize(vec![]).protosize().compact(), reply);
        let archive = rkyv::to_bytes::<rkyv::rancor::Error>(&response).unwrap();
        assert_eq!(
            rkyv::from_bytes::<Output, rkyv::rancor::Error>(&archive).unwrap(),
            response
        );
    }
}

/// What one hand-over types is a Waking: every queued input names its sender
/// and priority, one top-level vector, oldest first. Private ledger
/// keys never enter the prompt.
#[test]
fn a_letter_carries_a_waking_of_native_inputs_each_naming_its_sender() {
    let text = "TypeMessage.{ attempt-7 7d41e0 MiddleAbrupt.{ Notification Waking.[ Task.{ { Psyche flow Fable } t001 30 «Draft the proposal.» } Notice.{ Flow n001 «Reminder 1 of 4: task has no Done.» } Done.{ { Mind flow Sol } t001 «Proposal drafted.» } ] } }";
    let query = Potential::<Input>::from(text)
        .actualize(&mut budget())
        .unwrap_or_else(|error| panic!("{text}: {error:?}"));
    assert_eq!(query.datomize(vec![]).protosize().compact(), text);
    let archive = rkyv::to_bytes::<rkyv::rancor::Error>(&query).unwrap();
    assert_eq!(
        rkyv::from_bytes::<Input, rkyv::rancor::Error>(&archive).unwrap(),
        query
    );
    // One input alone is a Waking of one; the single-input form is gone.
    assert!(
        Potential::<Input>::from(
            "TypeMessage.{ attempt-8 7d41e0 Soft.{ Notification NativeInput.{ Notification Soft.Notice.«One alone.» } } }"
        )
        .actualize(&mut budget())
        .is_err()
    );
}

/// The id counters are a configuration family of their own: the next id
/// each family allocates, a logical delivery, a queue attempt and a send
/// outcome, in that order. Declared whole over Configure and read back as
/// the snapshot's last field. A declaration on a store that has recorded
/// any of them, one lower than a counter now stands, or one sent to a
/// Nexus opened for configuration only answers
/// ConfigureRefused.CountersRefused and changes nothing; Lowered carries
/// the counters as they stand.
#[test]
fn configure_declares_the_counters_and_the_snapshot_carries_them() {
    let text = "Configure.Counters.{ 120 45 300 }";
    let query = Potential::<Input>::from(text)
        .actualize(&mut budget())
        .unwrap_or_else(|error| panic!("{text}: {error:?}"));
    assert_eq!(query.datomize(vec![]).protosize().compact(), text);
    let archive = rkyv::to_bytes::<rkyv::rancor::Error>(&query).unwrap();
    assert_eq!(
        rkyv::from_bytes::<Input, rkyv::rancor::Error>(&archive).unwrap(),
        query
    );
    for reply in [
        "ConfigureRefused.CountersRefused.NotEmpty",
        "ConfigureRefused.CountersRefused.Lowered.{ 121 46 301 }",
        "ConfigureRefused.CountersRefused.NotRunning",
        "Configuration.{ { /srv/source { codex-stable-flow-client /home/someone/.codex /home/someone/.codex/control.sock [ gpt-5.6-terra ] } { codex-next-flow-client /home/someone/.codex-next /home/someone/.codex-next/control.sock [ gpt-6.1 ] } [] [ Psyche ] Some./srv/message-nexus.sock Some./usr/bin/message-nexus /srv/curriculum/curriculum.sock 60 None main /srv/herdr-config } [] [] Unconfigured Unconfigured Unconfigured 60000 [] [] [] None 45 None [] { 120 45 300 } 64 3 Unconfigured [] [] recovery-guidance 64 [] [] 64 50 task-reminder [] [] None }",
    ] {
        let response = Potential::<Output>::from(reply)
            .actualize(&mut budget())
            .unwrap_or_else(|error| panic!("{reply}: {error:?}"));
        assert_eq!(response.datomize(vec![]).protosize().compact(), reply);
        let archive = rkyv::to_bytes::<rkyv::rancor::Error>(&response).unwrap();
        assert_eq!(
            rkyv::from_bytes::<Output, rkyv::rancor::Error>(&archive).unwrap(),
            response
        );
    }
}

/// A stored send outcome refused for an unidentified sender holds the raw
/// evidence signal-flow 35 carries; the record round-trips datom → rkyv →
/// datom.
#[test]
fn a_send_outcome_refused_unidentified_carries_its_seat_evidence() {
    let text = "SendOutcomesRead.[ { Some.{ 4242 987654 } Unbound None digest-1 Refused.Unidentified.{ Some.{ herdr-1 w1-2 } Some.«Claude research» Some.01a0fdcc-c1a1 1761800000 { 4242 987654 } } } ]";
    let value = Potential::<Output>::from(text)
        .actualize(&mut budget())
        .unwrap();
    let archive = rkyv::to_bytes::<rkyv::rancor::Error>(&value).unwrap();
    let read = rkyv::from_bytes::<Output, rkyv::rancor::Error>(&archive).unwrap();
    assert_eq!(read, value);
    assert_eq!(read.datomize(vec![]).protosize().compact(), text);
}

/// ProtectedAddresses is a configuration family of its own: the Addresses
/// whose flows Flow keeps, declared whole over Configure and read back in
/// the snapshot before the counters. HarnessReset is taken here as on the
/// ordinary socket, with its answers.
#[test]
fn protected_addresses_and_the_meta_harness_reset_round_trip() {
    for text in [
        "Configure.ProtectedAddresses.[ { Psyche core Fable } ]",
        "Configure.ProtectedAddresses.[]",
        "HarnessReset.{ Design System }",
    ] {
        let query = Potential::<Input>::from(text)
            .actualize(&mut budget())
            .unwrap_or_else(|error| panic!("{text}: {error:?}"));
        assert_eq!(query.datomize(vec![]).protosize().compact(), text);
        let archive = rkyv::to_bytes::<rkyv::rancor::Error>(&query).unwrap();
        assert_eq!(
            rkyv::from_bytes::<Input, rkyv::rancor::Error>(&archive).unwrap(),
            query
        );
    }
    for reply in [
        "HarnessResetCompleted.c1a0de",
        "HarnessResetRefused.Unsupported.c1a0de",
        "OrdinaryRefused.Unknown.Address.{ Psyche core Fable }",
        "Configuration.{ { /srv/source { codex-stable-flow-client /home/someone/.codex /home/someone/.codex/control.sock [ gpt-5.6-terra ] } { codex-next-flow-client /home/someone/.codex-next /home/someone/.codex-next/control.sock [ gpt-6.1 ] } [] [ Psyche ] Some./srv/message-nexus.sock Some./usr/bin/message-nexus /srv/curriculum/curriculum.sock 60 None main /srv/herdr-config } [] [] Unconfigured Unconfigured Unconfigured 60000 [] [] [] None 30 None [ { Psyche core Fable } ] { 1 3 1 } 64 3 Unconfigured [] [] recovery-guidance 64 [] [] 64 50 task-reminder [] [] None }",
    ] {
        let response = Potential::<Output>::from(reply)
            .actualize(&mut budget())
            .unwrap_or_else(|error| panic!("{reply}: {error:?}"));
        assert_eq!(response.datomize(vec![]).protosize().compact(), reply);
        let archive = rkyv::to_bytes::<rkyv::rancor::Error>(&response).unwrap();
        assert_eq!(
            rkyv::from_bytes::<Output, rkyv::rancor::Error>(&archive).unwrap(),
            response
        );
    }
}

#[test]
fn handover_configuration_round_trips_zero_count_policy_and_archive_path() {
    for text in [
        "Configure.HandoverCount.0",
        "Configure.PublicationDeadline.60000",
        "Configure.HandoverArchive./srv/handover-archive",
        "Configure.HandoverPolicies.[ { claude-opus-5-5 15 «Continue every five minutes.» 5 } ]",
        "Configured.HandoverCount.0",
    ] {
        if text.starts_with("Configure.") {
            let query = Potential::<Input>::from(text)
                .actualize(&mut budget())
                .unwrap_or_else(|error| panic!("{text}: {error:?}"));
            assert_eq!(query.datomize(vec![]).protosize().compact(), text);
            let archive = rkyv::to_bytes::<rkyv::rancor::Error>(&query).unwrap();
            assert_eq!(
                rkyv::from_bytes::<Input, rkyv::rancor::Error>(&archive).unwrap(),
                query
            );
        } else {
            let response = Potential::<Output>::from(text)
                .actualize(&mut budget())
                .unwrap_or_else(|error| panic!("{text}: {error:?}"));
            assert_eq!(response.datomize(vec![]).protosize().compact(), text);
            let archive = rkyv::to_bytes::<rkyv::rancor::Error>(&response).unwrap();
            assert_eq!(
                rkyv::from_bytes::<Output, rkyv::rancor::Error>(&archive).unwrap(),
                response
            );
        }
    }
}

/// A harness's feature declaration is read whole: the Harnesses query
/// answers every declaration, each harness's features with their effects.
#[test]
fn the_harness_declarations_are_read_whole() {
    let query = Potential::<Input>::from("Harnesses")
        .actualize(&mut budget())
        .unwrap();
    assert_eq!(query, Input::Harnesses);
    assert_eq!(query.datomize(vec![]).protosize().compact(), "Harnesses");
    let text = "HarnessDeclarations.[ { Codex [ { AgentsMd [ Setting.{ project_doc_max_bytes 0 } ] } ] } ]";
    let response = Potential::<Output>::from(text)
        .actualize(&mut budget())
        .unwrap();
    assert_eq!(
        response,
        Output::HarnessDeclarations(meta_signal_flow::HarnessDeclarations(vec![
            flow_ethos::HarnessFeatures {
                harness_name: flow_ethos::HarnessName("Codex".to_string()),
                feature_vector: vec![flow_ethos::Feature {
                    feature_name: flow_ethos::FeatureName("AgentsMd".to_string()),
                    effect_vector: vec![flow_ethos::Effect::Setting(flow_ethos::Setting_Data {
                        setting_name: flow_ethos::SettingName("project_doc_max_bytes".to_string()),
                        setting_value: flow_ethos::SettingValue("0".to_string()),
                    })],
                }],
            }
        ]))
    );
    assert_eq!(response.datomize(vec![]).protosize().compact(), text);
}
