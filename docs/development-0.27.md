# Nexa 0.27 development preview

Frontend Nexa Core ditulis dalam Nexa dan dapat mengompilasi sumbernya sendiri. Perintah `core` dan `build --standalone` memakai frontend ini. Perintah `run` dan `build --native` tetap memakai jalur 0.26 untuk fitur bahasa yang lebih luas.

## Reproduce the bootstrap

```sh
nexa core --bootstrap
nexa core examples/core-native.nx
```

The first command checks a fixed point. The original Rust parser builds the initial frontend from [frontend.nx](../compiler/frontend.nx). That frontend emits stack instructions for its own source. Each of two successive compiler generations runs on the Nexa VM and recompiles the same normalized source. All three outputs must match [frontend.ir](../compiler/frontend.ir) byte for byte.

The normal Core path starts from the embedded IR. Tokenization, signatures, lexical scope, precedence, argument counts and control flow are implemented in Nexa. The Rust host resolves labels, decodes operands and supplies the VM and standard library. The executable emitter is written in Rust and shipped inside the CLI. This milestone covers a self-compiling frontend. Building the entire distribution from source still requires Cargo and Rust.

Core accepts functions, forward and recursive calls, positional parameters, integers, booleans, escaped strings, array literals, locals, assignment, if/else blocks, while, break, continue, return, throw and print. It provides the subset of builtins listed in `signatures` in the frontend source. Use nested if blocks inside else. Modules, type annotations, floating point, classes, closures and worker syntax remain on the original frontend. Input is limited to 64 KiB with 32 levels of expression or block nesting.

To refresh the seed after editing the frontend, serialize the LF-normalized frontend source as a JSON string with UTF-8 encoding. Run `nexa run compiler/frontend.nx --input source.json --output candidate.ir` with the prior runtime. Review the diff before replacing the seed, rebuild Nexa, and run the bootstrap check. The CLI never loads arbitrary IR from the command line.

## Build direct x86-64 executables

```sh
nexa build examples/core-native.nx --standalone --target windows-x64 --output demo.exe
nexa build examples/core-native.nx --standalone --target linux-x64 --output demo-linux
nexa build examples/core-native.nx --standalone --target macos-x64 --output demo-mac
```

No compiler or linker subprocess runs in this path. The resulting executables do not need Nexa installed. The Windows PE imports GetStdHandle, WriteFile and ExitProcess. Linux ELF uses direct system calls. The experimental Intel Mach-O uses LC_UNIXTHREAD, direct Darwin system calls and no code signature. Modern macOS may reject this layout. Apple Silicon native output is outside this preview. After copying a binary from Windows onto Unix, set the executable bit with `chmod +x`.

The standalone subset supports signed 64-bit integer expressions, integer functions, recursion, comparisons in conditions, branches, loops and decimal output. Calls to builtins, arrays, strings and boolean values are rejected. Overflow, division by zero and exceeding 255 active calls exit with status 1. Previously printed lines are retained. Each function has up to 128 local slots including parameters and 64 expression slots. Use a fresh output path.

The allocator ranks local accesses by loop depth and pins up to three hot locals in callee-saved registers. Four volatile registers hold intermediate values. Live temporaries spill before a call and excess values use the stack. The example prints 66, 55, 60, -9, -12 and the minimum signed 64-bit integer on separate lines.

## Heap lifetime

```sh
nexa run examples/heap-generations.nx --check-leaks
```

Each VM frame tracks young and mature root slots in 64-slot pages. New stores demote the replaced slot. Every 64 heap stores or 16 backward jumps, a minor pass checks young roots. Every eighth pass includes mature roots. Control-flow analysis follows both sides of branches and stops tracking a slot on reassignment. Nested capture operations and debugger hooks conservatively keep visible roots. Bodies longer than 4096 instructions skip this analysis.

The collector removes unused references to text, JSON data and closures. Shared immutable objects remain alive through other aliases and are deallocated by reference counting. Generation counters measure roots, not distinct objects. This does not implement tracing for cycles or manage external native allocations. The example prints 42 and 9.
