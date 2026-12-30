"""Compare new processes with no cache, a new cache, and a validated disk hit."""
import csv
from pathlib import Path
import statistics
import subprocess
import sys
import time

binary = Path("target/release/nexa" + (".exe" if sys.platform == "win32" else ""))
samples = {"off": [], "cold": [], "hit": []}
root=Path("target")/f"cache-bench-{time.time_ns()}"
with open("target/cache-startup.csv","w",newline="") as f:
    writer=csv.writer(f)
    writer.writerow(["sample","mode","ms"])
    for n in range(12):
        modes=list(samples)
        for mode in modes[n%3:]+modes[:n%3]:
            args=[binary,"jit","examples/native.nx","--workers","1","--stats"]
            if mode!="off":
                args.extend(["--cache-dir",Path(root)/(str(n) if mode=="cold" else "shared")])
            start=time.perf_counter_ns()
            p=subprocess.run(args,check=True,capture_output=True,text=True,timeout=30)
            ms=(time.perf_counter_ns()-start)/1e6
            hits=2 if mode=="hit" and n else 0
            writes=2 if mode!="off" and not hits else 0
            if p.stdout.splitlines()!=["17","4.5","30"] or f"disk_hits={hits} disk_writes={writes} disk_rejects=0" not in p.stderr:
                raise RuntimeError((mode,p.stdout,p.stderr))
            if n>=3:
                samples[mode].append(ms)
                writer.writerow([n-2,mode,ms])
for mode,rows in samples.items():
    print(mode,round(statistics.median(rows),4),"ms")
