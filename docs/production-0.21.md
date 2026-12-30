# Nexa 0.21 readiness guide

This alpha adds a task collector, native allocation optimizations and optional tools for inference and services. Use trusted programs. The VM does not provide a sandbox for arbitrary source.

## Worker memory

```sh
nexa run examples/task-gc.nx --workers 2 --memory
```

The program prints 42. Every 64 submissions in an execution frame, the VM checks whether at least 64 handles are pending. It marks task IDs reachable from the operand stack and local slots. It preserves IDs allocated before entry to protect suspended callers. Task handles cannot be serialized, transferred between workers or captured by closures. The VM drops unreachable completion receivers, leaving scheduled work to finish. Collection never reuses an ID.

The memory report includes task_sweeps and reclaimed_tasks. A handle still present in a local slot can survive a sweep. This collector covers the VM task table only. Shared strings, arrays, objects and closures still use automatic reference counting. See [memory counters](native-0.20.md).

Native applications now pass closure arguments as borrowed slices, transfer captured values into single-use worker calls and cache the concurrency limit per process.

## Dense inference

Run the example from a shell supporting input redirection.

```sh
python tools/accelerate.py infer --backend cpu < examples/network.json
python tools/accelerate.py infer --backend gpu < examples/network.json
```

In PowerShell use `Get-Content -Raw examples/network.json | python tools/accelerate.py infer --backend auto`. The input contains a batch and one to sixteen dense layers. Weights use input-by-output layout. Each layer adds one bias per output and supports linear, relu or softmax. The helper checks the entire shape and work budget before dispatch. GPU mode requires OpenCL. Matrix multiplication uses FP32 on the GPU. Bias and activation run on the CPU. Auto mode can fall back to CPU. The timeout applies per GPU dispatch. This path performs inference only.

## HTTP, WebSocket and SQLite

Start the Nexa service from the extracted folder with `nexa serve examples/service.nx --workers 2 --port 8080`. In another terminal, use Node.js 22.13+ with node:sqlite and install the locked WebSocket dependency.

```sh
npm ci --prefix tools/gateway --ignore-scripts --no-audit
node tools/gateway/server.cjs 8090 8080 nexa.sqlite
```

Use the literal loopback address 127.0.0.1. POST JSON to http://127.0.0.1:8090/run or send a text frame to ws://127.0.0.1:8090/ws from a local client without an Origin header. Send one request at a time per socket.

```json
{"a":19,"b":23}
```

Expect `{"status":200,"output":["42"]}`. GET /metrics on port 8090 groups at most 10,000 recent forwarded requests by transport and status. SQLite stores timing and status metadata only. Requests are limited to 64 KiB, the response to 1 MiB, connected sockets to 64 and concurrent requests to 32. The 15-second upstream timeout does not cancel VM computation. Both servers are local development services. Other processes on the same host can reach them. No authentication or TLS is provided by this gateway.

## Registry administration

The catalog and index remain publicly readable to clients that can reach the server. With both environment variables unset, `nexa registry catalog/dist 7878` is read-only. Use a separate writable registry directory for live data.

For scoped publishing set NEXA_PUBLISHERS on the registry process to the path of a private JSON file outside the served directory. Map each exact package name to the lowercase SHA-256 digest of a separate randomly generated, high-entropy publisher token. Do not include a trailing newline in the digest input. A token must contain at least 24 printable non-space ASCII characters. Restart the registry after editing permissions. Set NEXA_TOKEN on the publishing client to the corresponding token. Existing single-token servers still accept NEXA_TOKEN alone. Setting both variables on the server prevents startup.

Unlisted names cannot be published in scoped mode. Duplicate versions are rejected. The registry rejects writes that would exceed the 4 MiB index limit. Keep the service on loopback and use an operator-managed HTTPS proxy for remote clients. The hosted catalog, public issuer onboarding, package signatures and external review remain pending.

## Validation

In the source checkout run the [release checks](release-policy.md). The gateway integration check uses local ports and a temporary registry under target. To include direct OpenCL checks, set NEXA_TEST_OPENCL=1 before running tools/test_accelerate.py. A successful Windows test run alone does not qualify this snapshot for 1.0.
