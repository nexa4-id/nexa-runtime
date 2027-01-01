"""Rebuild the Core frontend and native generator with their own direct executables."""
import argparse
from pathlib import Path
import hashlib
import os
import platform
import shutil
import subprocess
import sys
import uuid

ROOT = Path(__file__).resolve().parents[1]
TOOLS = ROOT / "target" / "selfhost"
EXT = ".exe" if os.name == "nt" else ""
ARCH = {"amd64":"x64","x86_64":"x64","arm64":"arm64","aarch64":"arm64"}[platform.machine().lower()]
HOST = {"win32":"windows","linux":"linux","darwin":"macos"}[sys.platform]+"-"+ARCH
TARGETS = ["windows-x64","linux-x64","linux-arm64","macos-arm64"]


def sources():
    frontend = (ROOT / "compiler/frontend.nx").read_text(encoding="utf8")
    machine = (ROOT / "compiler/machine.nx").read_text(encoding="utf8")
    # The in-process hosts pass [target, lines]. Standalone stages exchange
    # LF-delimited IR with one CR separating the target and IR.
    adapter = [('let config=input();',r'let config=std.text.split(input(),"\r");'),
               ('let ir=get(config,1);',r'let ir=std.text.split(get(config,1),"\n");')]
    for old, new in adapter:
        if machine.count(old)!=1:
            raise ValueError("machine input adapter changed")
        machine = machine.replace(old,new)
    return {"frontend":frontend.encode(), "backend":machine.encode()}


def compile_program(tools, source, target):
    if len(source)>65536 or b"\0" in source:
        raise ValueError("Core requires at most 64 KiB of UTF-8 without NUL")
    source.decode("utf8")
    ir = subprocess.check_output([tools/("frontend"+EXT)],input=source,timeout=240)
    if not ir or b"\r" in ir:
        raise ValueError("Malformed frontend output")
    result = subprocess.check_output([tools/("backend"+EXT)],
        input=target.encode()+b"\r"+ir.rstrip(b"\n"),timeout=240)
    magic = {"windows":b"MZ","linux":b"\x7fELF","macos":b"\xcf\xfa\xed\xfe"}
    if not result.startswith(magic[target.split("-")[0]]):
        raise ValueError("Incomplete machine output")
    return result


def write(path, image, target):
    with path.open("xb") as f:
        f.write(image)
    if os.name!="nt":
        path.chmod(0o755)
    if target=="macos-arm64" and sys.platform=="darwin":
        subprocess.run(["codesign","-s","-","-i","org.nexa.core",path.resolve()],check=True)


def bootstrap(seed, initial):
    src=sources()
    job=TOOLS/uuid.uuid4().hex
    job.mkdir(parents=True)
    try:
        previous=initial
        if seed:
            previous=job/"0"
            previous.mkdir()
            for name, content in src.items():
                path=job/(name+".nx")
                path.write_bytes(content)
                subprocess.run([seed.resolve(),path,"-o",previous/(name+EXT)],timeout=300,check=True)
        for stage in ("1","2"):
            current=job/stage
            current.mkdir()
            for name, content in src.items():
                path=current/(name+EXT)
                write(path,compile_program(previous,content,HOST),HOST)
                data=path.read_bytes()
                print("Stage",stage,name,len(data),hashlib.sha256(data).hexdigest(),flush=True)
                if stage=="2" and data!=(previous/path.name).read_bytes():
                    raise ValueError("Compiler fixed point failed for "+name)
            previous=current
        for name in src:
            os.replace(previous/(name+EXT),TOOLS/(name+EXT))
        print("Fixed point verified",HOST)
    finally:
        shutil.rmtree(job)


if __name__=="__main__":
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument("source",help="bootstrap or a .nx file")
    p.add_argument("--seed",type=Path,help="optional existing standalone nexac executable")
    p.add_argument("--tools",type=Path,default=TOOLS,help="supplied stage binaries")
    p.add_argument("--target",choices=TARGETS,default=HOST)
    p.add_argument("-o",type=Path)
    args=p.parse_args()
    if args.source=="bootstrap":
        bootstrap(args.seed,args.tools.resolve())
    else:
        if not args.o or args.o.exists():
            p.error("pass a fresh output path with -o")
        source=Path(args.source).read_text(encoding="utf8").encode()
        write(args.o,compile_program(args.tools.resolve(),source,args.target),args.target)
