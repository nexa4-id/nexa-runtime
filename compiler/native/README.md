# Nexa Native 0.27 preview

Jalur ini membangun compiler dan aplikasi tanpa Rust atau Cargo. Frontend dan penghasil kode C++ ada di `compiler.nx`. Python menjalankan proses build. Compiler C++17 sistem menghasilkan kode mesin dan menautkan runtime. Program yang dihasilkan tidak memerlukan Nexa atau Python saat dijalankan.

This preview is separate from the existing Rust-hosted `nexa` command. Use commands below from the project root or the extracted native kit.

## Windows x64

Install Python 3.10 or newer and the MSVC C++ desktop tools with a Windows SDK. A prebuilt kit includes `target/native/nexac.exe`. You can skip the bootstrap command when using that kit.

```powershell
py -3 compiler\native\build.py bootstrap
py -3 compiler\native\build.py build examples\objects.nx -o product.exe
.\product.exe
```

The program prints 50, 42 and 84. Choose a new output name for each build. The Windows build uses the static MSVC runtime.

## Linux and macOS

Use Python 3.10 or newer and a C++17 compiler with floating-point `std::to_chars` support. On macOS install the Apple command line tools.

```sh
python3 compiler/native/build.py bootstrap
python3 compiler/native/build.py build examples/classify.nx -o predict
./predict --input examples/features.json
python3 compiler/native/test_native.py
```

The classifier prints `{"positive":true,"score":0.5}`. Native input is JSON via `--input`. The compiler itself takes a source file and emits C++ on stdout. If you need to inspect the translation on Unix, run `target/native/nexac examples/objects.nx > product.cpp` and compile it with `c++ -std=c++17 -pthread -Icompiler/native product.cpp -o product`.

## Targets

The host target is the default. The driver checks the PE, ELF or Mach-O machine field before installing a binary. ARM64 instruction selection and linking use the platform toolchain.

| Target | Required compiler |
| --- | --- |
| windows-x64, windows-arm64 | Windows with the corresponding Visual C++ tools and SDK |
| linux-x64, linux-arm64 | Host C++ compiler or a GNU cross compiler with target sysroot |
| macos-x64, macos-arm64 | Apple Clang and the macOS SDK |

For example, on Linux x64 with the AArch64 GNU cross toolchain installed, run `python3 compiler/native/build.py build examples/objects.nx --target linux-arm64 -o product-arm64`. Set `CXX` for a host compiler or `NEXA_CROSS_CXX` for a Linux cross compiler. Each variable holds one executable name or path. Windows and macOS targets require their respective host SDKs. The native bootstrap workflow runs the compiler and test programs directly on its host architecture.

## Bootstrap and seed audit

1. The driver compiles the checked-in `seed.cpp` with the host C++ compiler.
2. Stage zero translates `compiler.nx` to `target/native/stage1.cpp`.
3. The driver compiles stage one and uses it to translate the same source into `stage2.cpp`.
4. Both translations must match the seed byte for byte after CRLF normalization. The verified stage-one compiler becomes `target/native/nexac` or `nexac.exe`.

The seed is generated code. The first seed was produced with an earlier Nexa runtime. The current bootstrap uses no Rust tools. A fixed point checks reproducibility of generated C++ and does not authenticate the seed or guarantee identical executable binaries. For compiler changes, use the last trusted compiler to regenerate a candidate, review its diff, replace the seed and repeat the check.

## Coverage and limits

The Nexa frontend handles arithmetic, branches, nested loops, functions, annotations, generic syntax, arrays, indexing, imports, modules, structs, classes, interfaces, inheritance, methods, enums, pattern matching, closures, exceptions and worker expressions. Imports resolve under the input source directory, with a depth limit of 12 and a combined 1 MiB budget. Use relative paths with forward slashes.

The signature pass checks free function names and arity. Some checks take place at runtime. Calls bind generic arguments dynamically and validate repeated type parameters and supported constraints. The compiler checks inherited interface method signatures and overrides. Match exhaustiveness is checked on the executed path. See [the direct backend](../../docs/release-0.27.md) for the integer Core path. This preview does not implement the full strict type checker, registry package resolution, debug server or network/database services from the original CLI. Floating-point formatting and exception messages can differ. Case conversion covers ASCII and common Latin-1 pairs. Worker submissions use up to 64 active asynchronous tasks, with one wait per handle. The native call-depth limit is 128.

The C++ support library implements the 61 builtin names from the 0.27 Core host, including collections, text, JSON, math, tensors, gradients and classification. The examples exercise a subset of those operations. The portable kernels prioritize correctness over SIMD tuning.

## Collecting cycles

Ordinary map updates with `put` keep value semantics. `std.map.link(map,key,target)` explicitly creates a mutable edge to another map. It returns the original map and rejects updates while asynchronous jobs are active. The tracing pass counts incoming managed edges, marks objects reachable from externally owned references, then clears the edges of unreachable objects. Reference counting reclaims acyclic values. Each thread tracks its own allocations. Cycles spanning thread heaps and native resources are outside this collector's scope.

```powershell
py -3 compiler\native\build.py build compiler\native\cycles.nx -o cycles.exe
.\cycles.exe
```

Expected lines are `0`, `2`, `true`, `2`, and `604`. The first zero verifies that a live cycle survives. The last number counts unreachable objects reclaimed by tracing in this test. It is not a byte count or a general leak diagnostic.
