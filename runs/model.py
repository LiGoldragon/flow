"""The model of the runs, played for the true Claude, Codex, OpenCode and
Hermes: python3 model.py <port> <log>.

It is a thread that does what is sent it: it answers each Question and each
Task, and gives its handover when it is due. Words in what it is told say how:
WORK:5 works for so many seconds first, LATER leaves what is asked open,
THINK:5 says nothing for so long, SHELL:5 has a command run, BACK:5 has any but
Codex run one in the background, and work for a time once it has ended, SILENT gives
no handover, WRITES:20 takes so long to, FAIL is a fault of the model,
SIZE:150000 is how much it says it has read. What it was given stands in the log, a mark before each prompt."""

import json
import re
import sys
import threading
import time
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer

LOG, LOCK = open(sys.argv[2], "a", buffering=1), threading.Lock()


def texts(content):
    if isinstance(content, str):
        return content
    return "\n".join(part.get("text", "") for part in content if "text" in part)


class Turn:
    """One request, of any of them: all it was told, and what is new."""

    def __init__(self, body):
        items = body.get("messages") or body.get("input") or []
        own = lambda item: item.get("role") == "assistant" or "call" == item.get("type", "")[-4:]
        last = max((at for at, item in enumerate(items) if own(item)), default=-1)
        told = lambda items: [texts(item["content"]) for item in items if item.get("role") == "user"]
        new = told(items[last + 1 :])
        self.all, self.new = "\n\n\x1e".join(told(items)), "\n\n".join(new)
        # How it is to work is said by the last that came.
        self.last = re.split(r"\b[A-Z]\w+\.\{ ", self.new)[-1]
        self.asked = re.search(r"HandoverRequest\.\w{4}", self.new)
        # A harness asks some things of its own, with no tools.
        self.tools = body.get("tools") or [item for item in items if item.get("tools")]
        flow = re.search(r"FlowId\.(\w+)", self.all)
        self.flow = flow and flow.group(1)

    def number(self, word, default, told=None):
        found = re.findall(rf"{word}:(\d+)", told or self.last)
        return int(found[-1]) if found else default

    def calls(self):
        """The requests it makes of Flow."""
        calls = []
        for kind, asker, at, text in re.findall(r"(?:^|\n|\}|\[ ?)(Question|Task)\.\{ (\{ \w+ \w+ \}) (\w{4}) (?:\d+ )?([^«]*«.*?»)", self.new, re.S):
            if "LATER" not in text:
                answer = "Result" if kind == "Question" else "Done"
                calls.append(f"Send.{{ {asker} {answer}.{{ {at} «answered by {self.flow}» }} }}")
        if self.asked and "SILENT" not in self.all:
            own = re.search(r"Address\.(\{ \w+ \w+ \})", self.all).group(1)
            calls.append(f"Keep.{{ {own} Text.«kept by {self.flow}» }}")
        if "SIZE" in self.new:
            calls.append("Metaflows")  # Claude has a turn's last size in its transcript only after its Stop.
        return calls


class Model(BaseHTTPRequestHandler):
    protocol_version = "HTTP/1.1"

    def log_message(self, *_):
        pass

    def do_HEAD(self):
        self.answer(200, {})

    def do_GET(self):
        self.answer(404, {"error": {"type": "not_found_error", "message": "none"}})

    def answer(self, code, body):
        body = json.dumps(body).encode()
        self.send_response(code)
        self.send_header("content-type", "application/json")
        self.send_header("content-length", str(len(body)))
        self.end_headers()
        self.wfile.write(body)

    def do_POST(self):
        body = json.loads(self.rfile.read(int(self.headers["content-length"])) or b"{}")
        if "count_tokens" in self.path:
            return self.answer(200, {"input_tokens": 10})
        if str(body.get("model")).startswith("of-flow/"):
            return self.answer(404, {"error": {"message": f"The model `{body['model']}` does not exist", "type": "invalid_request_error", "code": "model_not_found"}})
        turn = Turn(body)
        if turn.tools and turn.flow:
            with LOCK:
                LOG.write(json.dumps({"at": time.time(), "flow": turn.flow, "all": turn.all}) + "\n")
        time.sleep(turn.number("WRITES", 0, turn.all) if turn.asked else 0.3)
        if "FAIL" in turn.last:
            return self.answer(400, {"type": "error", "error": {"type": "invalid_request_error", "message": "played fault"}})
        if "messages" in self.path and not body.get("stream"):
            said = {"id": "m", "type": "message", "role": "assistant", "model": body["model"], "stop_reason": "end_turn"}
            return self.answer(200, said | {"content": [{"type": "text", "text": "ok"}], "usage": {"input_tokens": 1, "output_tokens": 1}})
        self.send_response(200)
        self.send_header("content-type", "text/event-stream")
        self.send_header("transfer-encoding", "chunked")
        self.end_headers()
        try:
            kinds = {"messages": self.as_claude, "completions": self.as_hermes, "responses": self.as_codex}
            next(kind for path, kind in kinds.items() if path in self.path)(turn, body)
            self.wfile.write(b"0\r\n\r\n")
        except OSError:
            pass  # it was cut

    def event(self, name, **data):
        self.sends(f"event: {name}\ndata: {json.dumps({'type': name} | data)}\n\n")

    def sends(self, event):
        event = event.encode()
        self.wfile.write(f"{len(event):x}\r\n".encode() + event + b"\r\n")
        self.wfile.flush()

    def as_hermes(self, turn, body):
        this = {"id": f"c{time.time_ns()}", "object": "chat.completion.chunk", "created": int(time.time()), "model": body["model"]}
        chunk = lambda choices, **more: self.sends(f"data: {json.dumps(this | {'choices': choices} | more)}\n\n")
        says = lambda delta, why=None: chunk([{"index": 0, "delta": delta, "finish_reason": why}])
        says({"role": "assistant", "content": ""})
        time.sleep(turn.number("THINK", 0))
        for second in range(turn.number("WORK", 0) + 1):
            time.sleep(1 if second else 0)
            says({"content": f"{second} "})
        calls = [("flow", {"request": request}) for request in turn.calls()]
        if shell := turn.number("SHELL", 0):
            calls.append(("terminal", {"command": f"sleep {shell}", "timeout": 60}))
        if back := turn.number("BACK", 0):
            calls.append(("terminal", {"command": f"sleep {back} # WORK:9 waits", "background": True, "notify_on_complete": True}))
        for at, (name, given) in enumerate(calls):
            call = {"index": at, "id": f"call{at}{time.time_ns()}", "type": "function"}
            says({"tool_calls": [call | {"function": {"name": name, "arguments": json.dumps(given)}}]})
        says({}, "tool_calls" if calls else "stop")
        size = turn.number("SIZE", 10, turn.all)
        chunk([], usage={"prompt_tokens": size, "completion_tokens": 1, "total_tokens": size + 1})
        self.sends("data: [DONE]\n\n")

    def as_claude(self, turn, body):
        size = turn.number("SIZE", 10, turn.all)
        usage = {"input_tokens": size, "output_tokens": 1}
        message = {"type": "message", "role": "assistant", "content": [], "model": body["model"], "stop_reason": None}
        self.event("message_start", message=message | {"id": f"m{time.time_ns()}", "usage": usage})
        time.sleep(turn.number("THINK", 0))
        self.event("content_block_start", index=0, content_block={"type": "text", "text": ""})
        for second in range(turn.number("WORK", 0) + 1):
            time.sleep(1 if second else 0)
            self.event("content_block_delta", index=0, delta={"type": "text_delta", "text": f"{second} "})
        self.event("content_block_stop", index=0)
        calls = [("mcp__flow__flow", {"request": request}) for request in turn.calls()]
        if shell := turn.number("SHELL", 0):
            calls.append(("Bash", {"command": f"sleep {shell}", "description": "Waits"}))
        if back := turn.number("BACK", 0):
            # Claude is told of its end by these words.
            calls.append(("Bash", {"command": f"sleep {back}", "description": "WORK:9 waits", "run_in_background": True}))
        for at, (name, given) in enumerate(calls, 1):
            block = {"type": "tool_use", "id": f"toolu_{time.time_ns()}", "input": {}, "name": name}
            self.event("content_block_start", index=at, content_block=block)
            given = {"type": "input_json_delta", "partial_json": json.dumps(given)}
            self.event("content_block_delta", index=at, delta=given)
            self.event("content_block_stop", index=at)
        why = "tool_use" if calls else "end_turn"
        self.event("message_delta", delta={"stop_reason": why, "stop_sequence": None}, usage={"output_tokens": 1})
        self.event("message_stop")

    def as_codex(self, turn, body):
        this = f"r{time.time_ns()}"
        self.event("response.created", response={"id": this})
        time.sleep(turn.number("THINK", 0))
        said = {"type": "message", "role": "assistant", "id": f"m{this}"}
        self.event("response.output_item.added", item=said | {"content": []})
        for second in range(turn.number("WORK", 0) + 1):
            time.sleep(1 if second else 0)
            self.event("response.output_text.delta", delta=f"{second} ", item_id=f"m{this}", output_index=0, content_index=0)
        self.event("response.output_item.done", item=said | {"content": [{"type": "output_text", "text": "ok"}]})
        shell, back = turn.number("SHELL", 0), turn.number("BACK", 0)
        if "flow_flow" in [tool.get("name") for tool in body.get("tools") or []]:  # it is OpenCode
            calls = [("flow_flow", {"request": request}) for request in turn.calls()]
            calls += [("shell", {"command": f"sleep {shell}"})] * bool(shell)
            calls += [("shell", {"command": f"sleep {back} # WORK:9 waits", "background": True})] * bool(back)
            for at, (name, given) in enumerate(calls):
                call = {"type": "function_call", "id": f"f{at}{this}", "call_id": f"c{at}{this}", "name": name}
                self.event("response.output_item.added", output_index=at + 1, item=call | {"arguments": ""})
                self.event("response.output_item.done", output_index=at + 1, item=call | {"arguments": json.dumps(given)})
            calls = []
        else:
            calls = [("mcp__flow__flow", {"request": request}) for request in turn.calls()]
            calls += [("exec_command", {"cmd": f"sleep {shell}", "yield_time_ms": 60000})] * bool(shell)
        if calls:  # Codex has this model call its tools in a script
            script = "".join(f"text(await tools.{name}({json.dumps(given)}));\n" for name, given in calls)
            call = {"type": "custom_tool_call", "id": f"f{this}", "call_id": f"c{this}", "name": "exec", "namespace": "functions"}
            self.event("response.output_item.done", item=call | {"input": script})
        size = turn.number("SIZE", 10, turn.all)
        usage = {"input_tokens": size, "input_tokens_details": None, "output_tokens": 1, "output_tokens_details": None, "total_tokens": size + 1}
        self.event("response.completed", response={"id": this, "usage": usage})


ThreadingHTTPServer(("127.0.0.1", int(sys.argv[1])), Model).serve_forever()
