# Native 0.27 process benchmark

Linux x86_64, 10 million integer updates, result 535401.
Eleven fresh processes per entry after two discarded warmups, rotated order. Includes startup and output. Build time excluded.
Nexa uses --direct with checked arithmetic. Rust uses -O. C++ uses /O2 on Windows or -O3 on Linux. Go uses its standard release settings.

| Engine | Median ms | Min ms | Max ms |
|---|---:|---:|---:|
| Nexa | 96.172 | 94.622 | 98.650 |
| Rust | 20.914 | 20.789 | 21.045 |
| C++ | 38.608 | 38.222 | 39.062 |
| Go | 22.837 | 21.900 | 23.335 |

- c++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- rustc 1.101.0 (4fe83d837 2026-12-22)
- go version go1.27.5 linux/amd64
