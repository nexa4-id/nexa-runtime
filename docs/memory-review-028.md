# Core memory review for 0.28.0-alpha.1

Scope covers the direct runtime, live roots, cyclic maps, collection boundaries and allocation ownership. This is an internal implementation review and regression test record. It does not cover the full VM, JIT or external dependencies.

## Ownership and lifetime

- A new empty map owns eight inline buckets. Growth allocates a separate table. Only external tables are individually released. Maps created by immutable put own separate storage.
- Reclamation detaches unreachable inline maps before caching them. Cache links are separate from the active generation lists. Reuse clears metadata and all buckets before the next reference is exposed. At most 512 blocks of 328 bytes are cached, or 164 KiB of object storage excluding allocator overhead. The cache is process-local and does not promise secure erasure.
- The collector traces frame and operand roots. When an old map acquires a young reference, the remembered list preserves that edge through the next minor collection. The collector uses an iterative work list. Split construction defers collection until new elements are attached.
- Array append and immutable map put copy data. Repeated updates can use considerable memory. The heap follows OS allocation limits, with no application-specific quota. Direct programs have a bounded 8,192-value stack. Use trusted inputs.

## Reproduction

Run `python compiler/c11/check_values.py target/release/nexa` after preparing nexac. Add .exe on Windows. The suite covers invalid indexing, missing keys, the old array limit, long live chains, repeated table growth, isolated cycles, remembered references and invalid numeric results. It builds images for all four release targets and executes the local one. The release workflow runs it once per platform.

Compile examples/gc-churn.nx with the previous compiler at d486036 and the candidate, then run `python benchmarks/gc_028.py BEFORE AFTER results.csv`. The process benchmark alternates order and discards two warmups. Each successful process must print 42. See [raw timings](measurements/windows-gc-028.csv) and [the separate integer benchmark](measurements/windows-native-028.md). Process medians include startup and execution. They do not measure GC pauses in isolation.

Remaining verification includes native ARM64 runs, long-duration memory pressure and independent review. Test outcomes for a particular commit belong to its CI run.
