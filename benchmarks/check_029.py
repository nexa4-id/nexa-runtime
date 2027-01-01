"""Validate benchmark samples and optionally enforce the Linux x64 release target."""
import argparse
import csv
import math
from pathlib import Path
from statistics import median

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("root", type=Path)
parser.add_argument("--linux-release", action="store_true")
args = parser.parse_args()
root = args.root


def samples(file, column):
    groups = {}
    with (root / file).open(newline="") as stream:
        for row in csv.DictReader(stream):
            name = row["engine"]
            group = groups.setdefault(name, {})
            i, value = int(row["sample"]), float(row[column])
            if i in group or not 1 <= i <= 11 or not math.isfinite(value) or value <= 0:
                raise ValueError(f"Invalid or unavailable {column} for {name}, sample {i}")
            if column == "ms" and row["result"] != "535401":
                raise ValueError(f"Unexpected result for {name}")
            group[i] = value
    if not {"Nexa", "Baseline"} <= groups.keys() or any(len(g) != 11 for g in groups.values()):
        raise ValueError(f"Incomplete samples in {file}")
    return {name: median(group.values()) for name, group in groups.items()}


times = samples("samples.csv", "ms")
memory = samples("memory.csv", "peak_kib")
if times.keys() != memory.keys():
    raise ValueError("Timing and memory engines differ")
if args.linux_release:
    if times.keys() != {"Nexa", "Baseline", "Rust", "Cpp", "Go"}:
        raise SystemExit("Expected Nexa, 0.30 baseline, Rust, C++ and Go")
    report = (root / "report.md").read_text(encoding="utf8").splitlines()
    if "Linux x86_64, 10 million integer updates, result 535401." not in report:
        raise SystemExit("Expected the Linux x86_64 workload")
    if not any(line.startswith("Nexa uses standalone nexac with checked arithmetic.") for line in report):
        raise SystemExit("Expected standalone nexac with checked arithmetic")
for name in times:
    print(f"{name} median {times[name]:.6f} ms, peak {memory[name]:g} KiB")
print(f"Median time change: {(times['Nexa']/times['Baseline']-1)*100:+.2f}%")
print(f"Median peak memory change: {memory['Nexa']-memory['Baseline']:+g} KiB")
if args.linux_release and times["Nexa"] >= 20:
    raise SystemExit("Release blocked. Nexa median must be strictly below 20 ms.")
print("Median below 20 ms:", times["Nexa"] < 20)

print("0.31 target below 12 ms:", times["Nexa"] < 12)
