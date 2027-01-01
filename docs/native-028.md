# Native compiler development for Nexa 0.28

Nexa 0.28.0-alpha.1 includes the experimental Core compiler.
The new C11 tools support Core. Use the existing VM or C++17 path for exceptions, workers, modules, generics and more advanced object features.

## Use the single-file Core compiler

After bootstrap, copy just `target/c11/nexac.exe` on Windows or `target/c11/nexac` on Unix. In a release ZIP, nexac is at the archive root. After installation use nexac on PATH. The CI artifact is named `nexac-core-PLATFORM`. Restore execute permission with `chmod +x target/c11/nexac` on Unix after extracting the artifact. This is a separate compiler from the C++17 frontend under target/native.

```powershell
.\target\c11\nexac.exe examples\core-native.nx -o demo.exe
.\demo.exe
.\target\c11\nexac.exe examples\core-native.nx --target linux-arm64 -o demo-arm64
```

The default target follows the host. Direct compilation runs the Nexa frontend and machine backend in memory. It needs no Python, Rust, C or C++ toolchain. Native macOS signing uses the system codesign utility. The driver requires a new output file and limits compiler output to 16 MiB.

## Direct values on Windows x64, Linux x64 and ARM64, and macOS ARM64

The experimental ARM64 path requires validation on native runners. The direct generator links a small native runtime into programs using mixed values. Both the Core driver and the Nexa CLI produce the same executable. No C source or external compiler is needed to build these examples.

```powershell
.\target\c11\nexac.exe examples\native-values.nx -o values.exe
.\values.exe
.\target\c11\nexac.exe examples\direct-heap.nx -o heap.exe
.\heap.exe
.\target\c11\nexac.exe examples\direct-dynamic.nx -o dynamic.exe
.\dynamic.exe
.\target\c11\nexac.exe examples\objects.nx -o objects.exe
.\objects.exe
```

The first example prints `Nexa ell`, `3`, `true` and the number of reclaimed objects. The second retains a two-map cycle across 3,000 iterations, reads the saved value 42, then checks array and map updates. With the Rust-hosted CLI use `nexa build examples/direct-heap.nx --direct --output heap.exe`.

| Feature | Direct scope |
|---|---|
| Text | UTF-8 literals, concatenation, comparisons, split, contains, starts_with and std.text.utf8. Length and slice indices count Unicode scalars, so a multi-scalar grapheme may span multiple indices. |
| Arrays | Literals, get, append, len and std.array.sum. Append copies elements to keep the original array intact. |
| Maps | String keys, map, get, put, len, std.map.has and mutable std.map.link. Tables use open addressing, linear probing and growth at half capacity. |
| Numbers | Checked i64 math, binary64 arithmetic, comparisons, negation and std.math.sqrt. Decimal literals must fit an i64 numerator and scale. Printing rounds to six fractional places and requires a magnitude below 2^63. |
| Collection | Two generations with automatic minor and full collections. std.gc.collect returns the number of cells reclaimed. |

The heap grows on demand via the Windows process heap or Unix anonymous mappings. Memory is limited by the operating system. Allocation debt triggers a nursery sweep near 256 KiB. Every eighth automatic collection includes old objects. Up to 512 reclaimed small map blocks can be reused. Their slots are cleared before reuse. A full collection can also be requested with std.gc.collect(). Young survivors move into the old list. Mutating a promoted map records it for scanning during the next minor collection. Tracing uses an iterative work list and handles cycles. Frame slots are retained until reused or the function returns. The tagged stack holds 8,192 values with 64 local slots per frame. Bounds errors and resource exhaustion terminate with status 1. The direct runtime reads up to 1 MiB from standard input via input(). Printing an array writes raw bytes and requires each element to be an integer from 0 to 255.

Core supports named structs, classes, single inheritance, interface contracts and dynamic method dispatch on local receivers. Place declarations before functions and define base types and interfaces first. Constructors take positional fields, including inherited fields first. The frontend checks method arities and declared interface and override signatures. Field and free function annotations are not general runtime type checks. Objects use maps with a concrete type tag. Use locals for chained accesses. See [the product hierarchy](../examples/objects.nx).

Developers can run `python compiler/c11/check_values.py` after bootstrap, optionally passing the path to the Nexa CLI for byte comparisons. To update the embedded runtime after editing compiler/x64/values.asm, run the following in a Visual Studio x64 developer shell at the repository root and rebuild the compiler.

```powershell
ml64 /nologo /c /Fovalues.obj compiler\x64\values.asm
python compiler/x64/embed.py values.obj
```

Run `python compiler/arm64/lower.py` to regenerate AArch64 code from the shared assembly vocabulary. The generator embeds relocation-free bytes and symbol offsets in compiler/machine.nx. Assembling the runtime is only necessary when changing the assembly source.

## Self-hosting without a C11 compiler

The archive includes a matching pair of native stages in target/selfhost. Rebuild the Core frontend and machine-code generator with the system shell and the supplied stages. The Windows script also compiles Core files directly. Use a fresh output name.

```powershell
.\compiler\bootstrap.ps1
.\compiler\bootstrap.ps1 -Source examples\direct-dynamic.nx -Output dynamic.exe
.\dynamic.exe
```

```sh
chmod +x target/selfhost/frontend target/selfhost/backend nexac
sh compiler/bootstrap.sh
./nexac examples/direct-dynamic.nx -o dynamic
./dynamic
```

For a fresh checkout use `-Seed .\target\c11\nexac.exe` or `--seed target/c11/nexac` on the first run. Both scripts compare the second and third generations byte for byte before replacing the installed pair. The native stages use stdin and stdout for source, Core IR and executable bytes. No Python, Rust or C compiler is used for this rebuild. Cold seed creation, release packaging, tests and the optional compatibility driver still use Python. On macOS the driver uses the system codesign utility. The full VM and native C++17 compiler remain separate.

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

Use --require-all for Go coverage. Linux memory sampling requires GNU time. To benchmark the standalone driver, use target/c11/nexac as the first argument and add --standalone. The workflow uploads raw Linux results as native-028-linux-x64. Release runs use native-benchmark-028. Treat timing and resident memory as specific to the workload and operating system.
