"""Exercise real devices on demand. Default CI covers input validation."""
import json
import os
import subprocess
import sys

for engine in ("cuda","opencl"):
    command=[sys.argv[1],"gpu",engine]
    for invalid in ({"a":[[1]],"b":[[2],[3]]},{"a":[[]],"b":[[]]}):
        p=subprocess.run(command,input=json.dumps(invalid),text=True,capture_output=True,timeout=10)
        assert p.returncode and "matrix" in p.stderr.replace("matrices","matrix")
    if os.getenv("NEXA_TEST_"+engine.upper())!="1":
        print(engine,"hardware not requested")
        continue
    a=[[i%13-6,j-2,3] for i,j in enumerate(range(37))]
    b=[[i+q-5 for i in range(17)] for q in range(3)]
    actual=json.loads(subprocess.check_output(command,input=json.dumps({"a":a,"b":b}),text=True,timeout=45))
    expected=[[sum(x*y for x,y in zip(row,col)) for col in zip(*b)] for row in a]
    assert actual==expected
    print(engine,"37x3 by 3x17 matched CPU")
