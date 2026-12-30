import http.client
import json
from pathlib import Path
import sqlite3
import subprocess
import sys
import time

def check(binary):
    processes=[]
    try:
        nodes=[]
        for _ in range(2):
            proc=subprocess.Popen([binary,"serve","examples/service.nx","--workers","1","--instances","2","--port","0"],stderr=subprocess.PIPE,text=True)
            processes.append(proc)
            line=proc.stderr.readline()
            if not line.startswith("POST http://"):
                raise RuntimeError(line)
            nodes.append(line.split()[1].removesuffix("/run"))
        db=Path("target")/f"cluster-{time.time_ns()}.db"
        db.parent.mkdir(exist_ok=True)
        payload='{"a":1,"b":2}\n{"a":4,"b":5}\n{}\n{"a":6,"b":7}\n{"a":10,"b":20}\n'
        p=subprocess.run([sys.executable,"tools/cluster.py","--db",db,*nodes],input=payload,capture_output=True,text=True,timeout=30)
        if p.returncode!=1 or p.stderr:
            raise RuntimeError((p.returncode,p.stderr))
        conn=sqlite3.connect(db)
        try:
            rows=conn.execute("SELECT node,output,error FROM jobs ORDER BY id").fetchall()
        finally:
            conn.close()
        if [row[0] for row in rows]!=[0,1,0,1,0] or [json.loads(row[1]) for row in rows]!=[["3"],["9"],None,["13"],["30"]] or "422" not in rows[2][2]:
            raise RuntimeError(rows)
        for node in nodes:
            c=http.client.HTTPConnection(node.split("//")[1],timeout=5)
            c.request("GET","/")
            if b"JSON input" not in c.getresponse().read():
                raise RuntimeError("missing playground")
            c.request("GET","/health")
            if json.load(c.getresponse())!={"instances":2,"available":2}:
                raise RuntimeError("VM pool did not recover")
            c.close()
        print("Two nodes passed ordered dispatch, SQLite storage and error recovery")
    finally:
        for proc in processes:
            proc.terminate()
            proc.wait(timeout=5)

if __name__=="__main__":
    check(sys.argv[1])
