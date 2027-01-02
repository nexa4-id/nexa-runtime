# 10,000 HTTP connections and endurance monitoring

Run from the project root with Python 3, Node.js and an optimized runtime. On Linux give each process at least 10008 file descriptors plus room for logs, pipes and runtime internals. On Windows wait for the previous run's ephemeral ports to be released before starting another 10k test.

```sh
python benchmarks/http/burst.py target/release/nexa --clients 10000 --rounds 3 --mode forecast --out target/forecast-10k
python benchmarks/http/soak.py target/release/nexa --out target/soak-033
```

The client warms sockets in groups of 32, checks the live connection count and dispatches one POST per connection each round without retries. Each response must match a client-side simulation of 3600 days of integer compounding. The launcher and server share a machine. Dispatch and response verification compete with server work. Percentiles include client scheduling and exclude rejected requests. Check rejection counts separately. Server peak working set excludes the client and kernel socket memory.

## 24-hour test

On Windows the optional PowerShell helper `benchmarks/http/start-soak.ps1 -Binary target\release\nexa.exe` starts the same test in the background. Keep the host awake. Read status.json and samples.jsonl inside the output directory. Monitor the timestamp as well as the state. A stale RUNNING record after a process exit is incomplete. Use a new directory on restart.

The monitor runs one server for 86400 seconds. Every 30 seconds 256 clients each send 20 verified JSON echoes over persistent connections and then disconnect. The monitor checks the idle queue, VM capacity, timeouts, server RSS, peak memory and handles or file descriptors. Latencies are the worst per-round p95 and p99 in each burst. A monitoring gap above 120 seconds invalidates the run.

REVIEW flags growth above 16 MiB RSS or 32 handles between the medians of samples 11–40 and the last 30 samples. These are screening thresholds. A PASS cannot rule out smaller leaks. SHORT_RUN only validates the harness. This is repeated load with recovery periods, separate from the 10k test.

## Local Windows x64 observations

Four VMs, one worker each, 16 logical CPUs. Each row reports medians of round statistics, with a separate peak working set for the server process. Use --rounds 11 to reproduce the longer run. The earlier binary was built from 818bddf. The candidate includes checked quotient accumulation in the VM and TCP_NODELAY.

| Run | Rounds | Valid replies | Requests/s | p95 ms | p99 ms | Peak KiB | After KiB |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| [Earlier](tenk-033-base.json) | 3 | 30000 | 10760 | 791.4 | 820.0 | 194628 | 12936 |
| [Candidate](tenk-033-serial.json) | 3 | 30000 | 5535 | 1532.2 | 1550.3 | 145112 | 11956 |
| [Candidate longer run](tenk-033-eleven.json) | 11 | 110000 | 14594 | 577.0 | 593.6 | 147944 | 12092 |

All three runs recovered all four VMs with zero queue expirations and rejections. During the longer run the server admitted at most 147 requests simultaneously including the queue. The three-round candidate run saw slower client dispatch and higher tail latency. The client and server were not CPU-isolated. Use repeated alternating runs and an independent load generator before claiming an improvement in production. The 24-hour test is separate and its result is pending.
