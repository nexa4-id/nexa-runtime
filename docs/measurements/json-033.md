# Moving JSON values through the HTTP server

This follow-up compares the prepared server on 2f916e3 with a working build adding direct REST replies and consuming map and array operations. Both executables identify as 0.32.0-alpha.1. Use the hashes in the run metadata to distinguish them. Windows x64, seeds 3301 through 3303, 32 measured rounds per scenario and four warmups. All 15,360 measured responses matched the reference values across the two groups. See [reproduction instructions](../../benchmarks/http/README.md).

Median of per-seed median latencies in milliseconds. Lower is better.

| Workload | Clients | Nexa | Rust | Node | Python | Earlier Nexa | Change |
|---|---:|---:|---:|---:|---:|---:|---:|
| health | 1 | 0.428 | 0.256 | 0.469 | 0.389 | 0.400 | +7.2% |
| health | 4 | 0.681 | 0.468 | 0.688 | 0.764 | 0.813 | -16.3% |
| echo | 1 | 0.856 | 0.565 | 0.661 | 0.677 | 1.045 | -18.1% |
| echo | 4 | 1.595 | 0.946 | 1.028 | 1.635 | 1.638 | -2.6% |
| invoice | 1 | 0.615 | 0.333 | 0.518 | 0.522 | 0.604 | +1.8% |
| invoice | 4 | 1.475 | 0.581 | 0.929 | 1.172 | 1.531 | -3.7% |
| predict | 1 | 0.670 | 0.409 | 0.583 | 0.667 | 0.714 | -6.2% |
| predict | 4 | 1.395 | 0.620 | 0.860 | 1.576 | 1.228 | +13.7% |

Median peak server memory in KiB across seeds

- Nexa  10288
- Rust  5948
- Node  49636
- Python  22976

The previous server's lifetime peak working sets were 15,824, 10,140 and 10,408 KiB. The new values were 10,288, 10,428 and 10,260 KiB. The median fell by 120 KiB. With three runs this small difference is inconclusive. Peak process memory cannot tell us how many allocations occurred.

Echo latency improved with one and four clients. Four-client prediction, single-client health and single-client invoice were slower. Do not extrapolate from these timings to general compute performance. Compare only within this batch since host conditions differed from the earlier prepared-server run.

## What is reused

- Direct printing of a JSON container, or immediate print of its JSON stringification, can hand the value to the REST response handler. The VM skips creating and reparsing an intermediate JSON string in this case. Ordinary CLI output and /run retain text semantics.
- Map updates and array appends reuse unique containers and move owned values. Aliased objects still use copy-on-write. A unit test checks allocation identity for a unique map and the array buffer moved into it.
- Incoming HTTP bytes still undergo JSON parsing. Some field reads still clone nested data. Formatting text manually, returning a serialized string through another function, or retaining aliases can require copies. The final network response is serialized.
- A REST handler must produce exactly one reply. Tests cover aliases, multiple outputs, invalid text, and a new request after an error.
