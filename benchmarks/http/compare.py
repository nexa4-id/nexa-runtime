"""Aggregate several verified seeds. Optionally compare a previous Nexa executable."""
import argparse
import statistics
from pathlib import Path

from report import checked, ENGINES, ROUTES


def load(paths):
    collection = {}
    signature = None
    for path in paths:
        meta, samples = checked(path)
        key = meta["seed"]
        if key in collection:
            raise ValueError("seed reuse")
        ident = (meta["os"], meta["cpu"], meta["binaries"], meta["rounds"], meta["warmups"], meta["node"], meta["python"])
        if signature is not None and signature != ident:
            raise ValueError("build or host changed within group")
        signature = ident
        collection[key] = (meta, samples)
    return collection


def compare(group, baseline):
    if len(group) < 3:
        raise ValueError("need three distinct seeds")
    if baseline:
        if group.keys()!=baseline.keys():
            raise ValueError("different seeds")
        for seed,(meta,rows) in group.items():
            old,other = baseline[seed]
            if any(meta[k]!=old[k] for k in ("cpu","os","rounds","python","node","warmups")) or meta["binaries"]["Rust"]!=old["binaries"]["Rust"]:
                raise ValueError("different reference environments")
            for k,row in rows.items():
                if any(row[f]!=other[k][f] for f in ("input_sha256","expected_sha256","order")):
                    raise ValueError("unpaired comparison")

    def med(data, route, clients, engine):
        return statistics.median(statistics.median(int(row["latency_ns"]) for k,row in rows.items()
            if k[0]==route and k[1]==clients and k[3]==engine) for _,rows in data.values())/1e6

    print("Median of per-seed median latencies in milliseconds. Lower is better.\n")
    print("| Workload | Clients | Nexa | Rust | Node | Python |"+(" Earlier Nexa | Change |" if baseline else ""))
    print("|---|---:|---:|---:|---:|---:|"+("---:|---:|" if baseline else ""))
    for route in ROUTES:
        for clients in (1,4):
            timings=[med(group,route,clients,name) for name in ENGINES]
            cells=" | ".join(f"{v:.3f}" for v in timings)
            if baseline:
                prev=med(baseline,route,clients,"Nexa")
                cells+=f" | {prev:.3f} | {(timings[0]/prev-1)*100:+.1f}%"
            print(f"| {route} | {clients} | {cells} |")
    print("\nMedian peak server memory in KiB across seeds\n")
    for name in ENGINES:
        peaks=[meta["server_peak_kib"][name] for meta,_ in group.values()]
        print(f"- {name}  {statistics.median(peaks) if all(peaks) else 'unavailable'}")


if __name__=="__main__":
    cli=argparse.ArgumentParser(description=__doc__)
    cli.add_argument("paths",nargs="+",type=Path)
    cli.add_argument("--baseline",nargs="+",type=Path)
    args=cli.parse_args()
    compare(load(args.paths),load(args.baseline or []))
