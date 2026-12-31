"""Build Nexa Native from its generated C++ seed. No Cargo or Rust toolchain needed."""
import argparse
import functools
import hashlib
import os
from pathlib import Path
import platform
import shutil
import subprocess
import sys
import uuid

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
OUT = ROOT / "target" / "native"
EXT = ".exe" if os.name == "nt" else ""
COMPILER = OUT / ("nexac" + EXT)
ARCH = {"amd64":"x64", "x86_64":"x64", "arm64":"arm64", "aarch64":"arm64"}
SYSTEM = {"Darwin":"macos", "Linux":"linux", "Windows":"windows"}[platform.system()]
HOST = SYSTEM + "-" + ARCH[platform.machine().lower()]


def normalized(data):
    return data.replace(b"\r\n", b"\n")


@functools.lru_cache(maxsize=None)
def environment(target):
    env = os.environ.copy()
    system, arch = target.split("-")
    if system == "windows":
        if os.name != "nt":
            raise ValueError("Windows targets need MSVC on Windows")
        if not shutil.which("cl") or env.get("VSCMD_ARG_TGT_ARCH", "").lower() != arch:
            where = Path(os.environ["ProgramFiles(x86)"]) / "Microsoft Visual Studio/Installer/vswhere.exe"
            install = subprocess.check_output([where, "-latest", "-products", "*",
                                                "-property", "installationPath"], text=True).strip()
            script = Path(install) / "Common7/Tools/VsDevCmd.bat"
            if not script.is_file():
                raise ValueError("Install MSVC Desktop development with C++")
            cmd = f'call "{script}" -no_logo -arch={arch} -host_arch=x64 >nul && set'
            raw = subprocess.check_output(cmd, shell=True, text=True, errors="replace")
            env = {k.upper():v for line in raw.splitlines() if "=" in line and not line.startswith("=") for k,v in [line.split("=",1)]}
        cc = shutil.which("cl.exe", path=env.get("Path", env.get("PATH")))
        if not cc:
            raise ValueError(f"Missing MSVC tools for {arch}")
        return [cc, "/nologo", "/std:c++17", "/EHsc", "/bigobj", "/utf-8", "/MT",
                "/Od", "/I" + str(HERE)], env
    if system == "macos" and SYSTEM != "macos":
        raise ValueError("macOS targets need Apple Clang and a macOS SDK")
    if system == "linux" and target != HOST:
        default = "aarch64-linux-gnu-g++" if arch == "arm64" else "x86_64-linux-gnu-g++"
        cc = env.get("NEXA_CROSS_CXX", default)
    else:
        cc = env.get("CXX", "c++")
    flags = ["-arch", "arm64" if arch == "arm64" else "x86_64"] if system == "macos" else []
    return [cc, "-std=c++17", "-O1", "-pthread", "-I", str(HERE), *flags], env


def verify_machine(path, target):
    system, arch = target.split("-")
    with path.open("rb") as stream:
        header = stream.read(4096)
    if system == "windows":
        pe = int.from_bytes(header[60:64], "little")
        ok = header[:2] == b"MZ" and header[pe:pe+4] == b"PE\0\0"
        machine = int.from_bytes(header[pe+4:pe+6], "little")
        expected = {"x64":0x8664, "arm64":0xaa64}
    elif system == "linux":
        ok = header[:6] == b"\x7fELF\x02\x01"
        machine = int.from_bytes(header[18:20], "little")
        expected = {"x64":62, "arm64":183}
    else:
        ok = header[:4] == b"\xcf\xfa\xed\xfe"
        machine = int.from_bytes(header[4:8], "little")
        expected = {"x64":0x1000007, "arm64":0x100000c}
    if not ok or machine != expected[arch]:
        raise ValueError(f"Toolchain emitted the wrong format for {target}")


def compile_cpp(source, output, target):
    command, env = environment(target)
    output = output.resolve()
    output.parent.mkdir(parents=True, exist_ok=True)
    tmp = output.parent / (".native-" + uuid.uuid4().hex)
    tmp.mkdir()
    try:
        binary = tmp / ("result.exe" if target.startswith("windows") else "result")
        unit = tmp / "program.cpp"
        unit.write_bytes(source)
        flags = ["/Fe:" + str(binary)] if target.startswith("windows") else ["-o", str(binary)]
        subprocess.run([*command, str(unit), *flags], cwd=tmp, env=env, check=True)
        verify_machine(binary, target)
        os.replace(binary, output)
    finally:
        shutil.rmtree(tmp)


def generate(compiler, source):
    proc = subprocess.run([compiler, source], stdout=subprocess.PIPE, check=True)
    return normalized(proc.stdout)


def bootstrap():
    OUT.mkdir(parents=True, exist_ok=True)
    seed = normalized((HERE / "seed.cpp").read_bytes())
    code = seed
    for stage in range(2):
        exe = OUT / ("stage" + str(stage) + EXT)
        compile_cpp(code, exe, HOST)
        code = generate(exe, HERE / "compiler.nx")
        (OUT / f"stage{stage+1}.cpp").write_bytes(code)
        if code != seed:
            raise ValueError(f"stage {stage+1} differs from seed.cpp")
    os.replace(exe, COMPILER)
    print("Bootstrap verified", HOST, len(code), hashlib.sha256(code).hexdigest())
    print(COMPILER)


def build(source, output, target):
    if output.exists():
        raise ValueError("Output already exists: " + str(output))
    if not COMPILER.is_file():
        bootstrap()
    compile_cpp(generate(COMPILER, source.resolve()), output, target)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    commands = parser.add_subparsers(dest="cmd", required=True)
    commands.add_parser("bootstrap")
    app = commands.add_parser("build")
    app.add_argument("source", type=Path)
    app.add_argument("-o", "--output", type=Path, required=True)
    app.add_argument("--target", default=HOST, choices=[s+"-"+a for s in ("linux","macos","windows") for a in ("x64","arm64")])
    options = parser.parse_args()
    try:
        if options.cmd == "bootstrap":
            bootstrap()
        else:
            build(options.source, options.output, options.target)
    except (ValueError, OSError, subprocess.CalledProcessError) as error:
        sys.exit(str(error))
