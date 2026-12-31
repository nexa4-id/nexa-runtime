## Nexa process benchmark

Windows AMD64 · one million integer iterations · checked result 666669

Median of nine fresh processes after two discarded runs. Includes startup and output. Compilation of standalone executables is excluded. Nexa VM and JIT parse source each run.

| Runtime | Median ms | Min ms | Max ms |
|---|---:|---:|---:|
| Nexa VM | 20.030 | 18.837 | 24.788 |
| Nexa JIT | 11.538 | 10.922 | 12.013 |
| Nexa native | 7.199 | 6.944 | 7.622 |
| Python | 132.876 | 128.837 | 170.879 |
| JavaScript / Node.js | 43.236 | 41.246 | 48.044 |
| Rust | 7.322 | 6.757 | 8.649 |

Python 3.15.3
- node: v26.13.0
- rust: rustc 1.100.1 (20ddd0171 2026-11-25)
- go: unavailable

Run with `python benchmarks/engines.py --require-all` on the same machine for complete comparisons.
