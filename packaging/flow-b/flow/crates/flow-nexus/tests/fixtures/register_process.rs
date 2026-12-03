use super::*;

// Provider-free process witness: old hook and MCP artifacts do not get rebuilt
// against the Register wire. The optional joined tools exercise the receiving
// daemon's current direct and tagged SendSeveral contracts on the same seat.
#[test]
#[ignore = "requires the independently built 0.68.0 hook and 0.2.4 MCP binaries"]
fn register_retargets_the_unchanged_ordinary_cohort() {
    use meta_signal_flow::{
        ConfigurationChange, ConfigureModel, Input, Output, Register_Data, Session,
        SocketLinkChange, SocketLinkDirectory,
    };
    use serde_json::{Value, json};
    use std::fs;
    use std::io::{BufRead, BufReader, Write};
    use std::os::unix::{
        fs::{PermissionsExt, symlink},
        net::UnixListener,
    };
    use std::path::PathBuf;

    let root = tempfile::tempdir().unwrap();
    let root = root.path();
    let path = |part: &str| root.join(part);
    let abs = |part: &str| path(part).to_string_lossy().into_owned();
    let old_tools = PathBuf::from(std::env::var_os("ETJX_UNCHANGED_TOOLS").unwrap());
    let flows = path("source/flows");
    let links = path("links");
    let tools = path("bin");
    for dir in [&flows, &links, &tools] {
        fs::create_dir_all(dir).unwrap();
    }
    let session = "019ad2f1-7c3e-7000-8a1b-c2d3e4f5a6b7";
    let alias = "831cdf1";
    let flow_id = signal_flow::FlowId(alias.into());
    let address = signal_flow::Address {
        aspect: signal_flow::Aspect::Mind,
        topic: flow_ethos::Topic("registerWitness".into()),
        model: signal_flow::Model::Sol,
    };
    let exact_marker =
        "version=1\nharness=codex\nidentity=019ad2f17c3e70008a1bc2d3e4f5a6b7\nalias=831cdf1\n";
    let marker = flows.join(format!(".{alias}.flow-id"));
    fs::write(&marker, exact_marker).unwrap();
    let view = path("binding");
    let exact_view = json!([[session, alias]]).to_string();
    fs::write(&view, &exact_view).unwrap();
    let link = links.join(format!("{alias}.sock"));
    let source = path("seed.sock");
    let _seed = UnixListener::bind(&source).unwrap();
    symlink(&source, &link).unwrap();

    // An idle real fixture process; no provider or harness is invoked.
    let script = path("seat");
    fs::write(&script, "#!/bin/sh\nread -r until_test_closes\n").unwrap();
    let terminal = Command::new("/bin/sh")
        .arg(&script)
        .args([
            "--remote",
            &format!("unix://{}", abs("stable/control.sock")),
            "resume",
            session,
        ])
        .env_clear()
        .current_dir(root)
        .stdin(Stdio::piped())
        .spawn()
        .unwrap();
    let mut seat = StartedNexus {
        child: Some(terminal),
        _notify: tempfile::tempdir().unwrap(),
    };
    let worker = seat.child().id();
    let properties = || {
        let stat = fs::read_to_string(format!("/proc/{worker}/stat")).unwrap();
        stat.rsplit_once(") ")
            .unwrap()
            .1
            .split_whitespace()
            .nth(19)
            .unwrap()
            .to_owned()
    };
    let birth = properties();

    let herdr_socket = abs("herdr-config/herdr/sessions/fixture-session/herdr.sock");
    let expected_pane = "w1:p1";
    let listing = json!({"sessions": [{"name":"fixture-session","socket_path":herdr_socket}]});
    let roster = json!({"result":{"snapshot":{"agents":[{
        "agent": "codex", "name": "fixture-seat", "agent_status": "idle",
        "agent_session": {"value": session}, "workspace_id": "w1", "tab_id": "tab1",
        "pane_id": expected_pane, "terminal_id": "term1"
    }],"panes":[{"pane_id":expected_pane,"terminal_id":"term1"}]}}});
    let pane =
        json!({"result":{"pane":{"label":format!("{{ Mind registerWitness Sol {alias} }}")}}});
    let processes = json!({"result":{"process_info":{"pane_id":expected_pane,"foreground_processes":[{"pid":worker}]}}});
    let log = path("herdr.log");
    let herdr = tools.join("herdr");
    let shell = std::env::var("ETJX_FIXTURE_SHELL").unwrap();
    fs::write(&herdr, format!(
        "#!{shell}\nprintf '%s\\n' \"$*\" >> '{}'\ncase \"$*\" in\n        'session list --json') printf '%s\\n' '{}' ;;\n        '--session fixture-session api snapshot') printf '%s\\n' '{}' ;;\n        '--session fixture-session pane get {expected_pane}') printf '%s\\n' '{}' ;;\n        '--session fixture-session pane process-info --pane {expected_pane}') printf '%s\\n' '{}' ;;\n        *) exit 64 ;;\nesac\n",
        log.display(), listing, roster, pane, processes,
    )).unwrap();
    fs::set_permissions(&herdr, fs::Permissions::from_mode(0o755)).unwrap();

    let mut a = declared(&path("a"), &path("sa"));
    let mut b = declared(&path("b"), &path("sb"));
    a.place_name.0 = "a".into();
    b.place_name.0 = "b".into();
    let setup = |place: &Place| {
        let daemon = start_ready(root, place, &[("PATH", tools.to_str().unwrap())]);
        let Output::ModelEffortInspected(range) =
            meta_call(place, &Input::InspectModelEffort(signal_flow::Model::Sol))
        else {
            panic!("model range was not available");
        };
        let configure = |change: ConfigurationChange| {
            assert_eq!(
                meta_call(place, &Input::Configure(change.clone())),
                Output::Configured(change)
            );
        };
        let mut settings = configuration(root);
        settings.first_codex_endpoint.model_name_vector =
            vec![flow_ethos::ModelName(range.native.0.clone())];
        configure(ConfigurationChange::Nexus(settings));
        configure(ConfigurationChange::Models(vec![ConfigureModel {
            model: range.model,
            native: range.native,
        }]));
        let change = SocketLinkChange::Directory(Some(SocketLinkDirectory(abs("links"))));
        assert_eq!(
            meta_call(place, &Input::ConfigureSocketLink(change.clone())),
            Output::SocketLinkConfigured(change)
        );
        daemon
    };
    let mut old = setup(&a);
    let mut new = setup(&b);
    let register = |place: &Place, address| {
        meta_call(
            place,
            &Input::Register(Register_Data {
                address,
                session: Session(session.into()),
            }),
        )
    };
    let mut different = address.clone();
    different.topic.0 = "absentPane".into();
    let refused = register(&b, different);
    assert!(
        matches!(&refused, Output::Refused(meta_signal_flow::Refused_Data::StoreRefused(failure))
        if failure.0.contains("no Herdr pane corroborates the address and alias")),
        "{refused:?}"
    );
    assert_eq!(fs::read_link(&link).unwrap(), source);
    let events = |place: &Place| meta_call(place, &Input::ReadEvents(flow_id.clone()));
    let absent =
        || Output::ReadEventsRejected(meta_signal_flow::ReadEventsRejected_Data::UnknownFlow);
    assert_eq!(events(&b), absent());
    assert_eq!(
        register(&a, address.clone()),
        Output::Registered(flow_id.clone())
    );
    assert_eq!(fs::read_link(&link).unwrap(), a.ordinary_socket());
    let hook = |transcript: &str| {
        let mut hook = Command::new(old_tools.join("flow-hook"))
            .arg(format!("{{ {} }}", link.display()))
            .env_clear()
            .env("FLOW_ID", alias)
            .stdin(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        writeln!(hook.stdin.take().unwrap(), "{}", json!({
            "hook_event_name":"Stop","session_id":session,"transcript_path":transcript,"background_tasks":[]
        })).unwrap();
        let output = hook.wait_with_output().unwrap();
        assert!(
            output.status.success()
                && String::from_utf8_lossy(&output.stderr).ends_with("\t0\tReported\n"),
            "{output:?}"
        );
    };
    let start_mcp = |binary: PathBuf| {
        let child = Command::new(binary)
            .arg("--socket-links")
            .arg(&links)
            .env_clear()
            .env("FLOW_MCP_CODEX_BINDINGS", &view)
            .env("FLOW_ID", "not-the-calling-flow")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        StartedNexus {
            child: Some(child),
            _notify: tempfile::tempdir().unwrap(),
        }
    };
    let mut mcp = start_mcp(old_tools.join("flow-mcp"));
    let mut input = mcp.child().stdin.take().unwrap();
    let mut output = BufReader::new(mcp.child().stdout.take().unwrap());
    let mut rpc = |query: Value| -> Value {
        writeln!(input, "{query}").unwrap();
        let mut line = String::new();
        output.read_line(&mut line).unwrap();
        let reply: Value = serde_json::from_str(&line).unwrap();
        assert_eq!(reply["id"], query["id"], "{reply}");
        reply
    };
    let init = rpc(json!({"jsonrpc":"2.0","id":"init","method":"initialize","params":{}}));
    assert_eq!(init["result"]["serverInfo"]["name"], "flow-mcp");
    let mut current = |id: &str| {
        let reply = rpc(json!({"jsonrpc":"2.0","id":id,"method":"tools/call",
            "params":{"name":"flow","arguments":{"request":"Current.{ Mind registerWitness Sol }"},
            "_meta":{"threadId":session}}}));
        assert_eq!(
            reply["result"]["content"][0]["text"],
            format!("Current.Awake.{alias}"),
            "{reply}"
        );
    };
    let event_count = |reply: Output| match reply {
        Output::EventsRead(events) => events.harness_event_metadata_vector.len(),
        other => panic!("expected events, got {other:?}"),
    };
    current("before");
    let old_start = event_count(events(&a));
    hook("/fixture/before.jsonl");
    let old_after_hook = event_count(events(&a));
    assert_eq!(old_after_hook, old_start + 1);
    assert_eq!(events(&b), absent());

    assert_eq!(
        register(&b, address.clone()),
        Output::Registered(flow_id.clone())
    );
    assert_eq!(fs::read_link(&link).unwrap(), b.ordinary_socket());
    assert_eq!(
        register(&b, address.clone()),
        Output::Registered(flow_id.clone())
    );
    assert_eq!(
        event_count(events(&a)),
        old_after_hook,
        "Register itself did not erase the old row"
    );
    let new_start = event_count(events(&b));
    hook("/fixture/after.jsonl");
    assert_eq!(
        event_count(events(&a)),
        old_after_hook,
        "unchanged hook did not report to A again"
    );
    assert_eq!(
        event_count(events(&b)),
        new_start + 1,
        "B recorded the unchanged hook's report"
    );

    let mut peer = UnixStream::connect(a.ordinary_socket()).unwrap();
    peer.set_read_timeout(Some(Duration::from_secs(10)))
        .unwrap();
    use signal_flow::Contracted;
    peer.write_frame(
        &rkyv::to_bytes::<rkyv::rancor::Error>(&signal_flow::Input::greeting()).unwrap(),
    )
    .unwrap();
    assert_eq!(
        rkyv::from_bytes::<signal_flow::HandshakeReceipt, rkyv::rancor::Error>(
            &peer.read_frame().unwrap()
        )
        .unwrap(),
        signal_flow::HandshakeReceipt::Greeted(signal_flow::Input::contract_digest())
    );
    peer.write_query(&signal_flow::Input::Current(address.clone()))
        .unwrap();
    assert_eq!(
        peer.read_response().unwrap(),
        signal_flow::Output::Current(signal_flow::Current_Data::Down)
    );
    current("after-old-withdraws");

    if let Some(joined_tools) = std::env::var_os("ETJX_JOINED_TOOLS") {
        use datom_codec::{Actualizing, Budget, Potential};
        use protos::ReaderBudget;
        use signal_flow::{
            Output as Ordinary, Reached, VisibleDeliveryState, VisibleRefusal, VisibleSender,
        };

        let joined_tools = PathBuf::from(joined_tools);
        assert_eq!(
            meta_call(&b, &Input::HoldPermaflow(address.clone())),
            Output::PermaflowHeld(address.clone()),
        );
        // B's place file was written by setup. This CLI has just the explicit
        // scratch configured place; an inherited socket cannot select A.
        let config = root.join(".config");
        fs::write(config.join("nexus/flow-nexus.datom"), "{ b }\n").unwrap();
        let batch = |cohort: &str| {
            format!(
                "SendSeveral.[ ToOne.{{ {{ Mind registerWitness Sol }} Soft.Notice.«{cohort} one» }} \
                 ToSeveral.{{ [ {{ Mind absent Sol }} {{ Mind BadTopic Sol }} {{ Mind registerWitness Sol }} ] Soft.Notice.«{cohort} several» }} ]"
            )
        };
        let read_reached = |text: &str| {
            let mut budget = Budget {
                remaining: 65536,
                reader: ReaderBudget::try_from(65536).unwrap(),
                depth: 0,
                maximum_depth: 1024,
            };
            let reply = Potential::<Ordinary>::from(text.to_owned())
                .actualize(&mut budget)
                .unwrap();
            let Ordinary::SentSeveral(reached) = &reply else {
                panic!("expected the tool's batch answer: {reply:?}");
            };
            let [
                Reached::Sent(first),
                Reached::Down(down),
                Reached::Refused(VisibleRefusal::TopicRefused(invalid)),
                Reached::Sent(last),
            ] = reached.as_slice()
            else {
                panic!("batch did not preserve ordered admission outcomes: {reply:?}");
            };
            let mut absent = address.clone();
            absent.topic.0 = "absent".into();
            assert_eq!(down, &absent);
            assert_eq!(invalid.0, "BadTopic");
            assert_ne!(first, last);
            [first.clone(), last.clone()]
        };
        let cli = Command::new(joined_tools.join("flow"))
            .env_clear()
            .env("XDG_CONFIG_HOME", &config)
            .arg(batch("direct"))
            .output()
            .unwrap();
        assert!(cli.status.success(), "{cli:?}");
        let cli_ids = read_reached(std::str::from_utf8(&cli.stdout).unwrap().trim());

        // The new stdio server follows the same link and exact binding view.
        // The deliberately wrong inherited FLOW_ID must not be consulted.
        let mut joined_mcp = start_mcp(joined_tools.join("flow-mcp"));
        let mut joined_input = joined_mcp.child().stdin.take().unwrap();
        let mut joined_output = BufReader::new(joined_mcp.child().stdout.take().unwrap());
        let mut joined_rpc = |query: Value| -> Value {
            writeln!(joined_input, "{query}").unwrap();
            let mut line = String::new();
            joined_output.read_line(&mut line).unwrap();
            let reply: Value = serde_json::from_str(&line).unwrap();
            assert_eq!(reply["id"], query["id"], "{reply}");
            reply
        };
        let initialized = joined_rpc(
            json!({"jsonrpc":"2.0","id":"joined-init","method":"initialize","params":{}}),
        );
        assert_eq!(initialized["result"]["serverInfo"]["name"], "flow-mcp");
        let answer = joined_rpc(
            json!({"jsonrpc":"2.0","id":"joined-batch","method":"tools/call",
            "params":{"name":"flow","arguments":{"request":batch("tagged")},
            "_meta":{"threadId":session}}}),
        );
        assert_ne!(
            answer["result"]["isError"].as_bool(),
            Some(true),
            "{answer}"
        );
        let mcp_ids = read_reached(answer["result"]["content"][0]["text"].as_str().unwrap());

        let mut sends = codex_witness_ordinary(&b, signal_flow::Input::SnapshotSends(None));
        let Ordinary::SendsSnapshotted(snapshot) = sends.read_response().unwrap() else {
            panic!("expected B's typed delivery snapshot");
        };
        let rows = snapshot.visible_delivery_snapshot_vector;
        assert_eq!(rows.len(), 4, "{rows:?}");
        let expected = cli_ids
            .into_iter()
            .map(|id| (id, VisibleSender::Unbound))
            .chain(
                mcp_ids
                    .into_iter()
                    .map(|id| (id, VisibleSender::Sender(address.clone()))),
            );
        for (row, (id, sender)) in rows.iter().zip(expected) {
            assert_eq!(row.request_id, id);
            assert_eq!(row.address, address);
            assert_eq!(row.visible_sender, sender);
            assert_eq!(row.visible_delivery_state, VisibleDeliveryState::Queued);
        }
        assert!(
            rows.windows(2)
                .all(|pair| pair[0].delivery_cursor.0 < pair[1].delivery_cursor.0),
            "B did not retain the four admissions in order: {rows:?}"
        );
        assert!(joined_mcp.child().try_wait().unwrap().is_none());
        current("after-joined-batches");
    }

    assert!(mcp.child().try_wait().unwrap().is_none());
    assert!(seat.child().try_wait().unwrap().is_none());
    assert!(old.child().try_wait().unwrap().is_none());
    assert!(new.child().try_wait().unwrap().is_none());
    assert_eq!(properties(), birth);
    assert_eq!(fs::read_to_string(marker).unwrap(), exact_marker);
    assert_eq!(fs::read_to_string(view).unwrap(), exact_view);
    assert_eq!(fs::read_link(link).unwrap(), b.ordinary_socket());
    for call in fs::read_to_string(log).unwrap().lines() {
        assert!(
            matches!(
                call,
                "session list --json"
                    | "--session fixture-session api snapshot"
                    | "--session fixture-session pane get w1:p1"
                    | "--session fixture-session pane process-info --pane w1:p1"
            ),
            "unexpected Herdr operation: {call}"
        );
    }
}

// A real ordinary stream, powered only by the receiving daemon's observation
// records. These queries neither read the native peer nor move the registered seat.
fn codex_witness_ordinary(place: &Place, query: signal_flow::Input) -> UnixStream {
    use signal_flow::Contracted;

    let mut peer = UnixStream::connect(place.ordinary_socket()).unwrap();
    peer.set_read_timeout(Some(Duration::from_secs(25)))
        .unwrap();
    peer.write_frame(
        &rkyv::to_bytes::<rkyv::rancor::Error>(&signal_flow::Input::greeting()).unwrap(),
    )
    .unwrap();
    assert_eq!(
        rkyv::from_bytes::<signal_flow::HandshakeReceipt, rkyv::rancor::Error>(
            &peer.read_frame().unwrap()
        )
        .unwrap(),
        signal_flow::HandshakeReceipt::Greeted(signal_flow::Input::contract_digest())
    );
    peer.write_query(&query).unwrap();
    peer
}

fn codex_witness_prior_ordinary(
    place: &Place,
    query: signal_flow_076::Input,
) -> signal_flow_076::Output {
    use signal_flow_076::Contracted;

    let mut peer = UnixStream::connect(place.ordinary_socket()).unwrap();
    peer.set_read_timeout(Some(Duration::from_secs(25)))
        .unwrap();
    peer.write_frame(
        &rkyv::to_bytes::<rkyv::rancor::Error>(&signal_flow_076::Input::greeting()).unwrap(),
    )
    .unwrap();
    assert_eq!(
        rkyv::from_bytes::<signal_flow_076::HandshakeReceipt, rkyv::rancor::Error>(
            &peer.read_frame().unwrap()
        )
        .unwrap(),
        signal_flow_076::HandshakeReceipt::Greeted(signal_flow_076::Input::contract_digest())
    );
    peer.write_frame(&rkyv::to_bytes::<rkyv::rancor::Error>(&query).unwrap())
        .unwrap();
    rkyv::from_bytes::<signal_flow_076::Output, rkyv::rancor::Error>(&peer.read_frame().unwrap())
        .unwrap()
}

#[test]
#[ignore = "requires absolute ETJX_FIXTURE_SHELL and ETJX_FIXTURE_PYTHON paths"]
fn registered_codex_thread_is_passive_but_fresh_adoption_can_resume() {
    use flow_nexus::binding::ReadsProcessIdentity;
    use meta_signal_flow::{
        ConfigurationChange, ConfigureModel, FlowBinding, FlowBindingResult, FlowContainer,
        HerdrServerSocketPath, HerdrTabId, Input, MetaBindExisting, MetaFlowOwnerId, Output,
        ProcessIdentity, Register_Data, Session, SocketLinkChange, SocketLinkDirectory,
        WorkingDirectory,
    };
    use serde_json::{Value, json};
    use signal_flow::{AgentObservation, AgentState, FlowId, ObserveSelection};
    use std::fs;
    use std::io::{BufRead, BufReader, Write};
    use std::os::unix::{
        fs::{PermissionsExt, symlink},
        net::UnixListener,
    };
    use std::path::PathBuf;

    let scratch = tempfile::tempdir().unwrap();
    let root = scratch.path();
    let path = |part: &str| root.join(part);
    let abs = |part: &str| path(part).to_string_lossy().into_owned();
    let session = "019ad2f1-7c3e-7000-8a1b-c2d3e4f5a6b7";
    let alias = "831cdf1";
    let flow = FlowId(alias.into());
    let address = signal_flow::Address {
        aspect: signal_flow::Aspect::Mind,
        topic: flow_ethos::Topic("passiveRegisterWitness".into()),
        model: signal_flow::Model::Sol,
    };
    let pane_id = "w1:p1";
    let socket = path("stable/control.sock");
    let herdr_socket = path("herdr-config/herdr/sessions/fixture-session/herdr.sock");
    for directory in [
        path("source/flows"),
        path("links"),
        path("bin"),
        socket.parent().unwrap().to_owned(),
        herdr_socket.parent().unwrap().to_owned(),
    ] {
        fs::create_dir_all(directory).unwrap();
    }
    let marker = path("source/flows/.831cdf1.flow-id");
    let marker_text =
        "version=1\nharness=codex\nidentity=019ad2f17c3e70008a1bc2d3e4f5a6b7\nalias=831cdf1\n";
    fs::write(&marker, marker_text).unwrap();
    let link = path("links/831cdf1.sock");
    let seed = path("seed.sock");
    let _seed = UnixListener::bind(&seed).unwrap();
    symlink(&seed, &link).unwrap();

    let shell = PathBuf::from(std::env::var_os("ETJX_FIXTURE_SHELL").unwrap());
    let python = PathBuf::from(std::env::var_os("ETJX_FIXTURE_PYTHON").unwrap());
    assert!(shell.is_absolute() && python.is_absolute());
    let script = path("seat");
    fs::write(&script, "read -r until_test_closes\n").unwrap();
    let seat = Command::new(&shell)
        .arg(&script)
        .args([
            "--remote",
            &format!("unix://{}", socket.display()),
            "resume",
            session,
        ])
        .env_clear()
        .current_dir(root)
        .stdin(Stdio::piped())
        .spawn()
        .unwrap();
    let mut seat = StartedNexus {
        child: Some(seat),
        _notify: tempfile::tempdir().unwrap(),
    };
    let birth = ProcessIdentity::of(seat.child().id()).unwrap();

    let listing = json!({"sessions": [{"name":"fixture-session","socket_path":herdr_socket}]});
    let roster = json!({"result":{"snapshot":{"agents":[{
        "agent":"codex", "name":"fixture-seat", "agent_status":"idle",
        "agent_session":{"value":session}, "workspace_id":"w1", "tab_id":"tab1",
        "pane_id":pane_id, "terminal_id":"term1"
    }],"panes":[{"pane_id":pane_id,"terminal_id":"term1"}]}}});
    let pane = json!({"result":{"pane":{
        "label":format!("{{ Mind passiveRegisterWitness Sol {alias} }}")
    }}});
    let processes = json!({"result":{"process_info":{
        "pane_id":pane_id,"foreground_processes":[{"pid":seat.child().id()}]
    }}});
    let herdr_log = path("herdr.log");
    let herdr = path("bin/herdr");
    fs::write(&herdr, format!(
        "#!{}\nprintf '%s\\n' \"$*\" >> '{}'\ncase \"$*\" in\n        'session list --json') printf '%s\\n' '{}' ;;\n        '--session fixture-session api snapshot') printf '%s\\n' '{}' ;;\n        '--session fixture-session pane get {pane_id}') printf '%s\\n' '{}' ;;\n        '--session fixture-session pane process-info --pane {pane_id}') printf '%s\\n' '{}' ;;\n        *) exit 64 ;;\nesac\n",
        shell.display(), herdr_log.display(), listing, roster, pane, processes,
    )).unwrap();
    fs::set_permissions(&herdr, fs::Permissions::from_mode(0o755)).unwrap();

    let proxy = path("bin/codex");
    let trace = path("native.jsonl");
    fs::write(
        &proxy,
        format!(
            "#!{}\n{}",
            python.display(),
            include_str!("register_codex_peer.py"),
        ),
    )
    .unwrap();
    fs::set_permissions(&proxy, fs::Permissions::from_mode(0o755)).unwrap();
    let fake = Command::new(&python)
        .arg(&proxy)
        .arg("serve")
        .arg(&socket)
        .arg(&herdr_socket)
        .arg(&trace)
        .arg(session)
        .env_clear()
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut fake = StartedNexus {
        child: Some(fake),
        _notify: tempfile::tempdir().unwrap(),
    };
    let mut fake_input = fake.child().stdin.take().unwrap();
    let mut fake_output = BufReader::new(fake.child().stdout.take().unwrap());
    let mut acknowledgement = String::new();
    fake_output.read_line(&mut acknowledgement).unwrap();
    assert_eq!(acknowledgement, "ready\n");
    let mut control = |command: &str, expected: &str| {
        writeln!(fake_input, "{command}").unwrap();
        let mut response = String::new();
        fake_output.read_line(&mut response).unwrap();
        assert_eq!(response.trim_end(), expected, "fake peer: {command}");
    };

    let declaration = |name: &str| {
        let mut declared = declared(&path(name), &path(&format!("s{name}")));
        declared.place_name.0 = name.into();
        declared
    };
    let a = declaration("a");
    let b = declaration("b");
    let c = declaration("c");
    let tools = abs("bin");
    let environment = [("PATH", tools.as_str())];
    let configure_place = |place: &Place| {
        let Output::ModelEffortInspected(range) =
            meta_call(place, &Input::InspectModelEffort(signal_flow::Model::Sol))
        else {
            panic!("model range was not available");
        };
        let configure = |change: ConfigurationChange| {
            assert_eq!(
                meta_call(place, &Input::Configure(change.clone())),
                Output::Configured(change)
            );
        };
        let mut settings = configuration(root);
        settings.first_codex_endpoint.client_path = flow_ethos::ClientPath(abs("bin/codex"));
        settings.first_codex_endpoint.model_name_vector =
            vec![flow_ethos::ModelName(range.native.0.clone())];
        configure(ConfigurationChange::Nexus(settings));
        let native = range.native.clone();
        configure(ConfigurationChange::Models(vec![ConfigureModel {
            model: range.model,
            native: range.native,
        }]));
        let change = SocketLinkChange::Directory(Some(SocketLinkDirectory(abs("links"))));
        assert_eq!(
            meta_call(place, &Input::ConfigureSocketLink(change.clone())),
            Output::SocketLinkConfigured(change)
        );
        native
    };
    let setup = |place: &Place| {
        let daemon = start_ready(root, place, &environment);
        (daemon, configure_place(place))
    };
    let (old, _) = setup(&a);
    let (receiving, native_model) = setup(&b);
    let register = |place: &Place| {
        assert_eq!(
            meta_call(
                place,
                &Input::Register(Register_Data {
                    address: address.clone(),
                    session: Session(session.into()),
                })
            ),
            Output::Registered(flow.clone())
        );
    };
    let adopt = |place: &Place| {
        let reply = meta_call(
            place,
            &Input::MetaBindExisting(MetaBindExisting {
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
                    flow_id: flow.clone(),
                    aspect: address.aspect.clone(),
                    model_name: signal_flow::ModelName(native_model.0.clone()),
                    harness_kind: signal_flow::HarnessKind::Codex,
                    native_session_id: signal_flow::NativeSessionId(session.into()),
                    herdr_workspace_id: signal_flow::HerdrWorkspaceId("w1".into()),
                    herdr_pane_id: signal_flow::HerdrPaneId(pane_id.into()),
                    herdr_tab_id: HerdrTabId("tab1".into()),
                    herdr_terminal_id: signal_flow::HerdrTerminalId("term1".into()),
                    herdr_agent_name: signal_flow::HerdrAgentName("fixture-seat".into()),
                    process_identity: birth.clone(),
                    working_directory: WorkingDirectory(root.to_string_lossy().into_owned()),
                },
            }),
        );
        assert!(
            matches!(&reply, Output::BoundExisting(existing)
            if existing.flow_binding_result == FlowBindingResult::Bound(meta_signal_flow::BoundFlowBinding {
                flow_id: flow.clone(),
                flow_lifecycle: meta_signal_flow::FlowLifecycle::AdoptedActive,
            })),
            "adoption of exact seat: {reply:?}"
        );
    };

    let mut observation = codex_witness_ordinary(
        &b,
        signal_flow::Input::Observe(ObserveSelection::Agent(flow.clone())),
    );
    let expect = |peer: &mut UnixStream, agent_state| {
        assert_eq!(
            peer.read_response().unwrap(),
            signal_flow::Output::AgentObserved(AgentObservation {
                flow_id: flow.clone(),
                agent_state,
            }),
        );
    };
    expect(&mut observation, AgentState::Unknown);
    register(&a);
    register(&b);
    assert_eq!(fs::read_link(&link).unwrap(), b.ordinary_socket());
    let mut prior = codex_witness_ordinary(&a, signal_flow::Input::Current(address.clone()));
    assert_eq!(
        prior.read_response().unwrap(),
        signal_flow::Output::Current(signal_flow::Current_Data::Down),
    );
    drop(prior);
    expect(&mut observation, AgentState::Idle);

    control(&format!("status {session} active"), "status");
    expect(&mut observation, AgentState::Working);
    adopt(&b); // Same exact binding: acknowledges the seat, never grants a resume.
    let mut unrelated = address.clone();
    unrelated.topic.0 = "unrelatedSupervisorChange".into();
    assert_eq!(
        meta_call(&b, &Input::HoldPermaflow(unrelated.clone())),
        Output::PermaflowHeld(unrelated),
    );
    control(&format!("status {session} idle"), "status");
    expect(&mut observation, AgentState::Idle);
    drop(observation);
    assert!(old.terminate().success());
    assert!(receiving.terminate().success());

    let requests = || {
        fs::read_to_string(&trace)
            .unwrap()
            .lines()
            .map(|line| serde_json::from_str::<Value>(line).unwrap())
            .collect::<Vec<_>>()
    };
    let passive = requests();
    assert!(
        passive.iter().any(|call| call["method"] == "thread/read"),
        "{passive:?}"
    );
    for call in &passive {
        match call["method"].as_str() {
            Some("initialize" | "initialized" | "thread/loaded/list") => {}
            Some("thread/read") => assert_eq!(
                call["params"],
                json!({"threadId":session,"includeTurns":false})
            ),
            _ => panic!("registered thread received a non-passive operation: {call}"),
        }
    }

    // Separate receiving Memory, same fixture process: a fresh, explicit
    // adoption establishes custody and really may enter the mutating responder.
    // This manual fixture link merely directs custody for the isolated positive control.
    let link_to_c = || {
        fs::remove_file(&link).unwrap();
        symlink(c.ordinary_socket(), &link).unwrap();
    };
    if let Some(predecessor) = std::env::var_os("ETJX_PRIOR_0710") {
        use signal_flow_076 as old;

        let version = |daemon: &Path, expected: &str| {
            let reply = Command::new(daemon)
                .arg("--version")
                .env_clear()
                .output()
                .unwrap();
            assert!(reply.status.success(), "{reply:?}");
            assert_eq!(std::str::from_utf8(&reply.stdout).unwrap().trim(), expected);
        };
        let predecessor = PathBuf::from(predecessor);
        assert!(predecessor.is_absolute());
        version(&predecessor, "flow-nexus 0.71.0");
        version(
            Path::new(env!("CARGO_BIN_EXE_flow-nexus-daemon")),
            "flow-nexus 0.72.6",
        );

        // The grant and queued item are authored by the retained predecessor,
        // not recreated with the joined daemon or inferred on its startup.
        let pre = ready(start_with(&predecessor, root, &c, &environment));
        assert_eq!(configure_place(&c), native_model);
        assert_eq!(
            requests(),
            passive,
            "opening C did not authorize a native call"
        );
        link_to_c();
        control(&format!("status {session} active"), "status");
        adopt(&c);
        control("wait-resumes 1", "resumes 1");
        assert_eq!(
            meta_call(&c, &Input::HoldPermaflow(address.clone())),
            Output::PermaflowHeld(address.clone()),
        );
        let accepted = codex_witness_prior_ordinary(
            &c,
            old::Input::Send(old::SendRequest {
                address: address.clone(),
                sendable_message: old::SendableMessage::Soft(old::SendableRequest::Order(
                    "queued across the joined Matrix open".into(),
                )),
            }),
        );
        let old::Output::SendAccepted(accepted) = accepted else {
            panic!("the predecessor did not admit the queue item: {accepted:?}");
        };
        assert_eq!(
            accepted.visible_delivery_state,
            old::VisibleDeliveryState::Queued
        );
        let inspect = |place| {
            let reply = meta_call(place, &Input::Inspect(address.clone()));
            let Output::Inspected(inspected) = reply else {
                panic!("exact binding and queue were not readable: {reply:?}");
            };
            assert_eq!(
                inspected.permaflow_hold,
                meta_signal_flow::PermaflowHold::Held
            );
            let node = inspected.binding.flow_node_option.as_ref().unwrap();
            assert_eq!(node.flow_id, flow);
            assert_eq!(node.session_id.0, session);
            assert!(matches!(
                &node.herdr_route_selection,
                signal_flow::HerdrRouteSelection::Available(route)
                    if route.herdr_pane_id.0 == pane_id
            ));
            assert_eq!(
                inspected.visible_metaflow.visible_native_input_vector.len(),
                1
            );
            (inspected.binding, inspected.visible_metaflow)
        };
        let debug_delivery = |place| {
            let reply = meta_call(place, &Input::DebugDelivery(accepted.request_id.clone()));
            let Output::DeliveryDebugged(delivery) = reply else {
                panic!("queue item not readable: {reply:?}");
            };
            assert_eq!(delivery.delivery_snapshot.request_id, accepted.request_id);
            assert_eq!(
                delivery.delivery_snapshot.delivery_cursor.0,
                accepted.delivery_cursor.0
            );
            assert_eq!(
                delivery.delivery_snapshot.delivery_state,
                signal_flow::DeliveryState::Queued
            );
            delivery
        };
        let before_configuration = meta_call(&c, &Input::Configuration);
        assert!(matches!(before_configuration, Output::Configuration(_)));
        let before_binding = inspect(&c);
        let before_delivery = debug_delivery(&c);
        assert!(pre.terminate().success());
        assert_eq!(
            requests()
                .into_iter()
                .filter(|call| call["method"] == "thread/resume")
                .count(),
            1,
            "the predecessor resumed the granted binding exactly once",
        );

        // Open a copy: retain the original stopped 0.71.0 bytes. Runtime,
        // endpoint, process, pane, claim and exact bound link stay the same.
        let original = fs::read(c.store()).unwrap();
        let mut copy = c.clone();
        copy.state.0 = abs("sc-upgraded");
        fs::create_dir_all(copy.state_directory()).unwrap();
        fs::copy(c.store(), copy.store()).unwrap();
        let upgraded = start_ready(root, &copy, &environment);
        control("wait-resumes 2", "resumes 2"); // No adoption was called on the new daemon.
        assert_eq!(
            meta_call(&copy, &Input::Configuration),
            before_configuration
        );
        assert_eq!(inspect(&copy), before_binding);
        assert_eq!(debug_delivery(&copy), before_delivery);
        assert_eq!(fs::read_link(&link).unwrap(), copy.ordinary_socket());
        assert!(upgraded.terminate().success());
        assert_eq!(fs::read(c.store()).unwrap(), original);
        assert!(
            !requests().iter().any(|call| call["method"] == "turn/start"),
            "the held queue item was not submitted"
        );
    } else {
        let (adopting, adopted_model) =
            if let Some(predecessor) = std::env::var_os("ETJX_OLD_DAEMON") {
                let predecessor = PathBuf::from(predecessor);
                assert!(predecessor.is_absolute());
                let pre = ready(start_with(&predecessor, root, &c, &environment));
                let model = configure_place(&c);
                let before = meta_call(&c, &Input::Configuration);
                assert!(matches!(before, Output::Configuration(_)), "{before:?}");
                assert!(pre.terminate().success());
                let upgraded = start_ready(root, &c, &environment);
                assert_eq!(meta_call(&c, &Input::Configuration), before);
                (upgraded, model)
            } else {
                setup(&c)
            };
        assert_eq!(native_model, adopted_model);
        assert_eq!(
            requests(),
            passive,
            "opening C did not authorize a native call"
        );
        link_to_c();
        control(&format!("status {session} active"), "status");
        adopt(&c);
        control("wait-resumes 1", "resumes 1");
        assert!(adopting.terminate().success());
        let reopened = start_ready(root, &c, &environment);
        control("wait-resumes 2", "resumes 2");
        assert!(reopened.terminate().success());
    }
    let resumed = requests()
        .into_iter()
        .filter(|call| call["method"] == "thread/resume")
        .collect::<Vec<_>>();
    assert_eq!(resumed.len(), 2, "{resumed:?}");
    for call in resumed {
        assert_eq!(call["params"]["threadId"], session);
    }

    assert!(seat.child().try_wait().unwrap().is_none());
    assert_eq!(ProcessIdentity::of(seat.child().id()).unwrap(), birth);
    assert_eq!(fs::read_to_string(marker).unwrap(), marker_text);
    for call in fs::read_to_string(herdr_log).unwrap().lines() {
        assert!(
            matches!(
                call,
                "session list --json"
                    | "--session fixture-session api snapshot"
                    | "--session fixture-session pane get w1:p1"
                    | "--session fixture-session pane process-info --pane w1:p1"
            ),
            "unexpected Herdr operation: {call}"
        );
    }
}
