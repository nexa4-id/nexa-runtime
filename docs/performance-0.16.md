# Typed numeric calls in 0.16 alpha

Two release binaries ran the same Nexa source on Windows x64. Each sample started a new process with `jit --workers 1 --stats`. A loop called an annotated function 200,000 times. The script checked the result of 200000 and rejected any sample with an unexpected native function count. Version 0.15 ran the function through the VM. Version 0.16 completed 200,000 native function calls per sample.

| Parameter | 0.15 median | 0.16 median | Ratio |
|---|---:|---:|---:|
| int | 84.813 ms | 39.095 ms | 2.17x |
| float | 89.552 ms | 42.702 ms | 2.10x |

The script alternates which version runs first. It discards the first three pairs and reports the median of nine pairs per type. Measurements include process startup, parsing, compilation, loop execution and captured output. These numbers describe this small arithmetic workload. They do not measure array validation, GPU workloads or server throughput.

From the source directory run `python benchmarks/typed_calls.py PATH_TO_015 PATH_TO_016` with the two Windows release executables. The script writes the programs and samples.csv under target/typed-benchmark. See the [original samples](measurements/windows-x64-typed-0.16.csv).
