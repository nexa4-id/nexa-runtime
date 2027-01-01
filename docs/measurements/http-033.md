# Windows HTTP evidence for 0.33 development

The measured server change is commit 153f94d on top of d4414c7. Both executables still report 0.32.0-alpha.1. Earlier Nexa uses the unmodified 0.32 server. The new server shares prepared bytecode across requests and passes parsed JSON to the VM. The version number has not been released as 0.33.

Windows 11 x64, 16 logical processors, Rust 1.100.1, Node 26.13.0, Python 3.15.3. Seeds 3301, 3302 and 3303 each used four warmup rounds and 32 measured rounds. Each build group supplied 7,680 measured responses across four servers. All 15,360 responses passed whole-value validation. See the [test methodology](../../benchmarks/http/README.md).

Median of per-seed median latencies in milliseconds. Lower is better.

| Workload | Clients | Nexa | Rust | Node | Python | Earlier Nexa | Change |
|---|---:|---:|---:|---:|---:|---:|---:|
| health | 1 | 0.183 | 0.113 | 0.220 | 0.201 | 0.164 | +11.3% |
| health | 4 | 0.251 | 0.221 | 0.233 | 0.352 | 0.273 | -8.3% |
| echo | 1 | 0.457 | 0.252 | 0.317 | 0.323 | 0.577 | -20.8% |
| echo | 4 | 0.761 | 0.408 | 0.456 | 0.788 | 0.965 | -21.1% |
| invoice | 1 | 0.247 | 0.117 | 0.200 | 0.205 | 0.320 | -22.7% |
| invoice | 4 | 0.412 | 0.299 | 0.336 | 0.561 | 0.486 | -15.1% |
| predict | 1 | 0.321 | 0.157 | 0.222 | 0.305 | 0.391 | -17.8% |
| predict | 4 | 0.519 | 0.322 | 0.375 | 0.813 | 0.665 | -22.0% |

Median peak server memory in KiB across seeds

- Nexa  10580
- Rust  5956
- Node  49652
- Python  23032

The revised Nexa implementation had lower median latency in seven of eight comparisons with the previous Nexa build. Peak server memory fell from 11,440 to 10,580 KiB. Rust recorded the lowest median for every scenario. Nexa was ahead of Python with four clients in all four workloads. Node was faster than Nexa for the payload workloads. These observations apply to this machine and these implementations only.

The health control with one client needs investigation. The earlier medians were 0.155, 0.182 and 0.164 ms, and the new medians were 0.159, 0.183 and 0.408 ms. Keep the slow run. Repeat on an idle host and check the tail before drawing a conclusion about the cause. Memory figures measure whole server processes and cannot be compared to the small standalone integer executable.
