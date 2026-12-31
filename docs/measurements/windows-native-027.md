# Native 0.27 process benchmark

Windows AMD64, 10 million integer updates, result 535401.
Eleven fresh processes per entry after two discarded warmups, rotated order. Includes startup and output. Build time excluded.
Nexa uses --direct with checked arithmetic. Rust uses -O. C++ uses /O2 on Windows or -O3 on Linux. Go uses its standard release settings.

| Engine | Median ms | Min ms | Max ms |
|---|---:|---:|---:|
| Nexa | 75.392 | 72.858 | 78.049 |
| Rust | 19.995 | 19.436 | 20.991 |
| C++ | 33.972 | 33.370 | 36.684 |

- Microsoft (R) C/C++ Optimizing Compiler Version 19.52.37032 for x64
- rustc 1.100.1 (20ddd0171 2026-11-25)
- Go unavailable
