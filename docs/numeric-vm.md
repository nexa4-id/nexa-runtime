# Numeric execution in the Nexa VM

This development change extends the integer interpreter optimization to
floating-point locals. Users can try the [signal energy exercise](../examples/parallel-energy.nx)
with the existing public alpha. The faster execution path requires a new build.

## What changed

In assignments such as `position = position + speed;`, the VM can read two
locals and write the result directly. It also recognizes left-associated
arithmetic chains and comparisons immediately followed by conditional jumps.
An eligible float chain must start with a floating-point local. Subsequent
operands may be floating-point values or integers accepted by the VM's
existing conversion rule. Operations run in source order.

The destination changes only after every operation succeeds. Unsupported
instructions, changing types, failed conversions and nonfinite intermediates
fall back to normal execution, preserving error locations. No JIT is required.

## Windows x64 results

Median elapsed wall time per process on an Intel Core i5-13450HX, compiled
with rustc 1.100.1 in release mode. The baseline was commit 454d4fd.

| One million iterations | Baseline | Candidate | Baseline / candidate |
| --- | ---: | ---: | ---: |
| Position and speed updates | 149.435 ms | 69.492 ms | 2.15× |
| Floating-point comparison and arithmetic chain | 207.430 ms | 63.118 ms | 3.29× |
| Integer accumulation control | 32.485 ms | 32.345 ms | 1.00× |

The [60 raw measurements](measurements/windows-x64-numeric-vm.csv) include
startup, compilation, execution and output. Each sample launches a new process
with one worker. The runner alternates build order and discards two warm-up
rounds before recording ten rounds per case. It checks both the result and
iteration count using exact binary fractions. The chain is synthetic and
intentionally includes multiplication by 1.0. These results describe only
these VM workloads on this host. They do not predict worker scaling, JIT
performance or a speedup for every program.

## Reproduce

Run from the development checkout with Python 3 and the same Rust toolchain
for both builds. Choose an unused directory for the baseline.

```sh
git worktree add --detach ../nexa-baseline 454d4fd
cargo build --locked --release --bin nexa --manifest-path ../nexa-baseline/Cargo.toml --target-dir target/baseline
cargo build --locked --release --bin nexa --target-dir target/candidate
python benchmarks/numeric_vm.py target/baseline/release/nexa target/candidate/release/nexa
```

On Windows append .exe to both executable paths. Inspect generated programs
and samples.csv in target/numeric-vm. For a functional check run
`cargo test --locked --test float_vm --test integer_vm`.
