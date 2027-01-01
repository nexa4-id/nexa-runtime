"""Configure the x64 Visual Studio toolchain for subsequent GitHub Actions steps."""
import os
from pathlib import Path
import subprocess

vswhere = Path(os.environ["ProgramFiles(x86)"]) / "Microsoft Visual Studio/Installer/vswhere.exe"
installation = subprocess.check_output([
    vswhere, "-latest", "-products", "*", "-requires",
    "Microsoft.VisualStudio.Component.VC.Tools.x86.x64",
    "-property", "installationPath", "-utf8",
], encoding="utf-8-sig").strip()
if not installation:
    raise SystemExit("Visual Studio with MSVC x64 tools is required")

output = subprocess.check_output(
    ["cmd.exe", "/d", "/u", "/c", "call vcvars64.bat >nul && set"],
    cwd=Path(installation) / "VC/Auxiliary/Build", encoding="utf-16-le",
)
env = {k.upper(): v for k, v in (line.split("=", 1) for line in output.splitlines() if "=" in line)}
tools = Path(env["VCTOOLSINSTALLDIR"]) / "bin/Hostx64/x64"
for name in ("cl.exe", "link.exe", "ml64.exe"):
    if not (tools / name).is_file():
        raise SystemExit(f"Missing {tools / name}")

with open(os.environ["GITHUB_ENV"], "a", encoding="utf8") as file:
    for key in ("INCLUDE", "LIB", "LIBPATH", "VCTOOLSINSTALLDIR", "WINDOWSSDKDIR", "WINDOWSSDKVERSION"):
        print(f"{key}={env[key]}", file=file)
with open(os.environ["GITHUB_PATH"], "a", encoding="utf8") as file:
    # The Actions runner prepends the last entry first.
    sdk = Path(env["WINDOWSSDKDIR"]) / "bin" / env["WINDOWSSDKVERSION"] / "x64"
    print(sdk, file=file)
    print(tools, file=file)
print("MSVC linker", tools / "link.exe")
