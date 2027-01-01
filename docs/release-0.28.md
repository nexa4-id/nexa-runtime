# Nexa 0.28 Public Alpha 1

This preview ships the Nexa runtime and the single-file Core compiler together. Direct targets include Windows x64, Linux x64, Linux ARM64 and macOS ARM64. Use trusted source files and keep a separate installation prefix for this alpha.

## Try it

Windows users can install both command-line tools with the x64 MSI. The ZIP also contains the bootstrap stages, sources, examples and documentation. Extract the ZIP matching your operating system and CPU. From the extracted directory run these commands in PowerShell.

```powershell
.\nexa.exe doctor
.\nexac.exe examples\objects.nx -o objects.exe
.\objects.exe
.\compiler\bootstrap.ps1
```

On Linux or macOS run

```sh
chmod +x nexa nexac target/selfhost/frontend target/selfhost/backend
./nexa doctor
./nexac examples/objects.nx -o objects
./objects
sh compiler/bootstrap.sh
```

The example prints 50, 42 and 84. The bootstrap compares generations two and three. It uses the supplied native stages without Python. The optional install scripts install both nexa and nexac. Keep the extracted directory for examples and bootstrap files. The VSIX includes **Nexa: Build Native Executable** for trusted workspaces.

## What changed

- Core supports dynamic arrays, hash maps, UTF-8 text, double precision arithmetic, structs, classes, inherited methods and interface signatures.
- The generational collector traces cycles and reuses a bounded number of small map allocations. The new gc-churn example retains one object through 100,000 cyclic allocations.
- On one Windows x64 host, the median process time for that example fell from 27.78 ms to 23.49 ms over eleven measured runs. The numeric benchmark returned 535401 in all runs. The standalone compiler produced a median of 22.85 ms against 74.41 ms for Nexa 0.27, 19.85 ms for Rust and 34.05 ms for C++. Go measurements are collected separately in the Linux CI artifact. These results apply to the tested workloads.

## Scope and limitations

Core is a subset. Use the full runtime for modules, exceptions and worker tasks. The bootstrap starts from native seed binaries. The source-only seed build still uses the C11 toolchain. Direct programs run with normal process privileges. The fixed operand stack, object type checks and compiler input limits are described in docs/native-028.md. This alpha has undergone focused internal testing. It has no independent security certification.

## Panduan singkat

Ekstrak ZIP sesuai sistem operasi dan prosesor. Jalankan perintah di atas dari direktori hasil ekstraksi. Gunakan nama berkas keluaran baru. Perintah bootstrap membangun ulang compiler Core memakai dua executable yang disertakan, tanpa Python. Installer memasang nexa dan nexac. Simpan direktori ekstraksi bila ingin menjalankan bootstrap kembali.

Laporkan masalah di https://github.com/nexa4-id/nexa-runtime/issues dengan versi, platform, contoh program dan keluaran yang diharapkan.
