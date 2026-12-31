# Nexa Language

Install this VSIX with Extensions → Install from VSIX in VS Code. Open a trusted workspace. Set the user setting `nexa.executable` to the absolute path of Nexa 0.18 or newer if it is not on PATH, then reload the window.

The extension starts `nexa lsp` over standard input and output. It provides syntax highlighting, compiler diagnostics for single-file programs, keyword and standard library completion, and formatting. Files with imports receive lexical diagnostics only. Use `nexa check FILE` for the full project. Source text stays on your machine.
