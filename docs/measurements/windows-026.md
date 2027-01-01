# Nexa 0.26.0-dev.2 on Windows x64

[Loop samples](windows-engines-026.csv) · [Nested call samples](windows-calls-026.csv)

Both tests use the same integer recurrence. The second expresses the arithmetic through two functions and runs fewer iterations. Compare runtimes within a table. Process startup contributes to all timings. Small differences between native builds fall within observed run-to-run variation. Go was unavailable locally and is required by the Linux benchmark workflow.

Build with `cargo build --release --locked` in the repository root. The benchmark reads `NEXA_BENCH_BIN` when the executable is outside target/release. Omit `--require-all` to allow missing compilers.

## Integer loop

Windows AMD64 · 1,000,000 integer iterations (loop) · checked result 666669

Median of nine fresh processes after two discarded runs. Includes startup and output. Compilation of standalone executables is excluded. Nexa VM and JIT parse source each run.

| Runtime | Median ms | Min ms | Max ms |
|---|---:|---:|---:|
| Nexa VM | 19.158 | 18.921 | 23.472 |
| Nexa JIT | 11.419 | 10.655 | 11.867 |
| Nexa native | 7.188 | 6.935 | 8.019 |
| Python | 134.875 | 129.124 | 143.204 |
| JavaScript / Node.js | 44.308 | 42.186 | 46.476 |
| Rust | 7.129 | 6.654 | 10.765 |

Python 3.15.3
- node: v26.13.0
- rust: rustc 1.100.1 (20ddd0171 2026-11-25)
- go: unavailable

Run with `python benchmarks/engines.py --require-all` on the same machine for complete comparisons.

## Nested calls

Windows AMD64 · 100,000 integer iterations (nested calls) · checked result 993227

Median of nine fresh processes after two discarded runs. Includes startup and output. Compilation of standalone executables is excluded. Nexa VM and JIT parse source each run.

| Runtime | Median ms | Min ms | Max ms |
|---|---:|---:|---:|
| Nexa VM | 34.865 | 34.114 | 35.774 |
| Nexa JIT | 17.497 | 17.016 | 19.884 |
| Nexa native | 5.750 | 5.442 | 6.402 |
| Python | 34.061 | 33.099 | 35.888 |
| JavaScript / Node.js | 38.212 | 36.423 | 40.185 |
| Rust | 5.758 | 5.511 | 6.529 |

Python 3.15.3
- node: v26.13.0
- rust: rustc 1.100.1 (20ddd0171 2026-11-25)
- go: unavailable

Run with `python benchmarks/engines.py --calls --require-all` on the same machine for complete comparisons.
