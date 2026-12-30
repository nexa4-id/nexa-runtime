# Nexa 0.19 native builds

Use a stable Rust toolchain with the host linker. From the repository root, build the CLI with `cargo build --release --locked`. The commands below assume that Nexa is on PATH.

```sh
nexa build examples/aot.nx --native --strict --output demo.exe
./demo.exe
```

The four output lines are 25, 55, 12.5 and true. On Unix, choose a name such as demo and run ./demo. Choose a new output path each time. The destination filesystem must support hard links for atomic publication.

The compiler resolves imports, validates the program and divides each function into basic blocks. Single loops with one back edge and no entries into the middle of the body use structured branches when the number of forward targets is below 64. Other control flow uses a block dispatcher. It emits direct calls and single-assignment temporaries in Rust. Rust's optimizer and platform linker produce the executable. The result runs without Nexa, rustc or the original source files, subject to the platform's normal system libraries. Use a trusted toolchain. The RUSTC environment variable can select a compiler executable.

## Supported programs

- Signed 64-bit integers, finite floats, booleans, local variables and reassignment.
- Arithmetic, comparisons, branches, loops, break, continue and print.
- Direct user functions with scalar parameters and returns. Nested calls have a depth limit of 256. Keep stack usage small.
- Integer-only programs use untagged integers when comparisons feed branches exclusively. Other scalar programs retain type tags. Arithmetic failures terminate the application before buffered output is printed.

The native compiler rejects unsupported instructions even in unused functions. Arrays, strings, generic type guards, closures, library calls, JSON input and workers still need the VM. Use `nexa build` without `--native` for packaged VM programs. Native errors can have less source location detail. The VM uses reference counting for shared values. This release adds no tracing garbage collector.

## Targets

```sh
nexa build examples/hot-loop.nx --native --target x86_64-pc-windows-msvc --output sum.exe
```

The default target is the build host. Another target requires the Rust standard library, compatible linker and SDK for that target. The CLI passes the triple to rustc. Only the Windows x64 host target was exercised locally. A target flag alone does not install a cross toolchain.

## Matrix operations

The VM matrix and dense kernels process eight adjacent columns at a time with a scalar remainder. x86-64 selects an AVX-enabled implementation on compatible CPUs. Each column retains its reduction order. The optional OpenCL FP32 helper processes four output columns per work item with a separate tail. Set NEXA_TEST_OPENCL=1 and run `python tools/test_accelerate.py` to include direct GPU checks.

## Reproduce the benchmark

Build the release CLI in target/release and run `python benchmarks/engines.py` with Node.js and rustc on PATH. Go is optional. The script builds native programs separately, rotates execution order and checks output against an independent Python calculation. It records nine samples per engine after two warmups in target/engines/samples.csv. Each measurement includes process startup and output. Compilation of standalone executables is excluded.

## Local measurements

On Windows x64, the one-million-step integer recurrence produced 666669 in every measured process. The table reports median wall time in milliseconds for this workload only.

| Engine | Median ms |
| --- | ---: |
| Rust 1.100.1 | 7.7653 |
| Nexa AOT | 7.8681 |
| Nexa JIT | 9.4753 |
| Nexa VM | 17.2124 |
| Node.js 26.13.0 | 49.5266 |
| Python 3.15.3 | 136.7818 |

Go was unavailable. AOT samples ranged from 7.33 to 9.14 ms. Startup costs and system load can dominate short runs. The measured difference between Rust and Nexa AOT is small compared with this variability. The results do not predict performance on other workloads.
