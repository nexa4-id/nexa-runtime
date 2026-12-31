# Nexa 0.24 alpha | Language independence

## Compile and run WebAssembly

Run these commands at the repository or distribution root with nexa on PATH.
Use fresh output paths. Both compilers refuse to overwrite files.

```sh
nexa build examples/control-flow.nx --wasm --output flow.wasm
node tools/wasm.cjs flow.wasm
nexa bootstrap compiler/bootstrap.nx examples/bootstrap-input.nx --output first.wasm
node tools/wasm.cjs first.wasm
```

Expected output is 15 for flow and 42 for first. The Rust frontend and
direct binary emitter in the nexa executable need no external compiler or
linker for Wasm. A host must supply env.print(i64) and invoke exported main.
The supplied Node runner is for trusted modules. The backend supports an
integer subset with locals, branches, loops, calls and recursion. Checked
arithmetic failures trap. Use the VM for objects and exception recovery.

The stage-one [compiler](../compiler/bootstrap.nx) reads source text through
input(), parses integer expressions and writes a byte array containing a
Wasm module. The Rust host loads this compiler in the Nexa VM and handles
file I/O. This stage cannot compile its own source yet.

Stage one accepts a single fn main() with zero or more print statements.
Use nonnegative decimal integer literals, parentheses and binary + - * /.
The parser checks intermediate values during compilation. Limits are 1024
source characters, parser depth 12 and 110 instruction bytes per expression.
Comments, variables and user functions are outside this grammar.

## Language examples

```sh
nexa run examples/objects.nx
nexa run examples/exceptions.nx
nexa run examples/modules.nx
```

* [Objects](../examples/objects.nx) prints 50, 42 and 84. Declare interfaces
  and base classes before their users. A class can extend one class and
  implement several interfaces. Pass inherited fields first in positional
  constructors. Methods take an implicit self. Overrides preserve parameter
  types and return type. This alpha uses one dispatch function per method
  name across the program. Avoid collisions with free functions. Classes use
  tagged maps internally. The __class tag is reserved and provides no
  security boundary.
* [Exceptions](../examples/exceptions.nx) prints 42 and zero divisor.
  A throw statement propagates an error. A try expression evaluates its
  catch expression only on failure. The message binding is local to catch.
  Use JSON-compatible results. Recovery does not undo side effects.
* [Modules](../examples/modules.nx) prints 42. Import loads a file. A
  top-level module groups functions under a namespace. Internal calls can
  omit the prefix. External calls use moduleName.functionName(arguments).
  Nested modules and private exports are outside this release.

## Trusted host commands

```sh
nexa http https://example.org/
nexa http http://127.0.0.1:8080/ '[42]'
nexa sql postgres "SELECT CAST(? AS INTEGER)" '[42]'
nexa sql mysql "SELECT CAST(? AS SIGNED)" '[42]'
```

HTTP uses GET or JSON POST with a 15-second timeout, a 1 MiB request
limit and a 4 MiB UTF-8 response limit. The JSON result contains status and
body. HTTPS uses bundled WebPKI roots. Only pass trusted destinations.

The SQL client uses the Windows ODBC manager or a Unix build with unixODBC
and cargo build --features odbc. Install a matching database driver, set
NEXA_POSTGRES_DSN or NEXA_MYSQL_DSN to a configured DSN name and supply
NEXA_DB_USER and NEXA_DB_PASSWORD through the environment. Configure TLS
in the driver. The driver handles the wire protocol. Use parameter markers
for values. Parameters are JSON scalars bound as text or SQL NULL. Results
contain columns (count), rows (strings or null) and changes. Limits include
10,000 rows, 65,535 bytes per field and an 8 MiB accounting budget.

Both clients are host capabilities. Nexa scripts receive no automatic
network or database access. Run python tools/test_24.py target/release/nexa
with Node on PATH for local checks. Set NEXA_TEST_ODBC=1 with both DSNs
configured to include live database checks.
