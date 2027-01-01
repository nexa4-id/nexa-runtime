# Nexa 0.27 Public Alpha 1

Build an integer Core program directly with the packaged Nexa CLI. Choose a fresh output path.

```powershell
nexa build examples/core-native.nx --direct --target windows-x64 --output demo.exe
.\demo.exe
```

```sh
nexa build examples/core-native.nx --direct --target linux-arm64 --output demo
./demo
```

Use `linux-x64` on x86-64 Linux. Expected lines are 66, 55, 60, -9, -12 and -9223372036854775808.

## Compiler and runtime

The Nexa frontend emits Core instructions. The two-pass assembler in `compiler/machine.nx` encodes instructions, resolves labels and calls, and links a PE32+ or ELF64 executable with integer printing and exit routines. Windows uses Kernel32. Linux uses system calls. The output runs without Nexa, Rust, C++ or an external linker. This assembler accepts Core instructions only. It cannot link arbitrary object files.

Core supports signed integers, functions, recursion, comparisons, branches and nested loops. Division by zero and arithmetic overflow exit with status 1. Keep within 64 local slots per function, 255 active calls and 64 KiB of source. Use the regular VM for general applications. Direct Mach-O emission is unavailable.

The CLI hosts the compiler in the Rust VM. To test the independent host from source, run `python compiler/native/direct.py prepare` with a C++17 toolchain, then `python compiler/native/test_direct.py target/release/nexa` (append .exe on Windows). Preparation builds the compiler tools once. The broader native compiler still emits C++17. It now checks inherited interface signatures and overrides, rejects duplicate generic parameters and validates generic bindings dynamically. See `compiler/native/contracts.nx`.

## Verification and measurements

Release CI compares both compiler hosts byte for byte on three targets and executes the matching direct image on Windows x64, Linux x64 and Linux ARM64. macOS ARM64 runs the C++17 backend tests. See the Actions run for hardware results.

For 10 million integer updates on one Windows x64 system, median process times were 75.392 ms for Nexa, 19.995 ms for Rust and 33.972 ms for C++. Each produced 535401. This single workload includes startup and checked Nexa arithmetic. Local Go results are unavailable. Reproduce with `python benchmarks/native_027.py target/release/nexa --require-all` on Linux x64. Release CI saves the four-language report and samples as `native-benchmark-027`.

## Ringkasan Indonesia

Gunakan opsi `--direct` untuk membuat program integer Core yang dapat dijalankan tanpa memasang Nexa atau C++ di komputer tujuan. Pilih target sesuai sistem operasi dan prosesor. Untuk fitur bahasa yang lebih luas, gunakan VM atau jalur native C++17. Versi alfa ini masih eksperimental. Laporkan masalah di https://github.com/nexa4-id/nexa-runtime/issues dengan contoh kode, versi Nexa dan platform.
