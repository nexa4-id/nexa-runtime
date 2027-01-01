"""Check the release CLI against the examples shipped with a candidate."""
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import uuid

# Git Bash prepends its POSIX link.exe, which cannot link Rust MSVC objects.
if os.name == "nt" and os.environ.get("VCToolsInstallDir"):
    tools = Path(os.environ["VCToolsInstallDir"]) / "bin/Hostx64/x64"
    linker = tools / "link.exe"
    os.environ["PATH"] = str(tools) + os.pathsep + os.environ["PATH"]
    if not linker.is_file() or Path(shutil.which("link.exe") or "") != linker:
        raise RuntimeError(f"Expected the MSVC linker at {linker}")
    print("Native build linker", linker, flush=True)

binary = Path(sys.argv[1]).resolve()
root = Path(sys.argv[2]).resolve() if len(sys.argv)>2 else Path.cwd()
html = (root/"catalog/dist/learn.html").read_text(encoding="utf8")
lessons = json.loads(html.split('<script id="examples" type="application/json">')[1].split("</script>")[0])
cases = {entry["file"]:entry["output"] for entry in lessons}
cases.update({"invoices":"Total cents\n201940000","task-gc":"42","math":"10\n9\n1\n2\n4\n13\n4.5\n256\n0.5\n[2.0,6.0,12.0]\n9"})
cases.update({"methods":"25\n42\nNexa","train-xor":"false\ntrue\ntrue\nfalse","hot-loop":"500000500000"})
work = Path("target").resolve()
work.mkdir(exist_ok=True)
for name,expected in cases.items():
    src = root/"examples"/(name+".nx")
    for mode in ("vm","bundle","jit","native"):
        dest = work/(uuid.uuid4().hex+(".exe" if os.name=="nt" else ""))
        cmd = [binary,"run",src,"--workers","2"]
        if mode!="vm":
            build = [binary,"build",src,"--output",dest]
            if mode=="native":
                build.append("--native")
            elif mode=="jit":
                build.append("--jit")
            subprocess.run(build,check=True,stdout=subprocess.PIPE,timeout=90)
            cmd = [dest]
        try:
            result = subprocess.check_output(cmd,cwd=work,timeout=45,encoding="utf8")
            if result.strip()!=expected:
                raise RuntimeError((name,mode,result,expected))
        finally:
            if mode!="vm":
                dest.unlink(missing_ok=True)
    print(name,"VM, packaged, JIT and native passed")
