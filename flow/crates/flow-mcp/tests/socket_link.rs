//! Exercise the real stdio server twice, using one child and the same exact
//! Codex binding after the link moves between two tagged entrance fixtures.
use flow_mcp_signal::ordinary::{FromFlowId, Reply};
use rkyv::rancor::Error;
use serde_json::{Value, json};
use signal::{Contracted, Handshake};
use signal_flow::{Input, Output, Reached, Sending, VisibleRefusal, VisibleUnknown};
use std::{
    fs,
    io::{BufRead, BufReader, Read, Write},
    os::unix::net::{UnixListener, UnixStream},
    path::PathBuf,
    process::{Child, Command, Stdio},
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

struct Fixture(PathBuf);

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

struct Process(Child);

impl Drop for Process {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

fn frame(peer: &mut UnixStream) -> Vec<u8> {
    let mut length = [0; 4];
    peer.read_exact(&mut length).unwrap();
    let mut bytes = vec![0; u32::from_be_bytes(length) as usize];
    peer.read_exact(&mut bytes).unwrap();
    bytes
}

fn reply(peer: &mut UnixStream, bytes: &[u8]) {
    peer.write_all(&(bytes.len() as u32).to_be_bytes()).unwrap();
    peer.write_all(bytes).unwrap();
}

#[test]
fn the_same_mcp_process_follows_the_link_for_the_exact_calling_thread() {
    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let root = Fixture(std::env::temp_dir().join(format!("flm-{}-{nonce:x}", std::process::id())));
    fs::create_dir(&root.0).unwrap();
    let a = root.0.join("a.sock");
    let b = root.0.join("b.sock");
    let link = root.0.join("831cdf1.sock");
    let native = "019ad2f1-7c3e-7000-8a1b-c2d3e4f5a6b7";
    let view = root.0.join("binding");
    fs::write(&view, json!([[native, "831cdf1"]]).to_string()).unwrap();
    let listeners = [
        UnixListener::bind(&a).unwrap(),
        UnixListener::bind(&b).unwrap(),
    ];
    std::os::unix::fs::symlink(&a, &link).unwrap();
    let mut process = Process(
        Command::new(env!("CARGO_BIN_EXE_flow-mcp"))
            .arg("--socket-links")
            .arg(&root.0)
            .env_clear()
            .env("FLOW_MCP_CODEX_BINDINGS", &view)
            .env("FLOW_ID", "deadbeef")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap(),
    );
    let mut input = process.0.stdin.take().unwrap();
    let mut output = BufReader::new(process.0.stdout.take().unwrap());
    writeln!(
        input,
        "{}",
        json!({"jsonrpc":"2.0","id":"init","method":"initialize","params":{}})
    )
    .unwrap();
    let mut line = String::new();
    output.read_line(&mut line).unwrap();
    let initialized: Value = serde_json::from_str(&line).unwrap();
    assert_eq!(initialized["id"], "init");
    assert_eq!(initialized["result"]["serverInfo"]["name"], "flow-mcp");
    for (index, listener) in listeners.into_iter().enumerate() {
        if index == 1 {
            let staged = root.0.join("repoint");
            std::os::unix::fs::symlink(&b, &staged).unwrap();
            fs::rename(staged, &link).unwrap();
        }
        let datom = if index == 0 {
            "Queues"
        } else {
            "SendSeveral.[ ToOne.{ { Code Recipient } Notice.«first» } ToSeveral.{ [ { Code Absent } { Code Undeclared } ] Notice.«second» } ]"
        };
        writeln!(
            input,
            "{}",
            json!({"jsonrpc":"2.0","id":index,"method":"tools/call",
            "params":{"name":"flow","arguments":{"request":datom},"_meta":{"threadId":native}}})
        )
        .unwrap();
        listener.set_nonblocking(true).unwrap();
        let deadline = Instant::now() + Duration::from_secs(5);
        let mut peer = loop {
            match listener.accept() {
                Ok((peer, _)) => break peer,
                Err(error)
                    if error.kind() == std::io::ErrorKind::WouldBlock
                        && Instant::now() < deadline =>
                {
                    std::thread::yield_now()
                }
                Err(error) => {
                    panic!("MCP call {index} did not connect to expected listener: {error}")
                }
            }
        };
        peer.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
        let greeting = rkyv::from_bytes::<Handshake, Error>(&frame(&mut peer)).unwrap();
        assert_eq!(greeting, FromFlowId::greeting());
        reply(
            &mut peer,
            &rkyv::to_bytes::<Error>(&FromFlowId::receipt(&greeting)).unwrap(),
        );
        let request = rkyv::from_bytes::<FromFlowId, Error>(&frame(&mut peer)).unwrap();
        assert_eq!(request.flow_id.0, "831cdf1");
        let (output_value, expected_text) = if index == 0 {
            assert_eq!(request.input, Input::Queues);
            (Output::Queues(vec![]), "Queues.[]")
        } else {
            let Input::SendSeveral(sends) = request.input else {
                panic!("MCP did not send the batch input");
            };
            let [Sending::ToOne(first), Sending::ToSeveral(rest)] = sends.as_slice() else {
                panic!("MCP did not retain the written sending shapes");
            };
            let code = |domain: &str| {
                use flow_ethos::OpenEnum;
                flow_ethos::Faculty {
                    role: flow_ethos::Role::Code,
                    domain: flow_ethos::Domain::named(domain, ())
                        .expect("a fixture domain is a variant name"),
                }
            };
            assert_eq!(first.faculty, code("Recipient"));
            assert_eq!(rest.faculty_vector, [code("Absent"), code("Undeclared")]);
            (
                Output::SentSeveral(vec![
                    Reached::Sent(flow_ethos::RequestId("k7ph".into())),
                    Reached::Down(code("Absent")),
                    Reached::Refused(VisibleRefusal::Unknown(VisibleUnknown::Faculty(code(
                        "Undeclared",
                    )))),
                ]),
                "SentSeveral.[ Sent.k7ph Down.{ Code Absent } Refused.Unknown.Faculty.{ Code Undeclared } ]",
            )
        };
        let body = Reply::Answered(output_value);
        reply(&mut peer, &rkyv::to_bytes::<Error>(&body).unwrap());
        let mut line = String::new();
        output.read_line(&mut line).unwrap();
        let result: Value = serde_json::from_str(&line).unwrap();
        assert_eq!(result["id"], index);
        assert_eq!(result["result"]["content"][0]["text"], expected_text);
    }
    assert!(
        process.0.try_wait().unwrap().is_none(),
        "same MCP process kept running"
    );
}
