//! The purpose-only exact-owner recovery path, through the real daemon.
//!
//! Everything in this scenario is private to one temporary Place.  The old
//! native process is a fixture child, Curriculum and Herdr are local Unix
//! peers, and the ordinary client speaks the released wire.

use datom_codec::Datomizable;
use flow_nexus::CarriesSignalFrames;
use flow_nexus::binding::ReadsProcessIdentity;
use flow_nexus::place::{FindsFlowPlace, LaysOutPlace, Place, PlaceName};
use flow_nexus::store::ConfiguresOnlyStore;
use protos::{Compactable, Protosizable};
use signal_flow::{Contracted as _, Input, Output};
use std::fs;
use std::io::{BufRead, BufReader, Read, Write};
use std::os::unix::fs::{PermissionsExt, symlink};
use std::os::unix::net::{UnixDatagram, UnixListener, UnixStream};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, ExitStatus, Stdio};
use std::sync::mpsc;
use std::time::Duration;
use translator::place_file::{PlaceFile, WritesPlaceFile};

const WAIT: Duration = Duration::from_secs(120);
const OLD_FLOW: &str = "0f0e1d";
const OLD_SESSION: &str = "019b0000-0000-4000-8000-000000000001";

struct Process {
    child: Option<Child>,
    _held: Option<tempfile::TempDir>,
}

impl Process {
    fn child(&mut self) -> &mut Child {
        self.child.as_mut().expect("fixture process is held")
    }

    fn exit(mut self) -> ExitStatus {
        let mut child = self.child.take().expect("fixture process is held");
        let pid = child.id() as libc::pid_t;
        let (tx, rx) = mpsc::channel();
        std::thread::spawn(move || {
            let _ = tx.send(child.wait());
        });
        rx.recv_timeout(WAIT)
            .unwrap_or_else(|error| {
                // SAFETY: this is the exact child retained by the fixture.
                unsafe { libc::kill(pid, libc::SIGKILL) };
                panic!("fixture process {pid} did not exit: {error}")
            })
            .expect("fixture process status")
    }

    fn terminate(mut self) -> ExitStatus {
        // SAFETY: this is the exact child retained by the fixture.
        assert_eq!(
            unsafe { libc::kill(self.child().id() as libc::pid_t, libc::SIGTERM) },
            0
        );
        self.exit()
    }
}

impl Drop for Process {
    fn drop(&mut self) {
        if let Some(child) = self.child.as_mut() {
            let _ = child.kill();
            let _ = child.wait();
        }
    }
}

fn place(runtime: &Path, state: &Path) -> Place {
    let place = Place {
        place_name: PlaceName("recovery".into()),
        runtime: flow_nexus::place::Runtime(
            runtime
                .join("nexus/recovery")
                .to_string_lossy()
                .into_owned(),
        ),
        state: flow_nexus::place::State(state.to_string_lossy().into_owned()),
    };
    fs::create_dir_all(place.runtime_directory()).unwrap();
    fs::create_dir_all(place.state_directory()).unwrap();
    place
}

fn place_file(home: &Path) -> PlaceFile {
    use translator::place_file::{ConfigurationHome, LocatesConfigurationHome, LocatesPlaceFile};
    ConfigurationHome::under(None, Some(home.as_os_str()))
        .unwrap()
        .place_file(
            &<PlaceName as FindsFlowPlace>::nexus_name(),
            &PlaceName("recovery".into()),
        )
        .unwrap()
}

fn start(home: &Path, place: &Place, environment: &[(&str, &Path)]) -> Process {
    let file = place_file(home);
    file.write_place(place).unwrap();
    fs::write(
        file.path
            .with_file_name(flow_nexus::place::NATIVE_PROMPT_RECEIPT_WAIT_FILE),
        "1000",
    )
    .unwrap();
    let notify_dir = tempfile::tempdir().unwrap();
    let notify_path = notify_dir.path().join("notify.sock");
    let notify = UnixDatagram::bind(&notify_path).unwrap();
    notify.set_read_timeout(Some(WAIT)).unwrap();
    let mut command = Command::new(env!("CARGO_BIN_EXE_flow-nexus-daemon"));
    command
        .env_clear()
        .env("HOME", home)
        .env("NOTIFY_SOCKET", &notify_path);
    // Nix supplies the two system identifiers hidden in its sandbox. No
    // process observation is redirected, and host runs use the real IDs.
    match (
        std::env::var_os("FLOW_EXACT_OWNER_TEST_PRELOAD"),
        std::env::var_os("FLOW_EXACT_OWNER_TEST_REDIRECTS"),
    ) {
        (Some(preload), Some(redirects)) => {
            command
                .env("LD_PRELOAD", preload)
                .env("NIX_REDIRECTS", redirects);
        }
        (None, None) => {}
        _ => panic!("the exact-owner fixture needs both provenance redirect settings"),
    }
    for (name, value) in environment {
        command.env(name, value);
    }
    let child = command
        .arg("recovery")
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let mut daemon = Process {
        child: Some(child),
        _held: Some(notify_dir),
    };
    let mut message = [0_u8; 64];
    match notify.recv(&mut message) {
        Ok(length) => assert_eq!(&message[..length], b"READY=1"),
        Err(error) => {
            let _ = daemon.child().kill();
            let mut stderr = String::new();
            daemon
                .child()
                .stderr
                .take()
                .unwrap()
                .read_to_string(&mut stderr)
                .unwrap();
            panic!("daemon not ready ({error}): {stderr}");
        }
    }
    daemon
}

fn ordinary(place: &Place, query: &Input) -> Output {
    let mut peer = UnixStream::connect(place.ordinary_socket()).unwrap();
    peer.set_read_timeout(Some(WAIT)).unwrap();
    peer.write_frame(&rkyv::to_bytes::<rkyv::rancor::Error>(&Input::greeting()).unwrap())
        .unwrap();
    let receipt = rkyv::from_bytes::<signal_flow::HandshakeReceipt, rkyv::rancor::Error>(
        &peer.read_frame().unwrap(),
    )
    .unwrap();
    assert_eq!(
        receipt,
        signal_flow::HandshakeReceipt::Greeted(Input::contract_digest())
    );
    peer.write_query(query).unwrap();
    peer.read_response().unwrap()
}

fn meta(place: &Place, query: &meta_signal_flow::Input) -> meta_signal_flow::Output {
    use signal::Contracted;
    let mut peer = UnixStream::connect(place.meta_socket()).unwrap();
    peer.set_read_timeout(Some(WAIT)).unwrap();
    peer.write_frame(
        &rkyv::to_bytes::<rkyv::rancor::Error>(&meta_signal_flow::Input::greeting()).unwrap(),
    )
    .unwrap();
    assert_eq!(
        rkyv::from_bytes::<signal::HandshakeReceipt, rkyv::rancor::Error>(
            &peer.read_frame().unwrap(),
        )
        .unwrap(),
        signal::HandshakeReceipt::Greeted(meta_signal_flow::Input::contract_digest())
    );
    peer.write_frame(&rkyv::to_bytes::<rkyv::rancor::Error>(query).unwrap())
        .unwrap();
    rkyv::from_bytes::<meta_signal_flow::Output, rkyv::rancor::Error>(&peer.read_frame().unwrap())
        .unwrap()
}

fn configure(place: &Place, root: &Path, herdr_root: &Path, curriculum: &Path) {
    let empty_endpoint = |name: &str| flow_ethos::CodexEndpoint {
        client_path: flow_ethos::ClientPath(root.join(name).to_string_lossy().into_owned()),
        home: flow_ethos::Home(root.join(name).to_string_lossy().into_owned()),
        control_socket_path: flow_ethos::ControlSocketPath(
            root.join(format!("{name}.sock"))
                .to_string_lossy()
                .into_owned(),
        ),
        model_name_vector: vec![],
    };
    let nexus = meta_signal_flow::ConfigureNexus {
        source_root: flow_ethos::SourceRoot(root.join("source").to_string_lossy().into_owned()),
        first_codex_endpoint: empty_endpoint("first"),
        second_codex_endpoint: empty_endpoint("second"),
        harness_profiles: flow_ethos::HarnessProfiles(vec![meta_signal_flow::HarnessProfile {
            harness_kind: signal_flow::HarnessKind::Claude,
            command_sigil_vector: vec![flow_ethos::CommandSigil("/".into())],
            interrupt_keys: flow_ethos::InterruptKeys(vec![flow_ethos::KeyName("esc".into())]),
            submit_keys: flow_ethos::SubmitKeys(vec![]),
        }]),
        meta_aspects: flow_ethos::MetaAspects(vec![flow_ethos::Aspect::Mind]),
        message_nexus_path_option: None,
        message_nexus_binary_option: None,
        curriculum_nexus_path: meta_signal_flow::CurriculumNexusPath(
            curriculum.to_string_lossy().into_owned(),
        ),
        lease: flow_ethos::Lease(60),
        presentation_prompt_option: None,
        herdr_session_name: signal_flow::HerdrSessionName("fixture-session".into()),
        herdr_config_root: meta_signal_flow::HerdrConfigRoot(
            herdr_root.to_string_lossy().into_owned(),
        ),
    };
    flow_nexus::store::ConfigurationOnlyStore::open(&place.store())
        .unwrap()
        .configure_change(meta_signal_flow::ConfigurationChange::Nexus(nexus))
        .unwrap();
}

fn datom<T: Datomizable>(value: &T) -> String {
    value.datomize(vec![]).protosize().compact()
}

fn install(path: &Path, body: &str) {
    fs::write(path, body).unwrap();
    fs::set_permissions(path, fs::Permissions::from_mode(0o700)).unwrap();
}

fn serve_curriculum(socket: PathBuf, state: PathBuf) -> std::thread::JoinHandle<()> {
    use signal::{
        Contracted, Delivery, Dispatch, FrameCapacity, FrameReading, FrameWriting,
        HandshakeReceipt, Restorable as _, Signal, Signalizable as _,
    };
    use signal_curriculum_pair as wire;

    let listener = UnixListener::bind(socket).unwrap();
    std::thread::spawn(move || {
        let capacity = FrameCapacity::from(65_536usize);
        for stream in listener.incoming() {
            let Ok(mut stream) = stream else { break };
            let received = |stream: &mut UnixStream| {
                let body = FrameReading::read_frame(stream, capacity).ok()?;
                Signal::<Dispatch<wire::Input>>::from(Vec::<u8>::from(body))
                    .restore()
                    .ok()
            };
            let Some(Dispatch::Greet(greeting)) = received(&mut stream) else {
                continue;
            };
            let receipt = wire::Input::receipt(&greeting);
            let accepted = matches!(receipt, HandshakeReceipt::Greeted(_));
            let greeted = Delivery::<wire::Output>::Greeted(receipt)
                .signalize()
                .unwrap();
            FrameWriting::write_frame(&mut stream, &greeted, capacity).unwrap();
            if !accepted {
                continue;
            }
            let Some(Dispatch::Query(query)) = received(&mut stream) else {
                continue;
            };
            let response = match query {
                wire::Input::Modules => wire::Output::Modules(
                    [("Spirit", "core"), ("Intent", "energy")]
                        .into_iter()
                        .map(|(kind, subject)| wire::Module {
                            module_identity: wire::ModuleIdentity {
                                module_kind: wire::ModuleKind(kind.into()),
                                module_subject: wire::ModuleSubject(subject.into()),
                                number: wire::Number {
                                    version: wire::Version(0),
                                    subversion: wire::Subversion(0),
                                    revision: wire::Revision(0),
                                },
                            },
                            module_file: wire::ModuleFile(format!("{kind}:{subject}:0.0.0.md")),
                        })
                        .collect(),
                ),
                wire::Input::ComposeMatchedStartup(selection) => {
                    assert!(
                        state.join("refuse-curriculum").exists(),
                        "composition crossed the pre-native test boundary"
                    );
                    assert_eq!(
                        selection
                            .declared_selector_vector
                            .iter()
                            .map(|row| row.module_selector.0.as_str())
                            .collect::<Vec<_>>(),
                        ["spirit:core:0", "intent:energy:0"]
                    );
                    wire::Output::Rejected(wire::Refusal::InvalidRequest(
                        wire::RequestFault::NoSystemModule,
                    ))
                }
                other => panic!("unexpected Curriculum request: {other:?}"),
            };
            let answer = Delivery::Answer(response).signalize().unwrap();
            FrameWriting::write_frame(&mut stream, &answer, capacity).unwrap();
        }
    })
}

fn serve_herdr(
    socket: PathBuf,
    state: PathBuf,
    transcripts: PathBuf,
) -> std::thread::JoinHandle<()> {
    let listener = UnixListener::bind(socket).unwrap();
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(mut stream) = stream else { break };
            let mut line = String::new();
            if BufReader::new(&stream).read_line(&mut line).is_err() {
                continue;
            }
            let request: serde_json::Value = serde_json::from_str(&line).unwrap();
            if request["method"] == "events.subscribe" {
                writeln!(
                    stream,
                    "{}",
                    serde_json::json!({"id":request["id"],"result":{"type":"subscription_started"}})
                )
                .unwrap();
                continue;
            }
            let text = request
                .pointer("/params/text")
                .and_then(serde_json::Value::as_str)
                .unwrap_or_default();
            let session = fs::read_to_string(state.join("session"))
                .unwrap_or_else(|_| OLD_SESSION.to_owned());
            let prompt_log = if session.trim() == OLD_SESSION {
                "old-prompts"
            } else {
                "successor-prompt"
            };
            fs::write(state.join(prompt_log), text).unwrap();
            fs::create_dir_all(&transcripts).unwrap();
            let rows = [
                serde_json::json!({"type":"user","sessionId":session,"message":{"role":"user","content":text}}),
                serde_json::json!({"type":"assistant","sessionId":session,"uuid":"fixture-answer","message":{"content":[{"type":"text","text":"Ready."}]}}),
            ];
            fs::write(
                transcripts.join(format!("{}.jsonl", session.trim())),
                rows.iter().map(|r| format!("{r}\n")).collect::<String>(),
            )
            .unwrap();
            writeln!(
                stream,
                "{}",
                serde_json::json!({"id":request["id"],"result":{"type":"agent_prompted"}})
            )
            .unwrap();
        }
    })
}

fn address() -> signal_flow::Address {
    signal_flow::Address {
        aspect: signal_flow::Aspect::Mind,
        topic: flow_ethos::Topic("exactOwnerRecovery".into()),
        model: signal_flow::Model::Opus,
    }
}

#[test]
fn exact_owner_refresh_is_fenced_and_work_survives_harness_reset() {
    use meta_signal_flow::{
        ConfigurationChange, ConfigureMetaflow, ConfigureModel, FlowBinding, FlowBindingResult,
        FlowContainer, HerdrServerSocketPath, HerdrTabId, Input as MetaInput, MetaBindExisting,
        MetaFlowOwnerId, Output as MetaOutput, ProcessIdentity, WorkingDirectory,
    };
    use signal_flow::{FlowId, NativeSessionId};

    let temporary = tempfile::tempdir().unwrap();
    let root = temporary.path();
    let home = root.join("home");
    let runtime = root.join("runtime");
    let state_dir = root.join("state");
    let bin = root.join("bin");
    let fixture_state = root.join("fixture");
    let herdr_root = root.join("herdr-config");
    let herdr_socket = herdr_root.join("herdr/sessions/fixture-session/herdr.sock");
    let curriculum_socket = root.join("curriculum.sock");
    let source = root.join("source");
    let transcripts = home.join(".claude/projects/fixture");
    for directory in [
        &home,
        &bin,
        &fixture_state,
        herdr_socket.parent().unwrap(),
        &source,
        &transcripts,
    ] {
        fs::create_dir_all(directory).unwrap();
    }
    let place = place(&runtime, &state_dir);
    configure(&place, root, &herdr_root, &curriculum_socket);
    let _curriculum = serve_curriculum(curriculum_socket, fixture_state.clone());
    let _herdr_peer = serve_herdr(
        herdr_socket.clone(),
        fixture_state.clone(),
        transcripts.clone(),
    );

    let shell = String::from_utf8(
        Command::new("sh")
            .arg("-c")
            .arg("command -v sh")
            .output()
            .unwrap()
            .stdout,
    )
    .unwrap();
    let shell = shell.trim();
    for tool in ["awk", "cat", "cut", "mkdir", "rm", "sleep", "tr"] {
        let resolved = String::from_utf8(
            Command::new("sh")
                .arg("-c")
                .arg(format!("command -v {tool}"))
                .output()
                .unwrap()
                .stdout,
        )
        .unwrap();
        symlink(resolved.trim(), bin.join(tool)).unwrap();
    }
    let herdr = bin.join("herdr");
    install(
        &herdr,
        &format!(
            r#"#!{shell}
S='{state}'
printf '%s\n' "$*" >> "$S/calls"
case "$*" in
  'session list --json') printf '{{"sessions":[{{"name":"fixture-session","socket_path":"{socket}"}}]}}\n' ;;
  '--session fixture-session api snapshot')
    status=$(cat "$S/status" 2>/dev/null || printf active)
    old=; if [ -f "$S/old-pid" ]; then old=$(printf '{{"agent":"claude","name":"old","agent_status":"%s","agent_session":{{"value":"{old_session}"}},"workspace_id":"old-w","tab_id":"old-t","pane_id":"old-p","terminal_id":"old-term"}}' "$status"); fi
    new=; if [ -f "$S/pid" ]; then new=$(printf '{{"agent":"claude","name":"successor","agent_status":"idle","agent_session":{{"value":"%s"}},"workspace_id":"new-w","tab_id":"new-t","pane_id":"new-p","terminal_id":"new-term"}}' "$(cat "$S/session")"); fi
    sep=; [ -n "$old" ] && [ -n "$new" ] && sep=,
    pane=; workspace=; tab=; layout=
    if [ -f "$S/workspace" ] && [ ! -f "$S/pid" ]; then
      pane='{{"pane_id":"new-p","terminal_id":"new-term","workspace_id":"new-w","tab_id":"new-t","focused":true,"agent_status":"unknown","revision":1}}'
      workspace='{{"workspace_id":"new-w","number":1,"label":"fixture","focused":true,"pane_count":1,"tab_count":1,"active_tab_id":"new-t","agent_status":"unknown"}}'
      tab='{{"tab_id":"new-t","workspace_id":"new-w","number":1,"label":"fixture","focused":true,"pane_count":1,"agent_status":"unknown"}}'
      layout='{{"workspace_id":"new-w","tab_id":"new-t","zoomed":false,"area":{{"x":0,"y":0,"width":80,"height":24}},"focused_pane_id":"new-p","panes":[{{"pane_id":"new-p","focused":true,"rect":{{"x":0,"y":0,"width":80,"height":24}}}}],"splits":[]}}'
    fi
    printf '{{"result":{{"snapshot":{{"focused_workspace_id":"new-w","focused_tab_id":"new-t","focused_pane_id":"new-p","agents":[%s%s%s],"workspaces":[%s],"tabs":[%s],"panes":[%s],"layouts":[%s],"protocol":20,"version":"0.8.2"}}}}}}\n' "$old" "$sep" "$new" "$workspace" "$tab" "$pane" "$layout" ;;
  *'workspace create'*) printf '%s' 'new-w' > "$S/workspace"; printf '{{"result":{{"workspace":{{"workspace_id":"new-w"}},"root_pane":{{"pane_id":"new-p","terminal_id":"new-term"}}}}}}\n' ;;
  *'pane run'*) sh -c "$6" > "$S/marker" ;;
  *'pane wait-output'*) line=$(cat "$S/marker"); printf '{{"result":{{"pane_id":"new-p","matched_line":"%s"}}}}\n' "$line" ;;
  *'agent start'*)
    if [ -f "$S/refuse-start-once" ]; then rm -f "$S/refuse-start-once"; printf '{{"error":{{"code":"agent_start_failed","message":"fixture refuses first successor"}}}}\n'; exit 1; fi
    session='019b0000-0000-4000-8000-000000000002'; printf '%s' "$session" > "$S/session"
    sh -c 'exec sleep 120' --resume "$session" </dev/null >/dev/null 2>&1 & p=$!; printf '%s' "$p" > "$S/pid"
    birth=$(awk '{{print $22}}' "/proc/$p/stat"); mkdir -p '{claude_sessions}'; printf '{{"sessionId":"%s","pid":%s,"procStart":"%s"}}' "$session" "$p" "$birth" > '{claude_sessions}'/"$p.json"
    printf '{{"result":{{"agent":{{"name":"successor"}}}}}}\n' ;;
  *'agent prompt'*)
    mkdir -p '{transcripts}'; printf '{{"type":"user","sessionId":"{old_session}","message":{{"role":"user","content":"%s"}}}}\n' "$6" >> '{transcripts}/{old_session}.jsonl'
    printf '{{"result":{{"type":"agent_prompted","agent":{{"agent":"claude","name":"old","agent_status":"idle","agent_session":{{"value":"{old_session}"}},"workspace_id":"old-w","tab_id":"old-t","pane_id":"old-p","terminal_id":"old-term"}}}}}}\n' ;;
  *'agent wait'*) printf '{{"result":{{"status":"%s"}}}}\n' "$(cat "$S/status" 2>/dev/null || printf idle)" ;;
  *'agent get'*)
    status=$(cat "$S/status" 2>/dev/null || printf idle)
    if [ -f "$S/old-pid" ]; then printf '{{"result":{{"agent":{{"agent":"claude","name":"old","agent_status":"%s","agent_session":{{"value":"{old_session}"}},"workspace_id":"old-w","tab_id":"old-t","pane_id":"old-p","terminal_id":"old-term"}}}}}}\n' "$status"
    else printf '{{"result":{{"agent":{{"agent":"claude","name":"successor","agent_status":"%s","agent_session":{{"value":"%s"}},"workspace_id":"new-w","tab_id":"new-t","pane_id":"new-p","terminal_id":"new-term"}}}}}}\n' "$status" "$(cat "$S/session")"; fi ;;
  *'pane rename '*|*'pane report-metadata '*|*'workspace rename '*) printf '{{"result":{{}}}}\n' ;;
  *'pane get old-p'*) printf '{{"result":{{"pane":{{"pane_id":"old-p","terminal_id":"old-term","label":"","display_agent":""}}}}}}\n' ;;
  *'pane get new-p'*) printf '{{"result":{{"pane":{{"pane_id":"new-p","terminal_id":"new-term","label":"","display_agent":""}}}}}}\n' ;;
  *'workspace get '*) printf '{{"result":{{"workspace":{{"workspace_id":"new-w","label":""}}}}}}\n' ;;
  *'pane process-info --pane old-p'*) reply=$(printf '{{"result":{{"process_info":{{"pane_id":"old-p","foreground_processes":[{{"pid":%s}}]}}}}}}' "$FIXTURE_OLD_PID"); printf '%s' "$reply" > "$S/process-info-reply"; printf '%s\n' "$reply" ;;
  *'pane process-info --pane new-p'*) printf '{{"result":{{"process_info":{{"pane_id":"new-p","foreground_processes":[{{"pid":%s}}]}}}}}}\n' "$(cat "$S/pid")" ;;
  *'pane close old-p'*)
    kill "$FIXTURE_OLD_PID"
    n=0; while [ -r "/proc/$FIXTURE_OLD_PID/stat" ] && [ "$(awk '{{print $3}}' "/proc/$FIXTURE_OLD_PID/stat")" != Z ] && [ "$n" -lt 500 ]; do sleep .01; n=$((n + 1)); done
    rm -f "$S/old-pid"; printf '{{"result":{{}}}}\n' ;;
  *) printf 'unhandled: %s\n' "$*" >&2; exit 64 ;;
esac
"#,
            state = fixture_state.display(),
            socket = herdr_socket.display(),
            old_session = OLD_SESSION,
            claude_sessions = home.join(".claude/sessions").display(),
            transcripts = transcripts.display()
        ),
    );

    fs::create_dir_all(source.join("native-transcripts")).unwrap();
    let flow_id = source.join("native-transcripts/flow-id");
    install(
        &flow_id,
        &format!(
            r#"#!{shell}
mkdir -p "$3"
[ "$1" = claude ] && [ "$2" = --flows-root ] && [ "$4" = --parent-session ] || exit 2
identity=$(printf '%s' "$5" | tr -d -); alias=$(printf '%s' "$identity" | cut -c1-6)
printf 'version=1\nharness=claude\nidentity=%s\nalias=%s\nuuid-version=uuid-v4\n' "$identity" "$alias" > "$3/.$alias.flow-id"
printf '%s\n' "$alias"
"#
        ),
    );
    symlink(&flow_id, bin.join("flow-id")).unwrap();
    let claude = bin.join("claude");
    install(&claude, &format!("#!{shell}\nexec sleep 120\n"));

    fs::create_dir_all(source.join("flows")).unwrap();
    fs::write(
        source.join("flows/.0f0e1d.flow-id"),
        format!(
            "version=1\nharness=claude\nidentity={}\nalias={OLD_FLOW}\nuuid-version=uuid-v4\n",
            OLD_SESSION.replace('-', "")
        ),
    )
    .unwrap();
    let links = root.join("links");
    fs::create_dir_all(&links).unwrap();
    let seed_socket = root.join("seed.sock");
    let _seed = UnixListener::bind(&seed_socket).unwrap();
    symlink(&seed_socket, links.join(format!("{OLD_FLOW}.sock"))).unwrap();
    let mut old_native = Process {
        child: Some(
            Command::new("sleep")
                .arg("120")
                .current_dir(root)
                .spawn()
                .unwrap(),
        ),
        _held: None,
    };
    let old_identity = ProcessIdentity::of(old_native.child().id()).unwrap();
    let claude_sessions = home.join(".claude/sessions");
    fs::create_dir_all(&claude_sessions).unwrap();
    fs::write(
        claude_sessions.join(format!("{}.json", old_native.child().id())),
        serde_json::json!({
            "sessionId": OLD_SESSION,
            "pid": old_native.child().id(),
            "procStart": old_identity.process_start_token.0,
        })
        .to_string(),
    )
    .unwrap();
    fs::write(
        fixture_state.join("old-pid"),
        old_native.child().id().to_string(),
    )
    .unwrap();
    fs::write(fixture_state.join("status"), "idle").unwrap();
    let old_pid_text = old_native.child().id().to_string();
    let old_pid = Path::new(&old_pid_text);
    let path = std::env::join_paths([bin.as_path()]).unwrap();
    let path = Path::new(&path);
    let mut daemon = start(
        &home,
        &place,
        &[("PATH", path), ("FIXTURE_OLD_PID", old_pid)],
    );

    let at = address();
    let configure_change = |change: ConfigurationChange| {
        let answer = meta(&place, &MetaInput::Configure(change.clone()));
        assert_eq!(answer, MetaOutput::Configured(change));
    };
    configure_change(ConfigurationChange::Models(vec![ConfigureModel {
        model: signal_flow::Model::Opus,
        native: meta_signal_flow::Native("claude-opus-5-5".into()),
    }]));
    let socket_links = meta_signal_flow::SocketLinkChange::Directory(Some(
        meta_signal_flow::SocketLinkDirectory(links.to_string_lossy().into_owned()),
    ));
    assert_eq!(
        meta(
            &place,
            &MetaInput::ConfigureSocketLink(socket_links.clone())
        ),
        MetaOutput::SocketLinkConfigured(socket_links)
    );
    configure_change(ConfigurationChange::Metaflows(vec![ConfigureMetaflow {
        address: at.clone(),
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
        purpose: meta_signal_flow::Purpose("isolated exact owner recovery".into()),
        records: meta_signal_flow::Records(vec![]),
        effort: meta_signal_flow::Effort::Default,
    }]));
    let registered = meta(
        &place,
        &MetaInput::Register(meta_signal_flow::Register_Data {
            address: at.clone(),
            session: meta_signal_flow::Session(OLD_SESSION.into()),
        }),
    );
    assert_eq!(
        registered,
        MetaOutput::Registered(FlowId(OLD_FLOW.into())),
        "Herdr calls before registration refusal: {}; process reply: {}",
        fs::read_to_string(fixture_state.join("calls")).unwrap_or_default(),
        fs::read_to_string(fixture_state.join("process-info-reply")).unwrap_or_default()
    );
    let bound = meta(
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
            address: at.clone(),
            flow_binding: FlowBinding {
                flow_id: FlowId(OLD_FLOW.into()),
                aspect: at.aspect.clone(),
                model_name: signal_flow::ModelName("claude-opus-5-5".into()),
                harness_kind: signal_flow::HarnessKind::Claude,
                native_session_id: NativeSessionId(OLD_SESSION.into()),
                herdr_workspace_id: signal_flow::HerdrWorkspaceId("old-w".into()),
                herdr_pane_id: signal_flow::HerdrPaneId("old-p".into()),
                herdr_tab_id: HerdrTabId("old-t".into()),
                herdr_terminal_id: signal_flow::HerdrTerminalId("old-term".into()),
                herdr_agent_name: signal_flow::HerdrAgentName("old".into()),
                process_identity: old_identity.clone(),
                working_directory: WorkingDirectory(root.to_string_lossy().into_owned()),
            },
        }),
    );
    assert!(
        matches!(bound, MetaOutput::BoundExisting(ref result)
        if matches!(result.flow_binding_result, FlowBindingResult::Bound(_))),
        "{bound:?}"
    );
    fs::write(fixture_state.join("status"), "idle").unwrap();

    const HANDOVER_TITLE: &str = "Exact owner recovery handover";
    const HANDOVER_BODY: &str = "Keep this handover through the exact-owner fence.";
    let kept = ordinary(
        &place,
        &Input::Keep(signal_flow::Keep_Data {
            address: at.clone(),
            section: signal_flow::Section {
                title: signal_flow::Title(HANDOVER_TITLE.into()),
                description: signal_flow::Description("fixture handover".into()),
                body: signal_flow::Body(HANDOVER_BODY.into()),
            },
        }),
    );
    assert!(matches!(kept, Output::Kept(_)), "{kept:?}");

    let admitted = |input| match ordinary(&place, &input) {
        Output::SendAccepted(accepted) => accepted,
        other => panic!("fixture work was not admitted: {other:?}"),
    };
    let question = admitted(Input::Interrupt(signal_flow::TargetedRequest {
        target: flow_ethos::Target::Addressed(at.clone()),
        sendable_request: signal_flow::SendableRequest::Question(
            "Which exact owner did recovery release?".into(),
        ),
    }));
    let open_task = admitted(Input::Interrupt(signal_flow::TargetedRequest {
        target: flow_ethos::Target::Addressed(at.clone()),
        sendable_request: signal_flow::SendableRequest::Task(flow_ethos::AnswerableTask {
            minutes: flow_ethos::Minutes(30),
            string: "Keep this delivered-open task through recovery.".into(),
        }),
    }));
    fs::write(fixture_state.join("status"), "active").unwrap();
    let queued = admitted(Input::Send(signal_flow::TargetedRequest {
        target: flow_ethos::Target::Addressed(at.clone()),
        sendable_request: signal_flow::SendableRequest::Notice(
            "Drain this same queued entry after recovery.".into(),
        ),
    }));
    let question_id = question.request_id;
    let open_task_id = open_task.request_id;
    let queued_id = queued.request_id;

    assert!(matches!(
        ordinary(&place, &Input::Refresh(at.clone())),
        Output::RefreshQueued(_)
    ));
    assert!(daemon.terminate().success());

    let recovery = root.join("exact-owner.datom");
    fs::write(
        &recovery,
        format!("{{ {} {} {} }}\n", datom(&at), OLD_FLOW, OLD_SESSION),
    )
    .unwrap();
    daemon = start(
        &home,
        &place,
        &[
            ("PATH", path),
            ("FIXTURE_OLD_PID", old_pid),
            ("FLOW_EXACT_OWNER_RECOVERY_FILE", &recovery),
        ],
    );
    let before_current = ordinary(&place, &Input::Current(at.clone()));
    let before_recipient = ordinary(
        &place,
        &Input::ResolveRecipient(signal_flow::RecipientResolutionRequest(FlowId(
            OLD_FLOW.into(),
        ))),
    );
    let before_queues = ordinary(&place, &Input::Queues);
    let before_deliveries = meta(&place, &MetaInput::ReadQueueDeliveries(at.clone()));
    let old_process_before = old_native.child().try_wait().unwrap();
    let taken = ordinary(&place, &Input::TakeDown(at.clone()));
    if !matches!(taken, Output::TakenDown(_)) {
        let after_current = ordinary(&place, &Input::Current(at.clone()));
        panic!(
            "TakeDown: {taken:?}; Current before/after: {before_current:?} / {after_current:?}; recipient: {before_recipient:?}; queues: {before_queues:?}; deliveries: {before_deliveries:?}; old process: {old_process_before:?}; Herdr: {}",
            fs::read_to_string(fixture_state.join("calls")).unwrap_or_default()
        );
    }
    let _terminated_by_take_down = old_native.exit();
    assert!(!Path::new(&format!("/proc/{}", old_identity.process_id.0)).exists());

    let after = format!("{:?}", ordinary(&place, &Input::Queues));
    for request in [&question_id, &open_task_id, &queued_id] {
        assert!(
            after.contains(&request.0),
            "kept original ID {}: {after}",
            request.0
        );
    }
    assert!(matches!(
        ordinary(&place, &Input::Current(at.clone())),
        Output::Current(signal_flow::Current_Data::Down)
    ));
    let handover = ordinary(&place, &Input::Read(at.clone()));
    assert!(
        matches!(&handover, Output::Handover(sections)
            if sections.iter().any(|section|
                section.title.0 == HANDOVER_TITLE && section.body.0 == HANDOVER_BODY)),
        "{handover:?}"
    );
    let sends = format!("{:?}", ordinary(&place, &Input::ObserveSends(None)));
    assert!(
        sends.contains(&queued_id.0) && sends.contains(&queued.delivery_id.0.to_string()),
        "queued delivery retained: {sends}"
    );
    let calls = fs::read_to_string(fixture_state.join("calls")).unwrap();
    assert_eq!(
        calls
            .lines()
            .filter(|line| line.contains("pane close old-p"))
            .count(),
        1,
        "{calls}"
    );

    // A typed composition refusal happens before any native successor
    // effect. The Down fence, its work and handover remain restartable.
    fs::write(fixture_state.join("refuse-curriculum"), "").unwrap();
    let refused = ordinary(&place, &Input::Start(at.clone()));
    assert!(
        matches!(
            refused,
            Output::StartRejected(signal_flow::StartRejection::ContextRefused(
                signal_flow::ContextRefusal::ComposerRejected(_)
            ))
        ),
        "{refused:?}"
    );
    assert!(matches!(
        ordinary(&place, &Input::Current(at.clone())),
        Output::Current(signal_flow::Current_Data::Down)
    ));
    assert!(daemon.terminate().success());
    daemon = start(
        &home,
        &place,
        &[
            ("PATH", path),
            ("FIXTURE_OLD_PID", old_pid),
            ("FLOW_EXACT_OWNER_RECOVERY_FILE", &recovery),
        ],
    );
    let reopened = format!("{:?}", ordinary(&place, &Input::Queues));
    for request in [&question_id, &open_task_id, &queued_id] {
        assert!(
            reopened.contains(&request.0),
            "reopened original ID {}: {reopened}",
            request.0
        );
    }
    let reopened_handover = ordinary(&place, &Input::Read(at.clone()));
    assert!(
        matches!(&reopened_handover, Output::Handover(sections)
            if sections.iter().any(|section|
                section.title.0 == HANDOVER_TITLE && section.body.0 == HANDOVER_BODY)),
        "{reopened_handover:?}"
    );
    let calls = fs::read_to_string(fixture_state.join("calls")).unwrap();
    assert_eq!(
        calls
            .lines()
            .filter(|line| line.contains("workspace create"))
            .count(),
        0,
        "{calls}"
    );
    assert_eq!(
        calls
            .lines()
            .filter(|line| line.contains("agent start"))
            .count(),
        0,
        "{calls}"
    );
    assert!(!fixture_state.join("successor-prompt").exists());
    assert_eq!(
        calls
            .lines()
            .filter(|line| line.contains("pane close old-p"))
            .count(),
        1,
        "{calls}"
    );
    assert!(daemon.terminate().success());
}
