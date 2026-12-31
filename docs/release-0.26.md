# Nexa 0.26 Public Alpha 1

Nexa 0.26 adds direct recursion to the compiler written in Nexa, native x64 object output for integer kernels, automatic SIMD for selected loops, and work stealing in the runtime worker pool.

Nexa 0.26 menambahkan rekursi dan loop bersarang pada compiler yang ditulis dalam Nexa. Runtime dapat membagi pekerjaan antarworker dan membebaskan referensi heap yang sudah tidak diperlukan.

## Compile with Nexa

```sh
nexa bootstrap compiler/bootstrap.nx examples/bootstrap-recursion.nx --output recursion.wasm
node tools/wasm.cjs recursion.wasm
```

The program prints 21 and 720. Helpers support an optional base case written as `if (condition) { return expression; }` followed by a final return. A helper may call itself. Nested loops in main can break or continue the nearest loop, including from conditional branches. The compiler emits Wasm instructions and checks arithmetic on the executed path. It limits live helper calls to ten levels and loop iterations to 256 across the program. Source length is limited to 1024 characters. This bootstrap stage still runs on the Rust host.

## Windows x64 object files

```sh
nexa build examples/machine.nx --object --output kernel.obj
```

On Windows and Linux x64 this command emits a Windows AMD64 COFF object directly from the native encoder. No external compiler or linker runs during object generation. Link the object into an x64 Windows host using the standard Windows ABI.

```c
#include <stdint.h>
extern uint32_t nexa_fn(int64_t *frame);
int main(void) {
    int64_t frame[32] = {7, 9};
    return nexa_fn(frame) == 1 && frame[0] == 42 ? 0 : 1;
}
```

Define an integer function named `kernel` and a main function. Only kernel is exported. The supported subset uses straight-line arithmetic, local variables, addition, subtraction, multiplication and eligible inlined calls. Pass the arguments in order in a writable, initialized 32-word scratch frame. The caller owns the frame. Read word zero only on success. Overflow returns zero and can leave scratch values modified. Full application builds with `--native` still require Rust.

## Runtime checks

```sh
nexa jit examples/vector-loop.nx --stats
nexa jit examples/vector-loop.nx --stats --no-simd
nexa run examples/frame-gc.nx --check-leaks
```

On supported x64 hosts the vector example prints 100002. The automatic path packs two independent constant additions in a counted loop into SSE2 lanes. The VM checks lane bounds before execution. Other loops retain the existing execution paths. Look for `vector_loops=1` with SIMD enabled.

Every 16 backward jumps the VM can discard dead local references to strings, JSON and closures. The analysis follows both branch successors and preserves values reachable through aliases. It conservatively skips large frames beyond the first 64 slots, code over 2048 instructions, and paths involving nested captures. The acyclic heap uses reference counting. The counters measure released references, not bytes or cycles.

Workers take jobs from their own deque and steal from the opposite end of a busy peer's deque. Queue metadata uses a shared lock. Jobs run outside the lock. Saturated VM submissions can run on the producer. Nested VM jobs continue to execute inline.

See the [development measurements](development-0.26.md) for earlier builds. Those timings predate these scheduler changes.
