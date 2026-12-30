# Nexa 0.23 alpha

## Generic methods

Run `nexa check examples/methods.nx --strict` and `nexa run examples/methods.nx`. Expected output is 25, 42 and Nexa on separate lines.

```nx
struct Pair<T> { left: T, right: T }

fn swap<T>(self: Pair<T>) -> Pair<T> {
    return Pair(self.right, self.left);
}

fn main() {
    let pair = Pair(17, 25);
    print(pair.swap().left);
}
```

The compiler lowers a receiver call to an ordinary named function. The receiver is the first positional argument. The name self is conventional. A method returns a new value when it needs to change a record. Reassign the returned value to retain the change. The global function namespace permits one implementation per name. There is no inheritance, overload selection or dynamic method dispatch.

Migration note for strict mode. A missing literal field on a known record now fails compilation. Correct the spelling or use a map and a dynamic key for data with variable shape. Dynamic lookups still need runtime checks.

## Train directly in Nexa

```sh
nexa run examples/fit.nx
nexa run examples/train-xor.nx
nexa build examples/train-xor.nx --native --strict --output xor.exe
```

The linear regression example learns a slope near 2 and an intercept near 1 from five points. Its prediction for 3 is 7. The XOR example trains two sigmoid hidden units and a sigmoid output with 900 passes over four examples. Gradient updates use the original output weights for both hidden units. The four classifications are false, true, true and false. Initial values are fixed for reproducibility. These exercises measure fit on the examples themselves. They use the CPU and require no Python installation.

## Build and schedule work

| Command option | Build requirements | Execution |
| --- | --- | --- |
| Default build | Nexa | Bundled VM |
| --jit | Nexa | Bundled VM with runtime native compilation of eligible paths |
| --native | Nexa, rustc and linker | Ahead-of-time executable for the supported subset |

```sh
nexa build examples/hot-loop.nx --jit --output sum.exe
./sum.exe --workers 2 --stats
```

The JIT bundle embeds readable UTF-8 source and recompiles it at startup. Native completion statistics go to stderr. A count of zero can indicate VM fallback. JIT bundles target the host and cannot use --target. Each output path must be new.

VM jobs enter a bounded queue sized at eight jobs per worker, with a minimum of 32 and maximum of 2,048. Submission waits for space under pressure. Nested worker submissions run inline. This prevents a saturated queue from stranding all workers waiting on each other. This limit applies to queued jobs only. The public Rust WorkerPool constructor retains the original behavior.

## Native SQLite

The CLI and Rust host API use bundled SQLite. No separate SQLite server or Python driver is required. Run the following in a new directory.

```sh
nexa db demo.sqlite "CREATE TABLE measurements (id INTEGER PRIMARY KEY, value REAL)"
nexa db demo.sqlite "INSERT INTO measurements VALUES (?, ?)" "[1, 42.5]"
nexa db demo.sqlite "SELECT value FROM measurements WHERE id=?" "[1]"
```

The result contains columns, rows and changes. Bind data through the JSON array and keep SQL text trusted. Each invocation opens a separate connection and prepares one statement. Supported parameters are null, booleans as integers, signed 64-bit integers, finite floats and UTF-8 strings. Convert blobs explicitly in SQL. Results are limited to 10,000 rows with an additional 8 MiB budget for value slots and text. These limits do not constrain total SQLite memory or execution time. A result conversion error does not guarantee rollback of a write.

Rust callers can use `nexa_runtime::database::execute(path, sql, params)`. The language VM and HTTP handler gain no direct database access. This release covers SQLite. The PostgreSQL and MySQL metrics exporter remains an optional tool.

See the [draft specification](specification.md) and [release requirements](release-policy.md).
