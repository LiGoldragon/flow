//! The service is started with one datom, its place's name. Its place, its
//! sockets in Runtime and its memory in State, is read from its place file,
//! `<configuration home>/nexus/<place-name>/flow-nexus.signal`, before any
//! socket opens, and by nothing else: with no file it is refused, naming it. A new
//! memory starts unconfigured; configuration reaches the running Nexus
//! through its meta socket and takes effect at once. Every wait here is on
//! an event: the Nexus's READY=1, an answer, or the child's exit, each
//! bounded by EVENT_WAIT.
use datom_codec::Datomizable;
use flow_nexus::CarriesSignalFrames;
use flow_nexus::place::{FindsFlowPlace, LaysOutPlace, Place, PlaceName};
use flow_nexus::store::ConfiguresOnlyStore;
use protos::{Compactable, Protosizable};
use std::{
    io::Read,
    os::unix::net::{UnixDatagram, UnixStream},
    path::Path,
    process::{Child, Command, ExitStatus, Stdio},
    sync::mpsc,
    time::Duration,
};
use translator::place_file::{PlaceFile, WritesPlaceFile};

/// How long a test waits for any one event before it fails.
const EVENT_WAIT: Duration = Duration::from_secs(120);

/// The daemon deliberately fsyncs each staged Matrix. Keep these small
/// process fixtures on private tmpfs, not on a shared CoW build disk where
/// unrelated writeback can block a startup past EVENT_WAIT.
fn fixture_directory() -> std::io::Result<tempfile::TempDir> {
    tempfile::tempdir_in("/dev/shm")
}

struct StartedNexus {
    child: Option<Child>,
    _notify: tempfile::TempDir,
}

impl Drop for StartedNexus {
    fn drop(&mut self) {
        if let Some(child) = self.child.as_mut() {
            let _ = child.kill();
            let _ = child.wait();
        }
    }
}

impl StartedNexus {
    fn child(&mut self) -> &mut Child {
        self.child.as_mut().expect("the child is held")
    }

    /// The child's exit, waited on by a thread that hands it over. A child
    /// that has not exited within EVENT_WAIT is killed and fails the test.
    fn exit(mut self) -> ExitStatus {
        let mut child = self.child.take().expect("the child is held");
        let pid = child.id() as libc::pid_t;
        let (exited, exit) = mpsc::channel();
        std::thread::spawn(move || {
            let _ = exited.send(child.wait());
        });
        match exit.recv_timeout(EVENT_WAIT) {
            Ok(status) => status.expect("child status"),
            Err(error) => {
                // SAFETY: kill only sends a signal to the child this test
                // started, which has not been reaped.
                unsafe { libc::kill(pid, libc::SIGKILL) };
                panic!("flow-nexus did not exit within {EVENT_WAIT:?}: {error}")
            }
        }
    }

    /// Stops the Nexus as systemd does, and waits for its exit.
    fn terminate(mut self) -> ExitStatus {
        // SAFETY: kill only sends a signal to the child this test started.
        let sent = unsafe { libc::kill(self.child().id() as libc::pid_t, libc::SIGTERM) };
        assert_eq!(sent, 0, "SIGTERM sent");
        self.exit()
    }
}

/// The place `main` with its Runtime under `runtime` as the deployment
/// lays it out, `<runtime>/nexus/main`, and its State `state`.
fn place(runtime: &Path, state: &Path) -> Place {
    Place {
        place_name: flow_nexus::place::PlaceName("main".into()),
        runtime: flow_nexus::place::Runtime(
            runtime.join("nexus/main").to_string_lossy().into_owned(),
        ),
        state: flow_nexus::place::State(state.to_string_lossy().into_owned()),
    }
}

/// The place `main`, its two directories made as the environment declares
/// them: the Nexus finds them and makes neither.
fn declared(runtime: &Path, state: &Path) -> Place {
    let place = place(runtime, state);
    for directory in [place.runtime_directory(), place.state_directory()] {
        std::fs::create_dir_all(directory).expect("the declared place directory");
    }
    place
}

/// The place file of `place` under `home`'s configuration home,
/// `<home>/.config`: the file the Nexus reads its place from.
fn place_file(home: &Path, place_name: &str) -> PlaceFile {
    use translator::place_file::{ConfigurationHome, LocatesConfigurationHome, LocatesPlaceFile};
    ConfigurationHome::under(None, Some(home.as_os_str()))
        .expect("the configuration home")
        .place_file(
            &<PlaceName as FindsFlowPlace>::nexus_name(),
            &PlaceName(place_name.into()),
        )
        .expect("the place file")
}

/// Starts the Nexus in its place with `environment` added to an otherwise
/// empty environment and the notify socket systemd would give it: its place
/// is written to its place file, and it is started with its place's name.
fn start(home: &Path, place: &Place, environment: &[(&str, &str)]) -> (StartedNexus, UnixDatagram) {
    start_with(
        Path::new(env!("CARGO_BIN_EXE_flow-nexus-daemon")),
        home,
        place,
        environment,
    )
}

fn start_with(
    daemon: &Path,
    home: &Path,
    place: &Place,
    environment: &[(&str, &str)],
) -> (StartedNexus, UnixDatagram) {
    let file = place_file(home, &place.place_name.0);
    file.write_place(place).expect("the place file is written");
    std::fs::write(
        file.path
            .with_file_name(flow_nexus::place::NATIVE_PROMPT_RECEIPT_WAIT_FILE),
        "1000",
    )
    .expect("the typed launch wait is written");
    start_named_with(daemon, home, &place.place_name.0, environment)
}

/// Starts the Nexus with the place name alone, whatever its place file
/// holds or whether there is one.
fn start_named(
    home: &Path,
    place_name: &str,
    environment: &[(&str, &str)],
) -> (StartedNexus, UnixDatagram) {
    start_named_with(
        Path::new(env!("CARGO_BIN_EXE_flow-nexus-daemon")),
        home,
        place_name,
        environment,
    )
}

/// The same ready handshake for a retained predecessor binary in a disposable place.
fn start_named_with(
    daemon: &Path,
    home: &Path,
    place_name: &str,
    environment: &[(&str, &str)],
) -> (StartedNexus, UnixDatagram) {
    let notify_directory = fixture_directory().expect("notify directory");
    let notify_path = notify_directory.path().join("notify.sock");
    let notify = UnixDatagram::bind(&notify_path).expect("the notify socket binds");
    notify
        .set_read_timeout(Some(EVENT_WAIT))
        .expect("the notify socket gives up eventually");
    let mut command = Command::new(daemon);
    command
        .env_clear()
        .env("HOME", home)
        .env("NOTIFY_SOCKET", &notify_path)
        .stderr(Stdio::piped());
    for (name, value) in environment {
        command.env(name, value);
    }
    let child = command
        .arg(place_name)
        .spawn()
        .expect("flow-nexus spawns with its place's name");
    (
        StartedNexus {
            child: Some(child),
            _notify: notify_directory,
        },
        notify,
    )
}

/// Starts the Nexus and returns once it announced READY=1: both sockets
/// bound.
fn start_ready(home: &Path, place: &Place, environment: &[(&str, &str)]) -> StartedNexus {
    ready(start(home, place, environment))
}

/// Waits for the started Nexus's READY=1.
fn ready((mut nexus, notify): (StartedNexus, UnixDatagram)) -> StartedNexus {
    let mut message = [0_u8; 64];
    match notify.recv(&mut message) {
        Ok(length) => assert_eq!(&message[..length], b"READY=1"),
        Err(error) => {
            let _ = nexus.child().kill();
            let mut stderr = String::new();
            if let Some(mut pipe) = nexus.child().stderr.take() {
                let _ = pipe.read_to_string(&mut stderr);
            }
            panic!("flow-nexus announced no readiness ({error}): {stderr}");
        }
    }
    nexus
}

fn endpoint(name: &str, home: &Path) -> meta_signal_flow::CodexEndpoint {
    meta_signal_flow::CodexEndpoint {
        client_path: flow_ethos::ClientPath(format!("/opt/{name}-client")),
        home: flow_ethos::Home(home.join(name).to_string_lossy().into_owned()),
        control_socket_path: flow_ethos::ControlSocketPath(
            home.join(name)
                .join("control.sock")
                .to_string_lossy()
                .into_owned(),
        ),
        model_name_vector: vec![flow_ethos::ModelName(format!("{name}-model"))],
    }
}

fn configuration(home: &Path) -> meta_signal_flow::ConfigureNexus {
    meta_signal_flow::ConfigureNexus {
        source_root: flow_ethos::SourceRoot(home.join("source").to_string_lossy().into_owned()),
        first_codex_endpoint: endpoint("stable", home),
        second_codex_endpoint: endpoint("next", home),
        harness_profiles: flow_ethos::HarnessProfiles(vec![meta_signal_flow::HarnessProfile {
            harness_kind: signal_flow::HarnessKind::Codex,
            command_sigil_vector: vec![flow_ethos::CommandSigil("/".into())],
            interrupt_keys: flow_ethos::InterruptKeys(vec![flow_ethos::KeyName("esc".into())]),
            submit_keys: flow_ethos::SubmitKeys(Vec::new()),
        }]),
        meta_aspects: flow_ethos::MetaAspects(vec![
            flow_ethos::Aspect::Psyche,
            flow_ethos::Aspect::Mind,
        ]),
        message_nexus_path_option: Some(flow_ethos::MessageNexusPath("/run/message.sock".into())),
        message_nexus_binary_option: Some(flow_ethos::MessageNexusBinary(
            "/opt/message-nexus".into(),
        )),
        curriculum_nexus_path: meta_signal_flow::CurriculumNexusPath(
            "/fixture/curriculum.sock".into(),
        ),
        lease: flow_ethos::Lease(60),
        presentation_prompt_option: None,
        herdr_session_name: signal_flow::HerdrSessionName("fixture-session".into()),
        herdr_config_root: meta_signal_flow::HerdrConfigRoot(
            home.join("herdr-config").to_string_lossy().into_owned(),
        ),
    }
}

/// A memory in the place's State holding a Nexus declaration, written in
/// this process: this build carries no configuration of its own.
fn configured(place: &Place, home: &Path) {
    flow_nexus::store::ConfigurationOnlyStore::open(&place.store())
        .expect("a new configuration-only store opens")
        .configure_change(meta_signal_flow::ConfigurationChange::Nexus(configuration(
            home,
        )))
        .expect("the Nexus configuration commits");
}

fn write_meta(peer: &mut UnixStream, query: &meta_signal_flow::Input) {
    use signal::Contracted;
    peer.write_frame(
        &rkyv::to_bytes::<rkyv::rancor::Error>(&meta_signal_flow::Input::greeting())
            .expect("greeting encodes"),
    )
    .expect("greeting written");
    let receipt = rkyv::from_bytes::<signal::HandshakeReceipt, rkyv::rancor::Error>(
        &peer.read_frame().expect("greeting receipt"),
    )
    .expect("receipt decodes");
    assert_eq!(
        receipt,
        signal::HandshakeReceipt::Greeted(meta_signal_flow::Input::contract_digest())
    );
    let bytes = rkyv::to_bytes::<rkyv::rancor::Error>(query).expect("meta query encodes");
    peer.write_frame(&bytes).expect("meta query written");
}

fn read_meta(peer: &mut UnixStream) -> meta_signal_flow::Output {
    rkyv::from_bytes::<meta_signal_flow::Output, rkyv::rancor::Error>(
        &peer.read_frame().expect("meta response"),
    )
    .expect("meta response decodes")
}

fn meta_call(place: &Place, query: &meta_signal_flow::Input) -> meta_signal_flow::Output {
    let mut peer = UnixStream::connect(place.meta_socket()).expect("the meta socket listens");
    peer.set_read_timeout(Some(EVENT_WAIT)).unwrap();
    write_meta(&mut peer, query);
    read_meta(&mut peer)
}

fn metaflows_listed(place: &Place) -> bool {
    let mut ordinary =
        UnixStream::connect(place.ordinary_socket()).expect("the ordinary socket listens");
    // Every ordinary connection greets first.
    {
        use signal_flow::Contracted;
        ordinary
            .write_frame(
                &rkyv::to_bytes::<rkyv::rancor::Error>(&signal_flow::Input::greeting())
                    .expect("greeting encodes"),
            )
            .expect("greeting written");
        let receipt = rkyv::from_bytes::<signal_flow::HandshakeReceipt, rkyv::rancor::Error>(
            &ordinary.read_frame().expect("greeting receipt"),
        )
        .expect("receipt decodes");
        assert_eq!(
            receipt,
            signal_flow::HandshakeReceipt::Greeted(signal_flow::Input::contract_digest())
        );
    }
    ordinary
        .write_query(&signal_flow::Input::Metaflows)
        .expect("Metaflows written");
    matches!(
        ordinary.read_response().expect("Metaflows answered"),
        signal_flow::Output::Listed(_)
    )
}

#[test]
fn two_places_serve_disjoint_sockets_and_memory() {
    let home_a = fixture_directory().expect("home A");
    let home_b = fixture_directory().expect("home B");
    let runtime_a = fixture_directory().expect("runtime A");
    let runtime_b = fixture_directory().expect("runtime B");
    let state_a = fixture_directory().expect("state A");
    let state_b = fixture_directory().expect("state B");
    let place_a = declared(runtime_a.path(), state_a.path());
    let place_b = declared(runtime_b.path(), state_b.path());
    configured(&place_a, home_a.path());
    configured(&place_b, home_b.path());

    let _nexus_a = start_ready(home_a.path(), &place_a, &[]);
    let _nexus_b = start_ready(home_b.path(), &place_b, &[]);
    for place in [&place_a, &place_b] {
        assert!(metaflows_listed(place));
    }
    let configuration_of =
        |place: &Place| match meta_call(place, &meta_signal_flow::Input::Configuration) {
            meta_signal_flow::Output::Configuration(configuration) => configuration,
            other => panic!("the place returns its Configuration, not {other:?}"),
        };
    assert_eq!(
        configuration_of(&place_a).configured_nexus.0.source_root.0,
        home_a.path().join("source").to_string_lossy()
    );
    assert_eq!(
        configuration_of(&place_b).configured_nexus.0.source_root.0,
        home_b.path().join("source").to_string_lossy()
    );
    assert_eq!(place_a.store(), state_a.path().join("flow.sema"));
    assert!(place_a.store().exists());
    assert!(place_b.store().exists());
    assert_eq!(
        place_a.ordinary_socket(),
        runtime_a.path().join("nexus/main/flow.sock")
    );
}

/// Under systemd's Type=notify the Nexus sends READY=1 to $NOTIFY_SOCKET,
/// and only once its sockets are bound: when the message arrives, each
/// socket accepts a connection and the ordinary one answers. The test waits
/// on the message itself, never re-trying a connection.
#[test]
fn the_nexus_notifies_readiness_only_after_its_socket_is_bound() {
    let home = fixture_directory().expect("temporary home");
    let runtime = fixture_directory().expect("temporary runtime directory");
    let state = fixture_directory().expect("dedicated state directory");
    let place = declared(runtime.path(), state.path());
    configured(&place, home.path());
    let _nexus = start_ready(home.path(), &place, &[]);
    UnixStream::connect(place.meta_socket()).expect("the meta socket listens at readiness");
    assert!(metaflows_listed(&place));
}

/// A Configure applied to a running Nexus takes effect without a restart,
/// and a subscription on the meta socket sees it: the configuration on
/// open, then the replaced value once it is committed.
#[test]
fn a_configure_applied_to_a_running_nexus_takes_effect_without_a_harness_reset() {
    let home = fixture_directory().expect("temporary home");
    let runtime = fixture_directory().expect("temporary runtime directory");
    let state = fixture_directory().expect("dedicated state directory");
    let place = declared(runtime.path(), state.path());
    configured(&place, home.path());
    let nexus = start_ready(home.path(), &place, &[]);

    let mut subscription =
        UnixStream::connect(place.meta_socket()).expect("the meta socket listens");
    subscription
        .set_read_timeout(Some(EVENT_WAIT))
        .expect("the subscription gives up eventually");
    write_meta(
        &mut subscription,
        &meta_signal_flow::Input::ObserveConfiguration,
    );
    let meta_signal_flow::Output::Configuration(first) = read_meta(&mut subscription) else {
        panic!("the subscription opens with the configuration")
    };
    assert_eq!(
        first.configured_nexus,
        meta_signal_flow::ConfiguredNexus(configuration(home.path()))
    );

    let mut replaced = configuration(home.path());
    replaced.source_root =
        flow_ethos::SourceRoot(home.path().join("elsewhere").to_string_lossy().into_owned());
    replaced.first_codex_endpoint.model_name_vector =
        vec![flow_ethos::ModelName("stable-model-2".into())];
    assert_eq!(
        meta_call(
            &place,
            &meta_signal_flow::Input::Configure(meta_signal_flow::ConfigurationChange::Nexus(
                replaced.clone()
            ))
        ),
        meta_signal_flow::Output::Configured(meta_signal_flow::ConfigurationChange::Nexus(
            replaced.clone()
        ))
    );
    let meta_signal_flow::Output::Configuration(second) = read_meta(&mut subscription) else {
        panic!("the subscription sees the change")
    };
    assert_eq!(second.configured_nexus.0, replaced);
    // The same Nexus, never restarted, answers with the replaced value.
    let meta_signal_flow::Output::Configuration(now) =
        meta_call(&place, &meta_signal_flow::Input::Configuration)
    else {
        panic!("the running Nexus answers its Configuration")
    };
    assert_eq!(now.configured_nexus.0, replaced);
    drop(subscription);
    assert!(nexus.terminate().success());
}

/// Nothing in the environment configures the Nexus: FLOW_ variables, the
/// earlier FLOW_HOOK among them, change neither its memory nor its hook.
#[test]
fn environment_overrides_do_not_replace_the_explicit_configuration() {
    let home = fixture_directory().expect("temporary home");
    let runtime = fixture_directory().expect("temporary runtime directory");
    let state = fixture_directory().expect("dedicated state directory");
    let place = declared(runtime.path(), state.path());
    configured(&place, home.path());
    let nexus = start_ready(
        home.path(),
        &place,
        &[
            ("FLOW_SOURCE_ROOT", "/srv/elsewhere"),
            ("FLOW_CODEX_STABLE_CLIENT", "/opt/elsewhere-client"),
            ("FLOW_HOOK", "/opt/elsewhere/flow-hook"),
            ("XDG_RUNTIME_DIR", "/run/elsewhere"),
        ],
    );
    let meta_signal_flow::Output::Configuration(snapshot) =
        meta_call(&place, &meta_signal_flow::Input::Configuration)
    else {
        panic!("the running Nexus answers its Configuration")
    };
    assert_eq!(
        snapshot.configured_nexus,
        meta_signal_flow::ConfiguredNexus(configuration(home.path()))
    );
    assert_eq!(
        snapshot.configured_harness_hook,
        meta_signal_flow::ConfiguredHarnessHook(
            meta_signal_flow::HarnessHookConfiguration::Unconfigured
        )
    );
    assert!(metaflows_listed(&place));
    assert!(nexus.terminate().success());
    assert!(
        !home.path().join(".local/state/flow/flow.sema").exists(),
        "FLOW_ variables and defaults do not redirect the place's memory"
    );
}

fn recovery_flag(store: &Path) -> u8 {
    std::fs::read(store)
        .expect("store bytes read")
        .get(9)
        .map_or(0, |god| god & 2)
}

/// A stale socket at `socket`: one that never listened, so it is refused at
/// once, whatever child of a concurrent test still holds its descriptor.
fn plant_stale_socket(socket: &Path) {
    std::fs::create_dir_all(socket.parent().expect("socket directory")).expect("directory");
    plant_unlistened_socket(socket);
    assert!(
        UnixStream::connect(socket).is_err(),
        "{} is stale",
        socket.display()
    );
}

#[test]
fn sigterm_stops_the_daemon_and_closes_its_store_cleanly() {
    let home = fixture_directory().expect("temporary home");
    let runtime = fixture_directory().expect("temporary runtime directory");
    let state = fixture_directory().expect("dedicated state directory");
    let place = declared(runtime.path(), state.path());
    let store = place.store();
    configured(&place, home.path());
    plant_stale_socket(&place.ordinary_socket());
    plant_stale_socket(&place.meta_socket());

    let nexus = start_ready(home.path(), &place, &[]);
    assert!(metaflows_listed(&place), "answered past the stale socket");
    assert_eq!(recovery_flag(&store), 2, "a running writer holds the flag");

    assert!(nexus.terminate().success());
    assert_eq!(recovery_flag(&store), 0, "the store closed cleanly");
    redb::ReadOnlyDatabase::open(&store).expect("read-only recognition opens");
    flow_nexus::store::ConfigurationOnlyStore::open(&store).expect("the store is recognized");
    assert!(!place.ordinary_socket().exists());
    assert!(!place.meta_socket().exists());
}

#[test]
fn a_live_nexus_socket_is_never_taken_over() {
    let home = fixture_directory().expect("temporary home");
    let runtime = fixture_directory().expect("temporary runtime directory");
    let state = fixture_directory().expect("dedicated state directory");
    let other_state = fixture_directory().expect("second state directory");
    let place = declared(runtime.path(), state.path());
    configured(&place, home.path());
    let _nexus = start_ready(home.path(), &place, &[]);

    // A second Nexus at the same Runtime, with memory of its own.
    let intruding = Place {
        state: flow_nexus::place::State(other_state.path().to_string_lossy().into_owned()),
        ..place.clone()
    };
    configured(&intruding, home.path());
    let (intruder, _notify) = start(home.path(), &intruding, &[]);
    assert!(
        !intruder.exit().success(),
        "a live socket is refused, and the intruder exits"
    );
    assert!(metaflows_listed(&place), "the live Nexus still answers");
}

/// A place whose Runtime or State is absent is refused: the Nexus exits
/// without serving and makes neither directory. The wait for the exit is
/// bounded by EVENT_WAIT; a Nexus that made its place and served instead
/// fails the test there.
#[test]
fn a_nexus_whose_place_is_absent_is_refused_and_makes_nothing() {
    let home = fixture_directory().expect("temporary home");
    let runtime = fixture_directory().expect("temporary runtime root");
    let state = fixture_directory().expect("dedicated state directory");
    let place = place(runtime.path(), state.path());
    configured(&place, home.path());
    let (nexus, _notify) = start(home.path(), &place, &[]);
    assert!(!nexus.exit().success(), "an absent Runtime is refused");
    assert!(!runtime.path().join("nexus").exists(), "no Runtime is made");

    let state_root = fixture_directory().expect("state root");
    let absent_state = state_root.path().join("nexus/main");
    let place = declared(runtime.path(), state.path());
    let place = Place {
        state: flow_nexus::place::State(absent_state.to_string_lossy().into_owned()),
        ..place
    };
    let (nexus, _notify) = start(home.path(), &place, &[]);
    assert!(!nexus.exit().success(), "an absent State is refused");
    assert!(
        !state_root.path().join("nexus").exists(),
        "no State is made"
    );
    assert!(
        std::fs::read_dir(place.runtime_directory())
            .expect("the Runtime stands")
            .next()
            .is_none(),
        "the refused Nexus bound nothing in the Runtime"
    );
}

/// The place is shared with every other Nexus at it: a stopped Nexus
/// removes its own two sockets and nothing else, and both directories stay.
#[test]
fn a_stopped_nexus_removes_only_its_own_sockets() {
    let home = fixture_directory().expect("temporary home");
    let runtime = fixture_directory().expect("temporary runtime directory");
    let state = fixture_directory().expect("dedicated state directory");
    let place = declared(runtime.path(), state.path());
    configured(&place, home.path());
    let others = [
        place.runtime_directory().join("energy.sock"),
        place.runtime_directory().join("energy-translator.sock"),
        place.state_directory().join("energy.rkyv"),
    ];
    for other in &others {
        std::fs::write(other, "another Nexus's").expect("another's file");
    }
    let nexus = start_ready(home.path(), &place, &[]);
    assert!(place.ordinary_socket().exists() && place.meta_socket().exists());
    assert!(nexus.terminate().success());
    assert!(!place.ordinary_socket().exists());
    assert!(!place.meta_socket().exists());
    for other in &others {
        assert_eq!(
            std::fs::read(other).expect("another's file stays"),
            b"another Nexus's"
        );
    }
    assert!(place.runtime_directory().is_dir() && place.state_directory().is_dir());
}

/// A socket bound at `path` that never listened, then closed, as a Nexus
/// that died leaves one: a connection to it is refused, whoever else holds
/// the descriptor.
fn plant_unlistened_socket(path: &Path) {
    use std::os::unix::ffi::OsStrExt;
    // SAFETY: the address is a valid sockaddr_un holding the path within its
    // bounds; the descriptor is closed before return.
    unsafe {
        let descriptor = libc::socket(libc::AF_UNIX, libc::SOCK_STREAM | libc::SOCK_CLOEXEC, 0);
        assert!(descriptor >= 0, "a socket opens");
        let mut address: libc::sockaddr_un = std::mem::zeroed();
        address.sun_family = libc::AF_UNIX as libc::sa_family_t;
        assert!(path.as_os_str().len() < address.sun_path.len());
        for (slot, byte) in address.sun_path.iter_mut().zip(path.as_os_str().as_bytes()) {
            *slot = *byte as libc::c_char;
        }
        let bound = libc::bind(
            descriptor,
            (&raw const address).cast::<libc::sockaddr>(),
            std::mem::size_of::<libc::sockaddr_un>() as libc::socklen_t,
        );
        assert_eq!(bound, 0, "the socket binds at {}", path.display());
        libc::close(descriptor);
    }
}

/// One inotify event on the place's Runtime, as a watching peer reads it.
#[derive(Debug)]
struct RuntimeEvent {
    mask: u32,
    name: String,
    /// For a name moved in: a connection made the moment the event was read.
    connected: Option<bool>,
}

/// Watches `directory` as a peer of the Nexus does, on a thread blocked in
/// read(2): every event is handed over, and on each name moved in a
/// connection is made at once.
fn watch_runtime(directory: &Path) -> mpsc::Receiver<RuntimeEvent> {
    use std::os::unix::ffi::OsStrExt;
    let path = std::ffi::CString::new(directory.as_os_str().as_bytes()).expect("path");
    // SAFETY: inotify_init1 takes no pointer; add_watch reads a
    // zero-terminated path that outlives the call.
    let descriptor = unsafe { libc::inotify_init1(libc::IN_CLOEXEC) };
    assert!(descriptor >= 0, "inotify opens");
    let mask = libc::IN_CREATE
        | libc::IN_MOVED_TO
        | libc::IN_MOVED_FROM
        | libc::IN_ATTRIB
        | libc::IN_DELETE;
    // SAFETY: see above.
    assert!(unsafe { libc::inotify_add_watch(descriptor, path.as_ptr(), mask) } >= 0);
    let directory = directory.to_owned();
    let (sent, events) = mpsc::channel();
    std::thread::spawn(move || {
        let mut buffer = [0_u8; 4096];
        loop {
            // SAFETY: read writes at most the buffer's length into it.
            let length =
                unsafe { libc::read(descriptor, buffer.as_mut_ptr().cast(), buffer.len()) };
            if length <= 0 {
                return;
            }
            let mut at = 0;
            while at < length as usize {
                // SAFETY: the kernel writes whole events; the header is read
                // unaligned from within the bytes read.
                let header = unsafe {
                    std::ptr::read_unaligned(buffer[at..].as_ptr().cast::<libc::inotify_event>())
                };
                let start = at + std::mem::size_of::<libc::inotify_event>();
                let name_bytes = &buffer[start..start + header.len as usize];
                let name = String::from_utf8_lossy(name_bytes)
                    .trim_end_matches('\0')
                    .to_owned();
                at = start + header.len as usize;
                let connected = (header.mask & libc::IN_MOVED_TO != 0)
                    .then(|| UnixStream::connect(directory.join(&name)).is_ok());
                if sent
                    .send(RuntimeEvent {
                        mask: header.mask,
                        name,
                        connected,
                    })
                    .is_err()
                {
                    return;
                }
            }
        }
    });
    events
}

/// A socket appears at its name only listening: each name is moved in,
/// never made, changed or removed in place, and a peer that sees it moved in
/// connects at once. A stale socket at a name from a crash is replaced by
/// the move, with no removal before it, and a leftover temporary name of
/// another process is neither served nor touched.
#[test]
fn each_socket_appears_at_its_name_only_listening() {
    let home = fixture_directory().expect("temporary home");
    let runtime = fixture_directory().expect("temporary runtime directory");
    let state = fixture_directory().expect("dedicated state directory");
    let place = declared(runtime.path(), state.path());
    configured(&place, home.path());
    let names = ["flow.sock", "flow-meta.sock"];
    plant_unlistened_socket(&place.ordinary_socket());
    let leftovers = [".flow.sock.1", ".flow-meta.sock.1"]
        .map(|leftover| place.runtime_directory().join(leftover));
    for leftover in &leftovers {
        plant_unlistened_socket(leftover);
    }
    let events = watch_runtime(place.runtime_directory());
    let nexus = start_ready(home.path(), &place, &[]);

    // Every event up to both names moved in, in the order they came.
    let mut moved_in = Vec::new();
    while moved_in.len() < names.len() {
        let event = events
            .recv_timeout(EVENT_WAIT)
            .expect("the Nexus places its sockets");
        if event.name == "flow-mcp-codex-bindings.json" {
            // The non-socket view has its own published name. Verify that
            // it, too, arrives complete and private; don't treat it as a
            // socket or exempt any otherwise unexpected Runtime name.
            use std::os::unix::fs::PermissionsExt;
            let path = place.runtime_directory().join(&event.name);
            assert_eq!(event.mask & !libc::IN_ISDIR, libc::IN_MOVED_TO);
            assert_eq!(path.metadata().unwrap().permissions().mode() & 0o777, 0o600);
            assert_eq!(std::fs::read_to_string(path).unwrap(), "[]");
            continue;
        }
        if !names.contains(&event.name.as_str()) {
            assert!(
                event.name.starts_with('.')
                    && !leftovers.iter().any(|left| left.ends_with(&event.name)),
                "only the Nexus's own temporary names change beside its sockets: {event:?}"
            );
            continue;
        }
        assert_eq!(
            event.mask & !libc::IN_ISDIR,
            libc::IN_MOVED_TO,
            "a name is only ever moved in: {event:?}"
        );
        assert_eq!(
            event.connected,
            Some(true),
            "listening when moved in: {event:?}"
        );
        moved_in.push(event.name);
    }
    moved_in.sort();
    assert_eq!(moved_in, ["flow-meta.sock", "flow.sock"]);
    assert!(metaflows_listed(&place));
    for leftover in &leftovers {
        assert!(leftover.exists(), "another's leftover stays");
        assert!(
            UnixStream::connect(leftover).is_err(),
            "a leftover is never served"
        );
    }
    let mut runtime_names = std::fs::read_dir(place.runtime_directory())
        .expect("the Runtime reads")
        .map(|entry| {
            entry
                .expect("an entry")
                .file_name()
                .to_string_lossy()
                .into_owned()
        })
        .collect::<Vec<_>>();
    runtime_names.sort();
    assert_eq!(
        runtime_names,
        [
            ".flow-meta.sock.1",
            ".flow.sock.1",
            "flow-mcp-codex-bindings.json",
            "flow-meta.sock",
            "flow.sock"
        ],
        "no temporary name of the Nexus's own is left"
    );
    assert!(nexus.terminate().success());
    assert!(!place.ordinary_socket().exists() && !place.meta_socket().exists());
    assert!(
        !place
            .runtime_directory()
            .join("flow-mcp-codex-bindings.json")
            .exists()
    );
    assert!(leftovers.iter().all(|leftover| leftover.exists()));
}

/// The child's exit and what it wrote to stderr.
fn refusal(nexus: StartedNexus) -> (ExitStatus, String) {
    let mut nexus = nexus;
    let mut stderr = String::new();
    let pipe = nexus.child().stderr.take();
    let status = nexus.exit();
    if let Some(mut pipe) = pipe {
        let _ = pipe.read_to_string(&mut stderr);
    }
    (status, stderr)
}

#[test]
fn a_fresh_place_serves_and_persists_its_typed_model_effort_over_matched_meta() {
    use flow_ethos::Model;
    use meta_signal_flow::{
        AstraEffort, ConfigurationChange, ConfigureModel, Effort, Input, ModelEffortRange, Native,
        Output,
    };

    let home = fixture_directory().unwrap();
    let runtime = fixture_directory().unwrap();
    let state = fixture_directory().unwrap();
    let place = declared(runtime.path(), state.path());
    let daemon = start_ready(home.path(), &place, &[]);
    let configure = |change: ConfigurationChange| meta_call(&place, &Input::Configure(change));
    assert!(matches!(
        meta_call(&place, &Input::Configuration),
        Output::Unconfigured
    ));

    let query = Input::InspectModelEffort(Model::Astra);
    assert!(matches!(meta_call(&place, &query), Output::Refused(_)));
    let nexus = ConfigurationChange::Nexus(configuration(home.path()));
    assert_eq!(configure(nexus.clone()), Output::Configured(nexus));
    let wanted = ConfigureModel {
        model: Model::Astra,
        native: Native("gpt-6.3-astra".into()),
    };
    let models = ConfigurationChange::Models(vec![wanted.clone()]);
    assert_eq!(configure(models.clone()), Output::Configured(models));
    let Output::ModelEffortInspected(seeded) = meta_call(&place, &query) else {
        panic!("the configured model reads back");
    };
    assert_eq!(seeded.native, wanted.native);
    assert!(
        seeded
            .effort_vector
            .contains(&Effort::Astra(AstraEffort::Medium))
    );
    let declared = ModelEffortRange {
        model: Model::Astra,
        native: wanted.native.clone(),
        effort_vector: vec![
            Effort::Astra(AstraEffort::High),
            Effort::Astra(AstraEffort::Medium),
        ],
    };
    let set = ConfigurationChange::ModelWithEfforts(declared.clone());
    assert_eq!(configure(set.clone()), Output::Configured(set));
    assert_eq!(
        meta_call(&place, &query),
        Output::ModelEffortInspected(declared.clone())
    );
    assert!(daemon.terminate().success());

    let reopened = start_ready(home.path(), &place, &[]);
    let Output::Configuration(snapshot) = meta_call(&place, &Input::Configuration) else {
        panic!("the exact typed declarations reopen on a fresh-place store");
    };
    assert_eq!(snapshot.configured_models.0, vec![wanted]);
    assert_eq!(
        meta_call(&place, &query),
        Output::ModelEffortInspected(declared)
    );
    assert!(reopened.terminate().success());
}

/// A new memory: the Nexus makes it empty, starts unconfigured, binds and
/// announces readiness, answers Unconfigured, and is configured by the
/// replay over its meta socket, taking each Configure as it commits.
#[test]
fn a_new_memory_starts_unconfigured_and_is_configured_over_the_meta_socket() {
    let home = fixture_directory().expect("temporary home");
    let runtime = fixture_directory().expect("temporary runtime directory");
    let state = fixture_directory().expect("dedicated state directory");
    let place = declared(runtime.path(), state.path());
    assert!(!place.store().exists());

    let nexus = start_ready(home.path(), &place, &[]);
    assert!(place.store().exists(), "the new memory is made");
    assert_eq!(
        meta_call(&place, &meta_signal_flow::Input::Configuration),
        meta_signal_flow::Output::Unconfigured
    );
    let mut relative = configuration(home.path());
    relative.herdr_session_name = signal_flow::HerdrSessionName("not/a-session".into());
    assert!(matches!(
        meta_call(
            &place,
            &meta_signal_flow::Input::Configure(meta_signal_flow::ConfigurationChange::Nexus(
                relative
            )),
        ),
        meta_signal_flow::Output::ConfigureRefused(_),
    ));
    assert_eq!(
        meta_call(&place, &meta_signal_flow::Input::Configuration),
        meta_signal_flow::Output::Unconfigured,
        "an invalid Herdr session cannot become the initial configuration",
    );
    assert_eq!(
        meta_call(
            &place,
            &meta_signal_flow::Input::Configure(meta_signal_flow::ConfigurationChange::Nexus(
                configuration(home.path())
            ))
        ),
        meta_signal_flow::Output::Configured(meta_signal_flow::ConfigurationChange::Nexus(
            configuration(home.path())
        ))
    );
    let mut relative = configuration(home.path());
    relative.herdr_session_name = signal_flow::HerdrSessionName("..".into());
    assert!(
        matches!(
            meta_call(
                &place,
                &meta_signal_flow::Input::Configure(meta_signal_flow::ConfigurationChange::Nexus(
                    relative
                )),
            ),
            meta_signal_flow::Output::ConfigureRefused(_)
        ),
        "an invalid replacement may not disturb the configured session"
    );
    let meta_signal_flow::Output::Configuration(now) =
        meta_call(&place, &meta_signal_flow::Input::Configuration)
    else {
        panic!("the configured Nexus answers its Configuration")
    };
    assert_eq!(now.configured_nexus.0, configuration(home.path()));
    assert!(metaflows_listed(&place));
    assert!(nexus.terminate().success());

    // A memory that exists keeps its configuration across a start.
    let nexus = start_ready(home.path(), &place, &[]);
    let meta_signal_flow::Output::Configuration(kept) =
        meta_call(&place, &meta_signal_flow::Input::Configuration)
    else {
        panic!("the restarted Nexus answers its Configuration")
    };
    assert_eq!(kept.configured_nexus.0, configuration(home.path()));
    assert!(nexus.terminate().success());
}

/// With no place file the Nexus is refused, naming the file: the place is
/// held by the place file alone, so the standard runtime and state
/// directories, where they would lay a place, are not read, and nothing is
/// made.
#[test]
fn a_place_without_a_place_file_is_refused_naming_the_file_and_nothing_is_made() {
    let home = fixture_directory().expect("temporary home");
    let runtime = fixture_directory().expect("temporary runtime directory");
    let state = fixture_directory().expect("temporary state home");
    let place = declared(runtime.path(), state.path());
    let file = place_file(home.path(), "main");
    assert!(!file.path.exists());
    let (status, stderr) = refusal(
        start_named(
            home.path(),
            "main",
            &[
                ("XDG_RUNTIME_DIR", &runtime.path().to_string_lossy()),
                ("XDG_STATE_HOME", &state.path().to_string_lossy()),
            ],
        )
        .0,
    );
    assert!(!status.success());
    assert!(
        stderr.contains("Missing.") && stderr.contains(&*file.path.to_string_lossy()),
        "{stderr}"
    );
    assert!(!place.store().exists(), "no memory is made");
    assert!(
        std::fs::read_dir(place.runtime_directory())
            .unwrap()
            .next()
            .is_none(),
        "nothing is bound"
    );
}

#[test]
fn the_daemon_requires_a_positive_place_prompt_receipt_wait_before_opening() {
    let home = fixture_directory().expect("temporary home");
    let runtime = fixture_directory().expect("temporary runtime");
    let state = fixture_directory().expect("temporary state");
    let place = declared(runtime.path(), state.path());
    let file = place_file(home.path(), &place.place_name.0);
    file.write_place(&place).unwrap();
    let wait = file
        .path
        .with_file_name(flow_nexus::place::NATIVE_PROMPT_RECEIPT_WAIT_FILE);
    for text in [None, Some("0"), Some("-1"), Some("wrong"), Some("120 1500")] {
        if let Some(text) = text {
            std::fs::write(&wait, text).unwrap();
        }
        let (status, stderr) = refusal(start_named(home.path(), &place.place_name.0, &[]).0);
        assert!(!status.success());
        assert!(stderr.contains(&*wait.to_string_lossy()), "{stderr}");
        assert!(!place.store().exists());
        assert!(
            std::fs::read_dir(place.runtime_directory())
                .unwrap()
                .next()
                .is_none()
        );
    }
}

/// A place file that is not one framed Place of this place's, or holds a
/// relative directory, is refused naming the file, and nothing is made.
#[test]
fn a_place_file_that_is_not_this_place_is_refused_naming_it() {
    let home = fixture_directory().expect("temporary home");
    let runtime = fixture_directory().expect("temporary runtime directory");
    let state = fixture_directory().expect("dedicated state directory");
    let place = declared(runtime.path(), state.path());
    let file = place_file(home.path(), "main");

    let next = Place {
        place_name: PlaceName("next".into()),
        ..place.clone()
    };
    let next_file = place_file(home.path(), "next");
    next_file.write_place(&next).expect("written");
    std::fs::create_dir_all(file.path.parent().unwrap()).unwrap();
    std::fs::rename(&next_file.path, &file.path).unwrap();
    let (status, stderr) = refusal(start_named(home.path(), "main", &[]).0);
    assert!(!status.success());
    assert!(
        stderr.contains("Invalid.") && stderr.contains(&*file.path.to_string_lossy()),
        "{stderr}"
    );

    std::fs::write(&file.path, b"{ main /run /state }").unwrap();
    let (status, stderr) = refusal(start_named(home.path(), "main", &[]).0);
    assert!(!status.success());
    assert!(
        stderr.contains("Undecodable.") && stderr.contains(&*file.path.to_string_lossy()),
        "{stderr}"
    );
    assert!(!place.store().exists(), "no memory is made");
    assert!(
        std::fs::read_dir(place.runtime_directory())
            .unwrap()
            .next()
            .is_none(),
        "nothing is bound"
    );
}

#[test]
fn the_place_datom_round_trips_as_the_shell_writes_it() {
    let place = place(
        Path::new("/run/user/1001"),
        Path::new("/home/li/.local/state/nexus/main"),
    );
    assert_eq!(
        translator::encode(&place),
        "{ main /run/user/1001/nexus/main /home/li/.local/state/nexus/main }"
    );
}

#[path = "fixtures/register_process.rs"]
mod register_process;

/// This is a stopped, synthetic, pre-fence rollback. It must not be read
/// as authority to restore a checkpoint after a native effect or receipt.
#[test]
#[ignore = "requires the exact released 0.97.1 package in FLOW_0971_FIXTURE_PACKAGE"]
fn exact_recovery_format_and_stock_wire_allow_a_pre_fence_rollback() {
    use std::{fs, path::PathBuf};

    let old = PathBuf::from(std::env::var_os("FLOW_0971_FIXTURE_PACKAGE").unwrap());
    assert!(old.is_absolute());
    let old_daemon = old.join("bin/flow-nexus-daemon");
    let scratch = fixture_directory().unwrap();
    let root = scratch.path();
    let home = root.join("home");
    let runtime = root.join("runtime");
    let state = root.join("state");
    let backup = root.join("backups");
    let mut place = declared(&runtime, &state);
    place.place_name = PlaceName("rollback".into());
    place.runtime =
        flow_nexus::place::Runtime(runtime.join("nexus/rollback").to_str().unwrap().into());
    fs::create_dir_all(place.runtime_directory()).unwrap();
    fs::create_dir(&backup).unwrap();

    let file = place_file(&home, "rollback");
    file.write_place(&place).unwrap();
    fs::write(
        file.path
            .parent()
            .unwrap()
            .parent()
            .unwrap()
            .join("flow-nexus.datom"),
        "{ rollback }",
    )
    .unwrap();
    fs::write(
        file.path
            .with_file_name(flow_nexus::place::STORE_BACKUP_DIRECTORY_FILE),
        backup.to_str().unwrap(),
    )
    .unwrap();

    let check_stock = || {
        for (name, query, expected) in [
            ("flow", "Metaflows", "Listed"),
            (
                "flow-meta",
                "ReadQueueDeliveries.{ Mind rollback Sol }",
                "ReadQueueDeliveriesRejected.UnknownAddress",
            ),
        ] {
            let reply = Command::new(old.join("bin").join(name))
                .env_clear()
                .env("HOME", &home)
                .env("XDG_RUNTIME_DIR", &runtime)
                .arg(query)
                .output()
                .unwrap();
            assert!(
                reply.status.success(),
                "{name}: {}",
                String::from_utf8_lossy(&reply.stderr)
            );
            assert!(
                String::from_utf8_lossy(&reply.stdout)
                    .trim_start()
                    .starts_with(expected),
                "{name}: {}",
                String::from_utf8_lossy(&reply.stdout)
            );
        }
    };

    let serving_old = ready(start_with(&old_daemon, &home, &place, &[]));
    // Configure through the stock client's codec and greeting. The current
    // contract's Configuration grew and must not be sent to the old daemon.
    let change = meta_signal_flow::Input::Configure(meta_signal_flow::ConfigurationChange::Nexus(
        configuration(&home),
    ));
    let configured = Command::new(old.join("bin/flow-meta"))
        .env_clear()
        .env("HOME", &home)
        .env("XDG_RUNTIME_DIR", &runtime)
        .arg(change.datomize(vec![]).protosize().compact())
        .output()
        .unwrap();
    assert!(
        configured.status.success()
            && String::from_utf8_lossy(&configured.stdout)
                .trim_start()
                .starts_with("Configured.Nexus"),
        "stock Configure: stdout {:?}, stderr {:?}",
        String::from_utf8_lossy(&configured.stdout),
        String::from_utf8_lossy(&configured.stderr),
    );
    check_stock();
    assert!(serving_old.terminate().success());
    let store = place.store();
    let old_contents = fs::read(&store).unwrap();
    assert!(!old_contents.is_empty());
    let sealed = state.join("fixture-sealed-original.sema");
    fs::copy(&store, &sealed).unwrap();

    let candidate = match std::env::var_os("FLOW_RECOVERY_FIXTURE_PACKAGE") {
        Some(package) => {
            let executable = PathBuf::from(package).join("bin/flow-nexus-daemon");
            assert!(executable.is_absolute());
            ready(start_with(&executable, &home, &place, &[]))
        }
        None => start_ready(&home, &place, &[]),
    };
    check_stock();
    assert!(candidate.terminate().success());
    let migrated = fs::read(&store).unwrap();
    assert_ne!(migrated, old_contents);
    let backups = fs::read_dir(&backup)
        .unwrap()
        .collect::<Result<Vec<_>, _>>()
        .unwrap();
    assert_eq!(backups.len(), 1);
    assert_eq!(fs::read(backups[0].path()).unwrap(), old_contents);

    let (status, _) = refusal(start_with(&old_daemon, &home, &place, &[]).0);
    assert!(
        !status.success(),
        "old daemon must not use the candidate format"
    );
    assert_eq!(
        fs::read(&store).unwrap(),
        migrated,
        "old refusal wrote the store"
    );

    let restored = state.join("fixture-restore-incoming.sema");
    fs::copy(&sealed, &restored).unwrap();
    fs::rename(&restored, &store).unwrap();
    assert_eq!(fs::read(&store).unwrap(), old_contents);
    let rolled_back = ready(start_with(&old_daemon, &home, &place, &[]));
    check_stock();
    assert!(rolled_back.terminate().success());
}

#[path = "fixtures/exact_owner_recovery_codex_daemon.rs"]
mod exact_owner_recovery_codex_daemon;

struct SwitchPlaces {
    home: tempfile::TempDir,
    incumbent: Place,
    successor: Place,
    link: std::path::PathBuf,
    declaration: std::path::PathBuf,
}

impl SwitchPlaces {
    fn new() -> Self {
        let home = fixture_directory().expect("private switch home");
        let place = |name: &str| {
            let place = Place {
                place_name: PlaceName(name.to_owned()),
                runtime: flow_nexus::place::Runtime(home.path().join(name).display().to_string()),
                state: flow_nexus::place::State(
                    home.path()
                        .join(format!("{name}-state"))
                        .display()
                        .to_string(),
                ),
            };
            for path in [place.runtime_directory(), place.state_directory()] {
                std::fs::create_dir(path).unwrap();
            }
            place
        };
        let incumbent = place("a");
        let successor = place("b");
        configured(&incumbent, home.path());
        let declaration = place_file(home.path(), "b")
            .path
            .with_file_name("operator-switch.datom");
        std::fs::create_dir_all(declaration.parent().unwrap()).unwrap();
        std::fs::write(
            &declaration,
            format!(
                "{{ {} {} }}",
                incumbent.store().display(),
                home.path().join("curriculum-b.sock").display()
            ),
        )
        .unwrap();
        let directory = home.path().join("links");
        std::fs::create_dir(&directory).unwrap();
        let link = directory.join("a3b4c5.sock");
        std::os::unix::fs::symlink(incumbent.ordinary_socket(), &link).unwrap();
        Self {
            home,
            incumbent,
            successor,
            link,
            declaration,
        }
    }

    fn a(&self) -> StartedNexus {
        let a = start_ready(self.home.path(), &self.incumbent, &[]);
        use meta_signal_flow::{Input, Output, SocketLinkChange, SocketLinkDirectory};
        assert!(matches!(
            meta_call(
                &self.incumbent,
                &Input::ConfigureSocketLink(SocketLinkChange::Directory(Some(
                    SocketLinkDirectory(self.link.parent().unwrap().display().to_string())
                ))),
            ),
            Output::SocketLinkConfigured(_)
        ));
        a
    }

    fn b(&self) -> StartedNexus {
        start_ready(
            self.home.path(),
            &self.successor,
            &[
                (
                    "FLOW_SWITCH_SUCCESSOR_FILE",
                    self.declaration.to_str().unwrap(),
                ),
                ("FLOW_SWITCH_SUCCESSOR_NODES", "64"),
                ("FLOW_SWITCH_SUCCESSOR_DEPTH", "8"),
            ],
        )
    }

    fn seal(&self) {
        use meta_signal_flow::{Input, MatrixPath, Output, SocketPath};
        assert_eq!(
            meta_call(
                &self.incumbent,
                &Input::Seal(SocketPath(
                    self.successor.ordinary_socket().display().to_string()
                ))
            ),
            Output::Sealed(MatrixPath(self.incumbent.store().display().to_string()))
        );
        assert_eq!(
            std::fs::read_link(&self.link).unwrap(),
            self.successor.ordinary_socket()
        );
    }

    fn ordinary(&self, path: &Path) -> UnixStream {
        use signal_flow::Contracted;
        let mut peer = UnixStream::connect(path).unwrap();
        peer.set_read_timeout(Some(EVENT_WAIT)).unwrap();
        peer.write_frame(
            &rkyv::to_bytes::<rkyv::rancor::Error>(&signal_flow::Input::greeting()).unwrap(),
        )
        .unwrap();
        let greeting = rkyv::from_bytes::<signal::HandshakeReceipt, rkyv::rancor::Error>(
            &peer.read_frame().unwrap(),
        )
        .unwrap();
        assert_eq!(
            greeting,
            signal::HandshakeReceipt::Greeted(signal_flow::Input::contract_digest())
        );
        peer
    }
}

#[test]
fn seal_moves_a_link_and_take_releases_the_waiting_call_on_the_same_image() {
    use meta_signal_flow::{Input, MatrixPath, Output, SocketPath};
    use std::os::unix::fs::MetadataExt;
    let test = SwitchPlaces::new();
    // Bootstrap normally, without the leftover sweep seeing the synthetic
    // link. Configure its directory only once this epoch already serves.
    let _a = test.a();
    let b = test.b();
    assert!(!test.successor.store().exists());
    let before = test.incumbent.store().metadata().unwrap();
    test.seal();
    test.seal(); // Finishing the same seal is not a second Matrix write.
    assert_eq!(
        meta_call(&test.incumbent, &Input::Configuration),
        Output::Moved(SocketPath(
            test.successor.ordinary_socket().display().to_string()
        ))
    );
    let mut straggler = test.ordinary(&test.incumbent.ordinary_socket());
    straggler
        .write_query(&signal_flow::Input::Metaflows)
        .unwrap();
    assert_eq!(
        straggler.read_response().unwrap(),
        signal_flow::Output::Moved(signal_flow::SocketPath(
            test.successor.ordinary_socket().display().to_string()
        ))
    );
    let mut waiting = test.ordinary(&test.link);
    waiting.write_query(&signal_flow::Input::Metaflows).unwrap();
    {
        use flow_nexus::event_wait::AwaitsDescriptors;
        use std::{os::fd::AsFd, time::Instant};
        assert_eq!(
            [waiting.as_fd()].ready(Some(Instant::now())).unwrap(),
            [false]
        );
    }
    assert!(matches!(
        meta_call(
            &test.successor,
            &Input::Take(MatrixPath(test.successor.store().display().to_string()))
        ),
        Output::Refused(_)
    ));
    assert_eq!(
        meta_call(
            &test.successor,
            &Input::Take(MatrixPath(test.incumbent.store().display().to_string()))
        ),
        Output::Taken
    );
    assert!(matches!(
        waiting.read_response().unwrap(),
        signal_flow::Output::Listed(_)
    ));
    let after = test.incumbent.store().metadata().unwrap();
    assert_eq!((after.dev(), after.ino()), (before.dev(), before.ino()));
    assert!(!test.successor.store().exists());
    assert!(!test.declaration.exists());
    assert_eq!(
        std::fs::read_to_string(
            place_file(test.home.path(), "b")
                .path
                .with_extension("matrix")
        )
        .unwrap(),
        test.incumbent.store().to_str().unwrap(),
    );
    assert!(b.terminate().success());
    let _new_b = start_ready(test.home.path(), &test.successor, &[]);
    assert!(metaflows_listed(&test.successor));
    assert!(
        !test.link.exists(),
        "ordinary Boot ran the unheld-link sweep"
    );
}

#[test]
fn an_absent_first_successor_declaration_does_not_create_a_matrix() {
    let test = SwitchPlaces::new();
    std::fs::remove_file(&test.declaration).unwrap();
    let (child, _notify) = start(
        test.home.path(),
        &test.successor,
        &[(
            "FLOW_SWITCH_SUCCESSOR_FILE",
            test.declaration.to_str().unwrap(),
        )],
    );
    let (status, diagnostic) = refusal(child);
    assert!(!status.success());
    assert!(
        diagnostic.contains(&test.declaration.display().to_string()),
        "{diagnostic}"
    );
    assert!(!test.successor.store().exists());
}

#[test]
fn after_an_interrupted_promotion_restart_uses_the_take_and_becomes_ordinary() {
    use meta_signal_flow::{Input, MatrixPath, Output, SwitchRefused_Data};
    let test = SwitchPlaces::new();
    let _a = test.a();
    let b = test.b();
    test.seal();
    let placement = place_file(test.home.path(), "b")
        .path
        .with_extension("matrix");
    // B has already read its place. This obstructs only the write which
    // must happen after durable Take, leaving the operator declaration.
    std::fs::create_dir(&placement).unwrap();
    assert_eq!(
        meta_call(
            &test.successor,
            &Input::Take(MatrixPath(test.incumbent.store().display().to_string()))
        ),
        Output::SwitchRefused(SwitchRefused_Data::TakeUncertain),
    );
    assert!(test.declaration.exists());
    assert!(b.terminate().success());
    std::fs::remove_dir(&placement).unwrap();
    let restarted = test.b();
    assert!(metaflows_listed(&test.successor));
    assert!(!test.declaration.exists());
    assert!(placement.is_file());
    assert!(restarted.terminate().success());
    let _ordinary = start_ready(test.home.path(), &test.successor, &[]);
    assert!(metaflows_listed(&test.successor));
    assert!(!test.successor.store().exists());
}

#[test]
fn a_seal_that_cannot_collect_links_reopens_its_incumbent() {
    use meta_signal_flow::{Input, Output, SocketPath};
    let test = SwitchPlaces::new();
    let _a = test.a();
    let _b = test.b();
    let directory = test.link.parent().unwrap();
    std::fs::remove_file(&test.link).unwrap();
    std::fs::remove_dir(directory).unwrap();
    std::fs::write(directory, "not a link directory").unwrap();
    let result = meta_call(
        &test.incumbent,
        &Input::Seal(SocketPath(
            test.successor.ordinary_socket().display().to_string(),
        )),
    );
    assert!(matches!(result, Output::Refused(_)), "{result:?}");
    assert!(metaflows_listed(&test.incumbent));
    std::fs::remove_file(directory).unwrap();
    std::fs::create_dir(directory).unwrap();
    std::os::unix::fs::symlink(test.incumbent.ordinary_socket(), &test.link).unwrap();
    test.seal();
}

#[test]
fn a_held_matrix_never_announces_unavailable_as_ready() {
    use meta_signal_flow::{Input, Output};
    let test = SwitchPlaces::new();
    let _a = test.a();
    let mut contender = test.successor.clone();
    contender.state = test.incumbent.state.clone();
    let (_b, notify) = start(test.home.path(), &contender, &[]);
    // Once the socket serves its refusal, the startup decision has been made.
    use std::time::Instant;
    let expiry = Instant::now() + EVENT_WAIT;
    let mut peer = loop {
        match UnixStream::connect(contender.meta_socket()) {
            Ok(peer) => break peer,
            Err(error) => {
                assert!(Instant::now() < expiry, "unavailable socket: {error}");
                std::thread::yield_now();
            }
        }
    };
    peer.set_read_timeout(Some(EVENT_WAIT)).unwrap();
    write_meta(&mut peer, &Input::Configuration);
    assert!(matches!(read_meta(&mut peer), Output::Refused(_)));
    notify.set_nonblocking(true).unwrap();
    assert_eq!(
        notify.recv(&mut [0; 64]).unwrap_err().kind(),
        std::io::ErrorKind::WouldBlock
    );
}

#[test]
fn a_never_sealed_matrix_restarts_after_unclean_exit() {
    let test = SwitchPlaces::new();
    let mut a = test.a();
    a.child().kill().unwrap();
    assert!(!a.exit().success());
    let _a = test.a();
    assert!(metaflows_listed(&test.incumbent));
}

#[test]
fn unseal_moves_the_same_links_back_without_a_take() {
    use meta_signal_flow::{Input, Output};
    let test = SwitchPlaces::new();
    let _a = test.a();
    let _b = test.b();
    test.seal();
    assert_eq!(meta_call(&test.incumbent, &Input::Unseal), Output::Unsealed);
    assert_eq!(
        std::fs::read_link(&test.link).unwrap(),
        test.incumbent.ordinary_socket()
    );
    assert!(metaflows_listed(&test.incumbent));
    assert!(!test.successor.store().exists());
}
