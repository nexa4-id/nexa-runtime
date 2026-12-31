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
if not source.is_file():
    parser.error("Extract the release archive before installing.")
dest.parent.mkdir(parents=True, exist_ok=True)
try:
    output = dest.open("xb")
except FileExistsError:
    parser.error(f"{dest} already exists. Choose a different --prefix.")
try:
    with output, source.open("rb") as binary:
        shutil.copyfileobj(binary, output)
    dest.chmod(0o755)
except BaseException:
    dest.unlink(missing_ok=True)
    raise
print(f"Installed {dest}\nAdd {dest.parent} to PATH to use nexa.")
