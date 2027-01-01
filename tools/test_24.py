"""Exercise both Wasm compilers and the native HTTP client."""
import json
import os
from pathlib import Path
import subprocess
import sys
import threading
import uuid
from http.server import BaseHTTPRequestHandler, HTTPServer

binary=Path(sys.argv[1]).resolve()
work = Path("target") / ("alpha24-" + uuid.uuid4().hex)
work.mkdir(parents=True)
def cli(*args,success=True):
    p=subprocess.run([binary,*args],capture_output=True,text=True,timeout=30)
    if (p.returncode==0)!=success:
        raise RuntimeError((args,p.stdout,p.stderr))
    return p.stdout.strip()

for name, expected in {"objects": "50\n42\n84", "modules": "42",
                       "exceptions": "42\nzero divisor"}.items():
    source = Path("examples") / (name + ".nx")
    assert cli("run", source) == expected
    for flags in ([], ["--jit"]):
        app = work / (uuid.uuid4().hex + (".exe" if os.name == "nt" else ""))
        cli("build", source, "--output", app, *flags)
        assert subprocess.check_output([app], text=True, timeout=30).strip() == expected
print("Objects, modules and exceptions passed in VM, bundled and JIT modes")

def wasm(src,bootstrap=False):
    dst=work/(uuid.uuid4().hex+".wasm")
    if bootstrap:
        cli("bootstrap","compiler/bootstrap.nx",src,"--output",dst)
    else:
        cli("build",src,"--wasm","--output",dst)
    return subprocess.run(["node","tools/wasm.cjs",dst],text=True,capture_output=True,timeout=20)

for name in ["hot-loop","control-flow","bootstrap-input"]:
    src="examples/"+name+".nx"
    result=wasm(src)
    assert result.returncode==0 and result.stdout.strip()==cli("run",src),result
src=work/"input.nx"
for expression in ["7*6","1000-8*3","(300-500)/2","4+5*(7+3)","64+127","9000000/3"]:
    src.write_text("fn main(){ print("+expression+"); }")
    for bootstrap in (True,False):
        p=wasm(src,bootstrap)
        assert p.returncode==0 and p.stdout.strip()==cli("run",src),p
for statements in ["", "print(42);print(8-3-1);", "print(64);" * 28]:
    src.write_text("fn main(){" + statements + "}")
    p = wasm(src, True)
    assert p.returncode == 0 and p.stdout.strip() == cli("run", src), p
src.write_text("fn f(x){if(x<2){return 1;}return x*f(x-1);} fn main(){print(f(6));}")
assert wasm(src).stdout.strip()=="720"
for expression in ["9223372036854775807+x","(-9223372036854775807-1)-x","9223372036854775807*(x+1)","x/(x-1)"]:
    src.write_text("fn f(x){return "+expression+";} fn main(){print(f(1));}")
    p=wasm(src)
    assert p.returncode!=0 and "RuntimeError" in p.stderr,p
example = Path("examples/bootstrap-locals.nx")
p = wasm(example, True)
assert p.returncode == 0 and p.stdout.strip() == cli("run", example) == "42\n-6", p
example = Path("examples/bootstrap-branches.nx")
p = wasm(example, True)
assert p.returncode == 0 and p.stdout.strip() == cli("run", example) == "41", p
for statements in [
    "let x=5;if(x){x=x+1;let x=x+1;print(x);}print(x);",
    "if(0){print(1/0);}else{print(7);}",
    "let x=0;if(0){x=3;}else if(-1){x=9;}print(45/x);",
    "if(0){print(9223372036854775807+1);}print(2);",
    "print(9223372036854775807);",
    "if(1){" * 8 + "print(42);" + "}" * 8,
    *["let a=-4;if(a"+op+"-3){print(1);}else{print(2);}" for op in ("==","!=","<",">","<=",">=")],
]:
    src.write_text("fn main(){"+statements+"}")
    p = wasm(src, True)
    assert p.returncode == 0 and p.stdout.strip() == cli("run", src), (statements,p)
for program in [
    Path("examples/bootstrap-functions.nx").read_text(),
    Path("examples/bootstrap-recursion.nx").read_text(),
    "fn main(){let x=0;while(1){x=x+1;if(x<3){continue;}else if(x==4){break;}print(x);}print(x);}",
    "fn main(){let i=0;while(i<2){i=i+1;while(1){break;}continue;print(1/0);}}",
    "fn sum(n,a){if(n<=0){return a;}return sum(n-1,a+n);}fn main(){print(sum(5,0));}",
    "fn answer(){return 42;} fn main(){while(0){print(1/0);}print(answer());}",
    "fn sub(a,b){return a-b;}fn main(){let i=3;while(i){if(i==2){let i=6;print(i);}i=sub(i,1);}print(i);}",
    "fn div(a,b){return a/b;}fn main(){if(0){print(div(4,0));}print(div(6,3));}",
]:
    src.write_text(program)
    p = wasm(src, True)
    assert p.returncode == 0 and p.stdout.strip() == cli("run", src), (program,p)
for program in [
    "fn f(x){return x;}fn main(){print(f());}",
    "fn f(x,x){return x;}fn main(){}",
    "fn f(x){return x+1;}fn main(){print(f(9223372036854775807));}",
    "fn main(){let i=2;while(i){i=i-1;print(1/i);}}",
    "fn main(){while(1){}}",
    "fn main(){break;}", "fn main(){if(0){continue;}}",
    "fn forever(n){return forever(n);}fn main(){print(forever(1));}",
]:
    src.write_text(program)
    out = work / (uuid.uuid4().hex + ".wasm")
    cli("bootstrap", "compiler/bootstrap.nx", src, "--output", out, success=False)
    assert not out.exists()
for bad in ["if(0){print(missing);}", "if(1){let x=1;}print(x);",
            "if(1){print(3/0);}", "if(0){}else{print(9223372036854775807+1);}",
            "if(1){"*9+"print(0);"+"}"*9, "if(1){let n=0;let n=1;}",
            "let a=a;", "let a=1;let a=2;", "a=1;", "let true=1;",
            "let a=2;print(1/(a-2));", "let x=9223372036854775807;x=x+1;"]:
    src.write_text("fn main(){" + bad + "}")
    out = work / (uuid.uuid4().hex + ".wasm")
    cli("bootstrap", "compiler/bootstrap.nx", src, "--output", out, success=False)
    assert not out.exists()
src.write_text("fn main(){print(5+);}")
cli("bootstrap","compiler/bootstrap.nx",src,"--output",work/"bad.wasm",success=False)
assert not (work/"bad.wasm").exists()
print("Wasm parity, recursion, arithmetic traps and bootstrap checks passed")

class Handler(BaseHTTPRequestHandler):
    def do_GET(self):
        self.send_response(200)
        self.end_headers()
        self.wfile.write(b"ready")
    def do_POST(self):
        body=self.rfile.read(int(self.headers["Content-Length"]))
        self.send_response(201)
        self.end_headers()
        self.wfile.write(body)
with HTTPServer(("127.0.0.1",0),Handler) as server:
    thread=threading.Thread(target=server.serve_forever,daemon=True)
    thread.start()
    url="http://127.0.0.1:"+str(server.server_port)+"/"
    try:
        assert json.loads(cli("http",url))=={"status":200,"body":"ready"}
        assert json.loads(cli("http",url,"[42]"))=={"status":201,"body":"[42]"}
        cli("http",url,"bad JSON",success=False)
        cli("http","file:///ignored",success=False)
    finally:
        server.shutdown()
        thread.join()
print("HTTP GET and JSON POST passed")
for engine in ("postgres", "mysql"):
    clean = {k: v for k, v in os.environ.items() if not k.endswith("_DSN")}
    result = subprocess.run([binary, "sql", engine, "SELECT 1"], env=clean,
                            capture_output=True, text=True, timeout=10)
    assert result.returncode != 0 and ("DSN" in result.stderr or "odbc" in result.stderr), result
print("Missing DSN or disabled ODBC rejected")
if os.getenv("NEXA_TEST_ODBC")=="1":
    for db in ("postgres","mysql"):
        assert json.loads(cli("db-check",db)) == {"engine":db,"ok":True}
        out=json.loads(cli("sql",db,"SELECT CAST(? AS CHAR(5)), NULL",'["hello"]'))
        assert out["rows"]==[["hello",None]],out
        cli("sql",db,"SELECT ?",success=False)
        print(db,"ODBC passed")

for file in work.iterdir():
    file.unlink()
work.rmdir()
