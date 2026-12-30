"""Install the pinned Nexa alpha from GitHub Releases using Python 3.9+."""
import argparse
import hashlib
import os
import platform
from pathlib import Path
import shutil
import subprocess
import io
import uuid
from urllib.request import urlopen
from zipfile import ZipFile

TAG = "v0.24.0-alpha.1"
BASE = f"https://github.com/nexa4-id/nexa-runtime/releases/download/{TAG}/"
SYSTEM = {"Windows": "windows", "Linux": "linux", "Darwin": "macos"}
CPU = {"amd64": "x64", "x86_64": "x64", "aarch64": "arm64", "arm64": "arm64"}
TARGETS = {"windows-x64", "linux-x64", "linux-arm64", "macos-arm64"}


def download(name, limit):
    with urlopen(BASE + name, timeout=45) as response:
        if not response.geturl().startswith("https://"):
            raise ValueError("Expected HTTPS")
        data = response.read(limit + 1)
        if len(data) > limit:
            raise ValueError("Download exceeds size limit")
        return data


def install(prefix, target, fetch=download):
    if target not in TARGETS:
        raise ValueError(f"Unsupported platform {target}")
    exe = "nexa.exe" if target.startswith("windows") else "nexa"
    dest = prefix / "bin" / exe
    if dest.exists() or dest.is_symlink():
        raise FileExistsError(f"{dest} exists. Use a different --prefix.")
    name = f"nexa-{TAG}-{target}.zip"
    check = fetch(name + ".sha256", 512).decode("ascii").split()
    data = fetch(name, 128 << 20)
    if check != [hashlib.sha256(data).hexdigest(), name]:
        raise ValueError("Archive name or SHA-256 mismatch")
    dest.parent.mkdir(parents=True, exist_ok=True)
    staged = dest.parent / (uuid.uuid4().hex + "-" + exe)
    output = staged.open("xb")
    try:
        with output, ZipFile(io.BytesIO(data)) as z:
            if z.namelist().count(exe) != 1 or z.getinfo(exe).file_size > 256 << 20:
                raise ValueError("Invalid executable entry")
            with z.open(exe) as src:
                shutil.copyfileobj(src, output)
        staged.chmod(0o755)
        subprocess.run([str(staged), "doctor"], check=True, timeout=30)
        os.link(staged, dest)
    finally:
        staged.unlink(missing_ok=True)
    return dest


if __name__ == "__main__":
    default = (Path(os.environ["LOCALAPPDATA"]) / "Nexa"
               if os.name == "nt" else Path.home() / ".local")
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--prefix", type=Path, default=default)
    target = SYSTEM.get(platform.system(), "?") + "-" + CPU.get(platform.machine().lower(), "?")
    try:
        path = install(parser.parse_args().prefix.expanduser().resolve(), target)
    except Exception as error:
        parser.error(str(error))
    print(f"Installed {path}\nAdd {path.parent} to PATH.")
