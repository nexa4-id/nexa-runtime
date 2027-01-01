"""Compare both Nexa compiler hosts and execute the image for this machine."""
from pathlib import Path
import os
import platform
import subprocess
import sys
import uuid

import build
import direct

if os.environ.get("NEXA_PLATFORM", build.HOST) != build.HOST:
    sys.exit("Runner architecture mismatch")
print(build.HOST, platform.uname())
source = build.ROOT / "examples" / "core-native.nx"
tmp = build.OUT / ("verify-" + uuid.uuid4().hex)
tmp.mkdir()
try:
    for target in direct.TARGETS:
        image = Path(tmp) / (target + build.EXT)
        reference = image.with_suffix(".ref")
        direct.direct(source, image, target)
        subprocess.run([Path(sys.argv[1]).resolve(), "build", source, "--direct",
                        "--target", target, "--output", reference], check=True, timeout=90)
        if image.read_bytes() != reference.read_bytes():
            sys.exit("Different compiler output for " + target)
        print("Identical bytes", target)
        if target == build.HOST:
            lines = subprocess.check_output([image], text=True, timeout=15).splitlines()
            if lines != ["66", "55", "60", "-9", "-12", "-9223372036854775808"]:
                sys.exit("Incorrect output " + repr(lines))
            print("Executed", target)
finally:
    for file in tmp.iterdir():
        file.unlink()
    tmp.rmdir()
