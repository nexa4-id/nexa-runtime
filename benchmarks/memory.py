"""Windows high-water marks for identical, checked CLI workloads."""
import ctypes as c
from ctypes import wintypes as w
import json, subprocess, statistics, sys, time
from pathlib import Path

class Counters(c.Structure):
    _fields_ = [('cb',w.DWORD),('PageFaultCount',w.DWORD)]+[(k,c.c_size_t) for k in
        'PeakWorkingSetSize WorkingSetSize PeakPaged Paged PeakNonPaged NonPaged PagefileUsage PeakPagefileUsage'.split()]

memory = c.WinDLL('psapi',use_last_error=True).GetProcessMemoryInfo
memory.argtypes=[w.HANDLE,c.POINTER(Counters),w.DWORD]
memory.restype=w.BOOL
folder=Path('target/benchmark')
folder.mkdir(exist_ok=True,parents=True)
versions={'0.8':sys.argv[1],'0.9':sys.argv[2]}
def measure(file, expected, exe):
    log = folder/'task-output.txt'
    with log.open('wb') as out:
        start=time.perf_counter()
        with subprocess.Popen([exe,'run',str(file),'--workers','4'],stdout=out) as p:
            try:
                assert p.wait(timeout=45)==0
                elapsed=1000*(time.perf_counter()-start)
                m=Counters()
                m.cb=c.sizeof(m)
                if not memory(int(p._handle),c.byref(m),m.cb): raise c.WinError(c.get_last_error())
            finally:
                if p.poll() is None: p.kill()
    assert log.read_text().strip()==str(expected)
    return {'ms':elapsed,'peak_working_set_MiB':m.PeakWorkingSetSize/1048576,'peak_commit_MiB':m.PeakPagefileUsage/1048576}
raw={}
for count,width in [(1000,1),(50000,1),(32768,32)]:
    key=f'{count} tasks, batch {width}'
    lines=['fn main(){let i=0;let sum=0;while(i<'+str(count//width)+'){']
    lines.extend('let t'+str(j)+'=worker.submit { 1 };' for j in range(width))
    lines.extend('sum=sum+worker.wait(t'+str(j)+');' for j in range(width))
    lines.append('i=i+1;}print(sum);}')
    file=folder/f'tasks-{width}-{count}.nx'
    file.write_text('\n'.join(lines))
    runs={v:[] for v in versions}
    for i in range(6):
        for v in list(versions)[::1 if i%2==0 else -1]:
            result=measure(file,count,versions[v])
            if i: runs[v].append(result)
    raw[key]=runs
    for v,samples in runs.items():
        print(key,v,{k: round(statistics.median(x[k] for x in samples),3) for k in samples[0]},flush=True)
(folder/'memory.json').write_text(json.dumps(raw,indent=2))
