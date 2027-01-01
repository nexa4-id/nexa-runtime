"""Compare two compiled examples/gc-churn.nx programs on the same host."""
import csv
import statistics
import subprocess
import sys
import time
from pathlib import Path

before, after, output = map(Path, sys.argv[1:])
programs = [before.resolve(), after.resolve()]
samples = [[], []]
with output.open("w", newline="") as stream:
    writer = csv.writer(stream)
    writer.writerow(["sample", "baseline_ms", "candidate_ms"])
    for n in range(13):
        for i in (n % 2, 1 - n % 2):
            start = time.perf_counter_ns()
            value = subprocess.check_output([programs[i]], timeout=60)
            elapsed = (time.perf_counter_ns() - start) / 1e6
            if value.strip() != b"42":
                raise ValueError("Lost the retained object")
            samples[i].append(elapsed)
        if n >= 2:
            writer.writerow([n-1, samples[0][-1], samples[1][-1]])
print("Median ms", *(statistics.median(group[2:]) for group in samples))
