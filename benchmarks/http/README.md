# Dynamic loopback HTTP benchmark

Build the two release binaries using `cargo build --release --locked --bin nexa --example bench_http`. Install Python 3.12 or later and Node 22 or later. Run from the repository root with three unused output folders.

```sh
for seed in 3301 3302 3303; do
    python benchmarks/http/run.py target/release/nexa target/release/examples/bench_http --seed "$seed" --out "target/evidence/$seed"
done
python benchmarks/http/test_report.py target/evidence/3301
python benchmarks/http/compare.py target/evidence/3301 target/evidence/3302 target/evidence/3303
```

On Windows use the .exe suffix. To compare a previous Nexa build repeat the runs with that binary and new output directories. Append `--baseline` and the three previous output paths to the compare command. Keep the Rust reference binary and host unchanged. The git revision in metadata identifies the harness checkout. Binary hashes identify executables, which can come from another revision.

## What is measured

The driver starts four local servers on ephemeral ports. Nexa runs four VM instances with one worker each. Rust uses Axum and two Tokio threads, Node uses its built-in HTTP server, and Python uses a thread per persistent connection. The client sends one or four requests per batch over persistent HTTP/1.1 connections. It rotates engine order within shuffled blocks of four rounds. Each scenario has four warmup rounds and 32 measured rounds by default. Inputs are generated before timing. The JSON response is parsed and checked after the latency timer stops. The throughput denominator sums elapsed batch time including dispatch, excluding idle time between batches. Parallelism is bounded by the client pool. This does not measure peak production throughput.

- Health returns one boolean, serving as an HTTP control.
- Echo returns 64 records containing Unicode, quotes, flags and nulls.
- Invoice calculates total cents with 11% tax rounded down per line plus missing units for 96 items.
- Predict applies a fixed three-input, three-output dense layer and ReLU to 128 rows. Nexa uses its tensor API. Reference servers use equivalent integer formulas. Inputs and outputs are exactly representable.

The harness checks whole JSON values, treating integral floats as equivalent to integers. No HTTP or output errors are dropped. Samples include SHA-256 digests, position in the rotation and nanosecond timings. Per-run summaries include median latency, nearest-rank p95 and requests per second. Peak memory is the lifetime high-water mark on Windows and Linux. Unsupported systems report no memory measurement. Generated reports are for trusted local fixtures only. The servers do not implement production input hardening.

The three-seed report uses the median of per-run medians. It is a descriptive comparison of complete implementations. The shared Python client, host load, native libraries, serialization and runtime configurations affect results. Confirm small differences on other machines before making claims. Correctness gates fail CI. Speed differences remain visible for review without a noisy absolute timing gate.

## Bursts on persistent connections

Build the release binary above. Start a fresh server per measurement using the Python driver. It launches the Node load generator automatically. On Unix allow enough open file descriptors for the requested connections in both processes.

```sh
python benchmarks/http/test_admission.py target/release/nexa
python benchmarks/http/burst.py target/release/nexa --clients 4096 --rounds 5 --mode echo --out target/echo4096
python benchmarks/http/burst.py target/release/nexa --clients 4096 --rounds 5 --mode forecast --out target/forecast4096
```

Use a new output directory for each run. The driver verifies successful response contents, connection reuse, recovery of the VM pool and zero unexpected 503s. Only use --baseline with older executables that lack /health/load. That mode records 503s without failing. See [server limits and measurements](../../docs/measurements/burst-033.md).
