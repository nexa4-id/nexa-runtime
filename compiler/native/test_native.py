"""Native compiler integration tests. Only Python and a host C++ compiler are used."""
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
import json
import subprocess
import uuid
import build

CASES = {
    "dense-relu": ["[[9.0,1.0],[0.0,2.0]]"],
    "rest": ['{"body":[[9.0,1.0],[0.0,2.0]],"status":200}'],
    "contracts": ["42","mixed","bound","different","pair"],
    "science": ["Nexa/AI", "true", '{"ab":[true,3]}', '"🚀"', "invalid", "18", "[1,2]", "[6.0]", "[20.0]", "[0.5,0.5]", "[0.5,-0.5]"],
    "classify": ['{"positive":true,"score":0.5}'],
    "language": ["State.Ready", "42", "false"],
    "collections": ['["NÉXA","Surabaya"]', "Bandung / Surabaya / NÉXA", "né", "9", "true"],
    "objects": ["50", "42", "84"],
    "methods": ["25", "42", "Nexa"],
    "patterns": ["42", "true"],
    "generics": ["42", "ready"],
    "typed-data": ["demo", "49", "42", "5"],
    "control-flow": ["15"],
    "parallel-energy": ["7.75"],
    "worker-basic": ["42"],
    "exceptions": ["42", "zero divisor"],
    "modules": ["42"],
    "cycles": ["0", "2", "true", "2", "604"],
    "library": ["Nexa él", "a-b-c", "13", "6", "2.5", "overflow", "invalid division", "42", "consumed"],
}


def run_case(name):
    folder = build.HERE if name in ("cycles", "library", "science", "contracts") else build.ROOT / "examples"
    source = folder / (name + ".nx")
    output = directory / (name + build.EXT)
    build.build(source, output, build.HOST)
    args = ["--input", folder / "features.json"] if name=="classify" else []
    if name == "rest":
        request = directory / "predict.json"
        request.write_text(json.dumps({"method":"POST","path":"/api/predict","body":[[2,3],[-2,0]]}), encoding="utf8")
        args = ["--input", request]
    actual = subprocess.check_output([output, *args], timeout=30).decode("utf8").splitlines()
    if name == "rest":
        actual = [json.dumps(json.loads(line), sort_keys=True, separators=(",",":")) for line in actual]
        for invalid in ([[1]], [[1, 2], [3]], [[0, -1e308]]):
            request.write_text(json.dumps({"method":"POST","path":"/api/predict","body":invalid}), encoding="utf8")
            result = subprocess.run([output, *args], capture_output=True, timeout=10)
            if result.returncode != 1 or not result.stderr:
                raise AssertionError((invalid, result))
    if actual != CASES[name]:
        raise AssertionError((name, actual, CASES[name]))
    print(name, "passed", flush=True)


if __name__ == "__main__":
    if not build.COMPILER.exists():
        build.bootstrap()
    directory = build.OUT / ("test-" + uuid.uuid4().hex)
    directory.mkdir()
    examples = sorted((build.ROOT / "examples").glob("*.nx"))
    for source in examples:
        build.generate(build.COMPILER, source)
    print(len(examples), "example sources translated", flush=True)
    build.environment(build.HOST)
    for bad in ["fn main(){print(std.tensor.dense_relu([[1]],[[1]]));}",
                "interface A{fn f(i:int)->int;}class B implements A{fn f(i:string)->int{return 1;}}fn main(){}",
                "interface A{fn f()->int;}class B implements A{}fn main(){}",
                "class A extends B{}class B extends A{}fn main(){}",
                "fn f<T,T>(x:T){return x;}fn main(){}",
                "fn main(){print(missing(3));}", "fn main(){print(len(1,2));}",
                "fn main(){} fn main(){}", "fn main(){break;}", "fn main(){print(y);}", "fn main(){let x=1;let x=2;}",
                "fn main(){print(1+);}", 'import "../bad.nx"; fn main(){}']:
        src = directory / "invalid.nx"
        src.write_text(bad, encoding="utf8")
        proc = subprocess.run([build.COMPILER, src], capture_output=True, timeout=10)
        if proc.returncode != 1:
            raise AssertionError((bad, proc.stderr))
    with ThreadPoolExecutor(max_workers=2) as jobs:
        list(jobs.map(run_case, CASES))
    print(len(CASES), "programs and 13 invalid sources passed on", build.HOST)
