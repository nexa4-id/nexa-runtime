# Your first Nexa program

[Baca dalam bahasa Indonesia](start-id.md) · [Distribution options](distribution.md)

This alpha is for experiments. Run trusted programs only. Windows x64, Linux
x64 and ARM64, and Apple Silicon macOS are the release targets. Availability
depends on the assets listed under [Releases](https://github.com/nexa4-id/nexa-runtime/releases).

## Version 0.32

After installation, run `nexa doctor` and `nexac --version`. Both should report
`0.32.0-alpha.1`. If Windows selects an older release, check
`%LOCALAPPDATA%\Nexa\alpha032\bin`. Read the [results and limitations](release-0.29.md).

See the [REST, tensor and database guide](release-0.32.md) for 0.32.

## Install and verify

Save get_nexa.py from the release. Compare its digest with get_nexa.py.sha256
using `Get-FileHash .\get_nexa.py` in PowerShell or `shasum -a 256 get_nexa.py`
on macOS and `sha256sum get_nexa.py` on Linux. Review the script before running.
A checksum detects mismatched downloads. It cannot authenticate a compromised
release account.

Windows PowerShell with Python 3.9 or later

```powershell
py -3 get_nexa.py
$env:Path = "$env:LOCALAPPDATA\Nexa\bin;$env:Path"
nexa doctor
```

Linux and macOS

```sh
python3 get_nexa.py
export PATH="$HOME/.local/bin:$PATH"
nexa doctor
```

Add the same bin directory to your user PATH for future terminals. The installer
does not replace files. Use --prefix with a fresh directory to try a second
version. Remove just the installed binary and PATH entry to uninstall.

For offline use, check the platform ZIP against its matching SHA-256, extract
it and run `python tools/install.py` from the extracted directory. To use the
binary directly, run `.\nexa.exe doctor` on Windows or `chmod +x nexa` followed
by `./nexa doctor` on Unix. If the release is pending, build from the source
checkout with `cargo build --release --locked` and add target/release to PATH.

## Write, check and run

```sh
nexa init hello
cd hello
nexa run
```

The generated project prints `HELLO, NEXA!`. If `hello` already exists, use a fresh name for both `init` and `cd`.

Open main.nx in a plain text editor. Replace its contents and save in UTF-8.

```nx
fn main() {
    let greeting = "Hello, Nexa!";
    print(greeting);
}
```

Run `nexa check main.nx` and then `nexa run`. Expect Hello, Nexa!
The main function is the starting point. A let statement creates a local
variable. A semicolon ends each statement.

Next, replace the program with a function and a loop.

```nx
fn square(x) { return x * x; }
fn main() {
    let i = 1;
    while (i <= 3) {
        print(square(i));
        i = i + 1;
    }
}
```

Run again. Expect 1, 4 and 9 on separate lines. Change 3 to 5 to include 16
and 25. Use `nexa fmt main.nx --check` to check formatting.
Try [a worker](../examples/worker-basic.nx), [control flow](../examples/control-flow.nx),
[classes and modules](independence-0.24.md) or [your first package](registry.md).
Use `nexa std` to list built-in functions.

## Submit parallel work

```nx
fn main() {
    let a = worker.submit { 6 * 5 };
    let b = worker.submit { 3 * 4 };
    print(worker.wait(a) + worker.wait(b));
}
```

Run `nexa run main.nx --workers 2`. Both jobs are submitted before either
result is collected. Each handle can be consumed once. Expect 42.

## Editor and troubleshooting

In VS Code open Extensions, choose Install from VSIX and select the verified
nexa-language.vsix release file. In a trusted workspace open main.nx. Set
the user setting nexa.executable to the absolute executable path if needed.

* Command missing — run the binary directly and check PATH in the same terminal.
* Unknown variable — declare it before use and check spelling and block scope.
* Registry unavailable — verify curl is on PATH, check the registry URL and
  try the local registry in the extracted ZIP.
* If a program fails, reduce it to the smallest example possible and
  [open a report](https://github.com/nexa4-id/nexa-runtime/issues/new/choose).
