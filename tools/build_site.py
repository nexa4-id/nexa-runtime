"""Build an allowlisted GitHub Pages tree. Pass verified public release metadata if available."""
import argparse
import json
import os
import re
from html import escape
from urllib.parse import urlsplit
from zipfile import ZipFile, ZipInfo, ZIP_DEFLATED
from pathlib import Path
import shutil
from benchmark_page import build_benchmark
from get_nexa import TAG, BASE, TARGETS

ROOT = Path(__file__).resolve().parents[1]
LABELS = {"windows-x64": "Windows x64", "linux-x64": "Linux x64",
          "linux-arm64": "Linux ARM64", "macos-arm64": "macOS Apple Silicon"}


DEFAULT_SITE = "https://nexa4-id.github.io/nexa-runtime/"


def build_starter(path):
    files = {
        "main.nx": (ROOT / "examples/parallel-energy.nx").read_text(encoding="utf8"),
        "README.md": (ROOT / "site/starter/README.md").read_text(encoding="utf8"),
        "LICENSE": (ROOT / "LICENSE").read_text(encoding="utf8"),
        "nexa.json": json.dumps({"name": "energy", "version": "0.1.0", "dependencies": {}}, indent=2) + "\n",
        "nexa.lock": "{}\n",
    }
    with ZipFile(path, "x") as archive:
        for filename, content in files.items():
            archive.writestr(ZipInfo(filename), content.encode("utf8"), compress_type=ZIP_DEFLATED)


def metadata(html, lang, base, tag):
    url = base + ("id.html" if lang == "id" else "")
    title = re.search(r"<title>(.*?)</title>", html)[1]
    description = re.search(r'<meta name="description" content="([^"]+)"', html)[1]
    schema = {
        "@context": "https://schema.org", "@type": "SoftwareSourceCode",
        "name": "Nexa Runtime", "programmingLanguage": "Rust",
        "codeRepository": "https://github.com/nexa4-id/nexa-runtime",
        "version": tag[1:], "license": base + "LICENSE.txt", "url": url,
        "description": description, "inLanguage": lang,
    }
    return f"""<link rel="icon" type="image/png" href="icon.png">
<link rel="canonical" href="{escape(url)}">
<link rel="alternate" hreflang="en" href="{escape(base)}">
<link rel="alternate" hreflang="id" href="{escape(base)}id.html">
<link rel="alternate" hreflang="x-default" href="{escape(base)}">
<meta property="og:type" content="website">
<meta property="og:title" content="{escape(title)}">
<meta property="og:description" content="{escape(description)}">
<meta property="og:url" content="{escape(url)}">
<meta property="og:image" content="{escape(base)}icon.png">
<meta name="twitter:card" content="summary">
<script type="application/ld+json">{json.dumps(schema, ensure_ascii=False)}</script>"""


def build(out, release=None, base=DEFAULT_SITE, verification=""):
    if verification and not re.fullmatch(r"[A-Za-z0-9_-]+", verification):
        raise ValueError("Use only the content value from the Google verification tag")
    parsed = urlsplit(base)
    if (parsed.scheme != "https" or not parsed.hostname or parsed.username or
            not re.fullmatch(r"https://[A-Za-z0-9.-]+(/[A-Za-z0-9._~-]+)*/?", base)):
        raise ValueError("Expected an HTTPS site URL without credentials, query or fragment")
    base = base.rstrip("/") + "/"

    assert set(LABELS) == TARGETS
    # Keep the last published alpha available while the new release is a draft.
    tag = release["tagName"] if release else TAG
    if release and (tag not in (TAG, "v0.32.0-alpha.1", "v0.31.0-alpha.1", "v0.30.0-alpha.1", "v0.29.0-alpha.1", "v0.28.0-alpha.1", "v0.27.0-alpha.1", "v0.26.0-alpha.1", "v0.25.0-alpha.1", "v0.24.0-alpha.1") or release["isDraft"]):
        raise ValueError("Expected a public release matching the installer")
    download = BASE.replace(TAG, tag)
    assets = {a["name"] for a in release["assets"]} if release else set()
    cards = []
    msi = f"nexa-{tag}-windows-x64.msi"
    if {msi, msi + ".sha256"} <= assets:
        cards.append(f'<div data-platform="windows"><strong>Windows x64 installer</strong><br><a href="{download}{msi}">Download MSI</a> · <a href="{download}{msi}.sha256">SHA-256</a></div>')
    for key, label in [*LABELS.items(), ("vsix", "VS Code extension")]:
        name = "nexa-language.vsix" if key == "vsix" else f"nexa-{tag}-{key}.zip"
        if {name, name + ".sha256"} <= assets:
            links = f'<a href="{download}{name}">Download</a> · <a href="{download}{name}.sha256">SHA-256</a>'
        else:
            links = "Awaiting release"
        platform = key.split("-", 1)[0]
        cards.append(f'<div data-platform="{platform}"><strong>{label}</strong><br>{links}</div>')
    out.mkdir(parents=True, exist_ok=False)
    build_benchmark(out)
    build_starter(out / "nexa-starter.zip")
    for name in ("style.css", "play.js", "app.js", "academy.html", "academy.css", "course.js", "academy.js"):
        shutil.copyfile(ROOT / "site" / name, out / name)
    shutil.copyfile(ROOT / "academy/README.md", out / "academy-guide.md")
    shutil.copyfile(ROOT / "editors/vscode/icon.png", out / "icon.png")
    marker = '<div class="grid" id="assets">'
    for lang, filename in (("en", "index.html"), ("id", "id.html")):
        html = (ROOT / "site" / filename).read_text(encoding="utf8")
        html = html.replace("0.24.0-alpha.1", tag[1:])
        assert html.count(marker) == 1
        downloads = "".join(cards)
        if lang == "id":
            downloads = (downloads.replace("Download", "Unduh").replace("Awaiting release", "Menunggu rilis")
                         .replace("Windows x64 installer", "Pemasang Windows x64")
                         .replace("VS Code extension", "Ekstensi VS Code"))
        html = html.replace(marker, marker + downloads).replace(DEFAULT_SITE.rstrip("/"), base.rstrip("/"))
        if verification:
            html = html.replace("</head>", f'<meta name="google-site-verification" content="{verification}">\n</head>')
        html = html.replace("</head>", metadata(html, lang, base, tag) + "\n</head>")
        (out / filename).write_text(html, encoding="utf8")
    urls = ("", "benchmark.html", "benchmark-id.html", "id.html", "academy.html", "catalog/", "catalog/learn.html", "catalog/reference.html")
    entries = "".join(f"<url><loc>{escape(base + path)}</loc></url>" for path in urls)
    (out / "sitemap.xml").write_text(
        '<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">' + entries + '</urlset>', encoding="utf8")
    if urlsplit(base).path == "/":
        (out / "robots.txt").write_text(f"User-agent: *\nAllow: /\nSitemap: {base}sitemap.xml\n", encoding="utf8")
    for name in ("index.html", "index.json", "functions.json", "reference.html", "learn.html"):
        (out / "catalog").mkdir(exist_ok=True)
        shutil.copyfile(ROOT / "catalog/dist" / name, out / "catalog" / name)
    shutil.copyfile(out / "catalog/index.json", out / "index.json")
    installer = (ROOT / "tools/get_nexa.py").read_text(encoding="utf8")
    (out / "get_nexa.py").write_text(installer.replace(TAG, tag), encoding="utf8")
    shutil.copyfile(ROOT / "LICENSE", out / "LICENSE.txt")
    (out / ".nojekyll").touch()


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("output", type=Path)
    parser.add_argument("--release", type=Path)
    parser.add_argument("--site-url", default=DEFAULT_SITE)
    args = parser.parse_args()
    build(args.output, json.loads(args.release.read_text(encoding="utf8")) if args.release else None, args.site_url,
          os.environ.get("GOOGLE_SITE_VERIFICATION", ""))
