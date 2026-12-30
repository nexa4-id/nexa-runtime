"""Run from the source root with paths to 0.15 and 0.16 release binaries."""
import csv
from pathlib import Path
import re
from statistics import median
from subprocess import run
import sys
from time import perf_counter_ns

old, new = sys.argv[1:]
out = Path("target/typed-benchmark")
out.mkdir(parents=True, exist_ok=True)
with (out / "samples.csv").open("w", newline="") as samples:
    writer = csv.writer(samples)
    writer.writerow(["type", "sample", "v015_ms", "v016_ms"])
    for kind, start in [("int", "0"), ("float", "0.0")]:
        program = out / (kind + ".nx")
        program.write_text(f"""
fn inc(x: {kind}) -> {kind} {{
    let y: {kind} = x + 1;
    return y * 2 - y;
}}
fn main() {{
    let i = 0;
    let x = {start};
    while (i < 200000) {{
        x = inc(x);
        i = i + 1;
    }}
    print(x);
}}
""", encoding="utf8")
        values = [[], []]
        for n in range(12):
            for idx in (n % 2, 1 - n % 2):
                cmd = [[old, new][idx], "jit", str(program), "--workers", "1", "--stats"]
                begin = perf_counter_ns()
                p = run(cmd, capture_output=True, text=True, check=True, timeout=60)
                elapsed = (perf_counter_ns() - begin) / 1e6
                match = re.search(r"functions=(\d+)", p.stderr)
                if p.stdout.strip() != "200000" or not match or int(match[1]) != idx * 200000:
                    raise RuntimeError((cmd, p.stdout, p.stderr))
                if n >= 3:
                    values[idx].append(elapsed)
            if n >= 3:
                writer.writerow([kind, n - 2, values[0][-1], values[1][-1]])
        a, b = map(median, values)
        print(f"{kind}  0.15 {a:.3f} ms  0.16 {b:.3f} ms  ratio {a/b:.2f}x")
