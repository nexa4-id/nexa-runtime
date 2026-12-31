"""Generate the public reference from the runtime's actual builtin signatures."""
import json
from pathlib import Path
import re
import subprocess
import sys

lines=subprocess.check_output([sys.argv[1],"std"],text=True).splitlines()
items=[]
for line in lines:
    match=re.fullmatch(r"([\w.]+) \((\d+)\)",line)
    if not match:
        raise ValueError(line)
    items.append({"name":match[1],"arity":int(match[2])})
items.sort(key=lambda x:x["name"])
path=Path("catalog/dist/functions.json")
content=json.dumps(items,indent=2)+"\n"
if "--check" in sys.argv:
    if path.read_text(encoding="utf8")!=content:
        sys.exit("Regenerate functions.json with tools/reference.py")
else:
    path.write_text(content,encoding="utf8")
print(len(items),"functions")
