# Nexa 0.25 development preview

This branch still reports the public alpha version 0.24.0-alpha.1. Build from this branch to try the changes below.

Versi pengembangan ini masih memakai nomor versi Public Alpha. Gunakan hasil kompilasi cabang ini untuk mencoba fungsi klasifikasi, penjadwalan tugas, dan compiler Wasm yang baru. Angka pengukuran hanya berlaku untuk beban kerja yang dijelaskan di bawah.

## Worker memory and scheduling

Each task returns one result through a single-slot channel. With four workers and 50,000 integer tasks submitted before waiting, median peak process working set fell from 85.79 to 45.12 MiB on Windows x64. The [seven paired samples](measurements/windows-queued-results.csv) compare commit 14f54ec with the channel change alone. This measures retained task handles. Other programs may see different savings.

To repeat on Windows, copy `examples/queued_results.rs` into a separate checkout of 14f54ec. Run `cargo build --locked --release --example queued_results` in both trees with separate target directories. From the new checkout run the following with the two executable paths.

```powershell
python benchmarks/queued_results.py ../baseline/target/release/examples/queued_results.exe target/release/examples/queued_results.exe
```

When the bounded VM queue fills, the submitting thread executes the incoming task and returns a ready handle. This can delay the caller. Worker errors still surface on wait. Public Rust submissions retain their asynchronous behavior. Multicore throughput has yet to be measured.

## Native execution and tensors

NexaJIT can compile unary negation in eligible integer and floating-point functions. Checked integer overflow falls back to the VM. The MSE gradient shares the eight-column accumulation loop with matrix operations. AVX and ARM64 NEON targets allow compiler vectorization with a portable fallback and scalar remainder. ARM64 and per-kernel speedups still need measurements.

`std.ai.cross_entropy(logits, labels)` accepts a nonempty rectangular matrix of scores and one zero-based integer class per row. It subtracts each row maximum before exponentiation and returns mean loss and the gradient with respect to the input scores. Try the [classifier](../examples/classifier-loss.nx) with the commands below. The expected loss is about 0.126928.

```sh
cargo build --release --locked
cargo run --release -- run examples/classifier-loss.nx
```

## Process benchmark

See the [local report](measurements/windows-engines-025.md) and [raw samples](measurements/windows-engines-025.csv). This single integer recurrence includes process startup. The native and Rust ranges overlap. Go was unavailable locally. CI requires Python, Node.js, Go and Rust and uploads the report, sources and samples as the process-benchmark artifact.

```sh
python benchmarks/engines.py --require-all
```

## Compiler written in Nexa

The [stage-one compiler](../compiler/bootstrap.nx) now emits Wasm local.get and local.set for up to 64 integer locals. It supports reassignment, unary minus and line comments. It checks arithmetic while emitting code and rejects duplicate or unknown names. It accepts only straight-line main programs up to 1,024 characters. It still needs the host runtime and cannot compile itself.

```sh
cargo run --release -- bootstrap compiler/bootstrap.nx examples/bootstrap-locals.nx --output target/locals.wasm
node tools/wasm.cjs target/locals.wasm
```

Expected output is 42 followed by -6.
