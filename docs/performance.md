# NexaJIT 0.12 alpha

## Usage

From a Windows x64 release ZIP, run the following commands in PowerShell.

```powershell
.\nexa.exe run examples\hot-loop.nx --workers 1
.\nexa.exe jit examples\hot-loop.nx --workers 1 --stats
.\nexa.exe jit examples\hot-loop.nx --workers 1 --bench
```

The sum is 500000500000. The default portable VM remains available with `run`. The opt-in `jit` command uses the Nexa compiler and VM with an in-process native compiler. The V8 bridge was removed. No external compiler or Node process runs at runtime. From Rust use `Vm::with_jit(workers)` and `vm.jit_stats()`. Reuse one VM to reuse compiled code.

## Scope and safeguards

Nexa profiles backward branches. After 16 visits to a loop edge it attempts to lower integer operations to a register representation. The x64 backend handles addition, subtraction, multiplication, checked multiply-add, signed comparisons, and branches within eligible loops. It keeps up to four frequently accessed locals in CPU registers and spills others into a private array. The compiler may turn guarded updates into conditional moves.

Loop bodies are limited to 1,024 instructions and slots 0–31. Division stays on the portable path. Floats, strings, calls, task submission, printing and other unsupported operations inside a loop prevent native lowering of that loop. Functions and worker tasks can contain eligible loops. Windows x64 has been tested locally. Linux x64 and little-endian Linux ARM64 have experimental backends pending CI verification. Other targets use the VM.

## Functions and vectors

Run `nexa jit examples/native.nx --stats --cache-dir .nexa-cache` twice. Expect 17, 4.5 and 30. The second process should show two disk hits. The optional disk cache validates against fresh emission, so it still pays code generation costs at startup. Use a private cache directory. See the [internal review](native-safety.md).

Each function can specialize on first call for homogeneous integer or float arguments. Eligible bodies use locals, constants, addition, subtraction, multiplication and float division with a single straight-line return. The compiler examines at most 256 instructions and maps up to 256 virtual integer values onto 32 physical slots using last-use information. Float intermediates keep distinct slots for validity checks. Branching, recursive and mixed-argument calls use VM frames. x64 skips unchanged register stores and can reuse XMM0 across consecutive float operations.

The standard library batches products in `std.math.dot` with AVX or NEON when available and preserves scalar addition order. Short tails and unsupported CPUs use scalar arithmetic. General loop auto-vectorization is still open.

### Experimental automatic pairing in numeric functions

Pairing is automatic in 0.26.0-dev.2. Short functions can run more slowly. Compare scalar execution with `--no-simd` or `Vm::with_jit_options(1, None, false)`. This switch does not affect the standard library dot product.

Run `nexa jit examples/simd.nx --simd --stats`. On a supported host the result is 10.5 and `simd_pairs=1`. The counter records pairs in newly compiled kernels once, regardless of execution count or bailout. This optimization uses SSE2 on x64 and NEON on supported ARM64 hosts. It can combine adjacent independent operations of the same kind (+, -, *, /) when their destinations and corresponding operands occupy consecutive slots. An operation that consumes the previous result remains scalar. Nexa checks both results before returning and replays the original bytecode on a non-finite value.

Use `cargo run --locked --release --example simd_compare` for 21 paired measurements after three warmups. The benchmark runs the same bytecode with pairing disabled and enabled. Each timed sample includes the calling loop and 100,000 function calls. Dynamic-code restrictions may prevent native compilation.

Each VM retains at most 128 compiled kernels keyed by their lowered instructions. Cache entries are shared across worker threads. Each invocation uses separate scratch storage. Pages transition from writable to executable/read-only before use. Only successful native exits commit local values. Arithmetic overflow discards tentative writes so the VM can replay the loop with its usual source diagnostics. The native backend includes unsafe platform calls and has not undergone independent security review. Use trusted programs only.

## Reading statistics

Counters are cumulative per VM. `compiled` counts kernels created, `hits` counts kernel map hits, `completed` counts successful native loops and functions, `functions` counts successful native calls, `floats` counts their floating-point subset, `bailouts` counts aborted native executions, and `fallback` counts hot loop attempts that stayed in the VM. Programs without eligible code can show zero in every counter. The CLI prints diagnostics to stderr.

`--bench` executes the program 12 times, verifies stable output and requires at least one completed native loop or function per run. It reports the first run separately and the median of the last nine runs. Startup, source compilation, and terminal printing are outside that timer.

## Historical comparison with the VM (0.11)

The paired benchmark used a Windows 11 Intel Core i5-13450HX with 16 logical processors. Each sample evaluates 16 independent integer recurrences of 50,000 iterations each. Both engines receive the same compiled bytecode, and alternate execution order. Every result must match an independent Rust calculation. Each configuration used three warmups and nine timed repetitions. These are warm execution times in milliseconds for this particular workload.

| Configuration | VM | NexaJIT | Speedup |
| --- | ---: | ---: | ---: |
| serial | 7.7760 | 1.6179 | 4.81x |
| pool 1 | 8.0811 | 1.7840 | 4.53x |
| pool 2 | 4.0800 | 0.9094 | 4.49x |
| pool 4 | 2.1379 | 0.5433 | 3.94x |
| pool 8 | 1.2975 | 0.3942 | 3.29x |
| pool 16 | 1.1246 | 0.3087 | 3.64x |

Each configuration compiled once and recorded 191 cache hits, 192 successful native loop executions, and zero bailouts. A separate test times 100,000 calls to a function that computes `y = x + 1` then returns `y * 3 - y - y`. With three warmups and nine alternating paired measurements, integer calls took 26.5870 ms in the VM and 5.0750 ms with JIT (5.24x). Float calls took 27.1684 ms and 5.4728 ms (4.96x). These timings include the calling loop and exclude process startup. Neither benchmark measures SIMD throughput.

Reproduce from the source root on Windows x64 with Rust installed.

```powershell
cargo test --locked --all-targets
cargo test --release --locked --all-targets
cargo run --release --locked --example jit_compare > jit-compare.csv
cargo run --release --locked --example function_compare > functions.csv
```

See [the benchmark](../examples/jit_compare.rs), [loop lowering](../src/vm/trace.rs), [x64 emitter](../src/vm/trace/native/x64.rs) and [differential tests](../tests/nexajit.rs).
