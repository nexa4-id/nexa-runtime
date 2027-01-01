# Nexa registry alpha

A registry operator publishes immutable package versions. Anyone who can reach the server can read the catalog, source, and generated API descriptions. Use trusted libraries. The VM runs code without resource quotas. This alpha has one shared publisher credential and no per-package owner accounts.

## Try the catalog

Use a fresh copy of the ZIP or build with `cargo build --release --locked`. Add the directory containing the executable to PATH. The CLI uses curl for transfers. Windows includes curl.exe on the test machine.

```sh
nexa registry catalog/dist 7878
```

Open [the catalog](http://127.0.0.1:7878/) to browse numbers, metrics, labels and vectors. With no NEXA_TOKEN the registry is read-only. Leave it running and open another terminal at the project root.

```sh
nexa init report
cd report
nexa install metrics@1.0.0
nexa list
nexa verify
```

Replace report/main.nx with the contents of [metrics.nx](../examples/registry/metrics.nx). Run `nexa run` and expect `{"count":3,"mean":20.0}`. The metrics library depends on numbers. Only metrics needs an import.

## Install from HTTPS

Set the registry base URL in your shell. The project Pages URL below works after deployment. For local development use the loopback server above.

```powershell
$env:NEXA_REGISTRY = "https://nexa4-id.github.io/nexa-runtime"
nexa install "numbers@^1.0"
nexa install --locked
```

The default is http://127.0.0.1:7878. Remote URLs require HTTPS. No redirect is followed. A bare name selects the newest compatible stable version. A full X.Y.Z pins exactly. Quote ranges such as ^1.0, ~1.2 and >=1.0.0, <2.0.0. The resolver tries newer versions first and backtracks to find one version per package. Cycles, conflicting ranges, duplicate definitions, and missing dependencies are errors.

Commit nexa.json, nexa.lock, and nexa.registry.lock. The registry lock embeds the resolved sources, metadata, and SHA-256 checksums. Review all three files. The checksum covers a release including its documentation. It detects changes relative to the lock and does not prove publisher identity. A locked install can run offline. Adding or updating packages re-resolves the graph using the active registry. Removing a direct dependency prunes unused transitive dependencies. Local path dependencies remain supported for applications.

## Submit a community package to the public catalog

The Pages registry accepts reviewed GitHub contributions. Install the 0.25 CLI, fork the repository, and create a branch in your checkout. A new example package is already available under `examples/registry/signals`.

```sh
nexa init --lib mylibrary
cd mylibrary
# Give the functions in lib.nx unique names and document them with ///.
nexa doc
nexa publish --dry-run
nexa publish --catalog ../catalog/dist/index.json
```

This command validates dependencies and API metadata against the local catalog, rejects duplicate versions and stages the new entry on disk. No token or network connection is needed for the catalog step. A dry run with dependencies needs a registry. Review the diff, commit the catalog and open a pull request against main. Keep existing versions unchanged. Maintainers should review package source, run `cargo test --locked --lib curated_catalog_is_valid`, then merge and run **Publish Nexa website and registry**. Only then can users install the package from the public URL.

## Publish a library

Use a dedicated writable directory on the server. Set NEXA_TOKEN in both shells via your secret manager using a random secret of at least 24 printable non-space ASCII characters. Use a separate process for each registry directory. Do not put the token in a file served by the catalog or commit it.

```sh
nexa registry registry-data 7878
```

From a client shell pointing at that server, start with [the example library](../examples/registry/library) or create a new project.

```sh
nexa init --lib hello
cd hello
nexa doc
nexa publish --dry-run
nexa publish
```

A publisher sends only the package name, stable version, optional description, registry requirements, lib.nx, and generated API metadata. Never include secrets in lib.nx. Use lowercase names beginning with a letter. Bump the version before publishing changed contents. The same name and version cannot be published twice through the API.

Use `nexa install "numbers@^1"` to add a registry requirement. Library code calls its dependencies directly in the shared namespace. Avoid import lines, a main function, or local file dependencies in lib.nx. Use unique exported names. The consumer imports the top-level library with `import "pkg:hello";`.

## Documentation and HTTP API

Place `///` documentation lines immediately above a function or struct. Run `nexa doc` in the library directory for Markdown. On publication the server verifies the generated signatures and descriptions. The website lets readers filter by function or package, select a version, copy the installation command, and inspect source and dependencies.

| Method and path | Result |
| --- | --- |
| GET / | Catalog HTML |
| GET /index.json | Complete index including sources and API metadata |
| GET /v1/packages/{name}/{version}/api | JSON array of signature and description pairs |
| POST /v1/packages | Bearer-authenticated publication. HTTP 201 returns the SHA-256 receipt. HTTP 409 means the release already exists. |

## Deployment

For a read-only mirror, host only catalog/dist on a static HTTPS host. The included manual workflow **Publish read-only Nexa catalog** uses GitHub Pages. Enable GitHub Actions as the Pages source in repository settings and run the workflow on a reviewed branch. It deploys the checked-in catalog snapshot. The Pages URL becomes the NEXA_REGISTRY base. A static mirror supports catalog browsing and installation only.

For a writable registry, keep the Rust server bound to loopback and put an HTTPS reverse proxy on the same machine. Set NEXA_TOKEN only for trusted publishers and the service. Forward the Authorization header, restrict POST access, set request limits, and back up the persistent index.json. Do not use the development server as an unrestricted public upload service. A Caddy site block could be:

```
packages.example.org {
    reverse_proxy 127.0.0.1:7878
}
```

The current design targets small curated catalogs. Limits include a 128 KiB library source, 512 KiB publication body, 4 MiB index download, 128 selected packages, and bounded resolution attempts. It downloads the whole index on resolution. Use the dynamic service for publishing and refresh static mirrors separately.
