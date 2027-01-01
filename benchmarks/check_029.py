"""Summarize the native comparison without treating noisy timing as a CI failure."""
import csv
import math
from pathlib import Path
from statistics import median
import sys

root = Path(sys.argv[1])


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
print("Median below 20 ms:", times["Nexa"] < 20)
print(f"Median time change: {(times['Nexa']/times['Baseline']-1)*100:+.2f}%")
print(f"Median peak memory change: {memory['Nexa']-memory['Baseline']:+g} KiB")
