# Nexa 0.14 alpha guide

## Language

Run `nexa run examples/language.nx`. The expected lines are State.Ready, 42 and false.

* Declare unit variants before use with `enum State { Ready, Busy }`. Their runtime representation is the qualified string, so comparisons with matching strings also succeed. Variant payloads and exhaustiveness checks are outside this release.
* `let f = fn(x) { x * factor };` creates a single-expression closure with a snapshot of visible locals. Call the stored value with `f(7)`. A local callable takes precedence over a named function with the same spelling. Arity for local calls is checked at runtime. Task handles inside captures cannot be used from closures.
* `async { expression }` submits work to the native pool. `await { task }` consumes the handle once and blocks until it completes. Nested jobs execute inline. There is no async event loop.
* `try { expression }` yields a map with ok and value on success or ok and error on failure. Results must be JSON-compatible. Output and task consumption before a failure are preserved. This does not catch parser errors or roll back effects.
* Struct constructors and file or locked-package imports retain their earlier semantics. Values remain dynamically typed.

## Numerical computing

Run `nexa run examples/science.nx`. The CPU implementation accepts nonempty rectangular arrays with finite numeric values and uses f64 arithmetic. Each matrix is limited to 1,048,576 entries. A multiplication is limited to 67,108,864 multiply-accumulate steps.

| Function | Meaning |
|---|---|
| std.tensor.shape(A) | Row count and column count |
| std.tensor.transpose(A) | Exchange rows and columns |
| std.tensor.matmul(A, B) | Multiply matrices with compatible inner dimensions |
| std.ai.dense(X, W, b) | Compute X times W and add one bias per output column |
| std.ai.softmax(v) | Normalize a vector after subtracting its maximum |
| std.ai.mse_gradient(X, w, y) | Gradient of mean squared error with respect to linear weights |
| std.ai.grad(inputs, graph) | Reverse-mode derivative of the final scalar with respect to each input |
| std.data.column(rows, name) | Select a required field from each record |

Graph indices start at zero. Inputs come first. Each operation appends one value and can only refer to previous values. Supported operations are add, sub, mul, sigmoid and relu. ReLU has derivative zero at zero. The graph limit is 65,536 operations.

```nx
fn main() {
    let graph = [["mul",0,0],["mul",2,1],["add",3,0]];
    print(std.ai.grad([3,2],graph));
}
```

The example differentiates x*x*y+x at x=3, y=2 and returns [13.0,9.0].

### Optional accelerators

The standalone adapter uses Python 3. It exchanges JSON with Nexa through files or standard streams. The Rust runtime does not automatically offload work. Run `python tools/accelerate.py test` to compare a small OpenCL GPU product to a CPU reference. For `python tools/accelerate.py matmul`, pass an object with numeric matrices a and b on stdin. The result uses FP32 and may round differently from CPU f64.

The experimental `python tools/accelerate.py onnx MODEL` adapter requires NumPy and ONNX Runtime, accepts named FP32 input arrays from stdin, and runs trusted models with the CPU provider. This path has not been validated here.

## HTTP and batch processing

Start these commands in separate terminals from the extracted directory.

```sh
nexa serve examples/service.nx --workers 2 --instances 2 --port 8080
nexa serve examples/service.nx --workers 2 --instances 2 --port 8081
```

Open http://127.0.0.1:8080/ to send JSON to the selected program. GET /health reports available and total VM instances. POST /run accepts up to 64 KiB. Each instance owns its worker pool. The server permits up to 32 instances and 256 total workers. A saturated server returns 503. Program errors return 422.

For a batch, pipe newline-separated JSON objects such as `{"a":17,"b":25}` to the following command.

```sh
python tools/cluster.py --db results.db http://127.0.0.1:8080 http://127.0.0.1:8081
```

The coordinator uses one HTTP connection per origin and round-robin batches, retaining input order. SQLite records id, node, JSON output and error in the jobs table. Each invocation requires a new database path. There are no automatic retries, recovery or exactly-once guarantees. Remote origins require HTTPS. Serve only trusted applications behind an authenticated gateway. The bundled listener binds to loopback. A client timeout does not cancel a running VM.

## Catalog

Run `nexa registry catalog/dist 7878` and visit http://127.0.0.1:7878/reference.html. The dynamic registry and the static catalog both expose functions.json. Rebuild the static table using `python tools/reference.py PATH_TO_NEXA`. The manual Pages workflow publishes a read-only catalog when configured by the repository owner.
