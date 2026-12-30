import http.client
import json
from pathlib import Path
import subprocess
import sys

p=subprocess.Popen([sys.argv[1],"registry","catalog/dist","0"],stderr=subprocess.PIPE,text=True)
try:
    addr=p.stderr.readline().strip()
    if not addr.startswith("http://127.0.0.1:"):
        raise RuntimeError(addr)
    conn=http.client.HTTPConnection(addr.split("//")[1],timeout=5)
    for page in ("index.html","learn.html","reference.html","functions.json"):
        conn.request("GET","/"+page)
        response=conn.getresponse()
        data=response.read().decode().splitlines()
        expected=(Path("catalog/dist")/page).read_text(encoding="utf8").splitlines()
        if page.endswith("json"):
            data=json.loads("\n".join(data))
            expected=json.loads("\n".join(expected))
        if response.status!=200 or data!=expected:
            raise RuntimeError(page)
    html=Path("catalog/dist/learn.html").read_text(encoding="utf8")
    lessons=json.loads(html.split('<script id="examples" type="application/json">')[1].split("</script>")[0])
    for lesson in lessons:
        source=Path("examples")/(lesson["file"]+".nx")
        if source.read_text(encoding="utf8").strip()!=lesson["source"]:
            raise RuntimeError(source)
        output=subprocess.check_output([sys.argv[1],"run",source,"--workers","2"],text=True)
        if output.strip()!=lesson["output"]:
            raise RuntimeError(output)
    print("Catalog and reference routes match packaged files")
    conn.close()
finally:
    p.terminate()
    p.wait(timeout=5)
