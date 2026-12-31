"""Cold process times including startup, parsing and output. Run from repository root."""
import csv
import os
import platform
import pathlib
import shutil
import statistics
import subprocess
import sys
import time
import uuid
import atexit

only_go = "--only-go" in sys.argv
calls = "--calls" in sys.argv
root = pathlib.Path("target/engine-calls" if calls else "target/engines")
root.mkdir(exist_ok=True, parents=True)
suffix = ".exe" if sys.platform == "win32" else ""
sources = {
    "nx": "fn main(){let i=0;let x=7;while(i<1000000){x=x*3+1;if(x>=1000003){x=x-1000003;}if(x>=1000003){x=x-1000003;}i=i+1;}print(x);}",
    "py": "x=7\ni=0\nwhile i<1000000:\n x=x*3+1\n if x>=1000003:x-=1000003\n if x>=1000003:x-=1000003\n i+=1\nprint(x)",
    "js": "let x=7,i=0;while(i<1000000){x=x*3+1;if(x>=1000003)x-=1000003;if(x>=1000003)x-=1000003;i++}console.log(x)",
    "rs": 'fn main(){let mut x=7i64;let mut i=0;while i<1000000{x=x*3+1;if x>=1000003{x-=1000003;}if x>=1000003{x-=1000003;}i+=1;}println!("{x}");}',
    "go": 'package main\nimport "fmt"\nfunc main(){var x int64=7; i:=0;for i<1000000{x=x*3+1;if x>=1000003{x-=1000003};if x>=1000003{x-=1000003};i++};fmt.Println(x)}'
}
iterations = 100_000 if calls else 1_000_000
if calls:
    # Keep the same recurrence while exercising an arithmetic helper inside a call.
    sources = {
        "nx": """fn scale(a,b){return a*b;}
fn step(x,y){return scale(x,3)+y;}
fn main(){let i=0;let x=7;while(i<100000){x=step(x,1);if(x>=1000003){x=x-1000003;}if(x>=1000003){x=x-1000003;}i=i+1;}print(x);}""",
        "py": """def scale(a,b):return a*b
def step(x,y):return scale(x,3)+y
x=7
i=0
while i<100000:
 x=step(x,1)
 if x>=1000003:x-=1000003
 if x>=1000003:x-=1000003
 i+=1
print(x)""",
        "js": """function scale(a,b){return a*b}
function step(x,y){return scale(x,3)+y}
let x=7,i=0;while(i<100000){x=step(x,1);if(x>=1000003)x-=1000003;if(x>=1000003)x-=1000003;i++}console.log(x)""",
        "rs": """fn scale(a:i64,b:i64)->i64{a*b}
fn step(x:i64,y:i64)->i64{scale(x,3)+y}
fn main(){let mut x=7i64;let mut i=0;while i<100000{x=step(x,1);if x>=1000003{x-=1000003;}if x>=1000003{x-=1000003;}i+=1;}println!("{x}");}""",
        "go": """package main
import "fmt"
func scale(a,b int64)int64{return a*b}
func step(x,y int64)int64{return scale(x,3)+y}
func main(){var x int64=7; i:=0;for i<100000{x=step(x,1);if x>=1000003{x-=1000003};if x>=1000003{x-=1000003};i++};fmt.Println(x)}"""
    }
paths = {}
for ext, text in sources.items():
    paths[ext] = root / ("work." + ext)
    paths[ext].write_text(text, encoding="utf8")
nexa = pathlib.Path(os.environ.get("NEXA_BENCH_BIN", "target/release/nexa" + suffix)).resolve()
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
for _ in range(iterations):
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
            marker = f"functions={iterations} " if calls else "completed=1 "
            if p.stdout.strip()!=str(x) or (name=="jit" and marker not in p.stderr):
                raise RuntimeError((name,p.stdout,p.stderr))
            if n>=2:
                times[name].append(elapsed)
                writer.writerow([n-1,name,elapsed,x])
def version(*cmd):
    return subprocess.check_output(cmd, text=True, timeout=20).splitlines()[0]

labels = {"run":"Nexa VM", "jit":"Nexa JIT", "aot":"Nexa native", "python":"Python",
          "node":"JavaScript / Node.js", "go":"Go", "rust":"Rust"}
report = ["## Nexa process benchmark", "",
          f"{platform.system()} {platform.machine()} · {iterations:,} integer iterations ({'nested calls' if calls else 'loop'}) · checked result {x}",
          "", "Median of nine fresh processes after two discarded runs. Includes startup and output. "
          "Compilation of standalone executables is excluded. Nexa VM and JIT parse source each run.",
          "", "| Runtime | Median ms | Min ms | Max ms |", "|---|---:|---:|---:|"]
for name, rows in times.items():
    report.append(f"| {labels[name]} | {statistics.median(rows):.3f} | {min(rows):.3f} | {max(rows):.3f} |")
report.extend(["", f"Python {platform.python_version()}"])
for name, cmd in [("node", ["node","--version"]), ("rust", ["rustc","-V"]), ("go", ["go","version"])]:
    if name in times:
        report.append(f"- {name}: {version(*cmd)}")
    elif not only_go:
        report.append(f"- {name}: unavailable")
mode = " --calls" if calls else ""
report.append(f"\nRun with `python benchmarks/engines.py{mode} --require-all` on the same machine for complete comparisons.")
text = "\n".join(report) + "\n"
print(text)
(root / ("go-only.md" if only_go else "report.md")).write_text(text, encoding="utf8")
if os.environ.get("GITHUB_STEP_SUMMARY"):
    with open(os.environ["GITHUB_STEP_SUMMARY"], "a", encoding="utf8") as summary:
        summary.write(text)
