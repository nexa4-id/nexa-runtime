"""Windows peak memory of the queued_results example compiled in two checkouts."""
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

baseline, candidate = sys.argv[1:]
values = {"baseline": [], "candidate": []}
output = Path("target/queued-results.csv")
output.parent.mkdir(exist_ok=True)
with output.open("w", newline="") as stream:
    writer = csv.writer(stream)
    writer.writerow(["round", "build", "peak_working_set_bytes", "peak_commit_bytes"])
    for i in range(8):
        for name, path in list(zip(values, (baseline, candidate)))[::1 if i % 2 == 0 else -1]:
            with subprocess.Popen([path], stdout=subprocess.PIPE, text=True) as proc:
                stdout, _ = proc.communicate(timeout=60)
                if proc.returncode or stdout.strip() != "1249975000":
                    raise ValueError((proc.returncode, stdout))
                counters = Counters()
                counters.cb = c.sizeof(counters)
                if not memory(int(proc._handle), c.byref(counters), counters.cb):
                    raise c.WinError(c.get_last_error())
            if i:
                writer.writerow([i, name, counters.PeakWorkingSetSize, counters.PeakPagefileUsage])
                values[name].append(counters.PeakWorkingSetSize)
for name, rows in values.items():
    print(name, statistics.median(rows) / 2**20, "MiB")
