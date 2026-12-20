"""Credential-free responses endpoint: an SSE turn cannot finish before release."""
from http.server import BaseHTTPRequestHandler, HTTPServer
import json
from pathlib import Path
import sys
import time

from native import check_seat


class Handler(BaseHTTPRequestHandler):
    def do_GET(self):
        out = json.dumps({"object": "list", "data": [{"id": self.server.model, "object": "model"}]})
        encoded = out.encode()
        self.send_response(200)
        self.send_header("Content-Type", "application/json")
        self.send_header("Content-Length", str(len(encoded)))
        self.end_headers()
        self.wfile.write(encoded)

    def do_POST(self):
        body = self.rfile.read(int(self.headers.get("Content-Length", 0)))
        self.send_response(200)
        self.send_header("Content-Type", "text/event-stream")
        self.end_headers()
        item = {
            "id": "msg_fixture", "type": "message", "role": "assistant",
            "status": "in_progress", "content": [],
        }
        text = "LOCAL_FIXTURE_OK"
        indices = {"output_index": 0, "content_index": 0}
        events = [
            {"type": "response.created", "response": {"id": "resp_fixture"}},
            {"type": "response.output_item.added", "item": item, "output_index": 0},
            {"type": "response.content_part.added",
             "part": {"type": "output_text", "text": "", "annotations": []}, **indices},
            {"type": "response.output_text.delta", "delta": text, "item_id": "msg_fixture", **indices},
            {"type": "response.output_text.done", "text": text, "item_id": "msg_fixture", **indices},
            {"type": "response.output_item.done",
             "item": dict(item, status="completed",
                          content=[{"type": "output_text", "text": text, "annotations": []}])},
            {"type": "response.completed",
             "response": {"id": "resp_fixture", "object": "response", "status": "completed",
                          "output": [],
                          "usage": {"input_tokens": 1, "output_tokens": 1, "total_tokens": 2}}},
        ]
        for i, event in enumerate(events):
            self.wfile.write(("data: " + json.dumps(event) + "\n\n").encode())
            self.wfile.flush()
            if i == 0 and self.server.marker in body and not Path("release").exists():
                Path("held").touch()
                deadline = time.monotonic() + 180
                while not Path("release").exists():
                    if time.monotonic() >= deadline:
                        Path("expired").touch()
                        return
                    time.sleep(0.05)

    def log_message(self, *_):
        pass


if __name__ == "__main__":
    check_seat()
    model, marker = sys.argv[1:]
    with HTTPServer(("127.0.0.1", 0), Handler) as server:
        server.model = model
        server.marker = marker.encode()
        Path("port.new").write_text(str(server.server_port))
        Path("port.new").replace("port")
        server.serve_forever()
