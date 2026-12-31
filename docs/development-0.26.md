# Nexa 0.26.0-dev.1

Versi pengembangan ini mempercepat loop integer berulang, mengurangi salinan variabel worker, dan membebaskan hasil tugas yang tidak lagi dibutuhkan saat fungsi selesai. Compiler yang ditulis dalam Nexa kini dapat menghasilkan percabangan WebAssembly. Runtime utama masih menggunakan Rust.

## Runtime

Each VM frame can reuse its most recent compiled integer loop on a matching back edge. The cache checks the integer slot mask before entry. Execution uses scratch registers so a failed guard or arithmetic overflow leaves the interpreter state available for fallback.

Worker jobs omit unused trailing slots. Slot indices remain stable and nested captures conservatively preserve their layout. When a named function returns successfully, the VM releases newly created task results except a returned handle. Older caller handles survive. This complements periodic task collection. It does not cancel running jobs or introduce a general tracing collector.

## Windows x64 measurements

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

The bootstrap compiler emits Wasm control flow for nested if, else if and else with signed integer comparisons and nonzero truth. Local shadowing ends at block exit. Both branches undergo name checks, while only the selected path evaluates arithmetic. The example prints 41.

```sh
nexa bootstrap compiler/bootstrap.nx examples/bootstrap-branches.nx --output branches.wasm
node tools/wasm.cjs branches.wasm
```

This stage still requires the Rust host. Its subset supports a single main function, up to eight nested branches, 64 local slots and 1024 source characters. Loops and user-defined helper functions remain outside the bootstrap subset. Run `python tools/test_24.py target/release/nexa` with Node installed to check Wasm parity and rejection cases.
