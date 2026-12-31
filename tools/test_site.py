"""Offline checks for the localized Pages build and custom domain routing."""
import json
from pathlib import Path
import re
import shutil
import uuid
from xml.etree import ElementTree
from build_site import build, DEFAULT_SITE

work = Path("target") / ("web-" + uuid.uuid4().hex)
for name, base in [("project", DEFAULT_SITE), ("domain", "https://nexa.example/")]:
    output = work / name
    build(output, base=base, verification="verification-test" if name == "domain" else "")
    urls = [el.text for el in ElementTree.parse(output / "sitemap.xml").findall(".//{*}loc")]
    assert len(set(urls)) == len(urls) == 5
    for url in urls:
        assert url.startswith(base)
        assert (output / url[len(base):]).exists()
    assert (output / "robots.txt").exists() == (name == "domain")
    for page, lang in [("index.html", "en"), ("id.html", "id")]:
        html = (output / page).read_text(encoding="utf8")
        canonical = base + (page if lang == "id" else "")
        assert f'<html lang="{lang}">' in html and html.count("<h1>") == 1
        assert f'rel="canonical" href="{canonical}"' in html
        assert f'hreflang="en" href="{base}"' in html
        assert f'hreflang="id" href="{base}id.html"' in html
        assert ('content="verification-test"' in html) == (name == "domain")
        assert "nexa4-id.nexa-language" in html
        title = re.search(r"<title>(.*?)</title>", html)[1]
        schema = json.loads(re.search(r'<script type="application/ld\+json">(.*?)</script>', html)[1])
        assert schema["url"] == canonical and schema["inLanguage"] == lang
        assert len(title) <= 60 and len(schema["description"]) <= 155
        assert f'export NEXA_REGISTRY={base.rstrip("/")}</pre>' in html
        for link in re.findall(r'(?:href|src)="([^"]+)"', html):
            if link.startswith("#"):
                assert f'id="{link[1:]}"' in html, link
            elif not link.startswith("https://"):
                assert (output / link).is_file(), link
        print(name, lang, "title", len(title), "description", len(schema["description"]))
shutil.rmtree(work)
