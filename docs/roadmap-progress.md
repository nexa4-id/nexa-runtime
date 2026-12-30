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

## 2. Language — implemented subset, f0bf804

Expression closures, qualified enum constants, worker-backed async and await, and fallible expressions are covered in tests/language_next.rs. Existing structs and imports remain available. The 0.15 alpha adds [gradual type inference and generic functions](types.md), with per-call runtime guards and strict checks in tests/types.rs. The 0.16 alpha adds typed record constructors, nested array annotations, the number bound and numeric JIT guard checks. See tests/typed_data.rs and [the benchmark report](performance-0.16.md). [0.17](alpha-0.17.md) adds single-payload enum variants, exhaustive match expressions, the scalar bound, typed closure literals and shared compiled bodies for closures and tasks. Nested patterns and typed higher-order annotations remain open.

## 3. AI and numerical computing — implemented subset, e3f1533 and follow-up

CPU tensor functions, dense layers, softmax, reverse-mode gradients, mean squared error gradients and dataset selection have regression tests. The isolated OpenCL worker matched the CPU reference twice on RTX 3050 in the 0.17 validation run. One attempt exceeded eight seconds. A forced timeout in auto mode returned the expected CPU result. GPU performance and reliability across devices remain open. The ONNX adapter still needs the optional runtime and a real model fixture. GPU execution is external to the VM.

## 4. Backend and distributed systems — implemented subset, c0f3617

Two local HTTP processes passed round-robin dispatch, SQLite result storage and error recovery. The 0.17 coordinator can stage and resume SQLite jobs on the same machine. Ambiguous running rows require review. Multi-host deployment, authentication, automatic recovery, WebSockets, PostgreSQL, MySQL and production load testing remain open.

## 5. Developer tools — 0.18 alpha

[Developer tools](developer-tools.md) include standalone VM applications, formatting, tests, benchmarking, REPL, diagnostics, an LSP server and a VS Code extension. A local installer and draft release workflow are included. Cross-platform distribution awaits CI validation.

The [0.19 native compiler](native-0.19.md) supports scalar AOT, integer specialization and explicit Rust targets. The [0.20 update](native-0.20.md) adds reference lifetime optimizations, retention diagnostics, native collections, closures and worker tasks. Linux cross-target verification awaits CI. Version 0.21 traces task table roots. General heap cycles remain outside the supported value model.

## 6. Public ecosystem — local artifacts, 143eca6 and follow-up

The local JSON playground and dynamic and static reference pages are tested. The manual Pages workflow and CI checks are present. Hosted publication, public publisher enrollment, signed packages and automatic updates remain open. No remote deployment is recorded.

## 7. Stable release — pending

See [release policy](release-policy.md). Cross-engine compatibility fixtures, deterministic mutation tests and CI configuration are in place. Independent review, continuous fuzzing, a frozen specification, release signing and successful multi-platform runs remain unverified. This snapshot is 0.24.0-alpha.1.

## 0.21 readiness checks

See the [0.21 guide](production-0.21.md). Tests cover task retention across frames, native closure calls, dense inference on CPU and optional OpenCL, HTTP and WebSocket requests with SQLite metrics, package-scoped publishing and read-only registry restarts. Publication and independent review remain outstanding.

## 0.22 performance and ecosystem

The [0.22 guide](recovery-0.22.md) records alternating VM benchmarks, native math, classifier training, gateway metrics export, interactive examples and packaged candidate checks. Live PostgreSQL and MySQL tests require the database workflow. Public deployment and multi-platform validation remain open.

## 0.23 language and host capabilities

[0.23](language-0.23.md) introduces receiver syntax for free functions, strict record field diagnostics, bounded VM job queues, JIT-enabled application bundles, two training programs written in Nexa and a native SQLite driver for trusted hosts. The [language specification](specification.md) is a draft.

## 0.24 language independence

[0.24](independence-0.24.md) adds an integer Wasm backend, a first compiler written in Nexa, classes with inheritance, exception expressions, function namespaces and HTTP and SQL host clients. Full self-compilation, independent native machine code generation and direct database wire protocols remain open.
