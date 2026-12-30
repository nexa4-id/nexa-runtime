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

def enqueue(nodes,stream,database):
    """Create a queue in one transaction, before starting any network I/O."""
    for node in nodes:
        connection(node).close()
    Path(database).touch(exist_ok=False)
    db=sqlite3.connect(database)
    try:
        with db:
            db.execute("BEGIN IMMEDIATE")
            db.execute("CREATE TABLE origins(id INTEGER PRIMARY KEY, url TEXT NOT NULL)")
            db.executemany("INSERT INTO origins VALUES(?,?)",enumerate(nodes))
            db.execute("""CREATE TABLE jobs(
                id INTEGER PRIMARY KEY, node INTEGER NOT NULL, input TEXT,
                state TEXT NOT NULL, output TEXT, error TEXT)""")
            db.execute("CREATE INDEX by_state ON jobs(state,id)")
            for i,line in enumerate(stream):
                if len(line.encode())>65536:
                    raise ValueError(f"input too large at row {i}")
                json.loads(line)
                db.execute("INSERT INTO jobs(id,node,input,state) VALUES(?,?,?,'pending')",
                           (i,i%len(nodes),line))
    finally:
        db.close()

def claim(db,size):
    # A crash after a claim leaves an uncertain job. Never silently replay it.
    with db:
        db.execute("BEGIN IMMEDIATE")
        if db.execute("SELECT 1 FROM jobs WHERE state='running' LIMIT 1").fetchone():
            raise RuntimeError("running jobs require review before resume")
        batch=db.execute("SELECT id,input,node FROM jobs WHERE state='pending' ORDER BY id LIMIT ?",(size,)).fetchall()
        if any(node!=i%size for i,_,node in batch):
            raise ValueError("invalid node mapping")
        # Each batch uses a connection at most once, even after manual review.
        unique={}
        for i,line,node in batch:
            if node in unique:
                break
            unique[node]=(i,line)
        db.executemany("UPDATE jobs SET state='running' WHERE id=?",[(i,) for i,_ in unique.values()])
    return list(unique.values())

def run(nodes,stream,database,*,resume=False,enqueue_only=False):
    if not 1<=len(nodes)<=32:
        raise ValueError("expected 1 to 32 service origins")
    if enqueue_only:
        return enqueue(nodes,stream,database)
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
    if not resume:
        path.touch(exist_ok=False)
    elif not path.is_file():
        raise ValueError("queue does not exist")
    db=sqlite3.connect(path)
    try:
        if resume:
            saved=[row[0] for row in db.execute("SELECT url FROM origins ORDER BY id")]
            if saved!=nodes:
                raise ValueError("resume requires original service origins in the same order")
        else:
            db.execute("CREATE TABLE jobs(id INTEGER PRIMARY KEY, node INTEGER, output TEXT, error TEXT)")
        jobs=enumerate(stream)
        failed=bool(resume and db.execute("SELECT 1 FROM jobs WHERE state='failed' LIMIT 1").fetchone())
        with ThreadPoolExecutor(max_workers=len(nodes)) as pool:
            while True:
                if resume:
                    batch=claim(db,len(nodes))
                else:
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
                        if resume:
                            db.execute("UPDATE jobs SET state=?,input=NULL,output=?,error=? WHERE id=?",
                                       ("failed" if error else "done",json.dumps(lines),error,i))
                        else:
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
    mode=parser.add_mutually_exclusive_group()
    mode.add_argument("--enqueue-only",action="store_true",help="store JSON inputs for durable processing")
    mode.add_argument("--resume",action="store_true",help="dispatch pending jobs from an existing queue")
    args=parser.parse_args()
    try:
        sys.exit(run(args.nodes,sys.stdin,args.db,resume=args.resume,enqueue_only=args.enqueue_only))
    except (ValueError,RuntimeError,OSError,sqlite3.Error) as exc:
        sys.exit(str(exc))
