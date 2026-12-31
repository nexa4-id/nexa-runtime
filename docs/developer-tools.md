# Nexa 0.18 developer tools

## Install a release

Verify the ZIP against its SHA-256 file and extract it. Run the bundled binary directly or use Python 3.9+ to install it. The installer copies only the executable and refuses to replace an existing file. Keep the extracted folder for examples and companion tools.

```sh
python tools/install.py
```

Add the printed bin directory to PATH. Defaults are %LOCALAPPDATA%/Nexa/bin on Windows and ~/.local/bin on Unix. Use `--prefix DIRECTORY` to choose a different installation root. Remove the installed binary to uninstall it. For source checkouts, run `cargo build --release --locked` and use the executable under target/release.

See [native applications and memory profiling](native-0.20.md) for AOT support and the VM retention counters.

## Try the CLI

```sh
nexa doctor
nexa fmt examples/unit.nx --check
nexa test examples/unit.nx --strict
nexa bench examples/typed-data.nx --workers 1
nexa bench examples/typed-data.nx --workers 1 --jit
nexa build examples/patterns.nx --output demo.exe
nexa repl
```

- `doctor` runs a compiler, VM and worker smoke test and reports native execution availability.
- `fmt FILE` normalizes indentation and whitespace in place after comparing tokens. It preserves comments and keeps compact statements together. Use `--check` to detect changes without writing.
- `test FILE` discovers zero-argument functions beginning with `test_`. Return true or a nonzero integer to pass. Each test replaces the entry point in a fresh VM. Missing tests, arguments, runtime errors and failed assertions yield a failing command. Tests share the host filesystem.
- `bench` runs the compiled program three times to warm up and reports the minimum, median and maximum of nine timed runs. Choose a deterministic program safe to repeat. Output changes fail the benchmark. The JIT mode requires native execution in every run.
- `build` embeds readable source including resolved imports in a copy of the host runtime. Run `./demo.exe` with optional `--input data.json` and `--workers 4`. The output must be new. The application compiles its source into VM instructions at startup. External data files stay separate. The 64 MiB payload has an integrity checksum. It provides no code signing or secrecy. Verify platform signing requirements before distribution, especially on macOS.
- In the REPL, try `let x = 21;` and then `x * 2`. Definitions and expressions occupy one line each. Variables persist as JSON data, so task handles and closures cannot be saved. Use `:reset` or `:quit`.

## Editor

Install the included VSIX using **Extensions → Install from VSIX** in VS Code. Set the user setting `nexa.executable` to the absolute binary path if needed and reload the window. Use a trusted workspace. The extension launches `nexa lsp` over stdio for formatting, keyword and library completions, and diagnostics. Files with imports receive lexical diagnostics only. Run `nexa check FILE` for project checks.

## Release checks

Run `node tools/test_editor.cjs target/release/nexa` to test the client against a release binary. On Windows append .exe. Generate local archives with `python tools/package_release.py nexa.zip --vsix nexa-language.vsix` from a clean checkout after building. A pushed v-prefixed tag matching Cargo.toml triggers the release workflow. It prepares a draft prerelease only after all platform jobs succeed. Review the artifacts and signatures before publishing.
