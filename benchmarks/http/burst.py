"""Local correctness and burst test. Measure the server separately from the client."""
import argparse
import json
import os
import subprocess
import sys
import time
import urllib.request
from pathlib import Path
from run import HERE, service, peak


def resident(proc):
    if sys.platform.startswith("linux"):
        for line in Path(f"/proc/{proc.pid}/status").read_text().splitlines():
            if line.startswith("VmRSS:"):
                return int(line.split()[1])
    if os.name=="nt":
        import ctypes as c
        class Counters(c.Structure):
            _fields_=[("size",c.c_uint32),("faults",c.c_uint32),("peak",c.c_size_t),
                      ("rss",c.c_size_t),("rest",c.c_size_t*6)]
        info=Counters()
        info.size=c.sizeof(info)
        if not c.WinDLL("psapi").GetProcessMemoryInfo(c.c_void_p(int(proc._handle)),c.byref(info),info.size):
            raise c.WinError()
        return info.rss//1024
    return None


def main():
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument("binary",type=Path)
    parser.add_argument("--clients",type=int,default=2048)
    parser.add_argument("--rounds",type=int,default=3)
    parser.add_argument("--instances",type=int,default=4)
    parser.add_argument("--mode",choices=("echo","forecast"),default="echo")
    parser.add_argument("--baseline",action="store_true",help="accept 503s on an old binary")
    parser.add_argument("--out",type=Path,required=True)
    args=parser.parse_args()
    if not 1<=args.clients<=4096 or not 1<=args.rounds<=100:
        parser.error("expected 1..4096 clients and 1..100 rounds")
    args.out.mkdir(parents=True,exist_ok=False)
    command=[args.binary.resolve(),"serve",HERE/("forecast.nx" if args.mode=="forecast" else "service.nx"),"--workers","1","--instances",str(args.instances),"--port","0"]
    with service(command,args.out/"server.log") as (proc,port):
        start=resident(proc)
        def get(path):
            with urllib.request.build_opener(urllib.request.ProxyHandler({})).open(
                    f"http://127.0.0.1:{port}"+path,timeout=5) as response:
                return json.load(response)
        lines=subprocess.check_output(["node",HERE/"burst.cjs",str(port),str(args.clients),str(args.rounds),args.mode],
                                      timeout=60+args.rounds*25,text=True)
        batches=[json.loads(line) for line in lines.splitlines()]
        high=peak(proc)
        time.sleep(1)
        health=get("/health")
        stats=None if args.baseline else get("/health/load")
        report=dict(mode=args.mode,clients=args.clients,instances=args.instances,batches=batches,
                    server_start_kib=start,server_peak_kib=high,server_after_kib=resident(proc),
                    health=health,stats=stats)
        text=json.dumps(report,indent=2)
        (args.out/"result.json").write_text(text+"\n")
        print(text)
        if len(batches)!=args.rounds or health["available"]!=args.instances:
            raise ValueError("missing round or unrecovered VM")
        for b in batches:
            if b["ok"]+b["rejected"]!=args.clients or b["reused"]!=args.clients:
                raise ValueError("invalid connection count")
            if b["rejected"] and not args.baseline:
                raise ValueError("rejected requests")
        if stats and any(stats[k] for k in ("queued","active","reserved_bytes","rejected","expired")):
            raise ValueError("unexpected overload or leaked capacity")


if __name__=="__main__":
    main()
