"""Checked local service round trips. Report request and CLI latencies separately."""
import csv
import http.client
import json
from pathlib import Path
import statistics
import subprocess
import sys
import time
import uuid
from urllib.parse import urlsplit

binary = Path(sys.argv[1]).resolve()
work = Path("target/services-030") / uuid.uuid4().hex
work.mkdir(parents=True)
db = work / "sample.db"


def cli(*args, fail=False):
    p = subprocess.run([binary, *args], capture_output=True, text=True, timeout=30)
    if fail:
        if not p.returncode:
            raise ValueError("expected rejection")
        return
    if p.returncode:
        raise ValueError(p.stderr)
    return json.loads(p.stdout)


def require(actual, expected):
    if actual != expected:
        raise ValueError((actual, expected))


def request(method, path, data=None, status=200):
    conn.request(method, path, data, {"Content-Type": "application/json"})
    res = conn.getresponse()
    body = res.read()
    require(res.status, status)
    return json.loads(body) if body else None


def bench(name, fn, expected):
    values = []
    for i in range(13):
        start = time.perf_counter_ns()
        result = fn()
        elapsed = (time.perf_counter_ns() - start) / 1e6
        require(result, expected)
        if i >= 2:
            values.append(elapsed)
            writer.writerow([name, i - 1, elapsed])
    print(name, "median ms", round(statistics.median(values), 4))


require(cli("db-check", "sqlite"), {"engine":"sqlite","ok":True})
cli("db", db, "CREATE TABLE events(id INTEGER PRIMARY KEY, value INTEGER NOT NULL)")
insert = "INSERT INTO events VALUES(?,?)"
cli("db-batch", db, insert, "[[1,1],[1,2]]", fail=True)
require(cli("db", db, "SELECT COUNT(*) FROM events")["rows"], [[0]])
rows = [[i, i * 2] for i in range(256)]
require(cli("db-batch", db, insert, json.dumps(rows))["changes"], len(rows))
server = subprocess.Popen([binary, "serve", "examples/rest.nx", "--workers", "2",
                           "--instances", "2", "--port", "0"], stderr=subprocess.PIPE, text=True)
try:
    line = server.stderr.readline().strip()
    if not line.startswith("POST http://127.0.0.1:"):
        raise RuntimeError(line)
    conn = http.client.HTTPConnection("127.0.0.1", urlsplit(line[5:]).port, timeout=10)
    request("POST", "/api/echo", "{", 400)
    request("GET", "/api/missing", status=404)
    request("GET", "/api/predict", status=405)
    request("POST", "/api/predict", "[[1]]", 422)
    conn.request("POST", "/api/echo", "x"*65537)
    large = conn.getresponse()
    require(large.status, 413)
    large.read()
    conn.close()
    for method in ("GET", "POST", "PUT", "PATCH", "DELETE"):
        require(request(method, "/api/echo?a=1", "{}"),
                {"method":method,"path":"/api/echo","query":"a=1","body":{}})
    data = json.dumps(rows)
    with (work/"samples.csv").open("w", newline="") as output:
        writer = csv.writer(output)
        writer.writerow(["workload","sample","ms"])
        bench("HTTP GET", lambda: request("GET","/api/health"), {"ready":True})
        bench("JSON echo", lambda: request("POST","/api/echo",data)["body"], rows)
        bench("Dense ReLU", lambda: request("POST","/api/predict",data),
              [[5*i+1,i] for i in range(256)])
        bench("SQLite CLI", lambda: cli("db",db,"SELECT SUM(value) FROM events")["rows"], [[65280]])
        bench("Workers CLI", lambda: cli("run","examples/parallel-energy.nx","--workers","2"), 7.75)
    conn.close()
finally:
    server.terminate()
    server.wait(timeout=10)
print(work)
