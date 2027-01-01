"""Paired HTTP/1.1 benchmark. All engines receive identical generated requests."""
import argparse
import csv
import hashlib
import http.client
import json
import math
import os
import platform
import random
import re
import subprocess
import sys
import time
from concurrent.futures import ThreadPoolExecutor
from contextlib import ExitStack, contextmanager
from pathlib import Path

from report import ENGINES, ROUTES, summarize

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
WARMUPS = 4


def payload(route, rng):
    if route == "health":
        return None, {"ready": True}
    if route == "echo":
        data = [{"id": rng.randrange(1_000_000), "name": rng.choice(["Bandung", "東京", "München"]),
                 "flags": [True, False, None], "note": 'a"b'} for _ in range(64)]
        return data, data
    if route == "invoice":
        data = [[rng.randint(1, 99999), rng.randint(1, 100), rng.randint(0, 110)] for _ in range(96)]
        return data, [sum(p*q*111//100 for p, q, _ in data), sum(q-s for _, q, s in data if q > s)]
    if route != "predict":
        raise ValueError(route)
    data = [[rng.randint(-100, 100) for _ in range(3)] for _ in range(128)]
    columns = ((2, 1, -1), (-1, 2, 1), (3, -2, 1))
    return data, [[max(0, sum(x*y for x, y in zip(row, col)) + bias)
                   for col, bias in zip(columns, (1, -2, 0))] for row in data]


def normalize(value):
    if type(value) is float and math.isfinite(value) and value.is_integer():
        return int(value)
    if isinstance(value, list):
        return [normalize(v) for v in value]
    if isinstance(value, dict):
        return {k: normalize(v) for k, v in value.items()}
    return value


def canonical(value):
    return json.dumps(normalize(value), allow_nan=False, ensure_ascii=False,
                      separators=(",", ":"), sort_keys=True).encode()


@contextmanager
def service(cmd, log):
    with log.open("w", encoding="utf8") as stream:
        proc = subprocess.Popen(cmd, cwd=ROOT, stderr=stream, stdout=subprocess.DEVNULL)
        try:
            for _ in range(300):
                text = log.read_text(encoding="utf8", errors="replace")
                if proc.poll() is not None:
                    raise RuntimeError(f"{cmd[0]} exited: {text}")
                match = re.search(r"(?:PORT |POST http://127\.0\.0\.1:)([0-9]+)(?:/run)?\s", text)
                if match:
                    yield proc, int(match[1])
                    return
                time.sleep(0.05)
            raise TimeoutError(log)
        finally:
            if proc.poll() is None:
                proc.terminate()
                try:
                    proc.wait(timeout=5)
                except subprocess.TimeoutExpired:
                    proc.kill()
                    proc.wait()


def peak(proc):
    if sys.platform.startswith("linux"):
        for line in Path(f"/proc/{proc.pid}/status").read_text().splitlines():
            if line.startswith("VmHWM:"):
                return int(line.split()[1])
    if os.name == "nt":
        import ctypes as c
        class Counters(c.Structure):
            _fields_ = [("size", c.c_uint32), ("faults", c.c_uint32),
                        ("peak", c.c_size_t), ("rest", c.c_size_t*7)]
        info = Counters()
        info.size = c.sizeof(info)
        if not c.WinDLL("psapi").GetProcessMemoryInfo(c.c_void_p(int(proc._handle)), c.byref(info), info.size):
            raise c.WinError()
        return info.peak//1024
    return None


def request(conn, route, body):
    start = time.perf_counter_ns()
    conn.request("GET" if body is None else "POST", "/api/"+route, body,
                 {"Content-Type": "application/json"})
    response = conn.getresponse()
    raw = response.read()
    ns = time.perf_counter_ns()-start
    if response.status != 200 or response.headers.get_content_type() != "application/json":
        raise RuntimeError((route, response.status, raw[:120]))
    return ns, raw


def run(args):
    out = args.out.resolve()
    out.mkdir(parents=True, exist_ok=False)
    cmds = {"Nexa": [args.nexa.resolve(), "serve", HERE/"service.nx", "--workers", "1",
                     "--instances", "4", "--port", "0"],
            "Rust": [args.rust.resolve()], "Node": ["node", HERE/"service.cjs"],
            "Python": [sys.executable, HERE/"service.py"]}
    rng = random.Random(args.seed)
    order = random.Random(args.seed+1)
    metadata = {"seed": args.seed, "rounds": args.rounds, "warmups": WARMUPS,
                "os": platform.platform(), "cpu": platform.processor(), "logical_cpus": os.cpu_count(),
                "python": sys.version.split()[0]}
    for key, command in {"node":["node","--version"], "rust":["rustc","--version"],
                         "git":["git","rev-parse","HEAD"], "nexa":[args.nexa.resolve(),"doctor"]}.items():
        metadata[key] = subprocess.check_output(command, cwd=ROOT, text=True).strip().splitlines()[0]
    metadata["dirty"]=bool(subprocess.check_output(["git","status","--porcelain","--untracked-files=no"],cwd=ROOT))
    metadata["binaries"] = {name:hashlib.sha256(Path(cmds[name][0]).read_bytes()).hexdigest()
                            for name in ("Nexa","Rust")}
    with ExitStack() as stack:
        pool = stack.enter_context(ThreadPoolExecutor(max_workers=4))
        servers = {}
        connections = {}
        for name, cmd in cmds.items():
            proc, port = stack.enter_context(service(cmd, out/(name+".log")))
            servers[name] = proc
            connections[name] = [http.client.HTTPConnection("127.0.0.1", port, timeout=10) for _ in range(4)]
            for conn in connections[name]:
                stack.callback(conn.close)
        output = stack.enter_context((out/"samples.csv").open("w", newline=""))
        writer = csv.writer(output)
        writer.writerow(["route","clients","round","order","engine","client","input_sha256","expected_sha256",
                         "actual_sha256","latency_ns","batch_ns"])
        for clients in (1, 4):
            for route in ROUTES:
                for i in range(-WARMUPS, args.rounds):
                    pairs = [payload(route,rng) for _ in range(clients)]
                    bodies = [None if x is None else canonical(x) for x,_ in pairs]
                    expected = [canonical(y) for _,y in pairs]
                    if i % len(ENGINES) == 0:
                        names = list(ENGINES)
                        order.shuffle(names)
                    names = names[1:]+names[:1]
                    for pos, name in enumerate(names):
                        jobs = list(zip(connections[name], bodies))
                        start = time.perf_counter_ns()
                        if clients == 1:
                            responses = [request(jobs[0][0], route, jobs[0][1])]
                        else:
                            futures = [pool.submit(request, c, route, b) for c,b in jobs]
                            responses = [f.result() for f in futures]
                        batch = time.perf_counter_ns()-start
                        for j,(ns,raw) in enumerate(responses):
                            actual = canonical(json.loads(raw))
                            if actual != expected[j]:
                                raise ValueError(f"Response mismatch {name} {route} {i} client {j}: {actual[:140]}")
                            if i >= 0:
                                hashes = [hashlib.sha256(x).hexdigest() for x in (bodies[j] or b"",expected[j],actual)]
                                writer.writerow([route, clients, i, pos, name, j, *hashes, ns, batch])
                output.flush()
                print(route, clients, "verified", flush=True)
        metadata["server_peak_kib"] = {name:peak(p) for name,p in servers.items()}
    (out/"metadata.json").write_text(json.dumps(metadata,indent=2)+"\n",encoding="utf8")
    summarize(out)


if __name__ == "__main__":
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument("nexa",type=Path)
    cli.add_argument("rust",type=Path)
    cli.add_argument("--seed",type=int,default=3301)
    cli.add_argument("--rounds",type=int,default=32)
    cli.add_argument("--out",type=Path,required=True)
    options=cli.parse_args()
    if not 4 <= options.rounds <= 1000 or options.rounds % 4:
        cli.error("rounds must be a multiple of four from 4 to 1000")
    run(options)
