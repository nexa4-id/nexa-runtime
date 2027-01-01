"""Verify bootstrap and execute the direct backend on the runner's architecture."""
import os
import platform
import shutil
import subprocess
import sys
import uuid

import build

cpu = {"x86_64":"x64", "amd64":"x64", "arm64":"arm64", "aarch64":"arm64"}[platform.machine().lower()]
host = {"win32":"windows","darwin":"macos","linux":"linux"}[sys.platform] + "-" + cpu
work = build.OUT / uuid.uuid4().hex
work.mkdir(parents=True)
try:
    build.bootstrap(work)
    for name, source, expected in [
        ("values", (build.ROOT / "examples/native-values.nx").read_text(), ["Nexa ell","3","true","4"]),
        ("heap", """fn main(){
            let saved=put(map(),"a",["héllo"]);
            let i=0;
            while(i<30000){
                let m=map();
                m=std.map.link(m,"cycle",m);
                i=i+1;
            }
            print(std.text.slice(get(get(saved,"a"),0),1,4));
            print(1.25*2.0);
        }""", ["éll","2.5"]),
        ("overflow","fn main(){print(9223372036854775807+1);}",None),
        ("bounds","fn main(){print(get([1],1));}",None)
    ]:
        program = work / (name + ".nx")
        program.write_text(source,encoding="utf8")
        binary = work / (name + build.EXT)
        build.compile_c(build.translate(build.OUT,program,work),binary)
        proc = subprocess.run([binary],capture_output=True,timeout=30,encoding="utf8")
        if expected is None:
            if proc.returncode != 1 or not proc.stderr:
                sys.exit(f"{name} expected runtime error")
        elif proc.returncode or proc.stdout.splitlines()!=expected:
            sys.exit(f"{name} failed {proc}")
    src = build.ROOT / "examples/core-native.nx"
    isolated = work / "isolated"
    isolated.mkdir()
    tool = isolated / ("nexac" + build.EXT)
    shutil.copy2(build.OUT / tool.name, tool)
    env = dict(os.environ, PATH="")
    demo = isolated / ("program" + build.EXT)
    cmd = [tool, src, "-o", demo]
    subprocess.run(cmd, cwd=isolated, env=env, check=True, timeout=90)
    original = demo.read_bytes()
    if not subprocess.run(cmd, cwd=isolated, env=env, capture_output=True, timeout=90).returncode:
        sys.exit("compiler allowed overwrite")
    if original != demo.read_bytes():
        sys.exit("compiler changed existing output")
    bad = isolated / "bad.nx"
    bad.write_text("fn main(){ print(undefined); }",encoding="utf8")
    invalid = isolated / "invalid"
    failed = subprocess.run([tool,bad,"-o",invalid], cwd=isolated, env=env,
                            capture_output=True,timeout=90)
    if failed.returncode != 1 or invalid.exists():
        sys.exit("invalid source did not fail cleanly")
    print("Isolated driver, overwrite protection and invalid source passed")
    for target in ("linux-x64","linux-arm64","windows-x64","macos-arm64"):
        binary = work / (target + build.EXT)
        build.direct(src,target,binary,work)
        standalone = work / ("standalone-" + target + build.EXT)
        command = [build.OUT / ("nexac" + build.EXT), src, "--target", target, "-o", standalone]
        subprocess.run(command, check=True, timeout=90)
        if standalone.read_bytes() != binary.read_bytes():
            sys.exit("standalone compiler differs for " + target)
        print("Standalone image verified", target)
        if len(sys.argv)>1:
            ref = work / ("ref-"+target+build.EXT)
            subprocess.run([sys.argv[1],"build",src,"--direct","--target",target,"--output",ref],check=True)
            if binary.read_bytes()!=ref.read_bytes():
                sys.exit(f"image mismatch {target}")
            print("Identical image",target)
        if target==host:
            if original != standalone.read_bytes():
                sys.exit("default host target mismatch")
            binary = standalone
            if subprocess.check_output([binary],text=True,timeout=15).splitlines()!=[
                    "66","55","60","-9","-12","-9223372036854775808"]:
                sys.exit("direct execution failed")
            print("Executed",target)
finally:
    shutil.rmtree(work)
