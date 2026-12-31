# Release requirements

0.24.0-alpha.1 is an experimental build. It carries no production or long-term compatibility guarantee.

## Compatibility and contributions

Create a feature branch. Include a minimal Nexa program and expected output or error with each behavioral change. Update the language guide and function reference alongside changes to the public interface. Add a migration note for each incompatible change. Review behavior in the VM and JIT, including fallback and worker execution. Do not commit credentials, cache files or private data.

Run the following checks before submitting a change.

```sh
cargo fmt --all -- --check
cargo check --locked --all-targets
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked --all-targets
cargo test --release --locked --all-targets
cargo build --release --locked
python tools/reference.py target/release/nexa --check
python tools/test_cluster.py target/release/nexa
python tools/test_accelerate.py
npm ci --prefix tools/gateway --ignore-scripts --no-audit
python tools/test_production.py target/release/nexa
node tools/test_learn.cjs
python tools/test_metrics.py
python tools/check_candidate.py target/release/nexa .
```

Append .exe on Windows. The mutation smoke test compiles 6,144 deterministic edits in dynamic and strict modes without executing mutated code. It complements sustained coverage-guided fuzzing. It does not establish memory safety.

## Conditions for 1.0

A maintainer must verify each item against the candidate commit.

- Freeze a versioned language, bytecode support boundary, CLI and public library specification. Document deprecation and migration policy.
- Verify clean builds, tests and packaged binaries for Windows x64, Linux x64, Linux ARM64 and macOS. Test the documented installation and upgrade paths.
- Retain regression inputs from sustained parser, optimizer and VM fuzzing. Resolve correctness and safety failures before publishing.
- Complete independent review of native code generation, worker isolation, package integrity and server exposure. Record findings and remediation.
- Verify release provenance, package signatures, checksums and recovery procedures. Confirm deployment of the catalog and registry with owner approval.
- Name the release stable only after the remaining language, numerical and backend commitments are scoped and the evidence is attached to the release.
