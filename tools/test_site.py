"""Offline checks for the localized Pages build and custom domain routing."""
import json
from pathlib import Path
import re
import shutil
import uuid
from xml.etree import ElementTree
from build_site import build, DEFAULT_SITE, TAG

work = Path("target") / ("web-" + uuid.uuid4().hex)
for name, base in [("project", DEFAULT_SITE), ("domain", "https://nexa.example/")]:
    output = work / name
    build(output, base=base, verification="verification-test" if name == "domain" else "")
    urls = [el.text for el in ElementTree.parse(output / "sitemap.xml").findall(".//{*}loc")]
    assert len(set(urls)) == len(urls) == 8
    for page, value in (("benchmark.html", "14.292"), ("benchmark-id.html", "14,292")):
        benchmark = (output / page).read_text(encoding="utf8")
        assert value in benchmark and "535401" in benchmark
        for data in ("samples.csv", "memory.csv"):
            assert data in benchmark and (output / data).is_file()
    for url in urls:
        assert url.startswith(base)
        assert (output / url[len(base):]).exists()
    assert (output / "robots.txt").exists() == (name == "domain")
    academy = (output / "academy.html").read_text(encoding="utf8")
    for link in re.findall(r'(?:href|src)="([^"]+)"', academy):
        if not link.startswith("#"):
            assert (output / link).is_file(), link
    for page, lang in [("index.html", "en"), ("id.html", "id")]:
        html = (output / page).read_text(encoding="utf8")
        canonical = base + (page if lang == "id" else "")
        assert f'<html lang="{lang}">' in html and html.count("<h1>") == 1
        assert f'rel="canonical" href="{canonical}"' in html
        assert f'hreflang="en" href="{base}"' in html
        assert f'hreflang="id" href="{base}id.html"' in html
        assert ('content="verification-test"' in html) == (name == "domain")
        assert "nexa4-id.nexa-language" in html
        for platform in ("windows", "linux", "macos", "vsix"):
            assert f'data-platform="{platform}"' in html
        assert 'id="platform-picker"' in html and 'id="challenge"' in html
        title = re.search(r"<title>(.*?)</title>", html)[1]
        schema = json.loads(re.search(r'<script type="application/ld\+json">(.*?)</script>', html)[1])
        assert schema["url"] == canonical and schema["inLanguage"] == lang
        assert len(title) <= 60 and len(schema["description"]) <= 155
        assert f'export NEXA_REGISTRY={base.rstrip("/")}</pre>' in html
        assert ("academy.html?lang=id" if lang == "id" else "academy.html") in html
        for link in re.findall(r'(?:href|src)="([^"]+)"', html):
            if link.startswith("#"):
                assert f'id="{link[1:]}"' in html, link
            elif not link.startswith("https://"):
                assert (output / link.split("?", 1)[0]).is_file(), link
        print(name, lang, "title", len(title), "description", len(schema["description"]))
        assert ("Menunggu rilis" if lang == "id" else "Awaiting release") in html
msi = f"nexa-{TAG}-windows-x64.msi"
for verified in (False, True):
    output = work / ("paired" if verified else "missing-checksum")
    assets = [{"name": msi}]
    if verified:
        assets.append({"name": msi + ".sha256"})
    build(output, {"tagName": TAG, "isDraft": False, "assets": assets})
    for page in ("index.html", "id.html"):
        html = (output / page).read_text(encoding="utf8")
        assert (msi in html) == verified and (msi + ".sha256" in html) == verified
old = work / "previous"
previous = old.parent / "previous-025"
build(previous, {"tagName":"v0.25.0-alpha.1","isDraft":False,"assets":[]})
assert 'TAG = "v0.25.0-alpha.1"' in (previous/"get_nexa.py").read_text()
build(old, {"tagName":"v0.24.0-alpha.1","isDraft":False,"assets":[]})
assert 'TAG = "v0.24.0-alpha.1"' in (old/"get_nexa.py").read_text()
assert "0.24.0-alpha.1" in (old/"index.html").read_text(encoding="utf8")
shutil.rmtree(work)
