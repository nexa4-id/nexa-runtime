# Nexa 0.17 alpha guide

## Pattern matching

Run `nexa check examples/patterns.nx --strict` and `nexa run examples/patterns.nx`. The program prints 42 and true.

```nx
enum Reading { Value(int), Error(string), Missing }
fn main() {
    let reading = Reading.Value(21);
    let double = fn(x: int) -> int { x * 2 };
    let result = match reading {
        Reading.Value(n) => double(n),
        Reading.Error(message) => 0,
        Reading.Missing => 0,
    };
    print(result);
}
```

An enum variant holds zero or one JSON-compatible value. Unit variants still use qualified strings. A payload variant is encoded as a map with a tag and a value, for example `{"tag":"Reading.Value","value":21}`. The constructor and the selected pattern both check the payload type. This lets the same match handle JSON inputs. Do not rely on a tag for authentication.

Match a variable or a parenthesized expression. Arms must cover the declared enum or end with a wildcard `_ => expression`. Only the selected arm executes. Its binding shadows outer variables in that arm only. Invalid payloads or unknown tags without a wildcard produce runtime errors. Matching does not yet support nested patterns, guard clauses or multiple payload fields. Use a struct for compound payloads.

## Closures and constraints

An anonymous function can annotate parameters, its result or both. Typed closures keep by-value capture semantics. Direct local calls with known signatures are checked statically. Dynamic calls are checked by the VM. Closure annotations require concrete types. Generic type variables belonging to an enclosing function cannot appear in these annotations.

Use `fn same<T: scalar>(a: T, b: T) -> bool { return a == b; }` to compare two values of the same scalar type. The scalar bound admits int, float, bool or string. The existing number bound permits arithmetic. Struct type parameters support both bounds.

The Rust bytecode representation of closure and submission bodies now uses shared immutable code through Arc. Captured values and execution stacks remain separate. Tests check pointer identity for shared code, not total process memory consumption. Rust consumers that construct bytecode directly must convert nested vectors with `.into()`.

## Optional GPU tools

From the extracted directory use Python 3 and provide an object with matrices a and b on standard input.

```powershell
'{"a":[[1,2],[3,4]],"b":[[2],[3]]}' | python tools/accelerate.py auto --timeout 15
```

The expected matrix is [[8.0],[18.0]]. The OpenCL worker runs in a separate process. The timeout in seconds defaults to 15 and accepts positive values up to 300. The matmul and test modes report a driver failure or timeout. The auto mode logs a warning and falls back to CPU on a worker error or invalid shape. Use cpu for a deterministic choice of backend. GPU arithmetic uses FP32 and CPU fallback uses Python floating-point arithmetic. Small rounding differences are possible. Shape validation cannot detect every numerical error. This adapter remains separate from the Rust VM.

## Recoverable batches

Start two instances in separate terminals with `nexa serve examples/service.nx --port 8080` and `nexa serve examples/service.nx --port 8081`. Create a fresh queue, then process pending jobs.

```powershell
$nodes = @("http://127.0.0.1:8080", "http://127.0.0.1:8081")
'{"a":20,"b":22}' | python tools/cluster.py --db jobs.db --enqueue-only $nodes
python tools/cluster.py --db jobs.db --resume $nodes
```

- Staging persists JSON inputs in a private SQLite file before sending work. Use a directory under your control. SQL updates set the input column to NULL after completion. This is not secure erasure. Keep confidential data out of the example queue.
- Use one coordinator with the original service origins in the original order. Resume dispatches only pending rows. It skips done and failed rows. A failed job keeps the exit code nonzero.
- A crash between claiming a batch and persisting the results can leave running rows. Resume stops when any running row exists. Check the service logs before deciding whether a request may safely be issued again. There is no automatic retry or exactly-once guarantee.
- Default streaming mode still creates a results-only database. Only staged databases support resume. Keep remote services behind authenticated HTTPS gateways.
