# Nexa Runtime 0.33.0-alpha.1

[Road to 1.0](docs/stable-readiness.md) · [HTTP measurements](docs/measurements/http-033.md) · [Reproduce the benchmark](benchmarks/http/README.md)

[0.33 Public Alpha](docs/release-0.33.md) · [0.29 release notes · English & Indonesia](docs/release-0.29.md) · [Linux benchmark](https://nexa4-id.github.io/nexa-runtime/benchmark.html) · [0.28 alpha release notes](docs/release-0.28.md) · [Native Core guide](docs/native-028.md) · [0.27 release notes](docs/release-0.27.md) · [Native compiler bootstrap without Rust](compiler/native/README.md) · [Self-compiling Core frontend and standalone executable guide](docs/development-0.27.md)

[0.26 release notes](docs/release-0.26.md) · [0.26 development notes and measurements](docs/development-0.26.md) · [Public alpha 0.25.0-alpha.1](https://github.com/nexa4-id/nexa-runtime/releases/tag/v0.25.0-alpha.1)

[Developer tools and release notes](docs/release-0.25.md) · [Community package guide](docs/registry.md)

[Web Academy · 50 activities](https://nexa4-id.github.io/nexa-runtime/academy.html) · [Nexa Academy · 6 offline lessons / 6 latihan luring](academy/README.md) · [Project templates / Template proyek](docs/templates.md) · [0.25 development preview and benchmark data](docs/development-0.25.md) · [Classifier example](examples/classifier-loss.nx)

**Try parallel tasks** · [Two-channel signal energy](examples/parallel-energy.nx) runs on the public alpha. Follow the [English and Indonesian exercise](site/starter/README.md) to change an input and check the result. See [VM benchmark results](docs/numeric-vm.md) for the development build.

[Website](https://nexa4-id.github.io/nexa-runtime/) · [Bahasa Indonesia](https://nexa4-id.github.io/nexa-runtime/id.html) · [VS Code Marketplace](https://marketplace.visualstudio.com/items?itemName=nexa4-id.nexa-language)

[English guide](docs/start.md) · [Panduan Indonesia](docs/start-id.md) · [Releases](https://github.com/nexa4-id/nexa-runtime/releases) · [Distribution](docs/distribution.md) · [Contribute](CONTRIBUTING.md) · [Report a bug or ask for help](https://github.com/nexa4-id/nexa-runtime/issues/new/choose) · [MIT](LICENSE)

[0.24 language independence](docs/independence-0.24.md) covers the direct Wasm backend, bootstrap compiler in Nexa, objects, exceptions, modules, HTTP and ODBC.

See [0.23 methods, training in Nexa, SQLite and JIT applications](docs/language-0.23.md) and the [draft language specification](docs/specification.md). Try `nexa run examples/train-xor.nx`.

Start with [0.22 performance, native math, training and database export](docs/recovery-0.22.md). Run `nexa registry catalog/dist 7878` and open [Learn Nexa](http://127.0.0.1:7878/learn.html).

Read the [0.21 guide](docs/production-0.21.md) for task collection, dense neural inference, the WebSocket gateway, SQLite metrics and publisher permissions.

See [memory profiling, native workers and invoice measurements](docs/native-0.20.md). Try `nexa run examples/invoices.nx --workers 2 --memory`.

Try [native compilation](docs/native-0.19.md) with `nexa build examples/aot.nx --native --output demo.exe`. Native builds require rustc and a linker.

Start with the [developer tools and installation guide](docs/developer-tools.md). Run `nexa doctor` and `nexa test examples/unit.nx --strict` to check your installation.

See the [0.17 guide](docs/alpha-0.17.md) for payload variants, pattern matching, typed closures, GPU fallback and recoverable batches. Try `nexa run examples/patterns.nx`.

Try [generic structs, typed arrays and numeric functions](docs/types.md) with `nexa jit examples/typed-data.nx --stats`. See [typed-call measurements](docs/performance-0.16.md) for the Windows comparison with 0.15.

Start with the [language, scientific computing and HTTP guide](docs/alpha-0.14.md). The [release policy](docs/release-policy.md) lists validation requirements for 1.0.

See [roadmap progress](docs/roadmap-progress.md) and [0.13 performance measurements](docs/performance-0.13.md).

[NexaJIT](docs/performance.md) compiles eligible integer loops and numeric functions. The compiler automatically pairs eligible independent float operations. Use `--no-simd` for scalar execution. Try `nexa jit examples/simd.nx --stats` on Windows x64. Linux x64 and ARM64 backends await hardware verification. Read the [native compiler review](docs/native-safety.md) before enabling the JIT. Run `nexa jit examples/hot-loop.nx --bench --workers 1` for a measured example, or `nexa run examples/hot-loop.nx` to use the portable VM. Both print `500000500000`. Neither command requires Node.js.

The [registry guide](docs/registry.md) covers publishing, installing from HTTPS, resolving version ranges, and generating API documentation. Try the bundled catalog with `nexa registry catalog/dist` and open [the local package explorer](http://127.0.0.1:7878/).

Explore the [standard library and project manager](docs/packages.md). Run `nexa std` to see the built-in functions. The [sales example](examples/sales) uses a local package, a lockfile, and a worker to summarize three orders.

Nexa compiles small programs to a stack VM with a native worker pool. This alpha lets you run the same classification function from a JSON file or a local HTTP request. The [model](examples/lib/model.nx) uses two fixed weights to demonstrate logistic inference.

## Try it

Install stable Rust with rustup. From the project root run the following commands.

```sh
cargo build --release --locked
cargo run --locked -- run examples/classify.nx --input examples/features.json --workers 2
```

The expected output is `{"positive":true,"score":0.5}`. Change the features to `[0,4]` to get a negative prediction. The example loads a module, sends the features to a worker, and prints the returned record.

```text
import "lib/model.nx";

fn main() {
    let features = input().features;
    let task = worker.submit { predict(features) };
    let result = worker.wait(task);
    print(json_stringify(result));
}
```

After building, use `target/release/nexa` on Linux and macOS or `.\target\release\nexa.exe` on Windows. The following commands assume that executable is on PATH.

| Command | Purpose |
| --- | --- |
| `nexa run examples/worker-basic.nx --workers 4` | Double 21 on a worker and print 42 |
| `nexa run examples/control-flow.nx` | Sum 1 through 5 and print 15 |
| `nexa run examples/values.nx` | Check string capture and boolean expressions |
| `nexa check examples/classify.nx` | Resolve imports and compile without executing |
| `nexa bundle examples/classify.nx --output standalone.nx` | Combine local imports into one source file |
| `nexa run standalone.nx --input examples/features.json --output report.json` | Process JSON into a new file |
| `nexa install examples/lib/model.nx model@1.0.0` | Copy a validated local library and its imports to `packages/model@1.0.0.nx` |

Output paths must be new. To use an installed library, put `import "packages/model@1.0.0.nx";` at the top of a script in the project root. Imports occupy their own lines, share a namespace, and stay within the entry file's directory tree. Commit the installed source alongside your application. Use nexa install NAME for registry packages.

## Local HTTP example

Start the service and send a request from a second terminal.

```sh
nexa serve examples/classify.nx --port 8080 --workers 2
```

```sh
curl -H "Content-Type: application/json" --data-binary @examples/features.json http://127.0.0.1:8080/run
```

Use `curl.exe` in Windows PowerShell. The response is a JSON array of printed strings. Press Ctrl+C to stop the server. The default is one VM. Use `--instances N` to serve concurrent requests. A busy pool returns HTTP 503. Requests are limited to 64 KiB. Only run trusted programs with trusted inputs. The server binds to loopback and has no authentication, execution timeout, or memory quota.

## Language guide

- Use `fn main() {}` as the entry point. Functions take positional arguments and support recursion and `return`. Variables use `let`, assignment, and lexical block scope.
- Use `if`, `else if`, `else`, `while`, `break`, and `continue`. Conditions accept booleans and integers. Zero is false.
- Signed 64-bit integer arithmetic is checked. Decimal literals use finite 64-bit floats. Integer division truncates. Mixed float arithmetic rejects integers outside the exact range ±2^53.
- Comparisons return booleans. This changes 0.3 programs that treated comparisons as numbers. Strings support Unicode and concatenation with `+`.
- Build arrays with `[1, 2]` and maps with `put(map(), "key", value)`. Use `len`, `get`, brackets, or field access to read them. `append` and `put` return new collections. A declaration such as `struct Point { x, y }` creates a positional constructor that returns a map.
- Use `input()`, `json_parse`, `json_stringify`, and `str` for data conversion. Use `dot` and `sigmoid` for numeric inference.
- Workers capture values on submission. Each task handle can be consumed once. Nested submissions execute inline to avoid waiting on a saturated pool. Tasks cannot transfer handles across workers.
- The compiler checks names, duplicate declarations, argument counts, and loop control. Annotations and `check --strict` enable static type checks. The VM guards dynamic values at typed boundaries.

## Development

```sh
cargo fmt --all -- --check
cargo check --locked --all-targets
cargo test --locked --all-targets
cargo clippy --locked --all-targets -- -D warnings
```

This alpha is for experimentation. Automatic distributed job recovery, multi-user publisher accounts, general model loading, and production service hardening are future work. The recorded 0.13 results are specific to one benchmark.

The Cargo manifest declares the MIT license.
