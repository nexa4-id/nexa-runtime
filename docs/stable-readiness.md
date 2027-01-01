# Nexa 1.0 readiness

Current stage — development after 0.32 Public Alpha. This checklist is a proposed review process. A performance result alone cannot establish compatibility or operational reliability.

## Evidence available

- [Burst and recovery measurements](measurements/burst-033.md) with HTTP admission limits and a four-VM configuration. Long-running saturation remains open.

- [Windows comparison](measurements/http-033.md) with paired inputs for two Nexa builds and three reference servers.
- [Reproduction instructions](../benchmarks/http/README.md) and [four-platform workflow](../.github/workflows/service-evidence.yml). Inspect the samples and metadata artifacts for each platform.
- [Prepared program tests](../tests/prepared_program.rs) cover shared bytecode, concurrent request isolation, worker input, numeric limits and recovery after errors.

## Open checks before 1.0

| Area | Evidence needed | Status |
|---|---|---|
| Compatibility | Define supported syntax, integer overflow, JSON conversion, CLI exit codes and package lock format. Replay previous examples and downstream projects with migration notes. | Open |
| HTTP | Repeat single-client health tests on idle hosts. Check p95, saturation, responses under overload and recovery after disconnects. | Single-client health regression under review |
| Cross-platform | Review results for the same revision on Linux x64 and ARM64, macOS ARM64 and Windows x64. Verify every response, no missing samples and stable reference hashes within each group. | Local Windows data only |
| Long-running workloads | Track memory, worker queue, open handles and errors over repeated load and idle cycles. Investigate growth before stable release. | Open |
| Storage | Test transactions, concurrent writers, disconnect recovery, TLS verification and migration behavior with SQLite, PostgreSQL and MySQL. | Open |
| Numerical behavior | Compare scalar, AVX, NEON and available GPU outputs over boundary values and document tolerances. | Open |
| Release | Verify installation, upgrade, rollback and checksums on clean machines. Document supported targets, security reporting and known limitations. | Open |

Until these reviews are complete, keep the public release marked alpha. Keep the specialized 0.32 integer benchmark separate from service measurements.
