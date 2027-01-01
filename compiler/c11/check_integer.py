"""Exercise checked x64 arithmetic at both signed limits and branch boundaries."""
from pathlib import Path
import subprocess
import sys
import uuid
import shutil

compiler = Path(sys.argv[1]).resolve()
limit = 2**63 - 1
count = 0


def check(body, expected):
    global count
    folder = compiler.parent / uuid.uuid4().hex
    folder.mkdir()
    try:
        src = Path(folder) / "case.nx"
        exe = Path(folder) / "case.exe"
        src.write_text("fn main(){" + body + "}", encoding="utf8")
        subprocess.run([compiler, src, "-o", exe], check=True, timeout=30)
        p = subprocess.run([exe], capture_output=True, text=True, timeout=10)
        if expected is None:
            ok = p.returncode == 1 and not p.stdout
        else:
            ok = p.returncode == 0 and p.stdout.splitlines() == list(map(str, expected))
        if not ok:
            raise RuntimeError((body, expected, p))
        count += 1
    finally:
        shutil.rmtree(folder)


for multiplier in (3, 5, 9):
    for offset in (0, 1, 2147483647):
        low = -(limit // multiplier)
        high = (limit - offset) // multiplier
        for x in (low - 1, low, high, high + 1):
            result = x * multiplier + offset
            check(f"let x={x};let y=x*{multiplier}+{offset};print(y);",
                  [result] if low <= x <= high else None)

for k in (0, 17, 1073741823, 1073741824):
    for x in (-limit, -1, k - 1, k, 2*k - 1, 2*k, limit):
        branch = f"if(x>={k}){{x=x-{k};}}"
        check(f"let x={x};" + branch * 2 + "print(x);",
              [x - k * ((x >= k) + (x >= 2*k))])

check("let x=20;if(x>=8){x=x-8;}if(x>=7){x=x-7;}print(x);", [5])
check("let x=8;if(x>=8){x=x-8;}if(x>=8){x=x-8;}else{x=42;}print(x);", [42])
for m,c,k in [(3,1,1000003),(5,0,0),(9,2147483647,1073741823)]:
    for x in (-(limit//m)-1, -(limit//m), -1, 0, (k-c)//m, (2*k-c)//m+1, (limit-c)//m, (limit-c)//m+1):
        y=x*m+c
        branch=f"if(y>={k}){{y=y-{k};}}"
        expected=[y-k*((y>=k)+(y>=2*k))] if -(limit//m)<=x<=(limit-c)//m else None
        check(f"let x={x};let y=x*{m}+{c};"+branch*2+"print(y);",expected)
for slot in range(4):
    prefix="".join(f"let dummy{j}=0;" for j in range(slot))
    for step in (1,127,128):
        check(prefix+f"let x={limit};x=x+{step};print(x);",None)
        check(prefix+f"let x=-1;x=x+{step};if(x<2147483647){{print(x);}}",[step-1])
for k,c,x in [(2,0,1),(7,2,6),(1000003,1,7),(1073741823,2,1073741822),(13,1,-1),(9,1,11),(3,2,1),(81,1,79)]:
    for n in (0,1,1023,1024,1025,2051):
        expected=x
        for _ in range(n):
            expected=3*expected+c
            for _ in range(2):
                if expected>=k:
                    expected-=k
            if expected>limit or expected< -limit-1:
                expected=None
                break
        step=f"if(x>={k}){{x=x-{k};}}"
        check(f"let x={x};let i=0;while(i<{n}){{x=x*3+{c};"+step*2+"i=i+1;}print(x);print(i);",
              None if expected is None else [expected,n])
print(count, "checked integer cases passed")
