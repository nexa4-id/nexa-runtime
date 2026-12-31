# Nexa 0.20 memory and native applications

## Try the invoice application

Build the CLI with `cargo build --release --locked` or use the extracted binary. Run these commands from a directory containing the examples with Nexa on PATH.

```sh
nexa run examples/invoices.nx --workers 2 --memory
nexa build examples/invoices.nx --native --strict --output invoices.exe
./invoices.exe
```

Expected output is **Total cents** followed by **201940000** on the next line. A new output path is required. The native build uses rustc and the host linker. The executable runs without the compiler or the Nexa installation.

## Lifetime and allocation

Nexa uses automatic reference counting for shared heap values. Immutable values, by-value captures and copy-on-write updates keep ordinary value graphs acyclic. The VM transfers a heap value on a provable final load instead of cloning it. This conservative check examines at most 128 remaining instructions and avoids paths with backward jumps or indirect reads. Other references are released on replacement or frame exit. Closures and tasks skip unused captures in simple expression bodies. Nested captures conservatively retain their environment. Native map and array updates can reuse unique backing storage.

This is reference-counted collection. There is no tracing collector for arbitrary cycles. New mutable reference types would require revisiting that assumption.

## Diagnose retention

```sh
nexa run examples/collections.nx --memory
```

Diagnostics go to stderr. The CLI keeps stdout available for program results. The profiler holds weak references to shared text, JSON values and closure environments seen on the main VM operand stack.

| Counter | Meaning |
| --- | --- |
| observed | Distinct shared allocations observed during the run |
| peak_live | Highest number of those allocations alive at an observation point |
| early_releases | Final loads that moved a reference out of a local slot |
| survivors | Observed allocations with a remaining strong reference after VM teardown |

Investigate unexpected survivors by reducing the program and checking aliases, worker lifetime and retained captures. These counters exclude allocations solely inside workers, native executables, allocator overhead and OS resources. Zero survivors cannot establish that the whole process is leak-free. Profiling has overhead and should be disabled for timing.

## Native language coverage

The [0.19 backend](native-0.19.md) now also accepts strings, arrays, record constructors, field access, typed lists, generic guards, by-value closures, calls through locals and worker expressions. Try `examples/typed-data.nx`, `examples/values.nx` and `examples/collections.nx`. Basic map operations and the current text and array helpers are available. Unsupported instructions and library calls fail at build time. Use the packaged VM for pattern matching, try blocks, JSON input and the full standard library. Native error messages and float formatting in nested collections may differ from VM output.

Native workers use OS threads with a process-wide cap of the available logical CPUs up to 64. Excess submissions run inline. Each handle can be consumed only once, including through aliases. Wait for every required result before returning. This backend does not expose a worker-count flag.

## Cross compilation

The alpha CI workflow builds the invoice program on Linux x64 for both x64 and ARM64. It selects the ARM64 GNU linker through a RUSTC wrapper, runs the ARM64 binary under QEMU and compares both outputs to the expected total. The workflow requires a successful run for platform validation. The local Windows host has only the Windows x64 Rust target.

## Invoice benchmark

Run `python benchmarks/invoices.py` from a source checkout after building the release CLI. Two batches each process 10,000 copies of three line items with 11% tax rounded down per item. The harness validates each total against an independent calculation. Input is synthetic. Process startup, execution and stdout are timed. Native compilation is excluded. The harness rotates the three modes, discards two warmups per mode and saves nine measured samples per mode to target/invoices.csv.

| Windows x64 mode | Median time |
| --- | ---: |
| VM with one worker | 128.65 ms |
| VM with two workers | 75.47 ms |
| Native with two tasks | 35.03 ms |

The native executable was 211,968 bytes. These results describe this workload and machine only.
