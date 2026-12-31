"""Build an allowlisted GitHub Pages tree. Pass verified public release metadata if available."""
import argparse
import json
from pathlib import Path
import shutil
from get_nexa import TAG, BASE, TARGETS

ROOT = Path(__file__).resolve().parents[1]
LABELS = {"windows-x64": "Windows x64", "linux-x64": "Linux x64",
          "linux-arm64": "Linux ARM64", "macos-arm64": "macOS Apple Silicon"}


def build(out, release=None):
    assert set(LABELS) == TARGETS
    if release and (release["tagName"] != TAG or release["isDraft"]):
        raise ValueError("Expected a public release matching the installer")
    assets = {a["name"] for a in release["assets"]} if release else set()
    cards = []
    msi = f"nexa-{TAG}-windows-x64.msi"
    if {msi, msi + ".sha256"} <= assets:
        cards.append(f'<div><strong>Windows x64 installer</strong><br><a href="{BASE}{msi}">Download MSI</a> · <a href="{BASE}{msi}.sha256">SHA-256</a></div>')
    for key, label in [*LABELS.items(), ("vsix", "VS Code extension")]:
        name = "nexa-language.vsix" if key == "vsix" else f"nexa-{TAG}-{key}.zip"
        if {name, name + ".sha256"} <= assets:
            links = f'<a href="{BASE}{name}">Download</a> · <a href="{BASE}{name}.sha256">SHA-256</a>'
        else:
            links = "Awaiting release"
        cards.append(f"<div><strong>{label}</strong><br>{links}</div>")
    out.mkdir(parents=True, exist_ok=False)
    for name in ("style.css", "play.js", "app.js"):
        shutil.copyfile(ROOT / "site" / name, out / name)
    html = (ROOT / "site/index.html").read_text(encoding="utf8")
    marker = '<div class="grid" id="assets">'
    assert html.count(marker) == 1
    (out / "index.html").write_text(html.replace(marker, marker + "".join(cards)), encoding="utf8")
    for name in ("index.html", "index.json", "functions.json", "reference.html", "learn.html"):
        (out / "catalog").mkdir(exist_ok=True)
        shutil.copyfile(ROOT / "catalog/dist" / name, out / "catalog" / name)
    shutil.copyfile(out / "catalog/index.json", out / "index.json")
    shutil.copyfile(ROOT / "tools/get_nexa.py", out / "get_nexa.py")
    shutil.copyfile(ROOT / "LICENSE", out / "LICENSE.txt")
    (out / ".nojekyll").touch()


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("output", type=Path)
    parser.add_argument("--release", type=Path)
    args = parser.parse_args()
    build(args.output, json.loads(args.release.read_text(encoding="utf8")) if args.release else None)
