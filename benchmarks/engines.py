"""Cold process times including startup, parsing and output. Run from repository root."""
import csv
import pathlib
import shutil
import statistics
import subprocess
import sys
import time
import uuid
import atexit

only_go = "--only-go" in sys.argv
root = pathlib.Path("target/engines")
root.mkdir(exist_ok=True, parents=True)
suffix = ".exe" if sys.platform == "win32" else ""
sources = {
    "nx": "fn main(){let i=0;let x=7;while(i<1000000){x=x*3+1;if(x>=1000003){x=x-1000003;}if(x>=1000003){x=x-1000003;}i=i+1;}print(x);}",
    "py": "x=7\ni=0\nwhile i<1000000:\n x=x*3+1\n if x>=1000003:x-=1000003\n if x>=1000003:x-=1000003\n i+=1\nprint(x)",
    "js": "let x=7,i=0;while(i<1000000){x=x*3+1;if(x>=1000003)x-=1000003;if(x>=1000003)x-=1000003;i++}console.log(x)",
    "rs": 'fn main(){let mut x=7i64;let mut i=0;while i<1000000{x=x*3+1;if x>=1000003{x-=1000003;}if x>=1000003{x-=1000003;}i+=1;}println!("{x}");}',
    "go": 'package main\nimport "fmt"\nfunc main(){var x int64=7; i:=0;for i<1000000{x=x*3+1;if x>=1000003{x-=1000003};if x>=1000003{x-=1000003};i++};fmt.Println(x)}'
}
paths = {}
for ext, text in sources.items():
    paths[ext] = root / ("work." + ext)
    paths[ext].write_text(text, encoding="utf8")
nexa = pathlib.Path("target/release/nexa" + suffix)
commands = {mode: [nexa, mode, paths["nx"], "--workers","1"] for mode in ["run","jit"]}
commands["jit"].append("--stats")
if not only_go:
    native = root / ("native-" + uuid.uuid4().hex + suffix)
    subprocess.run([nexa,"build",paths["nx"],"--native","--output",native], check=True)
    atexit.register(native.unlink, missing_ok=True)
    commands["aot"] = [native]
commands["python"] = [sys.executable, paths["py"]]
commands["node"] = ["node", paths["js"]]
for name, build in [("rust", ["rustc","-O",paths["rs"],"-o"]),("go",["go","build","-o"])]:
    if only_go and name!="go":
        continue
    if not shutil.which(build[0]):
        print("Unavailable",name)
        if only_go or "--require-all" in sys.argv:
            raise SystemExit(1)
        continue
    binary = root / (name + suffix)
    subprocess.run(build + [binary] + ([paths["go"]] if name=="go" else []),check=True)
    commands[name] = [binary]
if only_go:
    commands={"go": commands["go"]}
x = 7
for _ in range(1000000):
    x = (x*3+1)%1000003
times = {key: [] for key in commands}
with (root/("go-only.csv" if only_go else "samples.csv")).open("w",newline="") as stream:
    writer=csv.writer(stream)
    writer.writerow(["sample","runtime","ms","result"])
    for n in range(11):
        order=list(commands)
        k=n%len(order)
        for name in order[k:]+order[:k]:
            start=time.perf_counter_ns()
            p=subprocess.run(commands[name],check=True,capture_output=True,text=True,timeout=60)
            elapsed=(time.perf_counter_ns()-start)/1e6
            if p.stdout.strip()!=str(x) or (name=="jit" and "completed=1 " not in p.stderr):
                raise RuntimeError((name,p.stdout,p.stderr))
            if n>=2:
                times[name].append(elapsed)
                writer.writerow([n-1,name,elapsed,x])
for name,rows in times.items():
    print(name,round(statistics.median(rows),4),"ms")
