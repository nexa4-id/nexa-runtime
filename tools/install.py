"""Install the Nexa binary from an extracted release archive."""
import argparse
import os
import shutil
from pathlib import Path

name = "nexa.exe" if os.name == "nt" else "nexa"
source = Path(__file__).resolve().parents[1] / name
default = (Path(os.environ["LOCALAPPDATA"]) / "Nexa"
           if os.name == "nt" and "LOCALAPPDATA" in os.environ else Path.home() / ".local")
parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--prefix", type=Path, default=default)
dest = parser.parse_args().prefix.expanduser().absolute() / "bin" / name
compiler = source.with_name("nexac" + source.suffix)
if not source.is_file() or not compiler.is_file():
    parser.error("Extract both nexa and nexac from the release archive.")
dest.parent.mkdir(parents=True, exist_ok=True)
created = []
try:
    for file in (source, compiler):
        target = dest.with_name(file.name)
        with target.open("xb") as output:
            created.append(target)
            with file.open("rb") as binary:
                shutil.copyfileobj(binary, output)
        target.chmod(0o755)
except BaseException:
    for file in created:
        file.unlink(missing_ok=True)
    raise
print(f"Installed nexa and nexac in {dest.parent}. Add it to PATH.")
