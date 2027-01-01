"""Exercise interactive VM debugging and process reload with real source changes."""
from pathlib import Path
import json
import shutil
import subprocess as sp
import sys
import time
import uuid

exe = Path(sys.argv[1]).resolve()
work = Path("target") / ("develop-" + uuid.uuid4().hex)
work.mkdir(parents=True)
main = work / "main.nx"


def wait_for(path, text):
    deadline = time.monotonic() + 15
    while time.monotonic() < deadline:
        if text in path.read_text():
            return
        time.sleep(.1)
    raise AssertionError((text, path.read_text()))


def editor_session():
    uri = "file:///lesson.nx"
    doc = {"uri":uri,"version":1}
    bad = 'fn demo(n) {\n let count=n;\n print(absent);\n}\nfn main(){print(demo(3));}'
    requests = [
        {"method":"initialize","id":1},
        {"method":"textDocument/didOpen","params":{"textDocument":dict(doc,text=bad)}},
        {"method":"textDocument/completion","id":2,"params":{"textDocument":doc,"position":{"line":2,"character":2}}},
        {"method":"textDocument/didChange","params":{"textDocument":dict(doc,version=2),"contentChanges":[{"text":bad.replace("absent","count")}]}},
        {"method":"shutdown","id":3},{"method":"exit"}
    ]
    wire = bytearray()
    for req in requests:
        body = json.dumps(dict(req,jsonrpc="2.0")).encode()
        wire.extend(f"Content-Length: {len(body)}\r\n\r\n".encode()+body)
    raw = sp.check_output([exe,"lsp"],input=bytes(wire),timeout=15)
    replies = []
    while raw:
        header,body = raw.split(b"\r\n\r\n",1)
        size = int(header.split(b":")[1])
        replies.append(json.loads(body[:size]))
        raw = body[size:]
    assert replies[1]["params"]["diagnostics"][0]["range"]["start"] == {"line":2,"character":7}
    labels = {item["label"]:item["kind"] for item in replies[2]["result"]}
    assert labels["demo"] == 3 and labels["n"] == labels["count"] == 6
    assert replies[3]["params"]["diagnostics"] == [] and replies[3]["params"]["version"] == 2
    print("Live diagnostics and completion over LSP passed")


try:
    editor_session()
    main.write_text("fn twice(n) {\n let doubled = n*2;\n return doubled;\n}\n"
                    "fn main(){\n let x = twice(21);\n print(x);\n}")
    debug = sp.run([exe, "debug", "main.nx", "--break", "3,7"], cwd=work,
                   input="locals\nc\np x\nc\n", capture_output=True, text=True, timeout=15, check=True)
    assert debug.stdout.strip() == "42", debug
    for line in ["Paused before line 3", "n = 21", "doubled = 42", "Paused before line 7", "x = 42"]:
        assert line in debug.stderr, debug
    main.write_text('import "lib.nx";\nfn main(){print(value());}')
    lib = work / "lib.nx"
    lib.write_text("fn value(){return 111;}")
    log = work / "output.log"
    with log.open("w") as stream:
        proc = sp.Popen([exe,"dev","main.nx","--workers","1"],cwd=work,stdout=stream,stderr=sp.STDOUT)
        try:
            wait_for(log,"111")
            lib.write_text("fn value(){return absent;}")
            wait_for(log,"unknown variable")
            lib.write_text("fn value(){return 222;}")
            wait_for(log,"222")
            assert proc.poll() is None
        finally:
            proc.terminate()
            proc.wait(timeout=10)
    print("Breakpoints, local inspection, imported-file reload and error recovery passed")
finally:
    shutil.rmtree(work)
