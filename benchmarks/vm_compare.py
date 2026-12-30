"""Alternate the baseline and current release against identical invoice input."""
import csv
import statistics
import subprocess
import sys
import time
from pathlib import Path

root=Path(__file__).resolve().parents[1]
baseline,current=map(Path,sys.argv[1:])
commands=[(engine,n,[exe,"run",root/"examples/invoices.nx","--workers",str(n)])
          for n in (1,2) for engine,exe in [("baseline",baseline),("current",current)]]
samples={(engine,n):[] for engine,n,_ in commands}
(root/"target").mkdir(exist_ok=True)
with (root/"target/vm-compare.csv").open("w",newline="",encoding="utf8") as f:
    writer=csv.writer(f)
    writer.writerow(["run","engine","workers","ms"])
    for i in range(14):
        for engine,n,command in (commands if i%2==0 else reversed(commands)):
            start=time.perf_counter_ns()
            output=subprocess.check_output(command,text=True,timeout=60)
            elapsed=(time.perf_counter_ns()-start)/1e6
            if output.splitlines()!=["Total cents","201940000"]:
                raise RuntimeError(output)
            if i>=2:
                samples[engine,n].append(elapsed)
                writer.writerow([i-1,engine,n,elapsed])
for key,values in samples.items():
    print(*key,round(statistics.median(values),4),"ms")
