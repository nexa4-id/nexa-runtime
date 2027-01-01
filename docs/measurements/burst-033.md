# Concurrent HTTP requests in Nexa 0.33 development

Run from the source tree after building the release binary.

```sh
nexa serve benchmarks/http/service.nx --workers 1 --instances 4 --connections 4096 --queue 4096 --queue-mib 16 --queue-timeout-ms 5000 --port 8080
```

## Admission and memory

- Each VM handles one request at a time. Four instances allow four VM executions. The async scheduler waits for a free VM without dedicating one OS thread per waiting client.
- The default HTTP connection cap is 4096. At the cap the accept loop pauses, holding at most one additional socket outside the managed set. Upgraded WebSocket sessions have a separate limit of 64.
- Each request body is limited to 64 KiB. The default aggregate 16 MiB payload budget covers HTTP uploads, waiting jobs and active jobs. The server reserves the advertised length before reading, or 64 KiB for an unknown length. WebSocket messages enter the shared budget after assembly. The budget excludes HTTP buffers, sockets, decoded values, response buffers and the VM heaps. It is not a process memory limit.
- Up to 4096 requests can wait beyond the active instances. Use --queue 0 for immediate rejection when all VMs are occupied. When the queue or byte budget fills, or the wait exceeds 5000 ms, the server returns 503. HTTP 503 responses include Retry-After of one second. Only retry operations that are safe to repeat.
- Headers have a 15-second timeout and a 16 KiB HTTP/1 buffer limit. Body collection has a 10-second timeout. The queue deadline applies before execution. It cannot interrupt running Nexa code. A cancelled waiter releases its reservations. A running task holds the VM until completion even after client disconnect.
- GET /health retains its original fields. GET /health/load exposes active, queued, reserved_bytes, expired, rejected, connections and peak_admitted. The latter samples active plus waiting requests at admission. Values are concurrent snapshots. The HTTP connection count includes the monitoring connection.
- Loopback only. Practical limits also depend on the OS, client ports, available memory, application work and worker count.

## Local Windows x64 measurements

Four VM instances with one worker each. The client prepares one keep-alive HTTP connection per client using /health. Every round launches one POST per connection, with no automatic retries. Each successful response must match its unique payload. The forecast handler compounds interest for 3600 days using integer cents. No client or server restart occurs between rounds of one run.

| Run | Rounds | Correct | HTTP 503 | Peak admitted | Correct/s | p95 ms | Peak MiB | After MiB |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| load-old2048 | 3 | 4770 | 1374 | - | 4814 | 254.7 | 54.54 | 16.34 |
| compare2048 | 3 | 6144 | 0 | 64 | 19639 | 79.4 | 36.76 | 9.86 |
| burst2048 | 10 | 20480 | 0 | 194 | 6197 | 253.7 | 37.35 | 10.01 |
| burst4096 | 5 | 20480 | 0 | 228 | 7160 | 465.8 | 64.81 | 10.51 |
| forecast4096 | 5 | 20480 | 0 | 3415 | 10624 | 328.3 | 82.52 | 11.92 |

The first two rows use the same three-round echo workload before and after admission control. The other rows are longer runs of the new server. Rates divide successful responses by total burst duration, excluding warmup and pauses. Latency is the median of each round's successful-response p95. Peak and post-run working sets cover only the server. The latter is sampled about one second after disconnection. The client runs on the same host and validates responses during the measurement. Scheduling, client load and CPU frequency affect results. These figures do not establish sustained production throughput.

The 4096-client forecast run observed 3415 admitted requests together. Some had already finished by the time others arrived. The four VMs processed all requests without an expired wait. The remaining queue and reserved payload count returned to zero. The sample does not demonstrate absence of leaks over hours or days. See the [reproduction guide](../../benchmarks/http/README.md).
