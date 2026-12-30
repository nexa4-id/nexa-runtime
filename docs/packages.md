# Nexa standard library and packages

## Run the included project

From the extracted Windows ZIP in PowerShell, use the following commands. When building from source, change the first path to `.\target\release\nexa.exe`.

```powershell
$nexa = (Resolve-Path .\nexa.exe).Path
Set-Location examples\sales
& $nexa install --locked
& $nexa verify
& $nexa run
```

The program sends three prices to a worker and prints `{"orders":3,"store":"NEXA","total":40000}`. Inspect `lib/receipt.nx` to see the local library. The next examples assume `nexa` is on PATH.

## Start your own project

```sh
nexa init demo
cd demo
nexa run
```

Create `greeting.nx` in the demo directory.

```text
fn greet(name) {
    return "Halo, " + std.text.trim(name) + "!";
}
```

Run `nexa add greeting@1.0.0 greeting.nx`. Replace the contents of the generated `main.nx` with the following program.

```text
import "pkg:greeting";

fn main() {
    print(greet(" Nexa "));
}
```

Run `nexa check` followed by `nexa run`. Expect `Halo, Nexa!`. Use `nexa bundle main.nx --output standalone.nx` to share one self-contained source file with other Nexa users.

## Dependency commands

Run these commands from the directory containing `nexa.json`. Keep the entry file there as well.

| Command | Effect |
| --- | --- |
| `nexa init [directory]` | Create main.nx, nexa.json, and nexa.lock. Refuse to overwrite an existing project. |
| `nexa add NAME@X.Y.Z FILE.nx` | Validate, bundle, cache, and record a local library. Supply its exact version yourself. |
| `nexa list` | Show declared names, versions, and source paths. |
| `nexa install` | Read local sources and install missing packages. Reject changed content for a previously locked path and version. |
| `nexa install --locked` | Require the manifest and sources to match the existing lock. Leave the lock unchanged. |
| `nexa verify` | Check the manifest against the lock and verify SHA-256 digests of the installed bundles. |
| `nexa update` | Accept reviewed changes to local sources and regenerate the lock. Versions come from the manifest. |
| `nexa remove NAME` | Remove a dependency from the manifest and lock. Leave source files and cached copies intact. Remove the corresponding import from your program. |
| `nexa install FILE.nx NAME@X.Y.Z` | Legacy mode. Copy a bundle into packages/ without changing project metadata. |

Commit the manifest, lock, entry file, and relative library sources. The generated `.nexa/` directory is disposable. If a cached file is damaged, move the cache aside and run `nexa install --locked` from trusted sources. Importing a package checks the cached bundle against its lock entry. The checksum detects changes relative to that lock. Review the lock and sources before trusting a new project.

Imports go on separate lines at the beginning of a file. Libraries can import relative .nx files within their own directory tree. Keep library functions in a shared namespace with unique names. A library cannot define main or use another pkg import. These rules apply to local packages. See the registry guide for transitive dependencies.

## Standard library

For online dependencies and publishing, see the [registry guide](registry.md).

These functions are available without imports. Run `nexa std` for the complete inventory with argument counts. A local named `std` shadows the standard namespace. Existing short names such as `len`, `dot`, and `json_parse` still work.

| Module | Calls |
| --- | --- |
| `std.text` | `trim(s)`, `lower(s)`, `upper(s)`, `len(s)`, `contains(s,part)`, `starts_with(s,prefix)`, `ends_with(s,suffix)`, `replace(s,from,to)`, `split(s,sep)`, `join(strings,sep)`, `slice(s,start,end)` |
| `std.math` | `abs(n)`, `sqrt(n)`, `floor(n)`, `ceil(n)`, `round(n)`, `min(a,b)`, `max(a,b)`, `pow(base,exponent)`, `dot(a,b)`, `sigmoid(n)` |
| `std.array` | `len(a)`, `append(a,item)`, `get(a,index)`, `slice(a,start,end)`, `reverse(a)`, `sum(a)` |
| `std.map` | `empty()`, `put(m,key,value)`, `get(m,key)`, `has(m,key)`, `keys(m)`, `values(m)`, `len(m)` |
| `std.json` | `parse(s)`, `stringify(value)`, `is_null(value)` |
| `std.convert` | `int(value)`, `float(value)`, `string(value)` |

Indices start at zero and slices exclude the end. Text positions count Unicode scalar values. An empty split separator is invalid. Map keys are strings. Keys and values follow sorted key order. Collection operations return new values. Integer sums detect overflow, and floating-point results must be finite. Integer conversion truncates fractional parts toward zero.
