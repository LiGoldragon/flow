//! Real-daemon proof that a Codex `systemError` is not exit authority.
use super::*;

fn ordinary(place: &Place, input: &signal_flow::Input) -> signal_flow::Output {
    use signal_flow::Contracted;
    let mut peer = UnixStream::connect(place.ordinary_socket()).unwrap();
    peer.set_read_timeout(Some(EVENT_WAIT)).unwrap();
    peer.write_frame(
        &rkyv::to_bytes::<rkyv::rancor::Error>(&signal_flow::Input::greeting()).unwrap(),
    )
    .unwrap();
    assert_eq!(
        rkyv::from_bytes::<signal_flow::HandshakeReceipt, rkyv::rancor::Error>(
            &peer.read_frame().unwrap()
        )
        .unwrap(),
        signal_flow::HandshakeReceipt::Greeted(signal_flow::Input::contract_digest()),
    );
    peer.write_query(input).unwrap();
    peer.read_response().unwrap()
}

fn serve_curriculum(socket: &Path, refusal: std::path::PathBuf) -> std::thread::JoinHandle<()> {
    use std::io::Write as _;
    use std::os::unix::net::UnixListener;
    let listener = UnixListener::bind(socket).unwrap();
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(mut stream) = stream else { break };
            let mut prefix = [0_u8; 4];
            if stream.read_exact(&mut prefix).is_err() {
                continue;
            }
            let mut query = vec![0_u8; u32::from_be_bytes(prefix) as usize];
            if stream.read_exact(&mut query).is_err()
                || !matches!(
                    rkyv::from_bytes::<signal_curriculum_nexus::Input, rkyv::rancor::Error>(&query),
                    Ok(signal_curriculum_nexus::Input::ComposeStartup(_))
                )
            {
                continue;
            }
            let refused;
            let answer: &[u8] = if refusal.exists() {
                refused = rkyv::to_bytes::<rkyv::rancor::Error>(
                    &signal_curriculum_nexus::Output::Rejected(
                        "private fixture refuses this pre-native launch".into(),
                    ),
                )
                .unwrap();
                &refused
            } else {
                include_bytes!("../unit/curriculum-60609/startup-composed.answer.rkyv")
            };
            stream
                .write_all(&(answer.len() as u32).to_be_bytes())
                .unwrap();
            stream.write_all(answer).unwrap();
        }
    })
}

#[test]
#[ignore = "requires absolute ETJX_FIXTURE_SHELL and ETJX_FIXTURE_PYTHON paths"]
fn codex_system_error_and_process_exit_are_both_required_before_exact_release() {
    run_codex_exact_owner_recovery(false, false, false)
}

#[test]
#[ignore = "requires absolute ETJX_FIXTURE_SHELL and ETJX_FIXTURE_PYTHON paths"]
fn codex_successor_receives_the_retained_recovery_work() {
    run_codex_exact_owner_recovery(true, false, false)
}

#[test]
#[ignore = "requires absolute ETJX_FIXTURE_SHELL and ETJX_FIXTURE_PYTHON paths"]
fn codex_successor_recovers_its_single_pending_native_submission() {
    run_codex_exact_owner_recovery(true, true, false)
}

#[test]
#[ignore = "requires absolute ETJX_FIXTURE_SHELL and ETJX_FIXTURE_PYTHON paths"]
fn codex_combines_delivered_open_work_and_interrupted_recovery() {
    run_codex_exact_owner_recovery(true, true, true)
}

fn run_codex_exact_owner_recovery(
    start_successor: bool,
    interrupt_successor: bool,
    seed_open_work: bool,
) {
    use flow_nexus::binding::ReadsProcessIdentity;
    use meta_signal_flow::{
        ConfigurationChange, ConfigureMetaflow, ConfigureModel, FlowBinding, FlowBindingResult,
        FlowContainer, HerdrServerSocketPath, HerdrTabId, Input as MetaInput, MetaBindExisting,
        MetaFlowOwnerId, Output as MetaOutput, ProcessIdentity, Register_Data, Session,
        SocketLinkChange, SocketLinkDirectory, WorkingDirectory,
    };
    use signal_flow::{FlowId, NativeSessionId, SendableRequest};
    use std::fs;
    use std::io::{BufRead, BufReader, Write};
    use std::os::unix::fs::{PermissionsExt, symlink};
    use std::os::unix::net::UnixListener;
    use std::path::PathBuf;

    const SESSION: &str = "019b1268-e357-7d63-b7c8-a75ee659d800";
    const FLOW: &str = "e7a91cd";
    let scratch = tempfile::tempdir().unwrap();
    let root = scratch.path();
    let path = |part: &str| root.join(part);
    let abs = |part: &str| path(part).to_string_lossy().into_owned();
    let shell = PathBuf::from(std::env::var_os("ETJX_FIXTURE_SHELL").unwrap());
    let python = PathBuf::from(std::env::var_os("ETJX_FIXTURE_PYTHON").unwrap());
    assert!(shell.is_absolute() && python.is_absolute());

    let control = path("first/control.sock");
    let curriculum_socket = path("curriculum.sock");
    let herdr_socket = path("herdr-config/herdr/sessions/fixture-session/herdr.sock");
    for directory in [
        path("source/flows"),
        path("links"),
        path("bin"),
        control.parent().unwrap().to_owned(),
        herdr_socket.parent().unwrap().to_owned(),
    ] {
        fs::create_dir_all(directory).unwrap();
    }
    fs::write(
        path("source/flows/.e7a91cd.flow-id"),
        "version=1\nharness=codex\nidentity=019b1268e3577d63b7c8a75ee659d800\nalias=e7a91cd\n",
    )
    .unwrap();
    let seed = path("seed.sock");
    let _seed = UnixListener::bind(&seed).unwrap();
    let refuse_curriculum = path("refuse-curriculum");
    let _curriculum = serve_curriculum(&curriculum_socket, refuse_curriculum.clone());
    symlink(&seed, path("links/e7a91cd.sock")).unwrap();

    // This is the exact old native process. Its argv carries `resume SESSION`,
    // so Herdr's process account and the stored birth name the same owner.
    let seat_script = path("seat.sh");
    fs::write(&seat_script, "read -r fixture_holds_the_exact_process\n").unwrap();
    let mut seat = Command::new(&shell)
        .arg(&seat_script)
        .args([
            "--remote",
            &format!("unix://{}", control.display()),
            "resume",
            SESSION,
        ])
        .env_clear()
        .current_dir(root)
        .stdin(Stdio::piped())
        .spawn()
        .unwrap();
    let seat_pid = seat.id();
    let successor_script = path("successor.sh");
    fs::write(&successor_script, "read -r fixture_holds_the_successor\n").unwrap();
    let synthetic_successor = Command::new(&shell)
        .arg(successor_script)
        .args(["resume", "019b1268-e357-7d63-b7c8-a75ee659d89d"])
        .env_clear()
        .current_dir(root)
        .stdin(Stdio::piped())
        .spawn()
        .unwrap();
    struct SyntheticSuccessor(std::process::Child);
    impl Drop for SyntheticSuccessor {
        fn drop(&mut self) {
            let _ = self.0.kill();
            let _ = self.0.wait();
        }
    }
    let synthetic_successor = SyntheticSuccessor(synthetic_successor);
    let birth = ProcessIdentity::of(seat_pid).unwrap();

    // Herdr closes the pane but deliberately cannot make this fixture process
    // exit. After close its readable snapshot proves the pane absent.
    let closed = path("pane-closed");
    let successor = path("successor");
    let successor_pid = path("successor-pid");
    let workspace = path("workspace");
    let listing =
        serde_json::json!({"sessions":[{"name":"fixture-session","socket_path":herdr_socket}]})
            .to_string();
    let open_snapshot = serde_json::json!({"result":{"snapshot":{"agents":[{
        "agent":"codex","name":"old","agent_status":"idle","agent_session":{"value":SESSION},
        "workspace_id":"w1","tab_id":"tab1","pane_id":"w1:p1","terminal_id":"term1"
    }],"panes":[{"pane_id":"w1:p1","terminal_id":"term1"}]}}})
    .to_string();
    let closed_snapshot =
        serde_json::json!({"result":{"snapshot":{"agents":[],"panes":[]}}}).to_string();
    let rect = serde_json::json!({"x":0,"y":0,"width":80,"height":24});
    let inventory = |agent: bool| {
        let status = if agent { "working" } else { "unknown" };
        let mut pane = serde_json::json!({
            "pane_id":"w2:p1","terminal_id":"term2","workspace_id":"w2",
            "tab_id":"w2:t1","focused":true,"agent_status":status,"revision":1
        });
        let agents = if agent {
            pane["agent"] = serde_json::json!("codex");
            let mut row = pane.clone();
            row["name"] = serde_json::json!("successor");
            row["agent_session"] = serde_json::json!({"source":"herdr:codex","agent":"codex","kind":"id","value":"019b1268-e357-7d63-b7c8-a75ee659d89d"});
            vec![row]
        } else {
            vec![]
        };
        serde_json::json!({"result":{"snapshot":{
            "version":"0.8.2","protocol":20,
            "focused_workspace_id":"w2","focused_tab_id":"w2:t1","focused_pane_id":"w2:p1",
            "workspaces":[{"workspace_id":"w2","number":1,"label":"fixture","focused":true,
                "pane_count":1,"tab_count":1,"active_tab_id":"w2:t1","agent_status":status}],
            "tabs":[{"tab_id":"w2:t1","workspace_id":"w2","number":1,"label":"fixture",
                "focused":true,"pane_count":1,"agent_status":status}],
            "layouts":[{"workspace_id":"w2","tab_id":"w2:t1","zoomed":false,"area":rect,
                "focused_pane_id":"w2:p1","panes":[{"pane_id":"w2:p1","focused":true,"rect":rect}],"splits":[]}],
            "panes":[pane],"agents":agents
        }}}).to_string()
    };
    let bare_snapshot = inventory(false);
    let successor_snapshot = inventory(true);
    let pane = serde_json::json!({"result":{"pane":{"pane_id":"w1:p1","terminal_id":"term1"}}})
        .to_string();
    let processes = serde_json::json!({"result":{"process_info":{"pane_id":"w1:p1","foreground_processes":[{"pid":seat_pid}]}}}).to_string();
    let herdr_log = path("herdr.log");
    let herdr = path("bin/herdr");
    fs::write(&herdr, format!(r#"#!{shell}
all="$*"
printf '%s\n' "$all" >> '{log}'
case "$all" in
  'session list --json') printf '%s\n' '{listing}' ;;
  '--session fixture-session api snapshot')
    if [ -f '{successor}' ]; then name=$(< '{agent_name}'); snapshot='{successor_snapshot}'; printf '%s\n' "${{snapshot/successor/$name}}";
    elif [ -f '{workspace}' ]; then printf '%s\n' '{bare_snapshot}';
    elif [ -f '{closed}' ]; then printf '%s\n' '{closed_snapshot}'; else printf '%s\n' '{open_snapshot}'; fi ;;
  *'workspace create'*) : > '{workspace}'; printf '{{"result":{{"workspace":{{"workspace_id":"w2"}},"root_pane":{{"pane_id":"w2:p1","terminal_id":"term2"}}}}}}\n' ;;
  *'pane run'*) shift 5; '{shell}' -c "$*" > '{marker}'; printf '{{"result":{{}}}}\n' ;;
  *'pane wait-output'*) printf '{{"result":{{"pane_id":"w2:p1","matched_line":"%s"}}}}\n' "$7" ;;
  *'agent start'*) printf '%s' "$5" > '{agent_name}'; printf '%s' '{synthetic_pid}' > '{successor_pid}'; : > '{successor}'; printf '{{"result":{{"agent":{{"name":"%s"}}}}}}\n' "$5" ;;
  *'agent read'*) printf '%s\n' '› ' ;;
  *'agent prompt'*) exec '{proxy}' pane-prompt '{herdr_socket}' "$5" "$6" ;;
  *'agent wait'*) printf '{{"result":{{"status":"idle"}}}}\n' ;;
  *'agent get'*) printf '{{"result":{{"agent":{{"name":"%s","agent":"codex","workspace_id":"w2","pane_id":"w2:p1","terminal_id":"term2","interactive_ready":true,"terminal_title_stripped":""}}}}}}\n' "$5" ;;
  *'pane rename '*) printf '%s' "$6" > '{pane_label}'; printf '{{"result":{{}}}}\n' ;;
  *'pane report-metadata '*) printf '%s' "$9" > '{agent_label}'; printf '{{"result":{{}}}}\n' ;;
  *'workspace rename '*) printf '%s' "$6" > '{workspace_label}'; printf '{{"result":{{}}}}\n' ;;
  *'workspace get '*) printf '{{"result":{{"workspace":{{"workspace_id":"w2","label":"%s"}}}}}}\n' "$(< '{workspace_label}')" ;;
  '--session fixture-session pane get w1:p1') printf '%s\n' '{pane}' ;;
  '--session fixture-session pane get w2:p1') printf '{{"result":{{"pane":{{"pane_id":"w2:p1","terminal_id":"term2","label":"%s","display_agent":"%s"}}}}}}\n' "$(< '{pane_label}')" "$(< '{agent_label}')" ;;
  '--session fixture-session pane process-info --pane w1:p1') printf '%s\n' '{processes}' ;;
  '--session fixture-session pane process-info --pane w2:p1') printf '{{"result":{{"process_info":{{"pane_id":"w2:p1","foreground_processes":[{{"pid":%s}}]}}}}}}\n' "$(< '{successor_pid}')" ;;
  '--session fixture-session pane close w1:p1') : > '{closed}'; printf '{{"result":{{}}}}\n' ;;
  *) printf 'unexpected Herdr fixture call: %s\n' "$*" >&2; exit 64 ;;
esac
"#,
        shell=shell.display(), log=herdr_log.display(), listing=listing, closed=closed.display(),
        closed_snapshot=closed_snapshot, open_snapshot=open_snapshot, pane=pane, processes=processes,
        synthetic_pid=synthetic_successor.0.id(), successor=successor.display(), successor_pid=successor_pid.display(), agent_name=path("agent-name").display(), marker=path("marker").display(),
        workspace=workspace.display(), proxy=path("bin/codex").display(),
        herdr_socket=herdr_socket.display(), pane_label=path("pane-label").display(),
        agent_label=path("agent-label").display(), workspace_label=path("workspace-label").display(),
        bare_snapshot=bare_snapshot, successor_snapshot=successor_snapshot,
    )).unwrap();
    fs::set_permissions(&herdr, fs::Permissions::from_mode(0o700)).unwrap();
    let flow_id = path("bin/flow-id");
    fs::create_dir_all(flow_id.parent().unwrap()).unwrap();
    fs::write(
        &flow_id,
        format!(
            "#!{}\nprintf 'version=1\\nharness=codex\\nidentity=019b1268e3577d63b7c8a75ee659d89d\\nalias=c0d3a11\\n' > '{}/.c0d3a11.flow-id'\nprintf 'c0d3a11\\n'\n",
            shell.display(),
            path("source/flows").display(),
        ),
    )
    .unwrap();
    fs::set_permissions(&flow_id, fs::Permissions::from_mode(0o700)).unwrap();

    let proxy = path("bin/codex");
    fs::write(
        &proxy,
        format!(
            "#!{}\n{}",
            python.display(),
            include_str!("exact_owner_recovery_codex.py")
        ),
    )
    .unwrap();
    fs::set_permissions(&proxy, fs::Permissions::from_mode(0o700)).unwrap();
    let trace = path("native.jsonl");
    let rollout = path("first/sessions/rollout-019b1268-e357-7d63-b7c8-a75ee659d89d.jsonl");
    let mut peer = Command::new(&python)
        .arg(&proxy)
        .args([
            "serve",
            &abs("first/control.sock"),
            &abs("herdr-config/herdr/sessions/fixture-session/herdr.sock"),
            &abs("native.jsonl"),
            SESSION,
            rollout.to_str().unwrap(),
        ])
        .env_clear()
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut peer_input = peer.stdin.take().unwrap();
    let mut peer_output = BufReader::new(peer.stdout.take().unwrap());
    let mut ready_line = String::new();
    peer_output.read_line(&mut ready_line).unwrap();
    assert_eq!(ready_line, "ready\n");
    let commands = |input: &mut std::process::ChildStdin,
                    output: &mut BufReader<std::process::ChildStdout>,
                    command: &str| {
        writeln!(input, "{command}").unwrap();
        let mut answer = String::new();
        output.read_line(&mut answer).unwrap();
        assert_eq!(answer.trim_end(), command);
    };
    if seed_open_work {
        commands(&mut peer_input, &mut peer_output, "healthy-incumbent");
    }

    let runtime = path("runtime");
    let state = path("state");
    let place = declared(&runtime, &state);
    let tools = abs("bin");
    let address = signal_flow::Address {
        aspect: signal_flow::Aspect::Mind,
        topic: flow_ethos::Topic("codexExitFence".into()),
        model: signal_flow::Model::Sol,
    };
    let recovery = path("exact-owner.datom");
    fs::write(
        &recovery,
        format!(
            "{{ {} {FLOW} {SESSION} }}\n",
            address.datomize(vec![]).protosize().compact()
        ),
    )
    .unwrap();
    let executable = std::env::var_os("ETJX_FIXTURE_FLOW_DAEMON")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(env!("CARGO_BIN_EXE_flow-nexus-daemon")));
    assert!(executable.is_absolute());
    let start = || {
        ready(start_with(
            &executable,
            root,
            &place,
            &[
                ("PATH", tools.as_str()),
                ("FLOW_EXACT_OWNER_RECOVERY_FILE", recovery.to_str().unwrap()),
            ],
        ))
    };
    let mut daemon = start();
    let MetaOutput::ModelEffortInspected(range) = meta_call(
        &place,
        &MetaInput::InspectModelEffort(signal_flow::Model::Sol),
    ) else {
        panic!("model range")
    };
    let configure = |change: ConfigurationChange| {
        assert_eq!(
            meta_call(&place, &MetaInput::Configure(change.clone())),
            MetaOutput::Configured(change)
        )
    };
    let mut nexus = configuration(root);
    nexus.first_codex_endpoint.client_path = flow_ethos::ClientPath(abs("bin/codex"));
    nexus.first_codex_endpoint.home = flow_ethos::Home(abs("first"));
    nexus.first_codex_endpoint.control_socket_path =
        flow_ethos::ControlSocketPath(abs("first/control.sock"));
    nexus.first_codex_endpoint.model_name_vector =
        vec![flow_ethos::ModelName(range.native.0.clone())];
    nexus.curriculum_nexus_path =
        meta_signal_flow::CurriculumNexusPath(curriculum_socket.to_string_lossy().into_owned());
    configure(ConfigurationChange::Nexus(nexus));
    configure(ConfigurationChange::Models(vec![ConfigureModel {
        model: range.model,
        native: range.native.clone(),
    }]));
    let links = SocketLinkChange::Directory(Some(SocketLinkDirectory(abs("links"))));
    assert_eq!(
        meta_call(&place, &MetaInput::ConfigureSocketLink(links.clone())),
        MetaOutput::SocketLinkConfigured(links)
    );
    let primary = ConfigureMetaflow {
        address: address.clone(),
        faculty: flow_ethos::Faculty {
            role: flow_ethos::Role::Code,
            domain: flow_ethos::Domain::System,
        },
        root_option: Some(meta_signal_flow::Root(root.to_string_lossy().into_owned())),
        leave_outs: signal_flow::LeaveOuts(vec![]),
        system_modules: signal_flow::SystemModules(vec![
            signal_flow::ModuleIdentity("spirit:core:0".into()),
            signal_flow::ModuleIdentity("intent:energy:0".into()),
        ]),
        prompt_modules: signal_flow::PromptModules(vec![]),
        flow_kind: signal_flow::FlowKind::Regular,
        tool_set: signal_flow::ToolSet::Default,
        continuity: meta_signal_flow::Continuity::Maintained,
        refresh_mode: meta_signal_flow::RefreshMode::Manual,
        purpose: meta_signal_flow::Purpose("Codex exact owner recovery fixture".into()),
        records: meta_signal_flow::Records(vec![]),
        effort: meta_signal_flow::Effort::Default,
    };
    let unrelated = signal_flow::Address {
        aspect: address.aspect.clone(),
        topic: flow_ethos::Topic("unrelatedFixture".into()),
        model: address.model.clone(),
    };
    let mut unrelated_declaration = primary.clone();
    unrelated_declaration.address = unrelated.clone();
    unrelated_declaration.faculty.role = flow_ethos::Role::Audit;
    configure(ConfigurationChange::Metaflows(vec![
        primary,
        unrelated_declaration,
    ]));
    let unrelated_readback = || {
        (
            ordinary(&place, &signal_flow::Input::Current(unrelated.clone())),
            ordinary(&place, &signal_flow::Input::Read(unrelated.clone())),
        )
    };
    let unchanged = unrelated_readback();

    assert_eq!(
        meta_call(
            &place,
            &MetaInput::Register(Register_Data {
                address: address.clone(),
                session: Session(SESSION.into())
            })
        ),
        MetaOutput::Registered(FlowId(FLOW.into()))
    );
    let bound = meta_call(
        &place,
        &MetaInput::MetaBindExisting(MetaBindExisting {
            flow_container: FlowContainer {
                herdr_session_name: signal_flow::HerdrSessionName("fixture-session".into()),
                herdr_server_socket_path: HerdrServerSocketPath(
                    herdr_socket.to_string_lossy().into_owned(),
                ),
                process_identity: ProcessIdentity::of(std::process::id()).unwrap(),
                meta_flow_owner_id: MetaFlowOwnerId(FlowId("fixture-owner".into())),
            },
            address: address.clone(),
            flow_binding: FlowBinding {
                flow_id: FlowId(FLOW.into()),
                aspect: address.aspect.clone(),
                model_name: signal_flow::ModelName(range.native.0),
                harness_kind: signal_flow::HarnessKind::Codex,
                native_session_id: NativeSessionId(SESSION.into()),
                herdr_workspace_id: signal_flow::HerdrWorkspaceId("w1".into()),
                herdr_pane_id: signal_flow::HerdrPaneId("w1:p1".into()),
                herdr_tab_id: HerdrTabId("tab1".into()),
                herdr_terminal_id: signal_flow::HerdrTerminalId("term1".into()),
                herdr_agent_name: signal_flow::HerdrAgentName("old".into()),
                process_identity: birth,
                working_directory: WorkingDirectory(root.to_string_lossy().into_owned()),
            },
        }),
    );
    assert!(
        matches!(bound, MetaOutput::BoundExisting(ref value) if matches!(value.flow_binding_result, FlowBindingResult::Bound(_))),
        "{bound:?}"
    );

    let kept = ordinary(
        &place,
        &signal_flow::Input::Keep(signal_flow::Keep_Data {
            address: address.clone(),
            section: signal_flow::Section {
                title: signal_flow::Title("Exact owner recovery handover".into()),
                description: signal_flow::Description("fixture handover".into()),
                body: signal_flow::Body("Original kept fixture handover.".into()),
            },
        }),
    );
    assert!(matches!(kept, signal_flow::Output::Kept(_)), "{kept:?}");

    let mut open_ids = Vec::new();
    if seed_open_work {
        for work in [
            SendableRequest::Question("Original delivered-open fixture question.".into()),
            SendableRequest::Task(flow_ethos::AnswerableTask {
                minutes: flow_ethos::Minutes(30),
                string: "Original delivered-open fixture task.".into(),
            }),
        ] {
            let sent = ordinary(
                &place,
                &signal_flow::Input::Interrupt(signal_flow::TargetedRequest {
                    target: flow_ethos::Target::Addressed(address.clone()),
                    sendable_request: work,
                }),
            );
            let signal_flow::Output::SendAccepted(entry) = sent else {
                panic!("open input: {sent:?}");
            };
            let delivered = || {
                let read = ordinary(&place, &signal_flow::Input::ObserveSends(None));
                let signal_flow::Output::SendsObserved(observed) = read else {
                    panic!("open delivery: {read:?}");
                };
                observed
                    .faculty_delivery_snapshot_vector
                    .iter()
                    .any(|snapshot| {
                        snapshot.request_id == entry.request_id
                            && snapshot.delivery_id == entry.delivery_id
                            && matches!(
                                snapshot.visible_delivery_state,
                                signal_flow::VisibleDeliveryState::Delivered
                                    | signal_flow::VisibleDeliveryState::Read
                            )
                    })
            };
            let deadline = std::time::Instant::now() + std::time::Duration::from_secs(12);
            while !delivered() && std::time::Instant::now() < deadline {
                std::thread::sleep(std::time::Duration::from_millis(50));
            }
            if !delivered() {
                eprintln!(
                    "final open observation: {:?}",
                    ordinary(&place, &signal_flow::Input::ObserveSends(None))
                );
                let mut stderr = String::new();
                let _ = daemon.child().kill();
                let _ = daemon.child().wait();
                if let Some(mut pipe) = daemon.child().stderr.take() {
                    let _ = pipe.read_to_string(&mut stderr);
                }
                panic!(
                    "old input was not delivered: {stderr}; Herdr: {}",
                    fs::read_to_string(&herdr_log).unwrap_or_default()
                );
            }
            open_ids.push(entry.request_id);
        }
        for _ in 0..3 {
            commands(&mut peer_input, &mut peer_output, "work-incumbent");
            std::thread::sleep(std::time::Duration::from_millis(150));
        }
    }

    let mut refresh = ordinary(&place, &signal_flow::Input::Refresh(address.clone()));
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(6);
    while refresh == signal_flow::Output::RefreshRejected(signal_flow::RefreshRejection::Locked)
        && std::time::Instant::now() < deadline
    {
        std::thread::sleep(std::time::Duration::from_millis(50));
        refresh = ordinary(&place, &signal_flow::Input::Refresh(address.clone()));
    }
    assert!(
        matches!(refresh, signal_flow::Output::RefreshQueued(_)),
        "{refresh:?}"
    );
    if seed_open_work {
        commands(&mut peer_input, &mut peer_output, "fail-incumbent");
        // A Soft Notice waits while the failed incumbent is still Awake.
        // Push below exercises its actual placement, without a second Send.
        configure(ConfigurationChange::PlainSendPriority(
            meta_signal_flow::PlainPriority::Soft,
        ));
    }

    let queue_notice = || {
        let admitted = ordinary(
            &place,
            &signal_flow::Input::Send(signal_flow::TargetedRequest {
                target: flow_ethos::Target::Addressed(address.clone()),
                sendable_request: SendableRequest::Notice("same queued identity".into()),
            }),
        );
        let signal_flow::Output::SendAccepted(accepted) = admitted else {
            panic!("queue admission: {admitted:?}")
        };
        let before = format!("{:?}", ordinary(&place, &signal_flow::Input::Queues));
        assert!(before.contains(&accepted.request_id.0), "{before}");
        (accepted, before)
    };
    let (accepted, before) = queue_notice();

    // Pane close alone is insufficient: the exact process is still alive and
    // the app-server reports only systemError, never an authoritative rest.
    let take_down = || {
        let attempt = || ordinary(&place, &signal_flow::Input::TakeDown(address.clone()));
        let mut answer = attempt();
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(12);
        while answer
            == signal_flow::Output::TakeDownRejected(signal_flow::TakeDownRejection::Locked)
            && std::time::Instant::now() < deadline
        {
            std::thread::sleep(std::time::Duration::from_millis(50));
            answer = attempt();
        }
        answer
    };
    let first = take_down();
    assert!(
        matches!(
            first,
            signal_flow::Output::TakeDownRejected(
                signal_flow::TakeDownRejection::CustodyUnresolved
            )
        ),
        "{first:?}"
    );
    assert!(seat.try_wait().unwrap().is_none());

    // Exact process exit alone remains insufficient while the old thread is
    // still loaded with systemError.
    seat.kill().unwrap();
    let _exact_exit = seat.wait().unwrap();
    let second = take_down();
    assert!(
        matches!(
            second,
            signal_flow::Output::TakeDownRejected(
                signal_flow::TakeDownRejection::CustodyUnresolved
            )
        ),
        "{second:?}"
    );

    // The same fenced attempt completes only after loaded absence joins exact
    // process exit. Repeating TakeDown is idempotent and never closes twice.
    writeln!(peer_input, "forget-incumbent").unwrap();
    let mut acknowledgement = String::new();
    peer_output.read_line(&mut acknowledgement).unwrap();
    assert_eq!(acknowledgement, "forget-incumbent\n");
    let released = take_down();
    assert_eq!(
        released,
        signal_flow::Output::TakenDown(address.clone()),
        "native calls: {}; Herdr calls: {}; queue: {:?}",
        fs::read_to_string(&trace).unwrap_or_default(),
        fs::read_to_string(&herdr_log).unwrap_or_default(),
        ordinary(&place, &signal_flow::Input::Queues),
    );
    assert_eq!(
        ordinary(&place, &signal_flow::Input::TakeDown(address.clone())),
        signal_flow::Output::TakenDown(address.clone())
    );
    let after = format!("{:?}", ordinary(&place, &signal_flow::Input::Queues));
    assert_eq!(
        after, before,
        "the exact queued ID and queue shape survive the fence"
    );
    let calls = fs::read_to_string(&herdr_log).unwrap();
    assert_eq!(
        calls
            .lines()
            .filter(|line| line.contains("pane close w1:p1"))
            .count(),
        1,
        "{calls}"
    );

    if start_successor {
        if interrupt_successor {
            fs::write(&refuse_curriculum, "").unwrap();
            let refused = ordinary(&place, &signal_flow::Input::Start(address.clone()));
            assert!(
                matches!(
                    refused,
                    signal_flow::Output::StartRejected(
                        signal_flow::StartRejection::ContextRefused(
                            signal_flow::ContextRefusal::ComposerRejected(_)
                        )
                    )
                ),
                "{refused:?}"
            );
            assert_eq!(
                format!("{:?}", ordinary(&place, &signal_flow::Input::Queues)),
                before
            );
            assert!(
                !workspace.exists(),
                "composition refusal opened a workspace"
            );
            fs::remove_file(&refuse_curriculum).unwrap();
            commands(&mut peer_input, &mut peer_output, "hold-receipt");
        }
        let mut started = ordinary(&place, &signal_flow::Input::Start(address.clone()));
        if interrupt_successor {
            assert!(
                matches!(started, signal_flow::Output::LaunchPending(_)),
                "{started:?}"
            );
            assert_eq!(
                format!("{:?}", ordinary(&place, &signal_flow::Input::Queues)),
                before
            );
            daemon.child().kill().unwrap();
            daemon.child().wait().unwrap();
            daemon = start();
            commands(&mut peer_input, &mut peer_output, "release-receipt");
            started = ordinary(&place, &signal_flow::Input::Start(address.clone()));
        }
        if !matches!(started, signal_flow::Output::Started(_)) {
            let _ = daemon.child().kill();
            let _ = daemon.child().wait();
            let mut stderr = String::new();
            if let Some(mut pipe) = daemon.child().stderr.take() {
                let _ = pipe.read_to_string(&mut stderr);
            }
            panic!(
                "Codex successor: {started:?}; daemon: {stderr}; Herdr calls: {}; native calls: {}",
                fs::read_to_string(&herdr_log).unwrap_or_default(),
                fs::read_to_string(&trace).unwrap_or_default(),
            );
        }
        if seed_open_work {
            let pushed = ordinary(
                &place,
                &signal_flow::Input::Push(signal_flow::Push_Data {
                    address: address.clone(),
                    priority: signal_flow::Priority::MiddleAbrupt,
                }),
            );
            assert_eq!(
                pushed,
                signal_flow::Output::Pushed(vec![accepted.request_id.clone()])
            );
        }
        let signal_flow::Output::Started(successor) = started else {
            unreachable!()
        };
        assert_eq!(successor.flow_id.0, "c0d3a11");
        assert_ne!(successor.flow_id.0, FLOW);
        let expected = "same queued identity";
        let mut delivery = String::new();
        for _ in 0..50 {
            delivery = format!(
                "{:?}",
                ordinary(&place, &signal_flow::Input::ObserveSends(None))
            );
            if delivery.contains("Delivered") && delivery.contains(&accepted.request_id.0) {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(100));
        }
        let calls = fs::read_to_string(&trace).unwrap();
        let turn_inputs: Vec<_> = calls
            .lines()
            .filter_map(|line| serde_json::from_str::<serde_json::Value>(line).ok())
            .filter(|call| {
                call["method"] == "turn/start"
                    || call["method"] == "fixture.pane_prompt" && call["params"]["pane"] == "w2:p1"
            })
            .collect();
        let current = ordinary(&place, &signal_flow::Input::Current(address.clone()));
        let queued = ordinary(&place, &signal_flow::Input::Queues);
        let methods: Vec<_> = calls
            .lines()
            .filter_map(|line| serde_json::from_str::<serde_json::Value>(line).ok())
            .map(|call| call["method"].to_string())
            .collect();
        if turn_inputs.len() != 2 {
            let mut stderr = String::new();
            let _ = daemon.child().kill();
            let _ = daemon.child().wait();
            if let Some(mut pipe) = daemon.child().stderr.take() {
                let _ = pipe.read_to_string(&mut stderr);
            }
            panic!(
                "drain: {delivery}; {current:?}; {queued:?}; native: {methods:?}; daemon: {stderr}; Herdr: {}",
                fs::read_to_string(&herdr_log).unwrap_or_default()
            );
        }
        let calls = fs::read_to_string(&herdr_log).unwrap();
        assert_eq!(
            calls
                .lines()
                .filter(|line| line.contains("workspace create"))
                .count(),
            1
        );
        assert_eq!(
            calls
                .lines()
                .filter(|line| line.contains("agent start"))
                .count(),
            1
        );
        let first_prompt = turn_inputs[0]["params"]["input"][0]["text"]
            .as_str()
            .unwrap();
        assert_eq!(
            first_prompt
                .matches("Original kept fixture handover.")
                .count(),
            1
        );
        for id in &open_ids {
            assert_eq!(first_prompt.matches(&id.0).count(), 1, "{first_prompt}");
        }
        if seed_open_work {
            assert!(first_prompt.contains("Original delivered-open fixture question."));
            assert!(first_prompt.contains("Original delivered-open fixture task."));
        }
        assert!(turn_inputs[1].to_string().contains(expected));
        assert!(
            delivery.contains("Delivered")
                && delivery.contains(&accepted.request_id.0)
                && delivery.contains(&accepted.delivery_id.0.to_string()),
            "{delivery}"
        );
        assert!(
            !format!("{:?}", ordinary(&place, &signal_flow::Input::Queues))
                .contains(&accepted.request_id.0)
        );
        let protocol = fs::read_to_string(&trace).unwrap();
        let first = protocol.find("\"method\": \"turn/start\"").unwrap();
        // The combined trace also has old Question/Task placements before
        // the first turn; only the successor's later placement counts.
        let later = protocol[first..]
            .find("\"method\": \"fixture.pane_prompt\"")
            .unwrap();
        assert!(protocol[first..first + later].contains("\"method\": \"thread/resume\""));
        assert!(daemon.terminate().success());
        daemon = start();
        assert_eq!(
            ordinary(&place, &signal_flow::Input::Current(address.clone())),
            signal_flow::Output::Current(signal_flow::Current_Data::Awake(successor.flow_id))
        );
        let debug = meta_call(
            &place,
            &MetaInput::DebugDelivery(accepted.request_id.clone()),
        );
        let MetaOutput::DeliveryDebugged(readback) = debug else {
            panic!("durable receipt: {debug:?}");
        };
        assert_eq!(readback.delivery_snapshot.request_id, accepted.request_id);
        assert_eq!(readback.delivery_snapshot.delivery_id, accepted.delivery_id);
        let signal_flow::DeliveryState::Delivered(receipt) =
            readback.delivery_snapshot.delivery_state
        else {
            panic!(
                "native delivery state: {:?}",
                readback.delivery_snapshot.delivery_state
            );
        };
        assert_eq!(receipt.harness_kind, signal_flow::HarnessKind::Codex);
        assert_eq!(
            receipt.native_session_id.0,
            "019b1268-e357-7d63-b7c8-a75ee659d89d"
        );
        assert!(
            !format!("{:?}", ordinary(&place, &signal_flow::Input::Queues))
                .contains(&accepted.request_id.0)
        );
    }

    assert_eq!(unrelated_readback(), unchanged);
    assert!(daemon.terminate().success());
    let _ = peer.kill();
    let _ = peer.wait();
    let requests = fs::read_to_string(trace).unwrap();
    assert!(
        requests.contains("systemError") || requests.contains("thread/read"),
        "{requests}"
    );
}
