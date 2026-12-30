# Contributing to Nexa

Ask for help and propose improvements through [GitHub Issues](https://github.com/nexa4-id/nexa-runtime/issues/new/choose).
Search existing reports first. Share a small example, the command, expected output,
actual result and platform. Remove secrets. Send sensitive reports privately to
the repository maintainers. Keep feedback specific, respectful and constructive.

## First pull request

Fork the repository, branch from the version you are testing and install stable
Rust with rustfmt and clippy. Keep each pull request focused. Include a regression
test and update the guide for changes in syntax, behavior or compatibility.

```sh
cargo fmt --all -- --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked --all-targets
cargo build --locked --release
python tools/test_launch.py target/release/nexa
```

Use Python 3.9+ and Node 22 for the launch tests. Append .exe on Windows.
Describe platform coverage and any checks you could not run.

## Contribute a package

Propose a package in Issues, then submit a pull request editing
[catalog/dist/index.json](catalog/dist/index.json). Include documented source,
description, version, dependencies, generated API entries and a usage example.
Add a new version instead of modifying an existing release. Run
`cargo test --locked --lib curated_catalog_is_valid` and test installation
from the [local registry](docs/registry.md). Maintainers review source and
dependency changes before publishing a snapshot. Public Pages accepts reads only.
The project is distributed under the [MIT license](LICENSE).
