"""Two concurrent invoice batches. Timings include startup and stdout."""
import csv
import os
from pathlib import Path
import statistics
import subprocess
import time
import uuid

root = Path(__file__).resolve().parents[1]
exe = ".exe" if os.name == "nt" else ""
nexa = root / "target/release" / ("nexa" + exe)
source = root / "examples/invoices.nx"
native = root / "target" / ("invoices-" + uuid.uuid4().hex + exe)
expected = sum(c*q + c*q*11//100 for c,q in [(1250,2),(799,3),(4200,1)]) * 20000
commands = {
    "vm1": [nexa, "run", source, "--workers", "1"],
    "vm2": [nexa, "run", source, "--workers", "2"],
    "native": [native],
}
samples = {name: [] for name in commands}
subprocess.run([nexa,"build",source,"--strict","--native","--output",native],check=True)
try:
    print("Native bytes",native.stat().st_size)
    with (root/"target/invoices.csv").open("w",newline="",encoding="utf8") as file:
        writer=csv.writer(file)
        writer.writerow(["trial","mode","ms","cents"])
        for trial in range(11):
            order=list(commands)
            start=trial % len(order)
            for name in order[start:]+order[:start]:
                before=time.perf_counter_ns()
                result=subprocess.run(commands[name],check=True,capture_output=True,text=True,timeout=60)
                ms=(time.perf_counter_ns()-before)/1e6
                if result.stdout.splitlines()!=["Total cents",str(expected)]:
                    raise RuntimeError((name,result.stdout))
                if trial>=2:
                    samples[name].append(ms)
                    writer.writerow([trial-1,name,ms,expected])
    for name,values in samples.items():
        print(name,"median ms",round(statistics.median(values),4),"cents",expected)
finally:
    native.unlink(missing_ok=True)
