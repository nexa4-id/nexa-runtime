# Nexa 0.26.0-dev.2

Versi pengembangan ini mempercepat loop integer berulang, mengurangi salinan variabel worker, dan membebaskan hasil tugas yang tidak lagi dibutuhkan saat fungsi selesai. Compiler yang ditulis dalam Nexa kini dapat menghasilkan percabangan WebAssembly. Runtime utama masih menggunakan Rust.

## Phase 2

[Process benchmarks and raw samples](measurements/windows-026.md) cover a loop and a separate nested-call workload.

### Task lifetime and diagnostics

Each active bytecode frame checkpoints after 64 task allocations. A minor pass checks only recent task IDs against stack and local roots. Survivors enter the older generation. After 512 allocations, a major pass also considers older handles within that frame. Suspended caller IDs remain protected. Function return cleanup still applies. The immutable value graph continues to use reference counting.

```sh
nexa run examples/task-gc.nx --memory
nexa run examples/frame-gc.nx --check-leaks
```

The second command fails if observed text, JSON or closure allocations survive VM teardown. The profiler uses weak references. It cannot detect unobserved allocations, worker-private heaps, native leaks or OS resources. Peak pending counts task handles, not bytes. The promotions counter counts live IDs retained across generation boundaries.

### Native numeric functions

The JIT expands eligible straight-line helper calls up to four levels with private local slots. It rejects recursive expansion beyond the limit, side effects and nested type checks. Integer functions can reuse slots after the final read and share equal integer literals. The physical limit remains 32 slots. The expanded code and virtual value limits are 256 each.

Independent adjacent float operations can now execute as SIMD pairs automatically. Compare the counters and results with the scalar override.

```sh
nexa jit examples/simd.nx --stats
nexa jit examples/simd.nx --stats --no-simd
```

## Phase 1 runtime

Each VM frame can reuse its most recent compiled integer loop on a matching back edge. The cache checks the integer slot mask before entry. Execution uses scratch registers so a failed guard or arithmetic overflow leaves the interpreter state available for fallback.

Worker jobs omit unused trailing slots. Slot indices remain stable and nested captures conservatively preserve their layout. When a named function returns successfully, the VM releases newly created task results except a returned handle. Older caller handles survive. This complements periodic task collection. It does not cancel running jobs or introduce a general tracing collector.

## Windows x64 measurements for 0.26.0-dev.1

One worker, release builds, alternating process order, one discarded warm-up pair per workload and nine measured pairs. The baseline is v0.25.0-alpha.1 (69ee52f). [Raw samples](measurements/windows-runtime-026.csv) are specific to these programs and this machine.

| Workload and median statistic | 0.25 alpha | 0.26 dev |
| --- | ---: | ---: |
| repeated-loop.nx, warm JIT execution | 25.4298 ms | 4.7756 ms |
| frame-gc.nx, peak process working set | 39.42 MiB | 10.29 MiB |

The loop repeatedly enters a short inner loop and must print 67680000 without a bailout. The task program discards 30 large results and must print 30 with no surviving tasks. Working set includes the entire process. These measurements do not predict cold start or typical application throughput.

Run from the repository root with two separately built release executables and CPython on Windows. The script writes target/runtime-026.csv.

```powershell
py -3 benchmarks/runtime_026.py target/nexa25.exe target/nexa26.exe
target/nexa26.exe run examples/frame-gc.nx --memory --workers 1
```

## Compiler written in Nexa

The bootstrap compiler emits Wasm control flow for nested if, else if and else with signed integer comparisons and nonzero truth. Local shadowing ends at block exit. Both branches undergo name checks, while only the selected path evaluates arithmetic. The branch example prints 41. The second example uses two arithmetic functions and a while loop to sum five squares and prints 55.

```sh
nexa bootstrap compiler/bootstrap.nx examples/bootstrap-branches.nx --output branches.wasm
node tools/wasm.cjs branches.wasm
nexa bootstrap compiler/bootstrap.nx examples/bootstrap-functions.nx --output functions.wasm
node tools/wasm.cjs functions.wasm
```

This stage still requires the Rust host. Define up to 16 integer helpers before main. Each accepts zero to two parameters and returns one arithmetic expression over parameters and literals. Main can call helpers in argument expressions. Helper bodies cannot call other functions. The compiler emits Wasm functions, calls and structured loops. It evaluates the live path during compilation for checked arithmetic. Each while loop permits 256 iterations. Nested loops, break and continue remain unsupported. Limits include eight control levels, 64 local slots and 1024 source characters. Run `python tools/test_24.py target/release/nexa` with Node installed to check Wasm parity and rejection cases.
