"""Compare distribution metadata with four downloaded public alpha artifacts."""
from pathlib import Path
import hashlib
import re
import sys
import uuid
from zipfile import ZipFile

import yaml

from build_site import build
from get_nexa import TARGETS

# Existing MSI, Homebrew and WinGet manifests are pinned to the previous release.
TAG = "v0.24.0-alpha.1"
BASE = f"https://github.com/nexa4-id/nexa-runtime/releases/download/{TAG}/"

source = Path(sys.argv[1])
folder = Path("packaging/winget/manifests/n/nexa4-id/Nexa") / TAG[1:]
manifests = []
for path in folder.glob("*.yaml"):
    raw = path.read_text(encoding="utf-8-sig")
    manifest = yaml.safe_load(raw)
    kind, version = manifest["ManifestType"], manifest["ManifestVersion"]
    header = f"# yaml-language-server: $schema=https://aka.ms/winget-manifest.{kind}.{version}.schema.json"
    assert raw.splitlines()[0] == header, f"{path}: expected {header}"
    manifests.append(manifest)
assert sorted(m["ManifestType"] for m in manifests) == ["defaultLocale", "installer", "version"]
assert {m["ManifestVersion"] for m in manifests} == {"1.9.0"}
assert all(m["PackageIdentifier"] == "nexa4-id.Nexa" and m["PackageVersion"] == TAG[1:] for m in manifests)
installer = next(m for m in manifests if m["ManifestType"] == "installer")
assert installer["NestedInstallerFiles"] == [{"PortableCommandAlias": "nexa", "RelativeFilePath": "nexa.exe"}]
formula = Path("Formula/nexa.rb").read_text()
assert f'version "{TAG[1:]}"' in formula
pairs = dict(re.findall(r'url "([^"]+)"\s+sha256 "([0-9a-f]{64})"', formula))
assert len(pairs) == 3
for target in sorted(TARGETS):
    name = f"nexa-{TAG}-{target}.zip"
    blob = source / name
    digest = hashlib.sha256(blob.read_bytes()).hexdigest()
    assert (source / (name + ".sha256")).read_text().split() == [digest, name]
    with ZipFile(blob) as z:
        assert z.testzip() is None
        assert ("nexa.exe" if target == "windows-x64" else "nexa") in z.namelist()
        assert "LICENSE" in z.namelist()
    if target == "windows-x64":
        item = installer["Installers"][0]
        assert item["InstallerUrl"] == BASE + name
        assert item["InstallerSha256"].lower() == digest
        assert digest in Path("packaging/windows/build.ps1").read_text()
    else:
        assert pairs[BASE + name] == digest
    print(target, digest)
site = Path("target") / ("distribution-" + uuid.uuid4().hex)
msi = f"nexa-{TAG}-windows-x64.msi"
build(site, {"tagName": TAG, "isDraft": False, "assets": [{"name": msi}, {"name": msi + ".sha256"}]})
html = (site / "index.html").read_text(encoding="utf8")
assert BASE + msi in html and BASE + msi + ".sha256" in html
print("Artifact hashes, manifest URLs, contents and MSI download card passed")
