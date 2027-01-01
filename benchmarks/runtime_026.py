"""Windows x64 paired runtime measurements. Pass release builds of 0.25 and 0.26."""
import re
import ctypes as c
from ctypes import wintypes as w
import csv, subprocess, statistics, sys
from pathlib import Path

class Counters(c.Structure):
    _fields_ = [('cb',w.DWORD),('PageFaultCount',w.DWORD)]+[(k,c.c_size_t) for k in
        'PeakWorkingSetSize WorkingSetSize PeakPaged Paged PeakNonPaged NonPaged PagefileUsage PeakPagefileUsage'.split()]

memory = c.WinDLL('psapi',use_last_error=True).GetProcessMemoryInfo
memory.argtypes=[w.HANDLE,c.POINTER(Counters),w.DWORD]
memory.restype=w.BOOL


def measure(exe, case):
    if case == "loop":
        p = subprocess.run([exe,"jit","examples/repeated-loop.nx","--workers","1","--bench","--stats"],
                           capture_output=True, text=True, timeout=60, check=True)
        assert p.stdout.strip() == "67680000" and "bailouts=0" in p.stderr and "compiled=1 " in p.stderr, p
        return float(re.search(r"warm median ([\d.]+) ms", p.stderr)[1])
    with subprocess.Popen([exe,"run","examples/frame-gc.nx","--workers","1","--memory"],
                          stdout=subprocess.PIPE,stderr=subprocess.PIPE,text=True) as proc:
        stdout, stderr = proc.communicate(timeout=60)
        assert proc.returncode == 0 and stdout.strip() == "30" and "survivors=0" in stderr, stderr
        counters = Counters()
        counters.cb = c.sizeof(counters)
        if not memory(int(proc._handle),c.byref(counters),counters.cb):
            raise c.WinError(c.get_last_error())
        return counters.PeakWorkingSetSize / 2**20


baseline,candidate = sys.argv[1:]
out = Path("target/runtime-026.csv")
out.parent.mkdir(parents=True, exist_ok=True)
with out.open("w",newline="") as stream:
    writer = csv.writer(stream)
    writer.writerow(["case","round","build","value","unit"])
    for case,unit in [("loop","ms"),("gc","MiB")]:
        values = {"baseline":[],"candidate":[]}
        for i in range(10):
            for build,exe in list(zip(values,(baseline,candidate)))[::1 if i%2==0 else -1]:
                result = measure(exe,case)
                if i:
                    values[build].append(result)
                    writer.writerow([case,i,build,result,unit])
        for name,rows in values.items():
            print(case,name,statistics.median(rows),unit)
