"""Dispatch a JSONL batch to Nexa HTTP workers. Each worker owns one connection."""
import argparse
from concurrent.futures import ThreadPoolExecutor
import http.client
import json
from pathlib import Path
import sqlite3
import sys
from urllib.parse import urlsplit

def connection(url):
    dest=urlsplit(url)
    if dest.username or dest.password or dest.path not in ("","/") or dest.query or dest.fragment or not dest.hostname:
        raise ValueError("use a bare service origin")
    if dest.scheme=="https":
        return http.client.HTTPSConnection(dest.hostname,dest.port,timeout=15)
    if dest.scheme=="http" and dest.hostname in ("127.0.0.1","localhost","::1"):
        return http.client.HTTPConnection(dest.hostname,dest.port,timeout=15)
    raise ValueError("remote services require HTTPS")

def run(nodes,stream,database):
    if not 1<=len(nodes)<=32:
        raise ValueError("expected 1 to 32 service origins")
    clients=[connection(url) for url in nodes]
    def send(job):
        i,line=job
        index=i%len(nodes)
        client=clients[index]
        try:
            body=line.encode()
            if len(body)>65536:
                raise ValueError("input too large")
            json.loads(line)
            client.request("POST","/run",body,{"Content-Type":"application/json"})
            reply=client.getresponse()
            raw=reply.read(1048577)
            if reply.status!=200 or len(raw)>1048576:
                raise ValueError(f"worker HTTP {reply.status}, response bytes {len(raw)}")
            lines=json.loads(raw)
            if not isinstance(lines,list) or not all(isinstance(x,str) for x in lines):
                raise ValueError("invalid worker output")
            return (i,index,lines,None)
        except (http.client.HTTPException,OSError,ValueError) as exc:
            client.close()
            return (i,index,None,str(exc))

    # Exclusive creation prevents overwriting results from a previous run.
    path=Path(database)
    path.touch(exist_ok=False)
    db=sqlite3.connect(path)
    try:
        db.execute("CREATE TABLE jobs(id INTEGER PRIMARY KEY, node INTEGER, output TEXT, error TEXT)")
        jobs=enumerate(stream)
        failed=False
        with ThreadPoolExecutor(max_workers=len(nodes)) as pool:
            while True:
                batch=[]
                for _ in nodes:
                    item=next(jobs,None)
                    if item is not None:
                        batch.append(item)
                if not batch:
                    break
                results=list(pool.map(send,batch))
                with db:
                    for i,node,lines,error in results:
                        db.execute("INSERT INTO jobs VALUES(?,?,?,?)",(i,node,json.dumps(lines),error))
                        failed |= error is not None
                for i,node,lines,error in results:
                    print(json.dumps(dict(id=i,node=node,output=lines,error=error)))
        return int(failed)
    finally:
        db.close()
        for client in clients:
            client.close()

if __name__=="__main__":
    parser=argparse.ArgumentParser()
    parser.add_argument("--db",required=True)
    parser.add_argument("nodes",nargs="+")
    args=parser.parse_args()
    sys.exit(run(args.nodes,sys.stdin,args.db))
