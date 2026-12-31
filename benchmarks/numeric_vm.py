"""Compare two release builds of the Nexa VM, including process startup."""
import argparse
import csv
from pathlib import Path
import platform
from statistics import median
import subprocess
import time

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("baseline", type=Path)
parser.add_argument("candidate", type=Path)
parser.add_argument("--output", type=Path, default=Path("target/numeric-vm"))
args = parser.parse_args()
args.output.mkdir(exist_ok=True, parents=True)
builds = {"baseline": args.baseline.resolve(), "candidate": args.candidate.resolve()}
count = 1_000_000
# Only binary fractions and exactly representable totals are used.
cases = {
    "trajectory": ("let position=0.0;let speed=0.25;", "i<1000000",
                   "position=position+speed;speed=speed+0.125;", "position",
                   count // 4 + count * (count - 1) // 16),
    "float_chain": ("let x=0.0;", "x<250000.0",
                    "x=x*1.0+0.25;", "x", count // 4),
    "integer_control": ("let x=0;", "i<1000000",
                        "x=x+i;", "x", count * (count - 1) // 2),
}
print(platform.system(), platform.machine(), "one worker, cold processes")
with (args.output / "samples.csv").open("w", newline="", encoding="utf8") as file:
    writer = csv.writer(file)
    writer.writerow(["case", "round", "build", "elapsed_ms", "result"])
    for name, (init, condition, body, variable, expected) in cases.items():
        source = args.output / (name + ".nx")
        source.write_text(
            f"fn main(){{ let i=0; {init} while({condition}){{ {body} i=i+1; }}"
            f"print({variable}); print(i); }}", encoding="utf8")
        rows = {label: [] for label in builds}
        for index in range(12):
            order = list(builds)[::1 if index % 2 == 0 else -1]
            for label in order:
                command = [builds[label], "run", source, "--workers", "1"]
                start = time.perf_counter_ns()
                run = subprocess.run(command, capture_output=True, text=True, timeout=30, check=True)
                elapsed = (time.perf_counter_ns() - start) / 1e6
                if run.stdout.splitlines() != [str(expected), str(count)]:
                    raise ValueError((name, label, expected, run.stdout, run.stderr))
                if index >= 2:
                    rows[label].append(elapsed)
                    writer.writerow([name, index - 1, label, elapsed, expected])
        old, new = (median(rows[label]) for label in builds)
        print(f"{name}: {old:.3f} ms -> {new:.3f} ms ({old/new:.2f}x)", flush=True)
