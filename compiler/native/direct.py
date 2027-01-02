"""File driver for the Nexa assembler and linker. Assembly and image layout live in machine.nx."""
import argparse
import json
import os
from pathlib import Path
import subprocess
import sys
import uuid
import build

TARGETS = ("windows-x64", "linux-x64", "linux-arm64", "macos-arm64")


def tool(name):
    return build.OUT / (name + build.EXT)


def prepare():
    if not build.COMPILER.is_file():
        build.bootstrap()
    for name in ("frontend", "machine"):
        src = build.HERE.parent / (name + ".nx")
        build.compile_cpp(build.generate(build.COMPILER, src), tool(name), build.HOST)


def run(name, payload):
    path = build.OUT / ("input-" + uuid.uuid4().hex + ".json")
    try:
        path.write_text(json.dumps(payload, ensure_ascii=False), encoding="utf8")
        data = subprocess.check_output([tool(name), "--input", path], timeout=90)
        return data.decode("utf8").splitlines()
    finally:
        path.unlink(missing_ok=True)


def direct(source, output, target):
    if target not in TARGETS:
        raise ValueError("Select a supported target with --target")
    if output.exists():
        raise ValueError("Output already exists")
    if not all(tool(name).exists() for name in ("frontend","machine")):
        prepare()
    text = source.read_text(encoding="utf8")
    if len(text.encode("utf8")) > 65536:
        raise ValueError("Core source exceeds 64 KiB")
    ir = run("frontend", text)
    chunks = run("machine", target + "\r" + "\n".join(ir))
    data = b"".join(bytes(json.loads(chunk)) for chunk in chunks)
    with output.open("xb") as stream:
        stream.write(data)
    build.verify_machine(output, target)
    if os.name != "nt":
        output.chmod(0o755)
    if target == "macos-arm64" and sys.platform == "darwin":
        subprocess.run(["codesign", "-s", "-", "-i", "org.nexa.core", output], check=True)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    sub = parser.add_subparsers(dest="action", required=True)
    sub.add_parser("prepare")
    app = sub.add_parser("build")
    app.add_argument("source", type=Path)
    app.add_argument("-o", "--output", type=Path, required=True)
    app.add_argument("--target", choices=TARGETS, default=build.HOST)
    args = parser.parse_args()
    try:
        if args.action == "prepare":
            prepare()
        else:
            direct(args.source, args.output, args.target)
    except (ValueError, OSError, subprocess.SubprocessError) as err:
        sys.exit(str(err))
