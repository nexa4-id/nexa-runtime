"""Build the Core compiler and programs with a C11 compiler and Python."""
import argparse
import json
import sys
import os
from pathlib import Path
import shutil
import subprocess
import uuid

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
OUT = ROOT / "target" / "c11"
EXT = ".exe" if os.name == "nt" else ""
SOURCES = {"frontend": HERE.parent / "frontend.nx", "emit": HERE / "emit.nx"}


def compile_c(source, output):
    if os.name == "nt":
        command = ["cl", "/nologo", "/std:c11", "/utf-8", "/O2", "/MT", "/I" + str(HERE),
                   "/Fe" + str(output), "/Fo" + str(output.with_suffix(".obj")), str(source)]
    else:
        command = [os.environ.get("CC", "cc"), "-std=c11", "-O2", "-I", HERE,
                   source, "-lm", "-o", output]
    subprocess.run(command, check=True, timeout=180)


def translate(tools, source, folder):
    data = source.read_text(encoding="utf8")
    if len(data.encode()) > 65536 or chr(0) in data:
        raise ValueError("Core requires at most 64 KiB without NUL")
    path = folder / (source.stem + ".src")
    path.write_bytes(data.encode())
    for step, suffix in (("frontend", ".ir"), ("emit", ".c")):
        data = subprocess.check_output([tools / (step + EXT), path], timeout=90)
        path = folder / (source.stem + suffix)
        path.write_bytes(data.replace(b"\r\n", b"\n"))
    return path


def standalone(work, machine):
    # Each translation unit gets its own private runtime and a distinct entry point.
    files = [HERE / "driver.c"]
    for name, source in [("frontend", work/"1/frontend.c"), ("emit_c", work/"1/emit.c"),
                         ("machine", machine)]:
        wrapper = work / ("stage_" + name + ".c")
        flags = b"#define NEXA_MACHINE 1\n" if name == "machine" else b""
        wrapper.write_bytes(flags + f"#define NEXA_STAGE {name}\n".encode() + source.read_bytes())
        files.append(wrapper)
    binary = work / ("nexac" + EXT)
    if os.name == "nt":
        command = ["cl", "/nologo", "/std:c11", "/utf-8", "/O2", "/MT",
                   "/I" + str(HERE), "/Fe" + str(binary), *files]
    else:
        command = [os.environ.get("CC", "cc"), "-std=c11", "-O2", "-I", HERE,
                   *files, "-lm", "-o", binary]
    subprocess.run(command, cwd=work, check=True, timeout=180)
    for name, source in [*SOURCES.items(), ("machine", HERE.parent / "machine.nx")]:
        check = work / (name + ".check")
        subprocess.run([binary, source, "--emit-c", "-o", check], check=True, timeout=90)
        expected = machine if name == "machine" else HERE / (name + ".c")
        if check.read_text(encoding="utf8") != expected.read_text(encoding="utf8"):
            raise ValueError("standalone compiler differs for " + name)
    return binary


def bootstrap(work):
    tools = HERE
    for stage in range(3):
        folder = work / str(stage)
        folder.mkdir()
        for name, src in SOURCES.items():
            seed = HERE / (name + ".c")
            code = translate(tools, src, folder) if stage else seed
            if code.read_text(encoding="utf8") != seed.read_text(encoding="utf8"):
                raise ValueError(f"stage {stage} differs from {seed}")
            if stage < 2:
                compile_c(code, folder / (name + EXT))
        tools = folder
    machine = translate(work / "1", HERE.parent / "machine.nx", work)
    driver = standalone(work, machine)
    machine.write_bytes(b"#define NEXA_MACHINE 1\n" + machine.read_bytes())
    compile_c(machine, work / ("machine" + EXT))
    os.replace(driver, OUT / driver.name)
    os.replace(work / ("machine" + EXT), OUT / ("machine" + EXT))
    for name in SOURCES:
        exe = name + EXT
        os.replace(work / "1" / exe, OUT / exe)
    print("C11 Core bootstrap verified, both compilers match stages 1 and 2")


def direct(source, target, binary, work):
    path = work / "source.txt"
    data = source.read_text(encoding="utf8").encode()
    if len(data)>65536 or b"\x00" in data:
        raise ValueError("Invalid Core source")
    path.write_bytes(data)
    ir = subprocess.check_output([OUT / ("frontend" + EXT), path], timeout=90)
    path.write_bytes(target.encode() + b"\r" + ir.replace(b"\r\n", b"\n").rstrip(b"\n"))
    chunks = subprocess.check_output([OUT / ("machine" + EXT), path], timeout=90)
    binary.write_bytes(b"".join(bytes(json.loads(line)) for line in chunks.splitlines()))
    if target == "macos-arm64" and sys.platform == "darwin":
        subprocess.run(["codesign", "-s", "-", "-i", "org.nexa.core", binary], check=True)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("source", help="bootstrap or path to a Core program")
    parser.add_argument("-o", "--output", type=Path)
    parser.add_argument("--direct", choices=["windows-x64","linux-x64","linux-arm64","macos-arm64"])
    args = parser.parse_args()
    if args.source != "bootstrap" and (not args.output or args.output.exists()):
        parser.error("choose a new output with -o")
    work = OUT / uuid.uuid4().hex
    work.mkdir(parents=True)
    try:
        if args.source == "bootstrap" or not all((OUT / (n + EXT)).exists() for n in [*SOURCES,"machine"]):
            bootstrap(work)
        if args.source != "bootstrap":
            binary = work / ("program" + EXT)
            if args.direct:
                direct(Path(args.source), args.direct, binary, work)
            else:
                code = translate(OUT, Path(args.source), work)
                compile_c(code, binary)
            with args.output.open("xb") as out, binary.open("rb") as inp:
                shutil.copyfileobj(inp, out)
            if not EXT:
                args.output.chmod(0o755)
    finally:
        shutil.rmtree(work)


if __name__ == "__main__":
    main()
