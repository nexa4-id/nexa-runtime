"""Validate complete paired samples before reporting any comparison."""
import csv
import json
import math
import re
import statistics
import sys
from pathlib import Path

ENGINES = ("Nexa","Rust","Node","Python")
ROUTES = ("health","echo","invoice","predict")


def checked(folder):
    meta = json.loads((folder/"metadata.json").read_text(encoding="utf8"))
    rounds = meta["rounds"]
    if not 4 <= rounds <= 1000 or rounds % 4:
        raise ValueError("invalid rounds")
    samples = {}
    with (folder/"samples.csv").open(newline="") as stream:
        for row in csv.DictReader(stream):
            key = (row["route"],int(row["clients"]),int(row["round"]),row["engine"],int(row["client"]))
            if key in samples:
                raise ValueError("duplicate sample")
            if row["actual_sha256"] != row["expected_sha256"] or not all(
                re.fullmatch("[a-f0-9]{64}",row[k]) for k in ("expected_sha256","input_sha256")):
                raise ValueError("incorrect response")
            samples[key] = row
    if len(samples) != 80*rounds:
        raise ValueError("incomplete benchmark")
    for route in ROUTES:
        for count in (1,4):
            unique = set()
            for i in range(rounds):
                position = {}
                inputs = {}
                for name in ENGINES:
                    batch = set()
                    for j in range(count):
                        row = samples.get((route,count,i,name,j))
                        if not row:
                            raise ValueError("missing request")
                        order = int(row["order"])
                        if position.setdefault(name,order) != order:
                            raise ValueError("inconsistent order")
                        pair = row["input_sha256"],row["expected_sha256"]
                        unique.add(pair[0])
                        if inputs.setdefault(j,pair) != pair:
                            raise ValueError("engines received different inputs")
                        duration = int(row["batch_ns"])
                        if not 0 < int(row["latency_ns"]) <= duration:
                            raise ValueError("invalid timing")
                        batch.add(duration)
                    if len(batch) != 1:
                        raise ValueError("inconsistent batch")
                if sorted(position.values()) != list(range(4)):
                    raise ValueError("invalid rotation")
            if route != "health" and len(unique) != rounds*count:
                raise ValueError("repeated dynamic inputs")
    return meta,samples


def summarize(folder):
    meta,samples = checked(folder)
    lines = ["# Loopback HTTP comparison","",
             f"{meta['os']}, seed {meta['seed']}, {meta['rounds']} measured rounds per workload.",
             "Each cell gives median and p95 request latency in milliseconds. Lower is better.",
             "", "| Workload | Clients | Nexa | Rust | Node | Python |",
             "|---|---:|---:|---:|---:|---:|"]
    with (folder/"summary.csv").open("w",newline="") as f:
        w=csv.writer(f)
        w.writerow(["route","clients","engine","requests","median_ms","p95_ms","requests_per_second"])
        for route in ROUTES:
            for count in (1,4):
                cells=[]
                for name in ENGINES:
                    group=[v for k,v in samples.items() if k[:2]==(route,count) and k[3]==name]
                    times=sorted(int(row["latency_ns"])/1e6 for row in group)
                    elapsed=sum(int(row["batch_ns"]) for row in group if row["client"]=="0")
                    median=statistics.median(times)
                    p95=times[math.ceil(len(times)*.95)-1]
                    w.writerow([route,count,name,len(times),f"{median:.6f}",f"{p95:.6f}",f"{len(times)*1e9/elapsed:.2f}"])
                    cells.append(f"{median:.3f} / {p95:.3f}")
                lines.append(f"| {route} | {count} | "+" | ".join(cells)+" |")
    lines.extend(["","Peak server memory over the complete run in KiB",""])
    for name in ENGINES:
        lines.append(f"- {name} — {meta['server_peak_kib'][name] or 'unavailable'}")
    lines.extend(["","These are end-to-end measurements of four local service implementations.",
                  "They include the client and HTTP stack. They do not isolate compiler performance."])
    report="\n".join(lines)+"\n"
    (folder/"report.md").write_text(report,encoding="utf8")
    print(report)


if __name__=="__main__":
    summarize(Path(sys.argv[1]))
