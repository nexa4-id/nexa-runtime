# Nexa delivery record

Baseline 2497cf4 (0.12). Work proceeds in numbered order. Record each new test, measurement and unresolved dependency here so the next session can resume at the first open item. Keep previous measurements with their original platform and workload.

## 1. Performance engine — 0.13 alpha, open

- [x] Coalesce last-use integer SSA slots before the existing native register allocator. See src/vm/trace/function.rs.
- [x] Inline eligible unary arithmetic leaves, keeping original bytecode for error replay.
- [x] Fold checked integer constants and prune unreachable instructions after semantic validation. Remap branch targets, including worker code.
- [x] Add elementwise std.math.multiply with the existing AVX, NEON and scalar paths. Test 65,539 elements and invalid inputs.
- [x] Reuse per-caller VM frame and result capacity between sibling calls.
- [x] Run Windows x64 format, check, strict Clippy, 90 debug and 90 release tests. Record process and cache samples in docs/measurements.
- [ ] Reduce verified persistent cache startup time below the cache-disabled baseline. Current disk hits still re-emit the image and verify the bytes. Keep verification intact.
- [ ] Complete the missing Go measurement. With Go installed, run `python benchmarks/engines.py --only-go` from this checkout. It checks the result and writes target/engines/go-only.csv without rewriting earlier samples. A separate Linux comparison job requires every engine. Keep different hosts separate.
- [ ] Verify Linux x64 and ARM64 CI after network access is restored. Local Windows results cannot establish Linux compatibility.

## 2. Language — 0.14, queued

Inventory existing module loading, then implement inference, structs, enums, generics, imports, error handling, closures and async execution with language tests.

## 3. AI and numerical computing — 0.15, queued

Reuse vector primitives. Scope covers tensors, matrix multiplication, autodiff, neural networks, GPU, ONNX and datasets.

## 4. Backend and distributed systems — 0.16, queued

Extend the existing HTTP service and worker pool. Cover WebSockets, PostgreSQL, MySQL, SQLite, pooling, remote workers, queues and balancing.

## 5. Developer tools — 0.17, queued

Build, format, test, check, bench, REPL, doctor, VS Code and LSP.

## 6. Public ecosystem — 0.18, queued

Build on the existing catalog, registry client and package lockfile. Cover public hosting, documentation, playground, installers, updates, signing and releases.

## 7. Stable release — 1.0, queued

Specification, API stability, independent audit, compatibility, compiler fuzzing, backward compatibility policy and contributor guidance. Report final recommendations after the seven stages are verified.
