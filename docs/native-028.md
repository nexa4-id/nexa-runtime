# Native compiler development for Nexa 0.28

This branch retains the 0.27 package version while the compiler is experimental.
The new C11 tools support Core. Advanced features such as classes, exceptions, workers and modules remain on the existing VM or C++17 path.

## Use the single-file Core compiler

After bootstrap, copy just `target/c11/nexac.exe` on Windows or `target/c11/nexac` on Unix. The CI artifact is named `nexac-core-PLATFORM`. Restore execute permission with `chmod +x target/c11/nexac` on Unix after extracting the artifact. This is a separate compiler from the C++17 frontend under target/native.

```powershell
.\target\c11\nexac.exe examples\core-native.nx -o demo.exe
.\demo.exe
.\target\c11\nexac.exe examples\core-native.nx --target linux-arm64 -o demo-arm64
```

The default target follows the host. Direct compilation runs the Nexa frontend and machine backend in memory. It needs no Python, Rust, C or C++ toolchain. Native macOS signing uses the system codesign utility. The driver requires a new output file and limits compiler output to 16 MiB.

## Mixed values on Windows and Linux x64

The direct generator now links a small native runtime into programs using mixed values. Both the Core driver and the Nexa CLI produce the same executable. No C source or external compiler is needed to build these examples.

```powershell
.\target\c11\nexac.exe examples\native-values.nx -o values.exe
.\values.exe
.\target\c11\nexac.exe examples\direct-heap.nx -o heap.exe
.\heap.exe
```

The first example prints `Nexa ell`, `3`, `true` and the number of reclaimed objects. The second retains a two-map cycle across 3,000 iterations, reads the saved value 42, then checks array and map updates. With the Rust-hosted CLI use `nexa build examples/direct-heap.nx --direct --output heap.exe`.

| Feature | Direct x64 scope |
|---|---|
| Text | Printable ASCII, escaped whitespace, quotes and backslashes, concatenation, comparisons, len and std.text.slice. Up to 1,008 bytes per string. |
| Arrays | Literals, get, append, len and std.array.sum. Up to 63 elements. |
| Maps | String keys, map, get, put, len, std.map.has and mutable std.map.link. Up to 31 entries. |
| Numbers | Checked i64 math, SSE2 binary64 arithmetic, comparisons, negation and std.math.sqrt. Decimal literals must fit an i64 numerator and scale. Printing rounds to six fractional places and requires a magnitude below 2^63. |
| Collection | Automatic mark and sweep when the 512 KiB heap fills. std.gc.collect returns the number of cells reclaimed. |

Each heap object occupies one 1 KiB cell. Live frames and temporary operands are roots, including slots retained until reuse or function return. Arrays and maps are traced recursively with a mark bit to stop cycles. The stack holds 8,192 tagged values with 64 local slots per frame. A type error, invalid index, nonfinite result or exhausted capacity exits with status 1. Printing supports scalar values. Use the C11 path for UTF-8 strings, larger objects or mixed values on ARM64.

Developers can run `python compiler/c11/check_values.py` after bootstrap, optionally passing the path to the Nexa CLI for byte comparisons. To update the embedded runtime after editing compiler/x64/values.asm, run the following in a Visual Studio x64 developer shell at the repository root and rebuild the compiler.

```powershell
ml64 /nologo /c /Fovalues.obj compiler\x64\values.asm
python compiler/x64/embed.py values.obj
```

The generator embeds relocation-free bytes and symbol offsets in compiler/machine.nx. Assembling the runtime is only necessary when changing the assembly source.

## C11 output

To emit C and compile with the supplied runtime header, run the following in a Windows Developer shell.

```powershell
.\target\c11\nexac.exe examples\native-values.nx --emit-c -o values.c
cl /nologo /std:c11 /utf-8 /O2 /MT /Icompiler\c11 values.c
.\values.exe
```

On Linux or macOS use `cc -std=c11 -O2 -Icompiler/c11 values.c -lm -o values`. The driver accepts trusted sources. Byte comparisons across all four targets form part of the bootstrap test. The standalone compiler also regenerates all three stages as C during bootstrap.

## Build with Python 3 and a C11 compiler

On Windows use an x64 Visual Studio Developer shell with MSVC. On Linux and macOS use cc. The build uses the C library and links libm on Unix. Neither Rust nor a C++ compiler is invoked by these commands.

```sh
python compiler/c11/build.py bootstrap
python compiler/c11/build.py examples/native-values.nx -o values.exe
python compiler/c11/build.py examples/core-native.nx --direct windows-x64 -o demo.exe
python compiler/c11/check.py
```

Use a new output path. Replace windows-x64 with linux-x64, linux-arm64 or macos-arm64 for other direct targets. On Windows run `./values.exe` and `./demo.exe`. The Windows development archive contains prebuilt tools under target/c11, so the direct build can run with Python alone. Rebuild the tools after changing compiler sources.

### Bootstrap

1. Compile the checked-in frontend.c and emit.c seeds using C11.
2. Translate compiler/frontend.nx and compiler/c11/emit.nx using the seeds. Compare the C output to the seeds after line ending normalization. Compile both outputs and repeat the comparison.
3. Use the resulting compiler to translate compiler/machine.nx and build the direct assembler and linker. Pass an existing Nexa CLI path to check.py for optional byte comparisons.

The checked-in C files are generated. Review changes in the Nexa sources and regenerate the seeds when editing the compiler. The C emitter consumes trusted frontend output only. Run trusted programs locally. There is no sandbox.

### Two output paths

The default C11 path emits native programs for the host with scalar printing, signed 64-bit integers, decimal floating point, booleans, UTF-8 text, arrays and string-key maps. It provides len, get, put, append, integer str, map, std.map.has, std.map.link, std.array.sum, std.math.sqrt, std.convert.int, std.text.slice, std.text.contains, std.text.starts_with, std.text.split and std.gc.collect. The collector traces the live stack and frame slots iteratively, handles cycles and sweeps after roughly 1 MiB of new allocations at push boundaries. Slots can retain objects until overwritten or until a function returns. Limitations include 128 slots per frame, 256 active calls, 64 KiB source and a 1 MiB input file. Input reads a raw file from the first program argument. Float output uses 15 significant digits.

The integer-only fast path produces Core executables from assembler instructions with no external compiler once prepared. On x64 the first three slots use callee-saved registers and remaining slots spill to the stack. A guarded nonnegative subtraction can use a conditional move. Arithmetic outside the guarded case retains overflow checks. Direct builds retain the 64-slot limit. The Mach-O ARM64 backend is experimental. Cross-built files need ad hoc signing on macOS with `codesign -s - -i org.nexa.core FILE`. The macOS host driver signs automatically. Check the macOS CI execution before distribution.

## Measurements

The [0.27 Linux x64 report](measurements/linux-native-027.md) comes from [release run 53017479007](https://github.com/nexa4-id/nexa-runtime/actions/runs/53017479007). The [Windows development comparison](measurements/windows-native-028.md) uses both versions on the same machine in rotated order. The workload performs 10 million integer updates. It does not exercise the C11 collector. See the [timings](measurements/windows-native-028.csv) and [peak working sets](measurements/windows-memory-028.csv).

```sh
python benchmarks/native_027.py target/release/nexa --memory --baseline PATH_TO_027
```

Use --require-all for Go coverage. Linux memory sampling requires GNU time. To benchmark the standalone driver, use target/c11/nexac as the first argument and add --standalone. The workflow uploads raw Linux results as native-028-linux-x64. Treat timing and resident memory as specific to the workload and operating system.
