"""Loopback-only fixture for valid requests from run.py."""
import json
import sys
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer


class Service(BaseHTTPRequestHandler):
    protocol_version = "HTTP/1.1"
    disable_nagle_algorithm = True

    def log_message(self, *args):
        pass

    def do_GET(self):
        body = self.rfile.read(int(self.headers.get("content-length", 0)))
        data = json.loads(body) if body else None
        if self.path == "/api/health":
            result = {"ready": True}
        elif self.path == "/api/echo":
            result = data
        elif self.path == "/api/invoice":
            total = missing = 0
            for price, qty, stock in data:
                cost = price * qty
                total += cost + cost * 11 // 100
                missing += max(0, qty - stock)
            result = [total, missing]
        elif self.path == "/api/predict":
            result = [[max(0, 2*a+b-c+1), max(0, -a+2*b+c-2), max(0, 3*a-2*b+c)]
                      for a, b, c in data]
        else:
            self.send_error(404)
            return
        output = json.dumps(result, ensure_ascii=False, separators=(",", ":")).encode()
        self.send_response(200)
        self.send_header("Content-Type", "application/json")
        self.send_header("Content-Length", str(len(output)))
        self.end_headers()
        self.wfile.write(output)

    do_POST = do_GET


with ThreadingHTTPServer(("127.0.0.1", 0), Service) as server:
    print("PORT", server.server_port, file=sys.stderr, flush=True)
    server.serve_forever()
