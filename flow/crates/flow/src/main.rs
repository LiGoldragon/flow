use datom_codec::{Actualizing, Budget, Potential};
use flow::Invocation;
use flow::client::{CallsFlowNexus, FlowClient, TextualizesFlowReply};
use flow::expected_form::Refusable;
use flow_ethos::place::{NamesPlaceSockets, PlaceSockets};
use flow_place::{CliEnvironment, ReadsCliEnvironment, ResolvesCliPlace};
use protos::ReaderBudget;
use std::{env, ffi::OsString, path::PathBuf};

/// The CLI is `flow '<Input>'`: the component's name, taking the datom
/// and nothing else. The place name is its configuration's,
/// `$XDG_CONFIG_HOME/nexus/flow-nexus.datom`; the place is read from that
/// place's place file, `$XDG_CONFIG_HOME/nexus/<place>/flow-nexus.signal`, the
/// file the Nexus reads, and the ordinary socket lies in the Runtime it holds.
/// With no place file the CLI is refused, naming it; no place is typed.
/// When `FLOW_SOCKET` is set and not empty, that path is the ordinary socket
/// instead, and the place configuration is not read. A Codex thread's shell
/// names its link instead: its launch's binding, `FLOW_CODEX_BINDING`, and
/// the link directory, `FLOW_SOCKET_LINKS`.
trait ParsesFlowCommand {
    fn parse_command(
        &self,
        arguments: impl Iterator<Item = String>,
        socket: &dyn ResolvesOrdinarySocket,
    ) -> Result<Invocation, String>;
}

/// The ordinary socket a CLI call connects to.
trait ResolvesOrdinarySocket {
    fn ordinary_socket(&self) -> Result<PathBuf, String>;
}

/// What the process names of its ordinary socket: `FLOW_SOCKET` when set and
/// not empty, else the link a Codex thread's shell names, else the place its
/// configuration names.
struct ProcessSocket {
    socket: Option<OsString>,
    codex: Option<CodexShellLink>,
    place: CliEnvironment,
}

/// A Codex thread's shell, which the Nexus that started the thread names in
/// the thread's own start configuration, before the thread has a FlowId: the
/// launch's private binding file, holding the one pair of the thread and its
/// FlowId once it is bound, and the directory holding the FlowId's link.
struct CodexShellLink {
    binding: PathBuf,
    links: PathBuf,
}

trait ReadsProcessSocket {
    /// `FLOW_SOCKET`, `FLOW_CODEX_BINDING`, `FLOW_SOCKET_LINKS`,
    /// `XDG_CONFIG_HOME` and `HOME` of this process.
    fn of_process() -> Self;
}

impl ReadsProcessSocket for ProcessSocket {
    fn of_process() -> Self {
        let named = |name: &str| env::var_os(name).filter(|value| !value.is_empty());
        Self {
            socket: env::var_os("FLOW_SOCKET"),
            codex: named("FLOW_CODEX_BINDING")
                .zip(named("FLOW_SOCKET_LINKS"))
                .map(|(binding, links)| CodexShellLink {
                    binding: binding.into(),
                    links: links.into(),
                }),
            place: CliEnvironment::of_process(),
        }
    }
}

impl ResolvesOrdinarySocket for ProcessSocket {
    fn ordinary_socket(&self) -> Result<PathBuf, String> {
        match (&self.socket, &self.codex) {
            (Some(socket), _) if !socket.is_empty() => Ok(PathBuf::from(socket)),
            (_, Some(codex)) => codex.ordinary_socket(),
            _ => Ok(PlaceSockets::ordinary_in(&self.place.place_runtime()?)),
        }
    }
}

/// The link of the one FlowId the binding file names. A subagent's command
/// carries its own thread, so the pair is taken whole, not looked up by the
/// thread; a file holding none or several names no link.
impl ResolvesOrdinarySocket for CodexShellLink {
    fn ordinary_socket(&self) -> Result<PathBuf, String> {
        use flow_ethos::socket_link::NamesSocketLink;
        let binding = self.binding.display();
        let text = std::fs::read_to_string(&self.binding)
            .map_err(|error| format!("FLOW_CODEX_BINDING {binding}: {error}"))?;
        let pairs = serde_json::from_str::<Vec<(String, String)>>(&text)
            .map_err(|error| format!("FLOW_CODEX_BINDING {binding}: {error}"))?;
        let [(_, flow_id)] = pairs.as_slice() else {
            return Err(format!(
                "FLOW_CODEX_BINDING {binding} binds {} threads, not one",
                pairs.len()
            ));
        };
        flow_ethos::FlowId(flow_id.clone())
            .socket_link_in(&self.links)
            .ok_or_else(|| {
                format!(
                    "FLOW_SOCKET_LINKS {} holds no link for the FlowId {flow_id}",
                    self.links.display()
                )
            })
    }
}

impl ParsesFlowCommand for FlowClient {
    fn parse_command(
        &self,
        mut arguments: impl Iterator<Item = String>,
        socket: &dyn ResolvesOrdinarySocket,
    ) -> Result<Invocation, String> {
        let usage = || {
            "usage: flow '<one inline Input datom>'; the place is the one $XDG_CONFIG_HOME/nexus/flow-nexus.datom names, read from its place file".to_owned()
        };
        let (Some(value), None) = (arguments.next(), arguments.next()) else {
            return Err(usage());
        };
        let socket = socket.ordinary_socket()?;
        let mut budget = Budget {
            remaining: 65_536,
            reader: ReaderBudget::try_from(65_536).expect("a constant reader budget"),
            depth: 0,
            maximum_depth: 1_024,
        };
        let input = Potential::<signal_flow::Input>::from(value.clone())
            .actualize(&mut budget)
            .map_err(|error| error.refusal(&value))?;
        Ok(Invocation {
            ordinary_socket_path: flow_ethos::OrdinarySocketPath(
                socket.to_string_lossy().into_owned(),
            ),
            input,
        })
    }
}

/// The one invocation that is not a datom: `--version` alone answers the
/// Cargo package version without reaching Flow Nexus. signal-flow carries no
/// Version query, so the version is answered at the CLI boundary.
trait AnswersVersion {
    fn version_answer(&self) -> Option<String>;
}

impl AnswersVersion for [String] {
    fn version_answer(&self) -> Option<String> {
        match self {
            [only] if only == "--version" => Some(format!("flow {}", env!("CARGO_PKG_VERSION"))),
            _ => None,
        }
    }
}

fn main() {
    let arguments = env::args().skip(1).collect::<Vec<_>>();
    if let Some(version) = arguments.version_answer() {
        println!("{version}");
        return;
    }
    let client = FlowClient;
    match client
        .parse_command(arguments.into_iter(), &ProcessSocket::of_process())
        .and_then(|invocation| {
            client.call(&invocation, &mut |reply| {
                println!("{}", client.textualize_reply(&reply))
            })
        }) {
        Ok(()) => {}
        Err(error) => {
            eprintln!("{error}");
            std::process::exit(2)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{AnswersVersion, ParsesFlowCommand};
    use flow::Invocation;
    use flow::client::{CallsFlowNexus, FlowClient, TextualizesFlowReply};
    use std::io::{Read, Write};
    use std::os::unix::net::UnixListener;

    trait ParsesTestQuery {
        fn parse_query(
            &self,
            arguments: impl Iterator<Item = String>,
        ) -> Result<signal_flow::Input, String>;
    }

    impl ParsesTestQuery for FlowClient {
        fn parse_query(
            &self,
            mut arguments: impl Iterator<Item = String>,
        ) -> Result<signal_flow::Input, String> {
            let Some(query) = arguments.next() else {
                return Err("missing fixture".into());
            };
            if arguments.next().is_some() {
                return Err("extra fixture".into());
            }
            let Invocation { input, .. } = self.parse_command([query].into_iter(), &FixedPlace)?;
            Ok(input)
        }
    }

    /// The place a test's configuration names, read from no file.
    struct FixedPlace;

    impl super::ResolvesOrdinarySocket for FixedPlace {
        fn ordinary_socket(&self) -> Result<std::path::PathBuf, String> {
            Ok("/run/user/test/nexus/main/flow.sock".into())
        }
    }
    use super::{ProcessSocket, ResolvesOrdinarySocket};
    use flow_ethos::{Domain, Faculty, OpenEnum, Role};
    use signal_flow::{Input, ObserveSelection, Output, SendableRequest, TargetedRequest};

    /// The faculty `{ role Domain }`, its domain a word of the open enum.
    fn faculty(role: Role, domain: &str) -> Faculty {
        Faculty {
            role,
            domain: Domain::named(domain, ()).expect("a fixture domain is a variant name"),
        }
    }

    fn code_system() -> Faculty {
        faculty(Role::Code, "System")
    }

    #[test]
    fn a_flow_socket_that_is_set_and_not_empty_is_the_ordinary_socket() {
        let place = flow_place::CliEnvironment {
            configuration_home: Some("/nonexistent/configuration".into()),
            home: None,
        };
        let named = ProcessSocket {
            socket: Some("/run/user/test/links/5a4d0b.sock".into()),
            codex: None,
            place: place.clone(),
        };
        assert_eq!(
            named.ordinary_socket(),
            Ok("/run/user/test/links/5a4d0b.sock".into())
        );
        for unnamed in [None, Some(std::ffi::OsString::new())] {
            let refused = ProcessSocket {
                socket: unnamed,
                codex: None,
                place: place.clone(),
            }
            .ordinary_socket()
            .expect_err("the place configuration decides and holds nothing");
            assert!(refused.contains("/nonexistent/configuration"), "{refused}");
        }
    }

    #[test]
    fn a_codex_shell_reaches_the_link_of_the_one_flow_its_binding_names() {
        let root = tempfile::tempdir().unwrap();
        let binding = root.path().join(".tmpbinding");
        let place = flow_place::CliEnvironment {
            configuration_home: Some("/nonexistent/configuration".into()),
            home: None,
        };
        let shell = |socket: Option<&str>| ProcessSocket {
            socket: socket.map(Into::into),
            codex: Some(super::CodexShellLink {
                binding: binding.clone(),
                links: root.path().to_owned(),
            }),
            place: place.clone(),
        };
        // Before the thread is bound its binding file is empty.
        std::fs::write(&binding, b"").unwrap();
        assert!(shell(None).ordinary_socket().is_err());
        std::fs::write(&binding, br#"[["019ad2f1-7c3e", "5f1e47"]]"#).unwrap();
        assert_eq!(
            shell(None).ordinary_socket(),
            Ok(root.path().join("5f1e47.sock"))
        );
        // FLOW_SOCKET, named, still decides.
        assert_eq!(
            shell(Some("/run/user/test/flow.sock")).ordinary_socket(),
            Ok("/run/user/test/flow.sock".into())
        );
        for unusable in [
            r#"[]"#,
            r#"[["a", "5f1e47"], ["b", "0a1b2c"]]"#,
            r#"[["a", "../5f1e47"]]"#,
        ] {
            std::fs::write(&binding, unusable).unwrap();
            let refused = shell(None).ordinary_socket().expect_err(unusable);
            assert!(!refused.contains("/nonexistent/configuration"), "{refused}");
        }
    }

    #[test]
    fn send_names_no_priority_and_deliver_all_is_typed() {
        let client = FlowClient;
        assert_eq!(
            client
                .parse_query(["Send.{ { Code System } Order.«Review.» }".into()].into_iter())
                .expect("current Send parses"),
            Input::Send(TargetedRequest {
                faculty: code_system(),
                sendable_request: SendableRequest::Order("Review.".into()),
            })
        );
        assert_eq!(
            client
                .parse_query(["Interrupt.{ { Code System } Order.«Stop.» }".into()].into_iter())
                .expect("Interrupt parses"),
            Input::Interrupt(TargetedRequest {
                faculty: code_system(),
                sendable_request: SendableRequest::Order("Stop.".into()),
            })
        );
        // A recipient is a faculty: no route relative to the sender, and no
        // three-field address.
        for relative in [
            "Send.{ Up Soft.Result.{ Order.«Review.» «Ready.» } }",
            "Send.{ Address.{ Mind core Sol } Soft.Order.«Review.» }",
            "Send.{ { Mind core Sol } Order.«Review.» }",
        ] {
            assert!(
                client.parse_query([relative.into()].into_iter()).is_err(),
                "must reject {relative}"
            );
        }
        assert!(matches!(
            client
                .parse_query(["DeliverAll.{ Code System }".into()].into_iter())
                .expect("DeliverAll parses"),
            Input::DeliverAll(_)
        ));
    }

    #[test]
    fn send_keeps_message_content_and_validates_positions() {
        let client = FlowClient;
        for message in [
            "Result.{ k7ph «Wake Send.{ is content }» }",
            "Notice.«Check the source.»",
            "Question.«Which revision?»",
            "Living.{ «context» «verbatim» }",
        ] {
            let explicit = client
                .parse_query([format!("Send.{{ {{ Design System }} {message} }}")].into_iter())
                .expect("Send parses");
            assert!(matches!(explicit, Input::Send(_)));
        }
        for invalid in [
            "Send.{}",
            "Send.{ { Design System } }",
            "Send.{ { Design System } Soft.Order.«Review.» extra }",
            "Send.{ { Design System } Unknown Soft.Order.«Review.» }",
            "Send.{ Unknown Soft.Order.«Review.» }",
            "Send.[ { Design System } Soft.Order.«Review.» ]",
            // The living's words are one saying; Psyche and Psyches are gone.
            "Send.{ { Design System } Soft.Psyche.{ «context» «verbatim» } }",
            "Send.{ { Design System } Soft.Psyches.[ { «context» «verbatim» } ] }",
        ] {
            assert!(
                client.parse_query([invalid.into()].into_iter()).is_err(),
                "must reject {invalid}"
            );
        }
    }

    /// The text of a call as the current form fails to read it.
    fn current_form_error(text: &str) -> String {
        use datom_codec::{Actualizing, Potential};
        use flow::expected_form::Refusable;
        let mut budget = super::Budget {
            remaining: 65_536,
            reader: protos::ReaderBudget::try_from(65_536).expect("a constant reader budget"),
            depth: 0,
            maximum_depth: 1_024,
        };
        let error = Potential::<signal_flow::Input>::from(text.to_owned())
            .actualize(&mut budget)
            .expect_err("the current form does not read it");
        error.refusal(text)
    }

    #[test]
    fn a_text_the_current_form_does_not_read_reports_its_error() {
        let client = FlowClient;
        for text in [
            "Send.{ nothing",
            "Send.{ Design.System Soft.Notice.«a» }",
            "Nonsense",
        ] {
            let Err(error) = client.parse_command([text.to_owned()].into_iter(), &FixedPlace)
            else {
                panic!("{text} reads");
            };
            assert_eq!(error, current_form_error(text), "{text}");
        }
    }

    /// The line a refusal adds below the codec's error: the form expected there.
    fn expected_line(text: &str) -> String {
        let refusal = current_form_error(text);
        refusal
            .split_once("\nexpected ")
            .unwrap_or_else(|| panic!("{refusal} names no form"))
            .1
            .to_owned()
    }

    #[test]
    fn a_faculty_without_its_request_is_refused_with_the_form_of_the_send() {
        let text = "Send.{ { Code FlowNexus } }";
        assert_eq!(
            current_form_error(text),
            "invalid Flow Input: Error { layer: Composition, path: [1], kind: Arity { expected: 2, found: 1 } }\nexpected TargetedRequest.{ Faculty SendableRequest }"
        );
    }

    #[test]
    fn a_head_that_is_no_input_is_refused_with_the_inputs_listed() {
        let text = "Sendd.{ x }";
        let refusal = current_form_error(text);
        assert!(
            refusal.starts_with("invalid Flow Input: Error { layer: Composition, path: [], kind: Variant { expected: \"Input\", found: \"Sendd\" } }\nexpected Input.["),
            "{refusal}"
        );
        assert!(refusal.matches('\n').count() > 10, "{refusal}");
        assert!(refusal.contains("Send.TargetedRequest"), "{refusal}");
    }

    #[test]
    fn a_result_missing_its_string_is_refused_with_the_form_of_the_result() {
        assert_eq!(
            expected_line("Send.{ { Code System } Result.{ ab12 } }"),
            "Result.{ RequestId String }"
        );
    }

    #[test]
    fn a_word_in_the_place_of_an_integer_is_refused_with_the_declaration_of_that_place() {
        assert_eq!(
            expected_line("Remind.{ { Code System } soon «Review.» }"),
            "Minutes.Integer"
        );
    }

    #[test]
    fn cli_parses_result_by_request_id() {
        let client = FlowClient;
        let Input::Send(send) = client
            .parse_query(
                ["Send.{ { Design System } Result.{ k7ph «Reviewed; green.» } }".into()]
                    .into_iter(),
            )
            .expect("a Result names the request it answers")
        else {
            panic!("fixture must remain a Send")
        };
        assert_eq!(
            send.sendable_request,
            SendableRequest::Result(signal_flow::SendableRequest_Result_Data {
                request_id: flow_ethos::RequestId("k7ph".into()),
                string: "Reviewed; green.".into(),
            })
        );
    }

    #[test]
    fn cli_prints_sent_with_request_id() {
        let client = FlowClient;
        assert_eq!(
            client.textualize_reply(&Output::Sent(signal_flow::VisibleSendReceipt(
                flow_ethos::RequestId("k7ph".into())
            ))),
            "Sent.k7ph"
        );
    }

    #[test]
    fn version_is_the_one_non_datom_invocation() {
        assert_eq!(
            (&["--version".to_owned()] as &[String]).version_answer(),
            Some(format!("flow {}", env!("CARGO_PKG_VERSION")))
        );
        assert_eq!(
            (&["--version".to_owned(), "extra".to_owned()] as &[String]).version_answer(),
            None
        );
        assert_eq!(
            (&["List.{ }".to_owned()] as &[String]).version_answer(),
            None
        );
        assert_eq!((&[] as &[String]).version_answer(), None);
    }

    #[test]
    fn resolve_is_nearly_argumentless_and_typed() {
        let client = FlowClient;
        assert_eq!(
            client
                .parse_query(["ResolveRecipient.fac697".into()].into_iter())
                .unwrap(),
            Input::ResolveRecipient(signal_flow::RecipientResolutionRequest(
                signal_flow::FlowId("fac697".into())
            ))
        );
    }

    #[test]
    fn start_and_take_down_accept_a_faculty_without_a_profile() {
        let client = FlowClient;
        let start = client
            .parse_query(["Start.{ Code Flow }".into()].into_iter())
            .unwrap();
        assert_eq!(start, Input::Start(faculty(Role::Code, "Flow")));
        assert_eq!(
            client
                .parse_query(["TakeDown.{ Code Flow }".into()].into_iter())
                .unwrap(),
            Input::TakeDown(faculty(Role::Code, "Flow"))
        );
    }

    #[test]
    fn start_with_handover_takes_a_faculty_and_a_path() {
        let client = FlowClient;
        assert_eq!(
            client
                .parse_query(
                    ["StartWithHandover.{ { Code Flow } /home/li/handover.md }".into()].into_iter()
                )
                .unwrap(),
            Input::StartWithHandover(signal_flow::StartWithHandover_Data {
                faculty: faculty(Role::Code, "Flow"),
                handover_path: signal_flow::HandoverPath("/home/li/handover.md".into()),
            })
        );
    }

    #[test]
    fn start_accepts_one_inline_typed_launch_profile() {
        let client = FlowClient;
        let Input::StartProfile(request) = client
            .parse_query([
                "StartProfile.{ request-7 [ spirit:core:0 intent:flow:0 ] [ operation:main-flow:0 compensation:behavior:0 ] Custom.[ 1b8ac0 ] { Operation Flow } gpt-6-astra medium Some.836818 messaging-build Some.[ SkillTool WorkflowTool ] Regular Default «Carry this bounded launch request.» }".into(),
            ]
            .into_iter())
            .expect("typed Start parses")
        else {
            panic!("Start fixture must remain a Start query")
        };
        assert_eq!(
            request.launch_request_id,
            signal_flow::LaunchRequestId("request-7".into())
        );
        assert_eq!(
            request
                .system_modules
                .0
                .iter()
                .map(|identity| identity.0.as_str())
                .collect::<Vec<_>>(),
            ["spirit:core:0", "intent:flow:0"]
        );
        assert_eq!(
            request
                .prompt_modules
                .0
                .iter()
                .map(|identity| identity.0.as_str())
                .collect::<Vec<_>>(),
            ["operation:main-flow:0", "compensation:behavior:0"]
        );
        assert_eq!(
            request.leave_outs_option,
            Some(vec![
                signal_flow::LeaveOut(flow_ethos::FeatureName("SkillTool".to_string())),
                signal_flow::LeaveOut(flow_ethos::FeatureName("WorkflowTool".to_string()))
            ])
            .map(signal_flow::LeaveOuts)
        );
        assert_eq!(
            request.instruction_prompt,
            signal_flow::InstructionPrompt("Carry this bounded launch request.".into())
        );
    }

    #[test]
    fn a_start_carrying_a_source_path_or_a_flag_is_refused() {
        let client = FlowClient;
        assert!(
            client
                .parse_query([
                    "StartProfile.{ request-7 [ { Vision/flowNexus.md 54c08e7190360a308e560935c120c69b81c4aacb4975751a4841912b599f4f5a } ] [ operation:main-flow:0 ] Predecessors.0 { Operation Flow } gpt-6-astra medium None messaging-build None Regular Default «Launch.» }".into(),
                ]
                .into_iter())
                .is_err()
        );
        assert!(
            client
                .parse_query(
                    [
                        "--system-modules".into(),
                        "[ spirit:core:0 ]".into(),
                        "ResolveRecipient.fac697".into(),
                    ]
                    .into_iter()
                )
                .is_err()
        );
    }

    #[test]
    fn replace_status_and_observe_are_inline_typed_queries() {
        let client = FlowClient;
        assert_eq!(
            client
                .parse_query(["LaunchStatus.request-8".into()].into_iter())
                .unwrap(),
            Input::LaunchStatus(signal_flow::LaunchRequestId("request-8".into()))
        );
        assert_eq!(
            client
                .parse_query(["Observe.Launch.request-8".into()].into_iter())
                .unwrap(),
            Input::Observe(signal_flow::ObserveSelection::Launch(
                signal_flow::LaunchRequestId("request-8".into())
            ))
        );
        let Input::Replace(request) = client
            .parse_query(["Replace.{ request-8 [ spirit:core:0 ] [] Predecessors.1 { Operation Flow } opus-5-5 high Some.fac697 messaging-build None Regular Default «Carry on from fac697.» }".into()].into_iter())
            .expect("typed Replace parses")
        else {
            panic!("Replace fixture must remain a Replace query")
        };
        assert_eq!(
            request.flow_id_option,
            Some(signal_flow::FlowId("fac697".into()))
        );
    }

    #[test]
    fn command_refuses_more_than_one_inline_value() {
        let client = FlowClient;
        assert!(
            client
                .parse_query(["ResolveRecipient.fac697".into(), "extra".into()].into_iter())
                .is_err()
        );
        assert!(
            client
                .parse_query(
                    ["Start.{ codex-medium { fac697 session-1 turn-2 } }".into()].into_iter()
                )
                .is_err()
        );
        assert!(client.parse_query(["Start.{".into()].into_iter()).is_err());
    }

    #[test]
    fn native_resolution_serialization_matches_the_signal_contract() {
        let client = FlowClient;
        let reply = Output::RecipientResolved(signal_flow::FlowNode {
            flow_id: signal_flow::FlowId("da1e3f".into()),
            session_id: signal_flow::SessionId("da1e3f9d-full".into()),
            harness_kind: signal_flow::HarnessKind::Claude,
            endpoint_selection: signal_flow::EndpointSelection::Unavailable,
            herdr_route_selection: signal_flow::HerdrRouteSelection::Available(
                signal_flow::HerdrRoute {
                    herdr_session_name: signal_flow::HerdrSessionName("messaging-build".into()),
                    herdr_agent_name: signal_flow::HerdrAgentName("recipient".into()),
                    herdr_pane_id: signal_flow::HerdrPaneId("w1:p2".into()),
                    herdr_terminal_id: signal_flow::HerdrTerminalId("term-current".into()),
                },
            ),
            origin: signal_flow::Origin::Unbound,
            flow_lifecycle: signal_flow::FlowLifecycle::Active,
        });
        assert_eq!(
            client.textualize_reply(&reply),
            "RecipientResolved.{ da1e3f da1e3f9d-full Claude Unavailable Available.{ messaging-build recipient w1:p2 term-current } Unbound Active }"
        );
    }

    /// A reminder names whom it reminds and after how many minutes; a time
    /// of day is no Minutes. Minutes that is no integer, or an integer
    /// beyond i64, is the CLI's compose error and never reaches Flow. A Task
    /// carries its words alone, as a Send, with no Minutes.
    #[test]
    fn remind_names_its_faculty_and_its_minutes_and_a_task_carries_its_words() {
        let client = FlowClient;
        assert!(
            client
                .parse_query(
                    ["Remind.{ 2026-10-29T23:30:00-06:00 «Check the capsule run.» }".into()]
                        .into_iter()
                )
                .is_err(),
            "a Remind at a time of day reads"
        );
        assert!(matches!(
            client
                .parse_query(
                    ["Remind.{ { Code System } 30 «Check the capsule run.» }".into()].into_iter()
                )
                .expect("a Remind reads"),
            Input::Remind(_)
        ));
        let Input::Send(send) = client
            .parse_query(
                ["Send.{ { Code System } Task.«Check the capsule run.» }".into()].into_iter(),
            )
            .expect("a Task reads")
        else {
            panic!("a Task is sent")
        };
        assert_eq!(
            send.sendable_request,
            SendableRequest::Task("Check the capsule run.".into())
        );
        for text in [
            "Remind.{ { Code System } soon «Check the capsule run.» }",
            "Remind.{ { Code System } 9223372036854775808 «Check the capsule run.» }",
            "Send.{ { Code System } Task.{ 30 «Check the capsule run.» } }",
        ] {
            assert!(
                client.parse_query([text.into()].into_iter()).is_err(),
                "{text} reads"
            );
        }
    }

    /// The fixture Nexus answers the client's greeting as Flow does.
    fn greeted(peer: &mut std::os::unix::net::UnixStream) {
        use signal_flow::Contracted;
        let mut length = [0_u8; 4];
        peer.read_exact(&mut length).unwrap();
        let mut frame = vec![0_u8; u32::from_be_bytes(length) as usize];
        peer.read_exact(&mut frame).unwrap();
        let greeting =
            rkyv::from_bytes::<signal_flow::Handshake, rkyv::rancor::Error>(&frame).unwrap();
        let receipt = rkyv::to_bytes::<rkyv::rancor::Error>(&Input::receipt(&greeting)).unwrap();
        peer.write_all(&(receipt.len() as u32).to_be_bytes())
            .unwrap();
        peer.write_all(&receipt).unwrap();
    }

    #[test]
    fn retirement_eof_and_truncated_frames_are_incomplete() {
        for reply in [Vec::new(), vec![0, 0], vec![0, 0, 0, 8, 1, 2]] {
            let directory = tempfile::tempdir().unwrap();
            let socket = directory.path().join("ordinary.sock");
            let listener = UnixListener::bind(&socket).unwrap();
            let server = std::thread::spawn(move || {
                let (mut peer, _) = listener.accept().unwrap();
                greeted(&mut peer);
                let mut length = [0_u8; 4];
                peer.read_exact(&mut length).unwrap();
                let mut query = vec![0_u8; u32::from_be_bytes(length) as usize];
                peer.read_exact(&mut query).unwrap();
                peer.write_all(&reply).unwrap();
            });
            let invocation = Invocation {
                ordinary_socket_path: flow_ethos::OrdinarySocketPath(
                    socket.to_string_lossy().into_owned(),
                ),
                input: Input::Observe(ObserveSelection::Retirement(faculty(
                    Role::Code,
                    "RetirementCli",
                ))),
            };
            assert!(FlowClient.call(&invocation, &mut |_| {}).is_err());
            server.join().unwrap();
        }
    }

    #[test]
    fn launch_observation_keeps_its_existing_clean_eof_semantics() {
        let directory = tempfile::tempdir().unwrap();
        let socket = directory.path().join("ordinary.sock");
        let listener = UnixListener::bind(&socket).unwrap();
        let server = std::thread::spawn(move || {
            let (mut peer, _) = listener.accept().unwrap();
            greeted(&mut peer);
            let mut length = [0_u8; 4];
            peer.read_exact(&mut length).unwrap();
            let mut query = vec![0_u8; u32::from_be_bytes(length) as usize];
            peer.read_exact(&mut query).unwrap();
        });
        let invocation = Invocation {
            ordinary_socket_path: flow_ethos::OrdinarySocketPath(
                socket.to_string_lossy().into_owned(),
            ),
            input: Input::Observe(ObserveSelection::Launch(signal_flow::LaunchRequestId(
                "request".into(),
            ))),
        };
        assert!(FlowClient.call(&invocation, &mut |_| {}).is_ok());
        server.join().unwrap();
    }

    #[test]
    fn a_terminal_retirement_failure_is_printed_and_fails_the_call() {
        let directory = tempfile::tempdir().unwrap();
        let socket = directory.path().join("ordinary.sock");
        let listener = UnixListener::bind(&socket).unwrap();
        let response = Output::RetirementObservationFailed(
            signal_flow::RetirementObservationFailure::Overflow,
        );
        let server = std::thread::spawn(move || {
            let (mut peer, _) = listener.accept().unwrap();
            greeted(&mut peer);
            let mut length = [0_u8; 4];
            peer.read_exact(&mut length).unwrap();
            let mut query = vec![0_u8; u32::from_be_bytes(length) as usize];
            peer.read_exact(&mut query).unwrap();
            let bytes = rkyv::to_bytes::<rkyv::rancor::Error>(&response).unwrap();
            peer.write_all(&(bytes.len() as u32).to_be_bytes()).unwrap();
            peer.write_all(&bytes).unwrap();
        });
        let invocation = Invocation {
            ordinary_socket_path: flow_ethos::OrdinarySocketPath(
                socket.to_string_lossy().into_owned(),
            ),
            input: Input::Observe(ObserveSelection::Retirement(faculty(
                Role::Code,
                "RetirementCli",
            ))),
        };
        let mut seen = Vec::new();
        assert!(
            FlowClient
                .call(&invocation, &mut |response| seen.push(response))
                .is_err()
        );
        assert_eq!(
            seen,
            vec![Output::RetirementObservationFailed(
                signal_flow::RetirementObservationFailure::Overflow
            )]
        );
        server.join().unwrap();
    }
}
