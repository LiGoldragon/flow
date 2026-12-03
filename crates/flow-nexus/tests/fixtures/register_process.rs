use super::*;

// Provider-free process witness: old hook and MCP artifacts do not get rebuilt
// against the Register wire. Both daemons use the private Register candidate.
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
    let mcp = Command::new(old_tools.join("flow-mcp"))
        .arg("--socket-links")
        .arg(&links)
        .env_clear()
        .env("FLOW_MCP_CODEX_BINDINGS", &view)
        .env("FLOW_ID", "not-the-calling-flow")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut mcp = StartedNexus {
        child: Some(mcp),
        _notify: tempfile::tempdir().unwrap(),
    };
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
    peer.write_query(&signal_flow::Input::Current(address))
        .unwrap();
    assert_eq!(
        peer.read_response().unwrap(),
        signal_flow::Output::Current(signal_flow::Current_Data::Down)
    );
    current("after-old-withdraws");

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
