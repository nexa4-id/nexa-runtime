"""Repeated verified bursts against a single server. Run on Linux or Windows."""
import argparse
import ctypes
import json
import os
from pathlib import Path
from statistics import median
import subprocess
import time

from burst import resident
from run import HERE, peak, service


def handles(proc):
    if os.name == "nt":
        count = ctypes.c_ulong()
        if not ctypes.WinDLL("kernel32").GetProcessHandleCount(
                ctypes.c_void_p(int(proc._handle)), ctypes.byref(count)):
            raise ctypes.WinError()
        return count.value
    return len(list(Path(f"/proc/{proc.pid}/fd").iterdir()))


def trends(samples):
    # Exclude startup. Require two non-overlapping 30-sample windows.
    if len(samples) < 70:
        return {}
    def change(key):
        return median(x[key] for x in samples[-30:]) - median(x[key] for x in samples[10:40])
    ram, objects = change("rss_kib"), change("handles")
    return dict(delta_kib=ram, delta_handles=objects, suspect=ram > 16384 or objects > 32)


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("binary", type=Path)
    p.add_argument("--seconds", type=int, default=86400)
    p.add_argument("--interval", type=int, default=30)
    p.add_argument("--out", required=True, type=Path)
    args = p.parse_args()
    if args.seconds < 1 or not 1 <= args.interval <= 60:
        p.error("expected positive duration and interval 1..60")
    args.out.mkdir(parents=True, exist_ok=False)
    status = dict(pid=os.getpid(), seconds=args.seconds, requests=0, binary=str(args.binary.resolve()))
    samples = []
    def save(state):
        tmp = args.out / "status.tmp"
        tmp.write_text(json.dumps(dict(status, state=state, updated=time.time()), indent=2))
        tmp.replace(args.out / "status.json")
    save("STARTING")
    cmd = [args.binary.resolve(), "serve", HERE/"service.nx", "--port", "0",
           "--workers", "1", "--instances", "4"]
    try:
        with service(cmd, args.out/"server.log") as (proc, port):
            status.update(server_pid=proc.pid, started=time.time())
            start = last = time.monotonic()
            while True:
                tick = time.monotonic()
                out = subprocess.check_output(["node", HERE/"burst.cjs", str(port),
                                               "256", "20", "echo", "verify"], timeout=90)
                rows = [json.loads(line) for line in out.splitlines()]
                summary = rows.pop()
                if summary["health"]["available"] != 4:
                    raise RuntimeError("unrecovered VM")
                if len(rows) != 20 or any(r["ok"] != 256 or r["rejected"] for r in rows):
                    raise RuntimeError("incomplete burst")
                stats = summary["stats"]
                if any(stats[k] for k in ("active", "queued", "reserved_bytes", "expired", "rejected")):
                    raise RuntimeError(str(stats))
                now = time.monotonic()
                if now-last > 120 or abs(time.time()-status["started"]-(now-start)) > 120:
                    raise RuntimeError("monitoring interrupted")
                last = now
                sample = dict(elapsed=round(now-start, 2), rss_kib=resident(proc),
                              peak_kib=peak(proc), handles=handles(proc),
                              worst_p95=max(r["p95"] for r in rows), worst_p99=max(r["p99"] for r in rows))
                if sample["rss_kib"] is None:
                    raise RuntimeError("RSS unavailable")
                samples.append(sample)
                with (args.out/"samples.jsonl").open("a") as log:
                    print(json.dumps(sample), file=log)
                status.update(sample, requests=len(samples)*5120, trend=trends(samples))
                save("RUNNING")
                if now-start >= args.seconds:
                    break
                time.sleep(max(0, min(tick+args.interval, start+args.seconds)-now))
        save("REVIEW" if status["trend"].get("suspect") else
             "PASS" if args.seconds >= 86400 and status["trend"] else "SHORT_RUN")
    except BaseException as error:
        status["error"] = str(error)
        save("INTERRUPTED")
        raise


if __name__ == "__main__":
    main()
