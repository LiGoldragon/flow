"""Disposable Unix/WebSocket peer for the process witness. No Codex binary or credentials."""

import base64
import hashlib
import json
import os
import select
import socket
import socketserver
import struct
import sys
import threading


def proxy(path):
    with socket.socket(socket.AF_UNIX, socket.SOCK_STREAM) as native:
        native.connect(path)
        while True:
            ready, _, _ = select.select([0, native], [], [])
            for source in ready:
                data = os.read(source.fileno() if source is native else source, 65536)
                if not data:
                    return
                if source is native:
                    sys.stdout.buffer.write(data)
                    sys.stdout.buffer.flush()
                else:
                    native.sendall(data)


class State:
    def __init__(self, log, thread):
        self.log = log
        self.thread = thread
        self.status = "idle"
        self.changed = threading.Condition()
        self.initialized = set()
        self.resumes = 0

    def record(self, request):
        with self.changed:
            print(json.dumps(request), file=self.log, flush=True)

    def change(self, thread, status):
        with self.changed:
            if thread == self.thread:
                self.status = status
            recipients = tuple(self.initialized)
        notification = {
            "method": "thread/status/changed",
            "params": {"threadId": thread, "status": {"type": status}},
        }
        for recipient in recipients:
            try:
                recipient.send(notification)
            except OSError:
                # A temporary read connection can close as a cue is sent.
                pass


class NativePeer(socketserver.StreamRequestHandler):
    def handle(self):
        self.writer = threading.Lock()
        headers = {}
        if self.rfile.readline() != b"GET / HTTP/1.1\r\n":
            return
        while (line := self.rfile.readline()) != b"\r\n":
            if not line:
                return
            key, value = line.split(b":", 1)
            headers[key.lower()] = value.strip()
        accept = base64.b64encode(
            hashlib.sha1(
                headers[b"sec-websocket-key"] + b"258EAFA5-E914-47DA-95CA-C5AB0DC85B11"
            ).digest()
        )
        self.wfile.write(
            b"HTTP/1.1 101 Switching Protocols\r\nUpgrade: websocket\r\n"
            b"Connection: Upgrade\r\nSec-WebSocket-Accept: " + accept + b"\r\n\r\n"
        )
        try:
            while (header := self.rfile.read(2)):
                opcode = header[0] & 15
                length = header[1] & 127
                if length == 126:
                    length = struct.unpack("!H", self.rfile.read(2))[0]
                elif length == 127:
                    length = struct.unpack("!Q", self.rfile.read(8))[0]
                mask = self.rfile.read(4) if header[1] & 128 else bytes(4)
                payload = self.rfile.read(length)
                if opcode == 8:
                    break
                if opcode == 1:
                    message = json.loads(
                        bytes(value ^ mask[offset % 4] for offset, value in enumerate(payload))
                    )
                    self.server.state.record(message)
                    self.answer(message)
        except (OSError, IndexError, struct.error):
            # Shutdown of the tested daemon also closes its proxy.
            pass
        finally:
            with self.server.state.changed:
                self.server.state.initialized.discard(self)

    def send(self, message):
        payload = json.dumps(message).encode()
        size = len(payload)
        header = bytes([129, size]) if size < 126 else b"\x81\x7e" + struct.pack("!H", size)
        with self.writer:
            self.wfile.write(header + payload)

    def answer(self, request):
        state = self.server.state
        method = request.get("method")
        identifier = request.get("id")
        params = request.get("params") or {}
        if identifier is None:
            if method == "initialized":
                with state.changed:
                    state.initialized.add(self)
            return
        with state.changed:
            status = state.status
        thread = {"id": state.thread, "parentThreadId": None, "status": {"type": status}}
        if method == "initialize":
            answer = {"result": {}}
        elif method == "thread/loaded/list":
            answer = {"result": {"data": [state.thread], "nextCursor": None}}
        elif method == "thread/read" and params.get("threadId") == state.thread:
            answer = {"result": {"thread": thread}}
        elif method == "thread/start":
            # Positive responder control performs this non-experimental probe.
            # It is an error, not a started fixture thread.
            answer = {
                "error": {
                    "code": -32600,
                    "message": "thread/start.dynamicTools requires experimentalApi capability",
                }
            }
        elif method == "thread/resume" and params.get("threadId") == state.thread:
            answer = {"result": {"thread": thread, "initialTurnsPage": {"data": []}}}
        elif method == "thread/backgroundTerminals/list" and params.get("threadId") == state.thread:
            answer = {"result": {"data": []}}
        else:
            answer = {"error": {"code": -32601, "message": "unexpected fixture request"}}
        self.send({"id": identifier, **answer})
        if method == "thread/backgroundTerminals/list" and "result" in answer:
            # This follows the exact resume receipt in the real responder.
            with state.changed:
                state.resumes += 1
                state.changed.notify_all()


class HerdrPeer(socketserver.StreamRequestHandler):
    def handle(self):
        for line in self.rfile:
            request = json.loads(line)
            if request.get("method") != "events.subscribe":
                raise AssertionError(f"unexpected Herdr socket request: {request}")
            self.wfile.write(
                (
                    json.dumps(
                        {"id": request["id"], "result": {"type": "subscription_started"}}
                    )
                    + "\n"
                ).encode()
            )


def serve(native_socket, herdr_socket, trace_path, thread):
    with (
        open(trace_path, "w", encoding="utf-8") as trace,
        socketserver.ThreadingUnixStreamServer(native_socket, NativePeer) as native,
        socketserver.ThreadingUnixStreamServer(herdr_socket, HerdrPeer) as herdr,
    ):
        native.state = State(trace, thread)
        for service in (native, herdr):
            service.daemon_threads = True
            threading.Thread(target=service.serve_forever, daemon=True).start()
        print("ready", flush=True)
        for line in sys.stdin:
            command, *arguments = line.split()
            if command == "status":
                native.state.change(*arguments)
                print("status", flush=True)
            elif command == "wait-resumes":
                expected = int(arguments[0])
                with native.state.changed:
                    ready = native.state.changed.wait_for(
                        lambda: native.state.resumes >= expected, timeout=20
                    )
                print(f"resumes {expected}" if ready else "resume timed out", flush=True)
            else:
                raise AssertionError(f"unexpected fixture command: {line!r}")


if sys.argv[1:4] == ["app-server", "proxy", "--sock"]:
    proxy(sys.argv[4])
elif sys.argv[1] == "serve":
    serve(*sys.argv[2:])
else:
    raise AssertionError(f"unexpected fixture invocation: {sys.argv}")
