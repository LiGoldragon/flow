"""Private, model-free Codex app-server fixture for exact-owner recovery."""
import base64, hashlib, json, os, select, socket, socketserver, struct, sys, threading

TOOL_GATE = "thread/start.dynamicTools requires experimentalApi capability"
SUCCESSOR_THREAD = "019b1268-e357-7d63-b7c8-a75ee659d89d"
SUCCESSOR_TURN = "019b1268-e357-7d63-b7c8-a75ee659d89e"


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
                    sys.stdout.buffer.write(data); sys.stdout.buffer.flush()
                else:
                    native.sendall(data)


class State:
    def __init__(self, trace, rollout, incumbent):
        self.trace, self.rollout, self.incumbent = trace, rollout, incumbent
        self.changed = threading.Condition(); self.connections = set()
        self.refuse_once = False; self.turns = 0; self.started = False; self.name = None
        self.incumbent_loaded = True
        self.incumbent_status = "systemError"
        self.incumbent_inputs = 0
        self.hold_receipt = False
        self.pending_text = None
        self.model, self.effort = "synthetic-model", "medium"

    def record(self, value):
        with self.changed:
            print(json.dumps(value, sort_keys=True), file=self.trace, flush=True)

    def knows(self, thread):
        return (thread == self.incumbent and self.incumbent_loaded) or (
            thread == SUCCESSOR_THREAD and self.started
        )

    def view(self, thread):
        status = self.incumbent_status if thread == self.incumbent else "idle"
        value = {"id": thread, "parentThreadId": None, "status": {"type": status}}
        if thread == SUCCESSOR_THREAD and self.name is not None:
            value["name"] = self.name
        return value

    def broadcast(self, value):
        with self.changed:
            peers = tuple(self.connections)
        for peer in peers:
            try: peer.send(value)
            except OSError: pass

    def begin_rollout(self):
        self.rollout.seek(0); self.rollout.truncate()
        self.append_rollout([{"type":"session_meta","payload":{"id":SUCCESSOR_THREAD}}])

    def write_rollout(self, text):
        self.append_rollout([
            {"type":"turn_context","payload":{"model":self.model,"effort":self.effort,"turn_id":SUCCESSOR_TURN}},
            {"type":"event_msg","payload":{"thread_id":SUCCESSOR_THREAD,"turn_id":SUCCESSOR_TURN,
             "item":{"type":"UserMessage","content":[{"type":"text","text":text}]}}},
            {"type":"response_item","payload":{"type":"message","role":"assistant",
             "content":[{"type":"output_text","text":"Synthetic fixture received the handover."}]}},
            {"type":"event_msg","payload":{"type":"task_complete","turn_id":SUCCESSOR_TURN}},
        ])

    def append_rollout(self, records):
        for record in records:
            print(json.dumps(record, separators=(",", ":")), file=self.rollout)
        self.rollout.flush(); os.fsync(self.rollout.fileno())


class NativePeer(socketserver.StreamRequestHandler):
    def handle(self):
        self.writer, self.experimental = threading.Lock(), False
        headers = {}
        if self.rfile.readline() != b"GET / HTTP/1.1\r\n": return
        while (line := self.rfile.readline()) != b"\r\n":
            if not line: return
            key, value = line.split(b":", 1); headers[key.lower()] = value.strip()
        key = headers.get(b"sec-websocket-key")
        if key is None: return
        accept = base64.b64encode(hashlib.sha1(key + b"258EAFA5-E914-47DA-95CA-C5AB0DC85B11").digest())
        self.wfile.write(b"HTTP/1.1 101 Switching Protocols\r\nUpgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Accept: " + accept + b"\r\n\r\n")
        try:
            while True:
                message = self.read_message()
                if message is None: break
                self.server.state.record(message); self.answer(message)
        except (OSError, ValueError, IndexError, struct.error, json.JSONDecodeError): pass
        finally:
            with self.server.state.changed: self.server.state.connections.discard(self)

    def read_message(self):
        header = self.rfile.read(2)
        if not header: return None
        opcode, length = header[0] & 15, header[1] & 127
        if length == 126: length = struct.unpack("!H", self.rfile.read(2))[0]
        elif length == 127: length = struct.unpack("!Q", self.rfile.read(8))[0]
        mask = self.rfile.read(4) if header[1] & 128 else bytes(4)
        payload = self.rfile.read(length)
        if len(payload) != length or opcode == 8: return None
        if opcode == 9:
            self.write_frame(10, payload); return self.read_message()
        if opcode != 1: raise ValueError("only whole text frames are supported")
        return json.loads(bytes(byte ^ mask[i % 4] for i, byte in enumerate(payload)))

    def write_frame(self, opcode, payload):
        size = len(payload)
        if size < 126: header = bytes([0x80 | opcode, size])
        elif size <= 0xFFFF: header = bytes([0x80 | opcode, 126]) + struct.pack("!H", size)
        else: header = bytes([0x80 | opcode, 127]) + struct.pack("!Q", size)
        with self.writer:
            self.wfile.write(header + payload); self.wfile.flush()

    def send(self, value): self.write_frame(1, json.dumps(value, separators=(",", ":")).encode())
    def reply(self, ident, result=None, error=None): self.send({"id":ident, "error" if error else "result":error or result})

    def answer(self, request):
        state, method = self.server.state, request.get("method")
        ident, params = request.get("id"), request.get("params") or {}
        if ident is None:
            if method == "initialized":
                with state.changed: state.connections.add(self)
            return
        if method == "initialize":
            self.experimental = (params.get("capabilities") or {}).get("experimentalApi") is True
            return self.reply(ident, {})
        if method == "thread/start":
            if params.get("dynamicTools") and not self.experimental:
                return self.reply(ident, error={"code":-32600,"message":TOOL_GATE})
            with state.changed:
                if state.refuse_once:
                    state.refuse_once = False
                    return self.reply(ident, error={"code":-32603,"message":"fixture refused successor thread/start"})
                state.started = True; state.model = params.get("model") or state.model
                state.effort = (params.get("config") or {}).get("model_reasoning_effort", state.effort)
                state.begin_rollout()
                thread = state.view(SUCCESSOR_THREAD)
            return self.reply(ident, {"thread":thread,"model":state.model,"reasoningEffort":state.effort})
        if method in ("thread/read", "thread/resume"):
            thread = params.get("threadId")
            with state.changed:
                if not state.knows(thread): return self.reply(ident, error={"code":-32602,"message":"unknown thread"})
                result = {"thread":state.view(thread)}
                if method == "thread/resume":
                    result.update({"model":state.model,"reasoningEffort":state.effort,
                                   "initialTurnsPage":{"data":[],"nextCursor":None}})
            return self.reply(ident, result)
        if method == "thread/loaded/list":
            with state.changed:
                data = ([state.incumbent] if state.incumbent_loaded else []) + (
                    [SUCCESSOR_THREAD] if state.started else []
                )
            return self.reply(ident, {"data":data,"nextCursor":None})
        if method == "thread/name/set":
            with state.changed: state.name = params.get("name")
            return self.reply(ident, {})
        if method in ("thread/section/move", "thread/inject_items", "thread/archive", "thread/delete"):
            return self.reply(ident, {})
        if method == "thread/backgroundTerminals/list": return self.reply(ident, {"data":[]})
        if method == "thread/turns/list": return self.reply(ident, {"data":[],"nextCursor":None})
        if method == "turn/start":
            if params.get("threadId") != SUCCESSOR_THREAD:
                return self.reply(ident, error={"code":-32602,"message":"wrong successor"})
            inputs = params.get("input") or []
            texts = [item.get("text") for item in inputs if item.get("type") == "text"]
            if len(texts) != len(inputs) or not texts:
                return self.reply(ident, error={"code":-32602,"message":"text input required"})
            with state.changed:
                state.turns += 1
                sequence = state.turns
                if sequence == 1:
                    if state.hold_receipt:
                        state.pending_text = "".join(texts)
                    else:
                        state.write_rollout("".join(texts))
                state.changed.notify_all()
            turn_id = SUCCESSOR_TURN if sequence == 1 else str(sequence)
            turn = {"id":turn_id,"status":"inProgress","items":[]}
            self.reply(ident, {"turn":turn})
            state.broadcast({"method":"turn/started","params":{"threadId":SUCCESSOR_THREAD,"turn":turn}})
            item = {"id":f"fixture-item-{sequence}","type":"userMessage","content":inputs}
            fields = {"threadId":SUCCESSOR_THREAD,"turnId":turn_id,"item":item}
            state.broadcast({"method":"item/started","params":fields})
            state.broadcast({"method":"item/completed","params":fields})
            state.broadcast({"method":"turn/completed","params":{"threadId":SUCCESSOR_THREAD,
                            "turn":dict(turn,status="completed")}})
            return
        self.reply(ident, error={"code":-32601,"message":"unexpected fixture request"})


def pane_prompt(path, pane, text):
    with socket.socket(socket.AF_UNIX, socket.SOCK_STREAM) as control:
        control.connect(path)
        data = {"id":"private-pane", "method":"fixture.pane_prompt", "pane":pane, "text":text}
        control.sendall((json.dumps(data) + "\n").encode())
        line = control.makefile("r", encoding="utf-8").readline()
        if not line:
            raise AssertionError("fixture placement was refused")
        sys.stdout.write(line)


class HerdrPeer(socketserver.StreamRequestHandler):
    def handle(self):
        for line in self.rfile:
            request = json.loads(line)
            if request.get("method") == "events.subscribe":
                result = {"type":"subscription_started"}
            elif request.get("method") == "fixture.pane_prompt":
                pane = request["pane"]
                state = self.server.state
                text = request["text"]
                with state.changed:
                    if pane == "w1:p1":
                        assert state.incumbent_status == "idle" and state.incumbent_loaded
                        state.incumbent_inputs += 1
                        turn_id = f"incumbent-fixture-turn-{state.incumbent_inputs}"
                        thread, terminal = state.incumbent, "term1"
                    else:
                        assert pane == "w2:p1" and state.started and state.turns == 1
                        state.turns += 1
                        turn_id = "turn-queued-original"
                        thread, terminal = SUCCESSOR_THREAD, "term2"
                state.record({"method":"fixture.pane_prompt","params":{"pane":pane,"text":text}})
                item = {"id":turn_id + "-item","type":"userMessage",
                        "content":[{"type":"text","text":text}]}
                fields = {"threadId":thread,"turnId":turn_id,"item":item}
                state.broadcast({"method":"item/started","params":fields})
                state.broadcast({"method":"item/completed","params":fields})
                result = {"type":"agent_prompted","agent":{"pane_id":pane,"terminal_id":terminal}}
            else:
                raise AssertionError(f"unexpected Herdr request: {request}")
            self.wfile.write((json.dumps({"id":request["id"],"result":result}) + "\n").encode())


class PrivateUnixServer(socketserver.ThreadingUnixStreamServer):
    allow_reuse_address = False
    def server_bind(self):
        super().server_bind(); os.chmod(self.server_address, 0o600)


def serve(native_socket, herdr_socket, trace_path, incumbent, rollout_path):
    for path in (native_socket, herdr_socket, trace_path, rollout_path):
        if os.path.exists(path): raise AssertionError(f"fixture refuses existing path: {path}")
    os.makedirs(os.path.dirname(rollout_path), mode=0o700, exist_ok=True)
    with open(trace_path, "x", encoding="utf-8") as trace, open(rollout_path, "x+", encoding="utf-8") as rollout, PrivateUnixServer(native_socket, NativePeer) as native, PrivateUnixServer(herdr_socket, HerdrPeer) as herdr:
        native.state = herdr.state = State(trace, rollout, incumbent)
        for server in (native, herdr):
            server.daemon_threads = True; threading.Thread(target=server.serve_forever, daemon=True).start()
        print("ready", flush=True)
        for line in sys.stdin:
            command, *arguments = line.split()
            with native.state.changed:
                if command == "refuse-start-once":
                    native.state.refuse_once = True; print(command, flush=True)
                elif command == "healthy-incumbent":
                    native.state.incumbent_status = "idle"; print(command, flush=True)
                elif command == "work-incumbent":
                    native.state.incumbent_status = "active"
                    native.state.broadcast({"method":"thread/status/changed","params":{
                        "threadId":native.state.incumbent,"status":{"type":"active"}}})
                    print(command, flush=True)
                elif command == "fail-incumbent":
                    native.state.incumbent_status = "systemError"; print(command, flush=True)
                elif command == "forget-incumbent":
                    native.state.incumbent_loaded = False; print(command, flush=True)
                elif command == "hold-receipt":
                    native.state.hold_receipt = True; print(command, flush=True)
                elif command == "release-receipt":
                    assert native.state.pending_text is not None
                    native.state.write_rollout(native.state.pending_text)
                    native.state.pending_text = None
                    print(command, flush=True)
                elif command == "wait-turns":
                    expected = int(arguments[0])
                    ready = native.state.changed.wait_for(lambda: native.state.turns >= expected, timeout=20)
                    print(f"turns {native.state.turns}" if ready else "turns timed out", flush=True)
                else: raise AssertionError(f"unexpected fixture command: {line!r}")


if sys.argv[1:4] == ["app-server", "proxy", "--sock"]: proxy(sys.argv[4])
elif len(sys.argv) == 7 and sys.argv[1] == "serve": serve(*sys.argv[2:])
elif len(sys.argv) == 5 and sys.argv[1] == "pane-prompt": pane_prompt(*sys.argv[2:])
else: raise AssertionError(f"unexpected fixture invocation: {sys.argv}")
