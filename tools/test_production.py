"""Integration checks for a local registry and application gateway."""
import hashlib
import json
import os
from pathlib import Path
import secrets
import socket
import sqlite3
import subprocess
import sys
import time
import urllib.error
import urllib.request
from contextlib import contextmanager

root = Path(__file__).resolve().parents[1]
binary = Path(sys.argv[1]).resolve()
folder = root / "target" / ("checks-" + secrets.token_hex(8))
folder.mkdir(parents=True)
client = urllib.request.build_opener(urllib.request.ProxyHandler({}))

@contextmanager
def server(args, readiness, extra=None):
    with socket.socket() as s:
        s.bind(("127.0.0.1", 0))
        port = s.getsockname()[1]
    env = os.environ.copy()
    for name in ("NEXA_TOKEN","NEXA_PUBLISHERS"):
        env.pop(name,None)
    env.update(extra or {})
    proc = subprocess.Popen([binary,*args,str(port)],env=env,cwd=root)
    base = f"http://127.0.0.1:{port}"
    try:
        for _ in range(100):
            if proc.poll() is not None:
                raise RuntimeError("server stopped")
            try:
                with client.open(base+readiness,timeout=1):
                    break
            except urllib.error.URLError:
                time.sleep(.1)
        else:
            raise RuntimeError("server did not start")
        yield base,port
    finally:
        proc.terminate()
        proc.wait(timeout=10)

def publish(base,release,token):
    req=urllib.request.Request(base+"/v1/packages",json.dumps(release).encode(),
        {"Content-Type":"application/json","Authorization":"Bearer "+token})
    try:
        with client.open(req,timeout=5) as resp:
            return resp.status
    except urllib.error.HTTPError as error:
        return error.code

package=json.loads((root/"catalog/dist/index.json").read_text(encoding="utf8"))[0]
secret=secrets.token_hex(32)
keys=folder/"publishers.json"
keys.write_text(json.dumps({package["name"]:hashlib.sha256(secret.encode()).hexdigest()}))
with server(["registry",folder/"catalog"],"/index.json",{"NEXA_PUBLISHERS":str(keys)}) as (base,_):
    assert publish(base,package,secrets.token_hex(32))==401
    assert publish(base,dict(package,name="unowned"),secret)==401
    assert publish(base,package,secret)==201
    assert publish(base,package,secret)==409
with server(["registry",folder/"catalog"],"/index.json") as (base,_):
    assert publish(base,package,secret)==403
    with client.open(base+"/index.json",timeout=5) as response:
        assert json.load(response)==[package]
print("Publisher scopes, immutable releases, persistence and read-only mode passed")
db=folder/"metrics.sqlite"
with server(["serve","examples/service.nx","--workers","2","--port"],"/health") as (_,port):
    subprocess.run(["node",root/"tools/gateway/test.cjs",str(port),db],check=True,timeout=45)
with sqlite3.connect(db) as conn:
    assert conn.execute("SELECT count(*) FROM runs").fetchone()==(2,)
print("Metrics persisted after shutdown")

with server(["serve","examples/dispatch.nx","--workers","2","--port"],"/health") as (_,port):
    from test_socket import test_socket
    test_socket(port)
    subprocess.run(["node",root/"tools/gateway/routes.cjs",str(port)],check=True,timeout=30)
    plan=subprocess.check_output([sys.executable,root/"examples/restock.py",str(port)],
        input=(root/"examples/stock.csv").read_bytes(),timeout=20)
    assert json.loads(plan)==[{"sku":"A","quantity":6},{"sku":"C","quantity":4}]
