#!/usr/bin/env python3
"""Native OpenCode 2.x witness; run only in a private loopback network
namespace. No host accounts, model network, Flow daemon or Herdr required.
The wrapper observes the TUI invocation and hands its generated local-server
credential straight to the in-process API oracle; it never logs or stores it.
"""
import argparse
import base64
import http.server
import json
import os
from pathlib import Path
import pty
import secrets
import shutil
import signal
import socket
import subprocess
import sys
import tempfile
import termios
import threading
import time
import urllib.request


def until(observe, description, timeout=30):
    end = time.monotonic() + timeout
    while time.monotonic() < end:
        result = observe()
        if result:
            return result
        time.sleep(.1)
    raise AssertionError("no " + description)


class Upstream(http.server.BaseHTTPRequestHandler):
    def log_message(self, *args):
        pass

    def do_POST(self):
        try:
            body = json.loads(self.rfile.read(int(self.headers["Content-Length"])))
            self.server.requests.append(body)
            if any(msg.get("role") == "user" and self.server.hold in json.dumps(msg.get("content"))
                   for msg in body.get("messages", [])):
                self.server.streaming.set()
                self.server.release.wait(15)
                return  # canceled request; do not supply any assistant content
            self.send_response(200)
            self.send_header("Content-Type", "text/event-stream")
            self.end_headers()
            choices = [({"role": "assistant", "content": self.server.reply}, None), ({}, "stop")]
            for delta, finish in choices:
                event = {"id": "chatcmpl-fixture", "object": "chat.completion.chunk", "created": 1,
                         "model": "fixture-model", "choices": [{"index": 0, "delta": delta, "finish_reason": finish}]}
                self.wfile.write(b"data: " + json.dumps(event).encode() + b"\n\n")
            self.wfile.write(b"data: [DONE]\n\n")
        except BrokenPipeError:
            pass


def script(path, source):
    path.write_text("#!" + sys.executable + "\n" + source)
    path.chmod(0o700)


def fixture(args, root, upstream):
    local_http = urllib.request.build_opener(urllib.request.ProxyHandler({}))
    node = shutil.which("node")
    project = root / "project"
    configs = root / "configs"
    for directory in (project, configs, root/"home", root/"runtime"):
        directory.mkdir(mode=0o700)
    session = "ses_" + secrets.token_hex(6) + secrets.token_hex(7)
    prompt = "fixture-user-" + secrets.token_hex(8)
    system = "fixture-system-" + secrets.token_hex(8)
    with socket.socket(socket.AF_UNIX) as observer:
        observer.bind(str(root/"observer"))
        observer.listen()
        observer.settimeout(.2)
        wrapper = root / "observed-opencode"
        script(wrapper, """import json, os, socket, sys
args = sys.argv[1:]
if '--server' in args:
    with socket.socket(socket.AF_UNIX) as s:
        s.connect(os.environ['FIXTURE_OBSERVER'])
        s.sendall(json.dumps([args, os.environ['OPENCODE_PASSWORD']]).encode())
os.execv(os.environ['FIXTURE_OPENCODE'], [os.environ['FIXTURE_OPENCODE'], *args])
""")
        hook = root / "observed-hook"
        script(hook, """import json, os, sys
event = json.load(sys.stdin)
if sys.argv[1:] != ['fixture-hook-configuration']: sys.exit(1)
with open(__file__ + '.events', 'a') as log:
    print(json.dumps(event), file=log)
""")
        env = {"PATH": os.environ["PATH"], "HOME": str(root/"home"), "TERM": "xterm-256color",
               "XDG_CONFIG_HOME": str(root/"xdg-config"), "XDG_DATA_HOME": str(root/"data"),
               "XDG_RUNTIME_DIR": str(root/"runtime"), "XDG_CACHE_HOME": str(root/"cache"),
               "XDG_STATE_HOME": str(root/"state"), "FIXTURE_OPENCODE": str(args.executable.resolve()),
               "FIXTURE_OBSERVER": str(root/"observer"), "FIXTURE_LOCAL_ROUTE": "test-only"}
        # Only the synthetic provider is in the project. The agent, system
        # and variant must come from the actual adapter, not this fixture.
        (project/"opencode.json").write_text(json.dumps({"providers": {"fixture": {
            "package": "@opencode/ai/providers/openai-compatible", "env": ["FIXTURE_LOCAL_ROUTE"],
            "settings": {"baseURL": f"http://127.0.0.1:{upstream.server_port}/v1"},
            "models": {"fixture-model": {"variants": [{"id": "high", "body": {"reasoning_effort": "high"}}]}}
        }}}))
        plan = {"executable": str(wrapper), "directory": str(project), "configurationRoot": str(configs),
                "session": session, "agent": "fixture-agent", "model": "fixture/fixture-model", "effort": "high",
                "systemPrompt": system, "hook": str(hook), "hookConfiguration": "fixture-hook-configuration",
                "startupTimeoutMs": 30000, "shutdownTimeoutMs": 2000, "retryIntervalMs": 100, "autoApprove": False}
        launch = root / "plan.json"
        launch.write_text(json.dumps(plan))
        command = [str(args.adapter)] if args.adapter else [node, str(Path(__file__).resolve().parents[2]/"launcher/opencode/adapter.mjs")]
        previous = None
        for incarnation in (1, 2):
            master, slave = pty.openpty()
            termios.tcsetwinsize(slave, (40, 140))
            proc = subprocess.Popen([*command, str(launch)], cwd=project, env=env, stdin=slave, stdout=slave,
                                    stderr=slave, start_new_session=True)
            os.close(slave)
            render = bytearray()

            def drain():
                try:
                    while True:
                        data = os.read(master, 8192)
                        if not data:
                            return
                        render.extend(data)
                        if len(render) > 1 << 20:
                            del render[:len(render) - (1 << 20)]
                except OSError:
                    return
            reader = threading.Thread(target=drain, daemon=True)
            reader.start()
            try:
                def attached():
                    if proc.poll() is not None:
                        # Only allow the adapter's own non-sensitive diagnostic.
                        diagnostics = [line for line in bytes(render).splitlines() if line.startswith(b"flow-opencode-adapter: ")]
                        raise AssertionError("adapter exited before TUI: " + (diagnostics[-1][:180].decode(errors="replace") if diagnostics else str(proc.returncode)))
                    try:
                        conn, _ = observer.accept()
                    except socket.timeout:
                        return None
                    with conn, conn.makefile("rb") as f:
                        return json.load(f)
                argv, credential = until(attached, "TUI invocation", 35)
                assert argv[argv.index("--session")+1] == session and "--prompt" not in argv and "--auto" not in argv
                origin = argv[argv.index("--server")+1]
                assert origin.startswith("http://127.0.0.1:")
                authorization = "Basic " + base64.b64encode(("opencode:" + credential).encode()).decode()

                def api(route, body=None):
                    req = urllib.request.Request(origin + "/api/" + route, headers={
                        "Authorization": authorization, "Content-Type": "application/json"},
                        data=json.dumps(body).encode() if body is not None else None)
                    with local_http.open(req, timeout=8) as res:
                        return json.load(res)

                def messages():
                    return api("session/" + session + "/message")["data"]

                def hooks():
                    path = root/"observed-hook.events"
                    return [json.loads(row) for row in path.read_text().splitlines()] if path.exists() else []

                until(lambda: b"state=idle" in render or b"OpenCode" in render or b"opencode" in render, "TUI render")
                assert [row["id"] for row in api("session")["data"]] == [session]
                if incarnation == 1:
                    assert messages() == [] and not upstream.requests, "fresh seat invented a turn"
                    assert all(e.get("hook_event_name") == "SessionStart" and e.get("session_id") == session
                               for e in hooks()), "fresh seat reported more than session creation"
                    # This tests native API delivery; it is not a Herdr keystroke witness.
                    api("session/" + session + "/prompt", {"text": prompt})
                    def answered():
                        rows = messages()
                        return rows if any(r["type"] == "idle" for r in rows) else None
                    try:
                        rows = until(answered, "finished native turn")
                    except AssertionError as exc:
                        raise AssertionError(f"native turn unfinished: {len(upstream.requests)} upstream calls, "
                                             f"message types/keys: {[(r.get('type'), sorted(r)) for r in messages()]}, "
                                             f"hook kinds: {[e.get('hook_event_name') for e in hooks()]}") from exc
                    user = next(row for row in rows if row["type"] == "user")
                    assistant = next((row for row in rows if row["type"] == "assistant"), None)
                    if not assistant:
                        idle = next(row for row in rows if row["type"] == "idle")
                        raise AssertionError(f"no native assistant: outcome={idle.get('outcome')}; "
                                             f"error={idle.get('error', {}).get('type')}; upstream={len(upstream.requests)}")
                    previous = (user["id"], assistant["id"])
                    assert user["text"] == prompt
                    assert any(part.get("type") == "text" and part.get("text") == upstream.reply
                               for part in assistant["content"])
                    assert assistant["agent"] == plan["agent"]
                    assert assistant["model"] == {"id": "fixture-model", "providerID": "fixture", "variant": "high"}
                    assert any(r.get("outcome") == "succeeded" and r["type"] == "idle" for r in rows)
                    assert any(r.get("model") == "fixture-model" and r.get("reasoning_effort") == "high" and system in json.dumps(r["messages"])
                               and prompt in json.dumps(r["messages"]) for r in upstream.requests), "wrong upstream model/system/user"
                    until(lambda: any(e["hook_event_name"] == "Stop" for e in hooks()), "Stop hook")
                    events = hooks()
                    assert all(e.get("session_id") == session for e in events)
                    assert any(e.get("prompt") == prompt and e["hook_event_name"] == "UserPromptSubmit" for e in events)
                    assert next(e for e in events if e["hook_event_name"] == "Stop")["last_assistant_message"] == upstream.reply
                    # Real TUI interruption: the provider holds this request
                    # without ever supplying a successful response. The scoped
                    # history must record interruption after two native Esc keys.
                    os.write(master, upstream.hold.encode("ascii"))
                    until(lambda: upstream.hold.encode("ascii") in render, "native composer input", 5)
                    os.write(master, b"\r")
                    assert upstream.streaming.wait(8), "held provider request never arrived"
                    os.write(master, b"\x1b")
                    time.sleep(.15)
                    os.write(master, b"\x1b")
                    until(lambda: any(r.get("type") == "idle" and r.get("outcome") == "interrupted"
                                      for r in messages()), "native TUI interrupt", 8)
                    until(lambda: len([e for e in hooks() if e["hook_event_name"] == "Stop"]) == 2,
                          "scoped interrupt hook", 5)
                    events = hooks()
                    assert all(e.get("session_id") == session for e in events)
                    assert [e.get("prompt") for e in events if e["hook_event_name"] == "UserPromptSubmit"] == [prompt, upstream.hold]
                    assert "last_assistant_message" not in [e for e in events if e["hook_event_name"] == "Stop"][-1]
                    assert [r.get("text") for r in messages() if r["type"] == "user"].count(upstream.hold) == 1
                    upstream.release.set()
                else:
                    ids = [r["id"] for r in messages()]
                    assert all(ids.count(i) == 1 for i in previous), "native turn lost/duplicated on restart"
            finally:
                upstream.release.set()
                if proc.poll() is None:
                    proc.terminate()
                leftover = False
                try:
                    proc.wait(timeout=7)
                finally:
                    try:
                        os.killpg(proc.pid, signal.SIGKILL)
                        leftover = True
                    except ProcessLookupError:
                        pass
                    finally:
                        proc.wait(timeout=5)
                        os.close(master)
                        reader.join(timeout=2)
                    assert not reader.is_alive(), "terminal reader did not stop"
                    assert not leftover, "adapter left a child after shutdown"
            assert not list(configs.iterdir()), "private seat configuration not cleaned"
        print("PASS: explicit private server + real TUI launch; native API user/assistant receipt; configured upstream model/system/variant; real TUI prompt and interrupt; scoped hooks; same-session reopen and cleanup")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--executable", type=Path, required=True)
    parser.add_argument("--adapter", type=Path, help="packaged adapter executable")
    arguments = parser.parse_args()
    if [name for _, name in socket.if_nameindex()] != ["lo"]:
        sys.exit("requires an isolated network namespace with only loopback up")
    with tempfile.TemporaryDirectory() as temp, http.server.ThreadingHTTPServer(("127.0.0.1", 0), Upstream) as server:
        server.requests = []
        server.hold = "fixture-interrupt-" + secrets.token_hex(8)
        server.streaming = threading.Event()
        server.release = threading.Event()
        server.reply = "fixture-reply-" + secrets.token_hex(8)
        serving = threading.Thread(target=server.serve_forever, daemon=True)
        serving.start()
        try:
            fixture(arguments, Path(temp), server)
        finally:
            server.release.set()
            server.shutdown()
            serving.join()
