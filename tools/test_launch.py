"""Offline release checks. Run from the repository root."""
import hashlib
import json
import os
from pathlib import Path
import platform
import re
import subprocess
import sys
import uuid
from zipfile import ZipFile
import shutil

from build_site import build
from get_nexa import CPU, SYSTEM, TAG, install

subprocess.run(["node", "tools/test_play.cjs"], check=True)
root = Path("target") / ("launch-" + uuid.uuid4().hex)
root.mkdir(parents=True)
binary = Path(sys.argv[1]).resolve()
target = SYSTEM[platform.system()] + "-" + CPU[platform.machine().lower()]
archive = root / f"nexa-{TAG}-{target}.zip"
with ZipFile(archive, "w") as bundle:
    bundle.write(binary, "nexa.exe" if os.name == "nt" else "nexa")
    bundle.writestr("nexac" + binary.suffix, b"test compiler")
data = archive.read_bytes()
check = (hashlib.sha256(data).hexdigest() + "  " + archive.name + "\n").encode()
files = {archive.name: data, archive.name + ".sha256": check}
fetch = lambda name, limit: files[name]
try:
    install(root, target, lambda name, limit: fetch(name, limit) + (b"" if name.endswith("sha256") else b"!"))
    raise AssertionError("Tampered archive installed")
except ValueError as e:
    assert "SHA-256" in str(e)
collision = root.resolve() / "existing"
existing = collision / "bin" / ("nexac" + binary.suffix)
existing.parent.mkdir(parents=True)
existing.write_bytes(b"keep")
try:
    install(collision, target, fetch)
    raise AssertionError("Overwrote installed compiler")
except FileExistsError:
    assert existing.read_bytes() == b"keep"
    assert not existing.with_name("nexa" + binary.suffix).exists()
exe = install(root.resolve(), target, fetch)
assert exe.with_name("nexac" + exe.suffix).read_bytes() == b"test compiler"
try:
    install(root, target, fetch)
    raise AssertionError("Overwrote installed binary")
except FileExistsError:
    pass
build(root / "preview")
starter = root / "energy"
with ZipFile(root / "preview/nexa-starter.zip") as starter_zip:
    assert set(starter_zip.namelist()) == {"LICENSE", "main.nx", "README.md", "nexa.json", "nexa.lock"}
    starter_zip.extractall(starter)
program = starter / "main.nx"
assert program.read_text(encoding="utf8") == Path("examples/parallel-energy.nx").read_text(encoding="utf8")
for expected in ("7.75", "12.75"):
    if expected == "12.75":
        program.write_text(program.read_text(encoding="utf8").replace("[2.0,", "[3.0,"), encoding="utf8")
    subprocess.run([exe, "check", "main.nx", "--strict"], cwd=starter, check=True, timeout=15)
    for workers in ("1", "2"):
        result = subprocess.check_output([exe, "run", "main.nx", "--workers", workers],
                                         cwd=starter, text=True, timeout=15)
        assert result.strip() == expected, (workers, result)
print("Starter ZIP and exercise passed with one and two workers")
assert "Awaiting release" in (root / "preview/index.html").read_text(encoding="utf8")
build(root / "live", {"tagName": TAG, "isDraft": False, "assets": [{"name": n} for n in files]})
html = (root / "live/index.html").read_text(encoding="utf8")
assert archive.name + ".sha256" in html and html.count("Awaiting release") == 4
assert (root / "live/index.json").read_bytes() == Path("catalog/dist/index.json").read_bytes()
for link in re.findall(r'(?:href|src)="([^"]+)"', html):
    if not link.startswith(("https://", "#")):
        assert (root / "live" / link).exists(), link
samples = [html.split('rows="8">')[1].split("</textarea>")[0]]
samples += ["fn main(){print(" + x + ");}" for x in
            ["(100-16)/2", "7+5*3", "-7/2", '"Hello, " + "Nexa"', "9007199254740993+1"]]
for source in samples:
    sample = root / "sample.nx"
    sample.write_text(source)
    cli = subprocess.check_output([exe, "run", sample], text=True).strip()
    browser = subprocess.check_output(["node", "-e",
        "console.log(require('./site/play.js')(process.argv[1]))", source], text=True).strip()
    assert cli == browser, (cli, browser)
subprocess.run(["node", "-e", """
const run = require('./site/play.js');
for (const x of ['1/0','9223372036854775807+1','unknown','process.exit()','(' .repeat(80)+'1'+')'.repeat(80)])
    require('node:assert').throws(() => run('fn main(){print('+x+');}'));
"""], check=True)
subprocess.run([exe, "init", "hello"], cwd=root, check=True)
project = root / "hello"
assert subprocess.check_output([exe, "run"], cwd=project, text=True, timeout=15).strip() == "HELLO, NEXA!"
(project / "main.nx").write_text(next(x for x in re.findall("<pre>(.*?)</pre>", html, re.S) if "worker.submit" in x))
subprocess.run([exe, "check", "main.nx"], cwd=project, check=True)
assert subprocess.check_output([exe, "run", "main.nx", "--workers", "2"], cwd=project, text=True).strip() == "42"
for guide, greeting in [("start.md", "Hello, Nexa!"), ("start-id.md", "Halo, Nexa!")]:
    snippets = re.findall(r"```nx\n(.*?)```", (Path("docs") / guide).read_text(encoding="utf8"), re.S)
    assert len(snippets) == 3, guide
    for snippet, expected in zip(snippets, [greeting, "1\n4\n9", "42"]):
        (project / "main.nx").write_text(snippet, encoding="utf8")
        result = subprocess.check_output([exe, "run", "main.nx", "--workers", "2"], cwd=project, text=True).strip()
        assert result == expected, (guide, result)
env = os.environ.copy()
env.pop("NEXA_TOKEN", None)
registry = subprocess.Popen([exe, "registry", root / "live", "0"], stderr=subprocess.PIPE, text=True, env=env)
try:
    base = registry.stderr.readline().strip()
    assert base.startswith("http://127.0.0.1:"), base
    env.update(NEXA_REGISTRY=base, NO_PROXY="127.0.0.1", no_proxy="127.0.0.1")
    for cmd in (["install", "metrics@1.0.0"], ["verify"]):
        subprocess.run([exe, *cmd], cwd=project, env=env, check=True, timeout=30)
    assert "metrics@1.0.0\n  numbers@" in subprocess.check_output([exe,"tree"],cwd=project,text=True)
    subprocess.run([exe,"install","restock@1.0.0"],cwd=project,env=env,check=True,timeout=30)
    (project / "main.nx").write_text('import "pkg:restock";\nfn main(){print(inventory_reply(2,7));}')
    assert json.loads(subprocess.check_output([exe,"run"],cwd=project,env=env,text=True))=={"status":200,"body":{"order":5}}
    subprocess.run([exe,"install","inventory@1.0.0"],cwd=project,env=env,check=True,timeout=30)
    (project / "main.nx").write_text('import "pkg:inventory";\nfn main(){ print(reorder(2,7)); }')
    assert subprocess.check_output([exe,"run"],cwd=project,env=env,text=True).strip()=="5"
    (project / "main.nx").write_text(next(x for x in re.findall("<pre>(.*?)</pre>", html, re.S) if "pkg:metrics" in x))
    result = subprocess.check_output([exe, "run"], cwd=project, env=env, text=True)
    assert json.loads(result) == {"mean": 20, "count": 3}
    subprocess.run([exe,"install","signals@1.0.0"], cwd=project, env=env, check=True, timeout=30)
    (project / "main.nx").write_text('import "pkg:signals";\nfn main(){ print(signal_energy([3,4])); }')
    assert subprocess.check_output([exe,"run"],cwd=project,env=env,text=True,timeout=15).strip()=="25"
    subprocess.run([exe,"install","responses@1.0.0"],cwd=project,env=env,check=True,timeout=30)
    (project / "main.nx").write_text('import "pkg:responses";\nfn main(){ print(json_response(201,42)); }')
    assert json.loads(subprocess.check_output([exe,"run"],cwd=project,env=env,text=True,timeout=15))=={"status":201,"body":42}
finally:
    registry.terminate()
    registry.wait(timeout=5)
shutil.rmtree(root)
print("Installer, integrity, platform links, catalog, browser parity and beginner project passed")
