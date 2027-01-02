# Native process benchmark

Linux x86_64, 10 million integer updates, result 535401.
Eleven fresh processes per entry after two discarded warmups, rotated order. Includes startup and output. Build time excluded.
Nexa uses standalone nexac with checked arithmetic. Rust uses -O. C++ uses /O2 on Windows or -O3 on Linux. Go uses its standard release settings.

| Engine | Median ms | Min ms | Max ms |
|---|---:|---:|---:|
| Nexa | 14.015 | 13.974 | 14.086 |
| Baseline | 22.360 | 22.295 | 23.225 |
| Rust | 17.306 | 17.278 | 17.380 |
| C++ | 26.840 | 26.768 | 26.934 |
| Go | 18.062 | 17.920 | 19.211 |

- c++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- rustc 1.101.0 (4fe83d837 2026-12-22)
- go version go1.27.5 linux/amd64

## Peak resident memory

Eleven separate runs per executable. Windows uses peak working set. Linux uses GNU time maximum RSS. Zero indicates unavailable accounting.

| Engine | Median KiB | Executable bytes |
|---|---:|---:|
| Nexa | 392 | 538 |
| Baseline | 392 | 554 |
| Rust | 2148 | 4607520 |
| C++ | 1544 | 15960 |
| Go | 1796 | 2346369 |

## Nexa 0.29 candidate

[Linux x64 job](https://github.com/nexa4-id/nexa-runtime/actions/runs/53109569195/job/164460265946)
tested commit `9de665c61e566217582c570db7f8a090ce1cc607` against Nexa 0.28
(`268c2f4094e1b69b57cc288e94d47eedc1538877`) on the same runner.

All 11 Nexa samples were below 20 ms. Median elapsed time fell from
22.359503 ms to 14.014501 ms (37.32%). Both versions recorded a median
peak RSS of 392 KiB. These results cover this integer workload only.

Recheck the [timings](samples.csv) and [memory samples](memory.csv) from the repository root.

```sh
python benchmarks/check_029.py docs/measurements/linux-029 --linux-release
```
