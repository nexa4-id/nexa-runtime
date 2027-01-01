"""Exercise mixed-value programs through the isolated Core compiler."""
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
    ("direct-dynamic", None, ["900","900","850","4097","9","🌍 東京","Néxa 🌍 東京","true"]),
    ("gc-churn",None,["42"]),
    ("recycled-table", """let root=map();
        let i=0;
        while(i<120){
            let m=map();
            if(len(m)!=0){return 1;}
            let j=0;
            while(j<20){m=std.map.link(m,str(j),j);j=j+1;}
            m=std.map.link(m,"self",m);
            root=std.map.link(root,"m",m);
            let count=std.gc.collect();
            i=i+1;
        }
        print(get(get(get(root,"m"),"self"),"17"));""",["17"]),
    ("objects",None,["50","42","84"]),
    ("unicode",'let t="π𐍈";print(len(t));print(len(std.text.utf8(t)));print(std.text.slice(t,1,2));',["2","6","𐍈"]),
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
    ("capacity", 'let a=[];let i=0;while(i<512){a=append(a,i);i=i+1;}print(len(a));print(get(a,511));', ["512","511"]),
    ("live-heap", 'let a=map();let i=0;while(i<3000){a=put(map(),"prev",a);i=i+1;}let n=std.gc.collect();print(len(a));', ["1"])
]

def main():
    work = build.OUT / uuid.uuid4().hex
    work.mkdir()
    try:
        tool = work / ("nexac" + build.EXT)
        shutil.copy2(build.OUT / tool.name,tool)
        cpu={"amd64":"x64","x86_64":"x64","aarch64":"arm64","arm64":"arm64"}[platform.machine().lower()]
        host={"win32":"windows","linux":"linux","darwin":"macos"}[sys.platform]+"-"+cpu
        for invalid in ["interface A { fn price() -> int; } class B implements A {} fn main(){}",
                        "interface A { fn price() -> int; } class B implements A { fn price() -> float { return 1.0; } } fn main(){}"]:
            bad=work/"invalid.nx"
            bad.write_text(invalid,encoding="utf8")
            out=work/"invalid"
            if not subprocess.run([tool,bad,"-o",out],capture_output=True,timeout=30).returncode or out.exists():
                raise ValueError("Invalid interface accepted")
        record = work/"record.nx"
        record.write_text('struct Point { x: int, y: int } fn main(){let p=Point(12,30);print(p.x+p.y);}',encoding="utf8")
        binary = work/("record"+build.EXT)
        subprocess.run([tool,record,"-o",binary],check=True,timeout=30)
        if subprocess.check_output([binary],timeout=10).splitlines()!=[b"42"]:
            raise ValueError("struct field lowering failed")
        for name, body, expected in cases:
            src = work / (name + ".nx")
            if body is None:
                shutil.copyfile(build.ROOT / "examples" / src.name,src)
            else:
                src.write_text("fn main(){" + body + "}",encoding="utf8")
            for target in ("windows-x64","linux-x64","linux-arm64","macos-arm64"):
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
                    result = subprocess.run([out],capture_output=True,timeout=30,encoding="utf8")
                    if result.returncode!=int(expected is None) or result.stdout.splitlines()!=(expected or []):
                        raise ValueError((name,target,result.returncode,result.stdout,expected))
        print(len(cases),"cases built for four targets, executed on",host)
    finally:
        shutil.rmtree(work)

if __name__=="__main__":
    main()
