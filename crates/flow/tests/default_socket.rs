//! The CLI is `flow '<Input>'`: it takes the datom and nothing else.
//! The place is its configuration's,
//! `$XDG_CONFIG_HOME/nexus/flow-nexus.datom`; the place itself is read from
//! that place's place file, `$XDG_CONFIG_HOME/nexus/<place>/flow-nexus.signal`,
//! and the CLI reaches the ordinary socket in the Runtime that file holds and
//! no other, whatever else the environment names, `XDG_RUNTIME_DIR` included.
//! With no place file it is refused, naming the file.
use std::{
    io::{Read, Write},
    os::unix::net::UnixListener,
    path::Path,
    process::{Command, Output},
};

/// The place `place_name`, its Runtime `runtime`, written to its place file
/// under the configuration home: where the Nexus's own place file lies.
fn write_place_file(configuration_home: &Path, place_name: &str, runtime: &Path) {
    use translator::place_file::{
        ConfigurationHome, LocatesConfigurationHome, LocatesPlaceFile, WritesPlaceFile,
    };
    use translator::placement::{NexusName, Place, PlaceName, Runtime, State};
    ConfigurationHome::under(Some(configuration_home.as_os_str()), None)
        .expect("the configuration home")
        .place_file(
            &NexusName("flow-nexus".into()),
            &PlaceName(place_name.into()),
        )
        .expect("the place file")
        .write_place(&Place {
            place_name: PlaceName(place_name.into()),
            runtime: Runtime(runtime.to_string_lossy().into_owned()),
            state: State(runtime.join("state").to_string_lossy().into_owned()),
        })
        .expect("the place file is written");
}

fn client(runtime: &Path, configuration_home: &Path, other: &Path, arguments: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_flow"))
        .env_clear()
        .env("XDG_RUNTIME_DIR", runtime)
        .env("XDG_CONFIG_HOME", configuration_home)
        .env("FLOW_SOCKET", other)
        .args(arguments)
        .output()
        .expect("client runs")
}

/// Reads the client's first frame as the Signal greeting and answers it as
/// Flow does: `Greeted` with this contract's digest, or, refusing, the typed
/// `GreetingRefused`. True when the frame was signal-flow's greeting.
fn answer_greeting(peer: &mut std::os::unix::net::UnixStream, greet: bool) -> bool {
    use signal_flow::Contracted;
    let mut length = [0; 4];
    peer.read_exact(&mut length).expect("greeting length");
    let mut frame = vec![0; u32::from_be_bytes(length) as usize];
    peer.read_exact(&mut frame).expect("greeting");
    let greeting = rkyv::from_bytes::<signal_flow::Handshake, rkyv::rancor::Error>(&frame)
        .expect("the first frame is a greeting");
    let receipt = if greet {
        signal_flow::Input::receipt(&greeting)
    } else {
        signal_flow::HandshakeReceipt::GreetingRefused(
            signal_flow::HandshakeRejection::ContractMismatch(signal_flow::ContractDigest(0)),
        )
    };
    let reply = rkyv::to_bytes::<rkyv::rancor::Error>(&receipt).expect("receipt encodes");
    peer.write_all(&(reply.len() as u32).to_be_bytes())
        .and_then(|_| peer.write_all(&reply))
        .expect("receipt written");
    greeting == signal_flow::Input::greeting()
}

fn observe_client_case(reply_bytes: Vec<u8>) -> Output {
    let runtime = tempfile::tempdir().unwrap();
    let configuration = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(configuration.path().join("nexus")).unwrap();
    std::fs::write(
        configuration.path().join("nexus/flow-nexus.datom"),
        "{ main }\n",
    )
    .unwrap();
    let place_runtime = runtime.path().join("place");
    std::fs::create_dir_all(&place_runtime).unwrap();
    write_place_file(configuration.path(), "main", &place_runtime);
    let listener = UnixListener::bind(place_runtime.join("flow.sock")).unwrap();
    let server = std::thread::spawn(move || {
        let (mut peer, _) = listener.accept().unwrap();
        assert!(answer_greeting(&mut peer, true));
        let mut length = [0; 4];
        peer.read_exact(&mut length).unwrap();
        let mut query = vec![0; u32::from_be_bytes(length) as usize];
        peer.read_exact(&mut query).unwrap();
        assert_eq!(
            rkyv::from_bytes::<signal_flow::Input, rkyv::rancor::Error>(&query).unwrap(),
            signal_flow::Input::Observe(signal_flow::ObserveSelection::Metaflows)
        );
        peer.write_all(&reply_bytes).unwrap();
    });
    let output = client(
        runtime.path(),
        configuration.path(),
        &runtime.path().join("unused.sock"),
        &["Observe.Metaflows"],
    );
    server.join().unwrap();
    output
}

#[test]
fn observe_requires_complete_frames_but_allows_clean_close() {
    let snapshot =
        rkyv::to_bytes::<rkyv::rancor::Error>(&signal_flow::Output::MetaflowsObserved(vec![]))
            .unwrap();
    let frame = [&(snapshot.len() as u32).to_be_bytes()[..], &snapshot[..]].concat();
    for (opening, stdout) in [(&[][..], ""), (&frame[..], "MetaflowsObserved.[]\n")] {
        for suffix in [&[][..], &[0], &[0, 0], &[0, 0, 0], &[0, 0, 0, 2, 0]] {
            let result = observe_client_case([opening, suffix].concat());
            assert_eq!(
                result.status.success(),
                suffix.is_empty(),
                "{suffix:?}: {result:?}"
            );
            assert_eq!(result.stdout, stdout.as_bytes(), "{suffix:?}: {result:?}");
        }
    }
}

#[test]
fn the_client_reaches_only_the_socket_of_the_place_its_configuration_names() {
    let runtime = tempfile::tempdir().expect("temporary runtime directory");
    let configuration = tempfile::tempdir().expect("temporary configuration home");
    std::fs::create_dir_all(configuration.path().join("nexus")).expect("nexus configuration");
    std::fs::write(
        configuration.path().join("nexus/flow-nexus.datom"),
        "{ next }\n",
    )
    .expect("the configuration names next");
    // The Runtime of `next` is not the default under XDG_RUNTIME_DIR: its
    // place file holds it, and the default is where decoys listen.
    let next = runtime.path().join("elsewhere/next");
    let main = runtime.path().join("nexus/main");
    let default_next = runtime.path().join("nexus/next");
    std::fs::create_dir_all(&next).expect("the place's runtime directory");
    std::fs::create_dir_all(&main).expect("another place's runtime directory");
    std::fs::create_dir_all(&default_next).expect("the default runtime directory");
    write_place_file(configuration.path(), "next", &next);
    let selected = next.join("flow.sock");
    let other = runtime.path().join("other.sock");
    let listener = UnixListener::bind(&selected).expect("selected fixture binds");
    let main_listener = UnixListener::bind(main.join("flow.sock")).expect("main fixture binds");
    let default_listener =
        UnixListener::bind(default_next.join("flow.sock")).expect("default fixture binds");
    let other_listener = UnixListener::bind(&other).expect("other fixture binds");
    for unreached in [&main_listener, &default_listener, &other_listener] {
        unreached
            .set_nonblocking(true)
            .expect("nonblocking fixture");
    }
    let answering = std::thread::spawn(move || {
        let (mut peer, _) = listener.accept().expect("the selected client connects");
        assert!(answer_greeting(&mut peer, true), "the client greets first");
        let mut length = [0; 4];
        peer.read_exact(&mut length).expect("query length");
        let mut query = vec![0; u32::from_be_bytes(length) as usize];
        peer.read_exact(&mut query).expect("query");
        let reply = rkyv::to_bytes::<rkyv::rancor::Error>(&signal_flow::Output::Listed(vec![]))
            .expect("reply encodes");
        peer.write_all(&(reply.len() as u32).to_be_bytes())
            .and_then(|_| peer.write_all(&reply))
            .expect("reply written");
    });
    let output = client(runtime.path(), configuration.path(), &other, &["Metaflows"]);
    assert!(output.status.success(), "{output:?}");
    answering.join().expect("selected fixture answered");
    assert_eq!(String::from_utf8_lossy(&output.stdout).trim(), "Listed.[]");

    // A place typed before the datom is a second argument, and refused:
    // no place is ever typed, and nothing is sent anywhere.
    for typed in [&["main", "Metaflows"][..], &["next", "Metaflows"][..]] {
        let refused = client(runtime.path(), configuration.path(), &other, typed);
        assert_eq!(refused.status.code(), Some(2), "{typed:?}: {refused:?}");
        assert!(
            String::from_utf8_lossy(&refused.stderr).starts_with("usage: flow '"),
            "{typed:?}: {refused:?}"
        );
    }
    for unreached in [&main_listener, &default_listener, &other_listener] {
        assert_eq!(
            unreached
                .accept()
                .expect_err("no other socket is reached")
                .kind(),
            std::io::ErrorKind::WouldBlock
        );
    }
}

#[test]
fn a_missing_configuration_is_refused_naming_its_path() {
    let runtime = tempfile::tempdir().expect("temporary runtime directory");
    let configuration = tempfile::tempdir().expect("temporary configuration home");
    let main = runtime.path().join("nexus/main");
    std::fs::create_dir_all(&main).expect("the place's runtime directory");
    let main_listener = UnixListener::bind(main.join("flow.sock")).expect("main fixture binds");
    main_listener
        .set_nonblocking(true)
        .expect("nonblocking fixture");
    let other = runtime.path().join("other.sock");
    let path = configuration.path().join("nexus/flow-nexus.datom");
    let refused = client(runtime.path(), configuration.path(), &other, &["Metaflows"]);
    assert_eq!(refused.status.code(), Some(2), "{refused:?}");
    let stderr = String::from_utf8_lossy(&refused.stderr);
    assert!(
        stderr.starts_with("Missing.") && stderr.contains(&*path.to_string_lossy()),
        "{stderr}"
    );

    // With no XDG_CONFIG_HOME the file is ~/.config/nexus/flow-nexus.datom.
    let home = tempfile::tempdir().expect("temporary home");
    let refused = Command::new(env!("CARGO_BIN_EXE_flow"))
        .env_clear()
        .env("XDG_RUNTIME_DIR", runtime.path())
        .env("HOME", home.path())
        .arg("Metaflows")
        .output()
        .expect("client runs");
    assert_eq!(refused.status.code(), Some(2), "{refused:?}");
    let stderr = String::from_utf8_lossy(&refused.stderr);
    let unset = home.path().join(".config/nexus/flow-nexus.datom");
    assert!(
        stderr.starts_with("Missing.") && stderr.contains(&*unset.to_string_lossy()),
        "{stderr}"
    );

    // A configuration naming no place is refused, naming the file too.
    std::fs::create_dir_all(path.parent().expect("nexus directory")).expect("nexus directory");
    std::fs::write(&path, "{ «../main» }\n").expect("an invalid configuration");
    let refused = client(runtime.path(), configuration.path(), &other, &["Metaflows"]);
    assert_eq!(refused.status.code(), Some(2), "{refused:?}");
    let stderr = String::from_utf8_lossy(&refused.stderr);
    assert!(
        stderr.starts_with("Invalid.{ ") && stderr.contains(&*path.to_string_lossy()),
        "{stderr}"
    );
    assert_eq!(
        main_listener
            .accept()
            .expect_err("nothing falls back to main")
            .kind(),
        std::io::ErrorKind::WouldBlock
    );
}

/// With no place file the CLI is refused, naming it: the place is held by
/// the place file alone, so the configuration naming a place whose Nexus has
/// no file reaches nothing, though the default Runtime under XDG_RUNTIME_DIR
/// has a listening Nexus.
#[test]
fn a_missing_place_file_is_refused_naming_it_and_the_default_runtime_is_not_tried() {
    let runtime = tempfile::tempdir().expect("temporary runtime directory");
    let configuration = tempfile::tempdir().expect("temporary configuration home");
    std::fs::create_dir_all(configuration.path().join("nexus")).expect("nexus configuration");
    std::fs::write(
        configuration.path().join("nexus/flow-nexus.datom"),
        "{ main }\n",
    )
    .expect("the configuration names main");
    let main = runtime.path().join("nexus/main");
    std::fs::create_dir_all(&main).expect("the default runtime directory");
    let default_listener =
        UnixListener::bind(main.join("flow.sock")).expect("default fixture binds");
    default_listener
        .set_nonblocking(true)
        .expect("nonblocking fixture");
    let other = runtime.path().join("other.sock");
    let file = configuration.path().join("nexus/main/flow-nexus.signal");
    let refused = client(runtime.path(), configuration.path(), &other, &["Metaflows"]);
    assert_eq!(refused.status.code(), Some(2), "{refused:?}");
    let stderr = String::from_utf8_lossy(&refused.stderr);
    assert!(
        stderr.starts_with("Missing.") && stderr.contains(&*file.to_string_lossy()),
        "{stderr}"
    );
    // Nor does the process need XDG_RUNTIME_DIR at all.
    let refused = Command::new(env!("CARGO_BIN_EXE_flow"))
        .env_clear()
        .env("XDG_CONFIG_HOME", configuration.path())
        .arg("Metaflows")
        .output()
        .expect("client runs");
    assert_eq!(refused.status.code(), Some(2), "{refused:?}");
    assert!(
        String::from_utf8_lossy(&refused.stderr).contains(&*file.to_string_lossy()),
        "{refused:?}"
    );
    assert_eq!(
        default_listener
            .accept()
            .expect_err("nothing falls back to the default runtime")
            .kind(),
        std::io::ErrorKind::WouldBlock
    );
}

/// O4: against a Nexus that refuses its greeting the CLI writes no Input,
/// says why and exits 2.
#[test]
fn the_flow_cli_stops_at_a_refused_greeting() {
    let runtime = tempfile::tempdir().expect("temporary runtime directory");
    let configuration = tempfile::tempdir().expect("temporary configuration home");
    std::fs::create_dir_all(configuration.path().join("nexus")).expect("nexus configuration");
    std::fs::write(
        configuration.path().join("nexus/flow-nexus.datom"),
        "{ main }\n",
    )
    .expect("the configuration names main");
    let main = runtime.path().join("places/main");
    std::fs::create_dir_all(&main).expect("the place's runtime directory");
    write_place_file(configuration.path(), "main", &main);
    let listener = UnixListener::bind(main.join("flow.sock")).expect("fixture binds");
    let other = runtime.path().join("other.sock");
    let refusing = std::thread::spawn(move || {
        let (mut peer, _) = listener.accept().expect("the client connects");
        assert!(answer_greeting(&mut peer, false));
        // Nothing more arrives: the client ends at the refusal.
        let mut rest = Vec::new();
        peer.read_to_end(&mut rest).expect("the client closes");
        rest
    });
    let output = client(runtime.path(), configuration.path(), &other, &["Metaflows"]);
    assert_eq!(output.status.code(), Some(2), "{output:?}");
    assert!(
        String::from_utf8_lossy(&output.stderr).contains("ordinary greeting refused"),
        "{output:?}"
    );
    assert!(
        refusing.join().expect("fixture answered").is_empty(),
        "no second frame after a refused greeting"
    );
}

/// `flow 'CloseRequest.<id>'` writes the CloseRequest Input for that id and
/// prints the Nexus's answer as its datom, `RequestClosed.<id>`.
#[test]
fn close_request_round_trips_through_the_cli() {
    let runtime = tempfile::tempdir().expect("temporary runtime directory");
    let configuration = tempfile::tempdir().expect("temporary configuration home");
    std::fs::create_dir_all(configuration.path().join("nexus")).expect("nexus configuration");
    std::fs::write(
        configuration.path().join("nexus/flow-nexus.datom"),
        "{ main }\n",
    )
    .expect("the configuration names main");
    let main = runtime.path().join("places/main");
    std::fs::create_dir_all(&main).expect("the place's runtime directory");
    write_place_file(configuration.path(), "main", &main);
    let listener = UnixListener::bind(main.join("flow.sock")).expect("fixture binds");
    let other = runtime.path().join("other.sock");
    let answering = std::thread::spawn(move || {
        let (mut peer, _) = listener.accept().expect("the client connects");
        assert!(answer_greeting(&mut peer, true), "the client greets first");
        let mut length = [0; 4];
        peer.read_exact(&mut length).expect("query length");
        let mut frame = vec![0; u32::from_be_bytes(length) as usize];
        peer.read_exact(&mut frame).expect("query");
        let query = rkyv::from_bytes::<signal_flow::Input, rkyv::rancor::Error>(&frame)
            .expect("the query is an ordinary Input");
        let reply = rkyv::to_bytes::<rkyv::rancor::Error>(&signal_flow::Output::RequestClosed(
            flow_ethos::RequestId("k7ph".into()),
        ))
        .expect("reply encodes");
        peer.write_all(&(reply.len() as u32).to_be_bytes())
            .and_then(|_| peer.write_all(&reply))
            .expect("reply written");
        query
    });
    let output = client(
        runtime.path(),
        configuration.path(),
        &other,
        &["CloseRequest.k7ph"],
    );
    assert!(output.status.success(), "{output:?}");
    assert_eq!(
        answering.join().expect("fixture answered"),
        signal_flow::Input::CloseRequest(flow_ethos::RequestId("k7ph".into()))
    );
    assert_eq!(
        String::from_utf8_lossy(&output.stdout).trim(),
        "RequestClosed.k7ph"
    );
}

fn answer_current_fixture(
    listener: UnixListener,
    done: &std::sync::atomic::AtomicBool,
    answer: Option<signal_flow::Output>,
) -> Vec<signal_flow::Input> {
    use std::{sync::atomic::Ordering, time::Duration};

    listener.set_nonblocking(true).unwrap();
    let mut calls = Vec::new();
    loop {
        let mut peer = match listener.accept() {
            Ok((peer, _)) => peer,
            Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                if done.load(Ordering::Acquire) {
                    return calls;
                }
                std::thread::sleep(Duration::from_millis(2));
                continue;
            }
            Err(error) => panic!("fixture accept: {error}"),
        };
        peer.set_read_timeout(Some(Duration::from_secs(2))).unwrap();
        assert!(answer_greeting(&mut peer, true));
        let mut size = [0; 4];
        peer.read_exact(&mut size).unwrap();
        let mut frame = vec![0; u32::from_be_bytes(size) as usize];
        peer.read_exact(&mut frame).unwrap();
        let request = rkyv::from_bytes::<signal_flow::Input, rkyv::rancor::Error>(&frame).unwrap();
        let response = match &request {
            // Model an old caller: the new peer does not identify this
            // process. This also exposes an accidental caller-based route.
            signal_flow::Input::Identify(process) => Some(signal_flow::Output::Refused(
                signal_flow::Refusal::Unidentified(signal_flow::SeatEvidence {
                    seat_pane_option: None,
                    pane_label_option: None,
                    native_session_id_option: None,
                    observed_at: signal_flow::ObservedAt(0),
                    process: process.clone(),
                }),
            )),
            signal_flow::Input::Current(_) => answer.clone(),
            other => panic!("unexpected non-read request: {other:?}"),
        };
        calls.push(request);
        if let Some(response) = response {
            let reply = rkyv::to_bytes::<rkyv::rancor::Error>(&response).unwrap();
            peer.write_all(&(reply.len() as u32).to_be_bytes()).unwrap();
            peer.write_all(&reply).unwrap();
        }
    }
}

#[test]
fn current_uses_the_new_holder_or_one_incumbent_read_after_a_definite_non_holder() {
    use signal_flow::{Current_Data as Current, FlowId, Input, Output};
    use std::sync::atomic::{AtomicBool, Ordering};

    let address = signal_flow::Address {
        aspect: signal_flow::Aspect::Psyche,
        topic: flow_ethos::Topic("assistance".into()),
        model: signal_flow::Model::Opus,
    };
    let current = Input::Current(address);
    // The before/after symptom, the reverse control, known-down authority,
    // and a truncated new reply that must not select the incumbent.
    for (local, incumbent, old_calls, expected) in [
        (
            Some(Output::Current(Current::Awake(FlowId("new123".into())))),
            Current::Down,
            0,
            Some("Current.Awake.new123"),
        ),
        (
            Some(Output::Current(Current::Unknown)),
            Current::Awake(FlowId("old456".into())),
            1,
            Some("Current.Awake.old456"),
        ),
        (
            Some(Output::Current(Current::Asleep)),
            Current::Awake(FlowId("old456".into())),
            1,
            Some("Current.Awake.old456"),
        ),
        (
            Some(Output::Current(Current::Down)),
            Current::Awake(FlowId("old456".into())),
            1,
            Some("Current.Awake.old456"),
        ),
        (
            Some(Output::Current(Current::Down)),
            Current::Unknown,
            1,
            Some("Current.Down"),
        ),
        (
            Some(Output::Refused(signal_flow::Refusal::Store(
                "Current owner at this place is unresolved".into(),
            ))),
            Current::Awake(FlowId("old456".into())),
            0,
            Some("Refused.Store.«Current owner at this place is unresolved»"),
        ),
        (None, Current::Down, 0, None),
    ] {
        let root = tempfile::tempdir().unwrap();
        let config = root.path().join("config");
        let new = root.path().join("v0670");
        std::fs::create_dir_all(config.join("nexus")).unwrap();
        std::fs::create_dir_all(&new).unwrap();
        std::fs::write(config.join("nexus/flow-nexus.datom"), "{ v0670 }\n").unwrap();
        write_place_file(&config, "v0670", &new);
        let old_socket = root.path().join("old.sock");
        std::fs::write(
            new.join("flow-incumbent.datom"),
            format!("{{ {} 1000 }}\n", old_socket.display()),
        )
        .unwrap();
        let local_socket = UnixListener::bind(new.join("flow.sock")).unwrap();
        let old_listener = UnixListener::bind(&old_socket).unwrap();
        let done = AtomicBool::new(false);
        let (observed, local_calls, incumbent_calls) = std::thread::scope(|scope| {
            let done = &done;
            let local = scope.spawn(move || answer_current_fixture(local_socket, done, local));
            let old = scope.spawn(move || {
                answer_current_fixture(old_listener, done, Some(Output::Current(incumbent)))
            });
            let observed = client(
                root.path(),
                &config,
                &old_socket,
                &["Current.{ Psyche assistance Opus }"],
            );
            done.store(true, Ordering::Release);
            (observed, local.join().unwrap(), old.join().unwrap())
        });
        match expected {
            Some(expected) => {
                assert!(observed.status.success(), "{observed:?}");
                assert_eq!(String::from_utf8_lossy(&observed.stdout).trim(), expected);
            }
            None => {
                assert_eq!(observed.status.code(), Some(2), "{observed:?}");
                assert!(observed.stdout.is_empty());
                assert!(
                    String::from_utf8_lossy(&observed.stderr)
                        .contains("could not check Current at the new place")
                );
            }
        }
        assert_eq!(local_calls, std::slice::from_ref(&current));
        assert_eq!(incumbent_calls.len(), old_calls);
        assert!(incumbent_calls.iter().all(|call| call == &current));
    }
}
