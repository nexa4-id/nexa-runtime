# Nexa 0.25.0-alpha.1

This public alpha targets Windows x64, Linux x64 and ARM64, and macOS Apple Silicon. Use the matching 0.25 VSIX and runtime. Run `nexa doctor` to check the executable path.

## First session / Sesi pertama

```sh
nexa new shop --template backend
cd shop
nexa check
nexa test
nexa dev --port 8080
```

Save main.nx to restart the local server. Stop with Ctrl+C. In a second terminal run `nexa http http://127.0.0.1:8080/health`.

Simpan main.nx untuk memulai ulang server lokal. Tekan Ctrl+C untuk berhenti. Perintah `nexa dev` memulai ulang proses saat kode atau data masukan berubah. Isi memori proses sebelumnya hilang.

## Edit and debug

The language server suggests named functions, parameters and in-scope locals in the current buffer. Diagnostics report the first compile error and track the document version. With imports the editor checks lexical errors only. Run `nexa check` for project checks.

From the extracted runtime folder, run the debugger on a standalone file.

```sh
nexa debug examples/debug-order.nx --break 3,8
```

At line 3 enter `locals` to inspect price, quantity and subtotal. Enter `c` and then `p bill` at line 8 to see 41. Continue with `c` or stop with `q`. Breakpoints apply before statements on the main VM thread. Worker threads run without stopping. Use `nexa bundle` first for multi-file programs and use the line numbers of the bundle. Output is printed when execution finishes.

In VS Code use the command palette to run **Nexa: Debug File in Terminal** with line breakpoints or **Nexa: Watch File**. Open only trusted projects. The terminal debugger supports unconditional breakpoints and inspection of the active locals.

## Reload

`nexa dev [FILE]` watches the bundled source, including imports. Add `--input data.json` to watch a JSON input, or `--port 8080` for a local HTTP server. Each stable change restarts the child process. In-memory state is discarded. Restarting repeats side effects. Keep a separate terminal open to see compile errors.

## Community packages

Use `nexa publish --catalog PATH/TO/index.json` from a library to stage a validated release for review. See the [registry guide](registry.md). This build includes signals@1.0.0 in the local catalog. After installation use `import "pkg:signals";` and call `signal_energy([3,4])` to get 25.

## Browser and learning

The browser compiler runs bounded bytecode locally. It supports functions, recursion, integer arithmetic, strings, booleans, conditions, loops, break, continue and reassignment. It limits input to 4,096 characters, execution to 100,000 instructions, calls to 64 nested levels and produced text to a 65,536-unit budget. Use the CLI for floats, arrays, workers, packages and servers.

Start the [offline course](../academy/README.md) with `nexa learn start course`. Try `nexa new --list` for backend, AI, automation and parallel projects. Read the [benchmark notes](development-0.25.md) for the earlier development measurements.
