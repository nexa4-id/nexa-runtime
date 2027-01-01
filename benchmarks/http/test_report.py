"""Corrupt real sample files to verify the reporting gate fails closed."""
import csv
from pathlib import Path
import shutil
import sys
import uuid

from report import checked

source=Path(sys.argv[1])
meta, samples=checked(source)
folder=source.parent/("negative-"+uuid.uuid4().hex)
folder.mkdir()
try:
    shutil.copyfile(source/"metadata.json",folder/"metadata.json")
    values=list(samples.values())
    for label,field,value in [
        ("missing",None,None),("duplicate",None,None),("wrong result","actual_sha256","f"*64),
        ("wrong input","input_sha256","0"*64),("bad duration","latency_ns","0"),
        ("reordered","order","12"),("bad client","client","100"),
    ]:
        rows=[row.copy() for row in values]
        if label=="missing":
            rows.pop()
        elif label=="duplicate":
            rows[0]=rows[1]
        else:
            rows[0][field]=value
        with (folder/"samples.csv").open("w",newline="") as output:
            writer=csv.DictWriter(output,fieldnames=values[0].keys())
            writer.writeheader()
            writer.writerows(rows)
        try:
            checked(folder)
        except ValueError:
            continue
        raise AssertionError("accepted "+label)
finally:
    shutil.rmtree(folder)
print("Seven corrupted evidence sets rejected")
