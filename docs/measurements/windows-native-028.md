# Native process benchmark

Windows AMD64, 10 million integer updates, result 535401.
Eleven fresh processes per entry after two discarded warmups, rotated order. Includes startup and output. Build time excluded.
Nexa uses --direct with checked arithmetic. Rust uses -O. C++ uses /O2 on Windows or -O3 on Linux. Go uses its standard release settings.

| Engine | Median ms | Min ms | Max ms |
|---|---:|---:|---:|
| Nexa | 51.102 | 47.055 | 56.974 |
| Baseline | 123.091 | 106.723 | 141.211 |
| Rust | 40.096 | 38.374 | 45.487 |
| C++ | 55.395 | 49.197 | 57.963 |

- Baseline: Nexa 0.27.0-alpha.1 on windows-x86_64
- Microsoft (R) C/C++ Optimizing Compiler Version 19.52.37032 for x64
- rustc 1.100.1 (20ddd0171 2026-11-25)
- Go unavailable

## Peak resident memory

Eleven separate runs per executable. Windows uses peak working set. Linux uses GNU time maximum RSS. Zero indicates unavailable accounting.

| Engine | Median KiB | Executable bytes |
|---|---:|---:|
| Nexa | 3008 | 1536 |
| Baseline | 3008 | 2048 |
| Rust | 4084 | 131072 |
| C++ | 3692 | 141824 |
