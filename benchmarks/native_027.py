"""Cold-process benchmark for native executables. Compilation is never timed."""
import argparse
import csv
import os
from pathlib import Path
import platform
import shutil
import statistics
import subprocess
import sys
import time
import uuid

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("nexa", type=Path)
parser.add_argument("--require-all", action="store_true")
parser.add_argument("--standalone", action="store_true", help="use the single-file Core compiler")
parser.add_argument("--output-dir", type=Path, help="keep results separate from prior measurements")
parser.add_argument("--baseline-nexac", type=Path, help="compare a previous standalone compiler on the same host")
parser.add_argument("--baseline", type=Path, help="also compile the same workload with a previous Nexa CLI")
parser.add_argument("--memory", action="store_true", help="also sample peak resident memory separately")
options = parser.parse_args()
if options.baseline and options.baseline_nexac:
    parser.error("choose only one baseline compiler")
root = options.output_dir or Path("target/native-028" if options.memory else "target/native-027")
root.mkdir(exist_ok=True, parents=True)
work = (root / uuid.uuid4().hex).resolve()
work.mkdir()
sources = {
    "nx": """fn main(){
    let i=0;let x=7;
    while(i<10000000){
        x=x*3+1;
        if(x>=1000003){x=x-1000003;}
        if(x>=1000003){x=x-1000003;}
        i=i+1;
    }
    print(x);
}""",
    "rs": """fn main(){
    let mut x=7i64;
    for _ in 0..10_000_000 {
        x=x*3+1;
        if x>=1000003{x-=1000003;}
        if x>=1000003{x-=1000003;}
    }
    println!("{x}");
}""",
    "cpp": r"""#include <cstdio>
int main(){
    long long x=7;
    for(int i=0;i<10000000;++i){
        x=x*3+1;
        if(x>=1000003)x-=1000003;
        if(x>=1000003)x-=1000003;
    }
    std::printf("%lld\n",x);
}""",
    "go": """package main
import "fmt"
func main(){
    var x int64=7
    for i:=0;i<10000000;i++ {
        x=x*3+1
        if x>=1000003 {x-=1000003}
        if x>=1000003 {x-=1000003}
    }
    fmt.Println(x)
}""",
}
for extension, source in sources.items():
    (work / ("work." + extension)).write_text(source, encoding="utf8")
suffix = ".exe" if os.name == "nt" else ""
commands = {}
versions = []
def compile_one(name, args):
    subprocess.run(args, cwd=work, check=True, timeout=180)
    commands[name] = work / (name + suffix)

if options.standalone:
    compile_one("Nexa", [options.nexa.resolve(), "work.nx", "-o", "Nexa"+suffix])
else:
    compile_one("Nexa", [options.nexa.resolve(), "build", "work.nx", "--direct", "--output", "Nexa"+suffix])
if options.baseline_nexac:
    compile_one("Baseline", [options.baseline_nexac.resolve(), "work.nx", "-o", "Baseline"+suffix])
if options.baseline:
    compile_one("Baseline", [options.baseline.resolve(), "build", "work.nx", "--direct", "--output", "Baseline"+suffix])
    versions.append("Baseline: " + subprocess.check_output([options.baseline.resolve(),"doctor"],text=True).splitlines()[0])
compile_one("Rust", ["rustc", "-O", "work.rs", "-o", "Rust"+suffix])
if os.name == "nt":
    compile_one("Cpp", ["cl", "/nologo", "/O2", "/MT", "work.cpp", "/Fe:Cpp.exe"])
    versions.append(subprocess.run(["cl"], capture_output=True, text=True).stderr.splitlines()[0])
else:
    compile_one("Cpp", ["c++", "-O3", "work.cpp", "-o", "Cpp"])
    versions.append(subprocess.check_output(["c++","--version"],text=True).splitlines()[0])
versions.append(subprocess.check_output(["rustc","-V"],text=True).strip())
if shutil.which("go"):
    compile_one("Go", ["go","build","-o","Go"+suffix,"work.go"])
    versions.append(subprocess.check_output(["go","version"],text=True).strip())
elif options.require_all:
    sys.exit("Go toolchain required")
else:
    versions.append("Go unavailable")
# Closed form of x[n+1] = 3*x[n]+1 modulo the odd modulus.
expected = str((15 * pow(3,10_000_000,1_000_003)-1) * 500002 % 1_000_003)
times = {name: [] for name in commands}
with (root/"samples.csv").open("w",newline="") as file:
    writer = csv.writer(file)
    writer.writerow(["sample","engine","ms","result"])
    for n in range(13):
        names=list(commands)
        shift=n%len(names)
        for name in names[shift:]+names[:shift]:
            start=time.perf_counter_ns()
            result=subprocess.check_output([commands[name]],text=True,timeout=30).strip()
            ms=(time.perf_counter_ns()-start)/1e6
            if result!=expected:
                raise ValueError((name,expected,result))
            if n>=2:
                times[name].append(ms)
                writer.writerow([n-1,name,ms,result])
report=["# Native process benchmark", "",
    f"{platform.system()} {platform.machine()}, 10 million integer updates, result {expected}.",
    "Eleven fresh processes per entry after two discarded warmups, rotated order. Includes startup and output. Build time excluded.",
    ("Nexa uses standalone nexac" if options.standalone else "Nexa uses --direct") +
    " with checked arithmetic. Nexa 0.32 can compose 1024 iterations of this specific recurrence into one modular update. This workload measures specialized code generation. Rust uses -O. C++ uses /O2 on Windows or -O3 on Linux. Go uses its standard release settings.",
    "", "| Engine | Median ms | Min ms | Max ms |","|---|---:|---:|---:|"]
for name, samples in times.items():
    report.append(f"| {name.replace('Cpp','C++')} | {statistics.median(samples):.3f} | {min(samples):.3f} | {max(samples):.3f} |")
report.append("")
report.extend("- "+v for v in versions)
if options.memory:
    from peak import measure
    report.extend(measure(root, commands, expected))
summary="\n".join(report)+"\n"
print(summary)
(root/"report.md").write_text(summary,encoding="utf8")
if os.environ.get("GITHUB_STEP_SUMMARY"):
    with open(os.environ["GITHUB_STEP_SUMMARY"],"a",encoding="utf8") as page:
        page.write(summary)
