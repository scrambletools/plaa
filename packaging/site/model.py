#!/usr/bin/env python3
"""model.py PORT: a model server that answers the tour's request the same way each time."""
import json
import sys
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer

FRAME = ("get_frames", {"at": [101], "size": 640})
STEPS = [
    FRAME,
    ("apply_filter", {"picture": "eq=saturation=1.3:contrast=1.05,colortemperature=temperature=5400"}),
    FRAME,
    ("cut", {"from": 0, "to": 20}),
]
DONE = (
    "The film now has 30% more color, a little more contrast and a warmer tone. "
    "The first 20 seconds are cut. You can undo both."
)


class Handler(BaseHTTPRequestHandler):
    def send(self, body, kind="application/json"):
        self.send_response(200)
        self.send_header("Content-Type", kind)
        self.send_header("Content-Length", str(len(body)))
        self.end_headers()
        self.wfile.write(body)

    def do_GET(self):
        self.send(json.dumps({"object": "list", "data": [{"id": "local-model", "object": "model"}]}).encode())

    def do_POST(self):
        asked = json.loads(self.rfile.read(int(self.headers["Content-Length"])))
        step = sum(len(message.get("tool_calls") or []) for message in asked["messages"])
        if step < len(STEPS):
            name, arguments = STEPS[step]
            call = {"id": f"call-{step}", "type": "function", "function": {"name": name, "arguments": json.dumps(arguments)}}
            message, reason = {"role": "assistant", "content": None, "tool_calls": [call]}, "tool_calls"
        else:
            message, reason = {"role": "assistant", "content": DONE}, "stop"
        answer = {"id": f"answer-{step}", "object": "chat.completion", "created": 0, "model": "local-model"}
        usage = {"prompt_tokens": 1, "completion_tokens": 1, "total_tokens": 2}
        if not asked.get("stream"):
            choice = {"index": 0, "message": message, "finish_reason": reason}
            return self.send(json.dumps({**answer, "choices": [choice], "usage": usage}).encode())
        for index, call in enumerate(message.get("tool_calls", [])):
            call["index"] = index
        answer["object"] = "chat.completion.chunk"
        chunks = [
            {**answer, "choices": [{"index": 0, "delta": message, "finish_reason": None}]},
            {**answer, "choices": [{"index": 0, "delta": {}, "finish_reason": reason}], "usage": usage},
        ]
        text = "".join(f"data: {json.dumps(chunk)}\n\n" for chunk in chunks) + "data: [DONE]\n\n"
        self.send(text.encode(), "text/event-stream")

    def log_message(self, *_):
        pass


ThreadingHTTPServer(("127.0.0.1", int(sys.argv[1])), Handler).serve_forever()
