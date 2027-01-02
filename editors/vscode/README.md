# Nexa Language

Install this VSIX with Extensions → Install from VSIX in VS Code. Open a trusted workspace. Set the user setting `nexa.executable` to the absolute path of Nexa 0.18 or newer if it is not on PATH, then reload the window.

The extension starts `nexa lsp` over standard input and output. It provides syntax highlighting, compiler diagnostics for single-file programs, keyword and standard library completion, and formatting. Files with imports receive lexical diagnostics only. Use `nexa check FILE` for the full project. Source text stays on your machine.

## Nexa 0.25

Use the matching 0.25 runtime for local variable, parameter and function completions. The server reports the first compiler error after an edit and updates the range using UTF-16 positions.

In a trusted workspace, set a breakpoint on an executable statement in a standalone file. Run **Nexa: Debug File in Terminal** from the command palette. Use `locals`, `p name`, `c` and `q` at the prompt. This runs the CLI debugger. Conditions, logpoints and the Variables panel are not supported.

Use **Nexa: Watch File** to restart a trusted program when its source or an imported file changes. Stop the task with Ctrl+C. Restarting clears in-memory state.

## Nexa 0.33

Use the integrated terminal to start `nexa serve examples/dispatch.nx --port 8080` from the expanded runtime ZIP. The server accepts native WebSocket clients on `/ws/api/restock`. See the [0.33 guide](https://github.com/nexa4-id/nexa-runtime/blob/v0.33.0-alpha.1/docs/release-0.33.md) for GPU and database prerequisites.

## Native Core builds in 0.33

Open a local .nx file in a trusted workspace. Run **Nexa: Build Native Executable** from the Command Palette and choose a new file name. The task runs the configured Nexa CLI with --direct and the current host target. It saves pending edits first and leaves execution to you. Existing files are protected by the compiler. With Nexa 0.33, run `nexa doctor` and `nexac --version` to check the installed runtime and standalone compiler.
