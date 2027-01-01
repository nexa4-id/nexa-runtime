# Native process benchmark

Windows AMD64, 10 million integer updates, result 535401.
Eleven fresh processes per entry after two discarded warmups, rotated order. Includes startup and output. Build time excluded.
Nexa uses standalone nexac with checked arithmetic. Rust uses -O. C++ uses /O2 on Windows or -O3 on Linux. Go uses its standard release settings.

| Engine | Median ms | Min ms | Max ms |
|---|---:|---:|---:|
| Nexa | 16.457 | 15.822 | 18.017 |
| Baseline | 22.825 | 22.058 | 31.223 |
| Rust | 19.830 | 19.113 | 20.997 |
| C++ | 34.133 | 33.189 | 37.887 |

- Microsoft (R) C/C++ Optimizing Compiler Version 19.52.37032 for x64
- rustc 1.100.1 (20ddd0171 2026-11-25)
- Go unavailable

## Peak resident memory

Eleven separate runs per executable. Windows uses peak working set. Linux uses GNU time maximum RSS. Zero indicates unavailable accounting.

| Engine | Median KiB | Executable bytes |
|---|---:|---:|
| Nexa | 3248 | 1536 |
| Baseline | 3248 | 1536 |
| Rust | 4328 | 131072 |
| C++ | 3936 | 141824 |

## Reproduction

Baseline used the local Nexa 0.28 alpha 1 Windows package's standalone compiler.
Nexa used the candidate x64 backend after a full Core bootstrap. Both compiled
the same program. The direct CLI produced the same executable as standalone
Nexa. The candidate reduced median elapsed time by 27.90% with equal median
peak working sets. These numbers apply to this Windows machine and workload.
The Linux release runner needs a separate measurement.

From a Visual Studio x64 developer shell, save the 0.28 compiler to
`target/baseline.exe` before rebuilding. Run the following commands.

```sh
python compiler/c11/build.py bootstrap
python compiler/c11/check_integer.py target/c11/nexac.exe
python benchmarks/native_027.py target/c11/nexac.exe --standalone --memory --baseline-nexac target/baseline.exe --output-dir target/native-029
python benchmarks/check_029.py target/native-029
```

[Timing samples](samples.csv) and [peak working sets](memory.csv) include every measured run.
