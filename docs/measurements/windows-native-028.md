# Native process benchmark

Windows AMD64, 10 million integer updates, result 535401.
Eleven fresh processes per entry after two discarded warmups, rotated order. Includes startup and output. Build time excluded.
Nexa uses standalone nexac with checked arithmetic. Rust uses -O. C++ uses /O2 on Windows or -O3 on Linux. Go uses its standard release settings.

| Engine | Median ms | Min ms | Max ms |
|---|---:|---:|---:|
| Nexa | 22.845 | 22.587 | 26.693 |
| Baseline | 74.408 | 72.085 | 75.570 |
| Rust | 19.845 | 19.532 | 20.671 |
| C++ | 34.052 | 32.768 | 35.322 |

- Baseline: Nexa 0.27.0-alpha.1 on windows-x86_64
- Microsoft (R) C/C++ Optimizing Compiler Version 19.52.37032 for x64
- rustc 1.100.1 (20ddd0171 2026-11-25)
- Go unavailable

## Peak resident memory

Eleven separate runs per executable. Windows uses peak working set. Linux uses GNU time maximum RSS. Zero indicates unavailable accounting.

| Engine | Median KiB | Executable bytes |
|---|---:|---:|
| Nexa | 3248 | 1536 |
| Baseline | 3248 | 2048 |
| Rust | 4324 | 131072 |
| C++ | 3932 | 141824 |
