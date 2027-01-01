# Installing the Nexa public alpha

For 0.30.0-alpha.1 use the GitHub release assets after the release workflow completes. The per-user x64 MSI installs nexa.exe and nexac.exe in `%LOCALAPPDATA%\Nexa\alpha030\bin`. The MSI has no Authenticode signature. Compare the download against its .sha256 file. Use the ZIP to obtain the bootstrap stages. The 0.24 third-party distribution instructions below refer to the historical release.

[English quick start](start.md) · [Panduan Indonesia](start-id.md) · [Official downloads](https://github.com/nexa4-id/nexa-runtime/releases/tag/v0.30.0-alpha.1)

The release ZIPs and get_nexa.py are the established installation paths.
Choose one method per machine. The additional channels below need separate
validation and publication. Check the release assets for availability.

## Windows x64 MSI

Use the matching SHA-256 file to verify the MSI before opening it. The alpha
MSI is unsigned. It installs the executable and license for the current user
in `%LOCALAPPDATA%\Nexa\alpha024\bin` and appends the folder to the user PATH.
Open a fresh terminal and run `where.exe nexa` followed by `nexa doctor`.
Uninstall Nexa Runtime 0.24 Public Alpha 1 from Installed apps.
Windows Installer uses numeric version 0.24.1 for this alpha only.

To build from the repository root on Windows, save the official Windows ZIP
there and run these commands in Windows PowerShell.

```powershell
$base = "nexa-v0.24.0-alpha.1-windows-x64"
.\packaging\windows\build.ps1 -Archive "$base.zip" -Output "$base.msi"
py -3 packaging/windows/verify.py "$base.msi" "$base.zip"
```

The builder verifies the pinned ZIP, stages the two files and uses Windows
Installer and makecab. Each build gets a unique package code and checksum.
Use a fresh output path. Never replace a published MSI silently.

## WinGet

The candidate manifests use the original Windows ZIP and expose nexa.exe as
a portable command. They do not depend on the MSI. Verify the directory with
`winget validate --manifest packaging/winget/manifests/n/nexa4-id/Nexa/0.24.0-alpha.1`.

For maintainers, submit the contents of packaging/winget/manifests under
the corresponding manifests directory in microsoft/winget-pkgs. Follow
[Microsoft's submission process](https://learn.microsoft.com/windows/package-manager/package/repository).
Only after acceptance and indexing, check availability with
`winget show --id nexa4-id.Nexa --exact` and install with
`winget install --id nexa4-id.Nexa --exact`.

## Homebrew

After Formula/nexa.rb is merged into the default branch and platform checks
pass, use the repository as a custom tap on Apple Silicon or Linux x64/ARM64.

```sh
brew tap nexa4-id/nexa https://github.com/nexa4-id/nexa-runtime.git
brew install nexa4-id/nexa/nexa
brew test nexa4-id/nexa/nexa
nexa doctor
```

Remove with `brew uninstall nexa4-id/nexa/nexa`. This tap is maintained by
the Nexa project independently of Homebrew core.

## Release checklist

Run Test Nexa distribution on the pull request. Review the Windows install,
uninstall, WinGet and Homebrew results. From main, the manual workflow with
publish_msi enabled can attach the MSI and checksum after the MSI tests pass.
Run Publish Nexa website and registry again after adding the assets.
The download page lists the installer only when both files exist.
