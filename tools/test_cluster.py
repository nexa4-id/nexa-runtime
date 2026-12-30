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
        queue=db.with_suffix(".queue.db")
        def dispatch(mode,content="",origins=nodes):
            return subprocess.run([sys.executable,"tools/cluster.py",mode,"--db",queue,*origins],
                                  input=content,capture_output=True,text=True,timeout=30)
        staged=dispatch("--enqueue-only",payload)
        if staged.returncode or staged.stdout:
            raise RuntimeError(staged.stderr)
        if "original service origins" not in dispatch("--resume",origins=nodes[::-1]).stderr:
            raise RuntimeError("changed node list accepted")
        conn=sqlite3.connect(queue)
        try:
            with conn:
                conn.execute("UPDATE jobs SET state='running' WHERE id=0")
            if "require review" not in dispatch("--resume").stderr:
                raise RuntimeError("uncertain job replayed")
            with conn:
                conn.execute("UPDATE jobs SET state='done',input=NULL,output='[]' WHERE id=0")
            resumed=dispatch("--resume")
            if resumed.returncode!=1 or [json.loads(line)["id"] for line in resumed.stdout.splitlines()]!=[1,2,3,4]:
                raise RuntimeError((resumed.stdout,resumed.stderr))
            if dispatch("--resume").stdout:
                raise RuntimeError("completed jobs replayed")
            state=conn.execute("SELECT state,input FROM jobs ORDER BY id").fetchall()
            if state!=[(s,None) for s in ["done","done","failed","done","done"]]:
                raise RuntimeError(state)
        finally:
            conn.close()
        print("Durable queue passed staging, safe resume and no replay")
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
