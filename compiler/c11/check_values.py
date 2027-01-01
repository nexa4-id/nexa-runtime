"""Exercise mixed-value x64 programs through the isolated Core compiler."""
import os
from pathlib import Path
import platform
import shutil
import subprocess
import sys
import uuid

import build

cases = [
    ("native-values", None, ["Nexa ell","3","true","4"]),
    ("direct-heap", None, ["42","2","4","1.5","0.875","hello Nexa","bcd","true","2","42","7","true"]),
    ("text", r'print(len(""));print("a b"=="a b");print("a"<"ab");print("z"<"y");print("a\\tb");',
     ["0","true","true","false","a\\tb"]),
    ("numbers", 'print(-3.25);print(0.125);print(1.75-3);print(1.0<2);print(-7/2);print(4.0==4);',
     ["-3.25","0.125","-1.25","true","-3","true"]),
    ("keys", 'let x=put(map(),"",0);print(std.map.has(x,""));print(std.map.has(x,"x"));print(get(x,""));',
     ["true","false","0"]),
    ("cycles", 'let a=map();a=std.map.link(a,"loop",a);let n=std.gc.collect();print(std.map.has(a,"loop"));a=0;print(std.gc.collect()>0);print(std.gc.collect());',
     ["true","true","0"]),
    ("bounds", 'print(get([5],-1));', None),
    ("missing", 'print(get(map(),"x"));', None),
    ("bad-key", 'let a=put(map(),1,2);', None),
    ("bad-slice", 'print(std.text.slice("a",1,0));', None),
    ("bad-value", 'print("a"+1);', None),
    ("overflow", 'let v=[];print(9223372036854775807+1);', None),
    ("zero", 'print(1.0/0.0);', None),
    ("sqrt", 'print(std.math.sqrt(-1.0));', None),
    ("capacity", 'let a=[];let i=0;while(i<64){a=append(a,i);i=i+1;}', None),
    ("live-heap", 'let a=map();let i=0;while(i<600){a=put(map(),"prev",a);i=i+1;}', None)
]

def main():
    work = build.OUT / uuid.uuid4().hex
    work.mkdir()
    try:
        tool = work / ("nexac" + build.EXT)
        shutil.copy2(build.OUT / tool.name,tool)
        host = {"win32":"windows-x64","linux":"linux-x64"}.get(sys.platform)
        if platform.machine().lower() not in ("amd64", "x86_64"):
            host = None
        for name, body, expected in cases:
            src = work / (name + ".nx")
            if body is None:
                shutil.copyfile(build.ROOT / "examples" / src.name,src)
            else:
                src.write_text("fn main(){" + body + "}",encoding="utf8")
            for target in ("windows-x64","linux-x64"):
                out = work / (name + target + build.EXT)
                subprocess.run([tool,src,"--target",target,"-o",out],env=dict(os.environ,PATH=""),
                               cwd=work,check=True,timeout=30)
                if len(sys.argv)>1:
                    ref = out.with_suffix(".ref")
                    subprocess.run([sys.argv[1],"build",src,"--direct","--target",target,"--output",ref],
                                   check=True,timeout=90)
                    if out.read_bytes()!=ref.read_bytes():
                        raise ValueError(f"{name} differs on {target}")
                if host==target:
                    result = subprocess.run([out],capture_output=True,timeout=10,text=True)
                    if result.returncode!=int(expected is None) or result.stdout.splitlines()!=(expected or []):
                        raise ValueError((name,target,result.returncode,result.stdout,expected))
        print(len(cases),"cases built for both x64 targets, executed on",host)
    finally:
        shutil.rmtree(work)

if __name__=="__main__":
    main()
