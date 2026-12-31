# Nexa 0.13 alpha performance record

## Optimizer scope

The compiler validates calls even in unreachable code. Constant folding covers checked integer addition, subtraction, multiplication and division within one basic block. Failed operations retain their runtime error. Straight-line JIT functions may inline a unary arithmetic leaf that reads its input first and exactly once. Integer last-use analysis lets a destination share a source location. Floating-point intermediates remain available for validation.

The VM reuses call buffers within a single caller. Each recursive invocation owns its buffers. `std.math.multiply([2,3],[4,5])` returns a floating-point array with values 8 and 15. Equal lengths and finite numeric products are required. The four-element product path shares the standard library dot-product dispatcher. These changes do not establish a speedup over 0.12 without a paired comparison.

## Windows x64 process measurements

Run `cargo build --locked --release`, then `python benchmarks/engines.py`. All engines calculate the same recurrence for one million iterations. Each run checks the independently computed result 666669. NexaJIT also requires a native completion. Launch order rotates. The median uses nine samples after two warmups per engine. Process creation, parsing where applicable, computation and captured output are included. Offline compilation of Rust, Go and the Nexa runtime is excluded.

| Runtime | Median ms |
|---|---:|
| Rust 1.100.1 optimized | 14.3782 |
| NexaJIT, one worker | 20.2281 |
| Nexa VM, one worker | 30.1424 |
| Node.js 26.13.0 | 81.0626 |
| Python 3.15.3 | 353.4079 |

Go was unavailable on this machine. See [raw samples](measurements/windows-x64-process.csv). These numbers cover one workload and include Windows launch overhead.

## Persistent cache

Run `python benchmarks/cache_startup.py` for the native.nx example. The script rotates three conditions, validates disk counters and output, and records nine new processes per condition after three warmups. The cache-disabled median was 14.1281 ms. Populating a new cache took 21.2308 ms. A verified hit took 16.3054 ms. [Raw samples](measurements/windows-x64-cache.csv) show the spread. A hit avoids writes but still regenerates machine code for exact validation. The cache remains optional and the startup objective remains open.
