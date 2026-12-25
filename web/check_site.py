"""Validate the static gallery and optionally stage it in a fresh dist directory."""
import argparse
import json
import os
import shutil
import xml.etree.ElementTree as ET
from html.parser import HTMLParser
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
BASE = "https://raykit.co/"


class Page(HTMLParser):
    def __init__(self, path):
        super().__init__()
        self.tags = []
        self.schema = []
        self.feed(path.read_text())
        self.close()

    def handle_starttag(self, tag, attrs):
        self.tags.append((tag, dict(attrs)))

    def handle_data(self, data):
        if self.tags and self.tags[-1][1].get("type") == "application/ld+json" and data.strip():
            self.schema.extend(json.loads(data)["@graph"])

    def all(self, tag, **attrs):
        return [a for t, a in self.tags if t == tag and attrs.items() <= a.items()]

    def one(self, tag, **attrs):
        matches = self.all(tag, **attrs)
        assert len(matches) == 1, (tag, attrs)
        return matches[0]


def check():
    home = Page(ROOT / "index.html")
    error = Page(ROOT / "404.html")
    guide = Page(ROOT / "docs" / "index.html")
    files = {"index.html", "404.html", "robots.txt", "llms.txt", "sitemap.xml", "_headers", "_redirects"}
    for page in (home, error, guide):
        for tag in ("title", "main", "h1"):
            page.one(tag)
        page.one("meta", name="description")
        page.one("meta", name="theme-color", content="#101012")
        for _, attrs in page.tags:
            url = attrs.get("src") or attrs.get("href", "")
            if url.startswith("#"):
                assert any(a.get("id") == url[1:] for _, a in page.tags), url
            elif not url.startswith("https://"):
                target = url.split("#", 1)[0]
                if target.endswith("/"):
                    target += "index.html"
                target = target.lstrip("/")
                if target:
                    files.add(target)
    error.one("meta", name="robots", content="noindex")
    assert not home.all("meta", name="robots")
    status = {"target": "_blank", "rel": "noopener", "aria-label": "System status (opens in new tab)"}
    home.one("a", href="https://epsilon.fail", **status)
    home.one("link", rel="canonical", href=BASE)
    home.one("meta", property="og:url", content=BASE)
    guide.one("link", rel="canonical", href=BASE + "docs/")
    assert not guide.all("meta", name="robots")
    assert {node["@type"] for node in home.schema} >= {"WebSite", "SoftwareApplication", "Organization"}
    for key in ("image", "image:alt", "title", "description"):
        value = home.one("meta", property="og:" + key)["content"]
        assert value and value == home.one("meta", name="twitter:" + key)["content"]
        if key == "image":
            assert value.startswith(BASE)
            files.add(value[len(BASE):])
    images = [a for a in home.all("img") if "src" in a]
    hero = images[0]
    home.one("link", rel="preload", imagesrcset=hero["srcset"], imagesizes=hero["sizes"])
    for img in images:
        assert img["alt"].strip() and int(img["width"]) > 0 and int(img["height"]) > 0
        assert img is hero or img["loading"] == "lazy"
        for candidate in img.get("srcset", "").split(","):
            if candidate:
                files.add(candidate.split()[0])
    xml = ET.parse(ROOT / "sitemap.xml")
    assert [n.text for n in xml.findall("{*}url/{*}loc")] == [BASE, BASE + "docs/"]
    originals = [BASE + a["href"] for a in home.all("a") if a.get("href", "").endswith(".jpg")]
    assert len(originals) == len(images) == 27
    assert sorted(n.text for n in xml.findall(".//{*}image/{*}loc")) == sorted(originals)
    assert "Sitemap: " + BASE + "sitemap.xml" in (ROOT / "robots.txt").read_text()
    for icon in json.loads((ROOT / "manifest.json").read_text())["icons"]:
        files.add(icon["src"].lstrip("/"))
    for name in files:
        assert (ROOT / name).is_file() and (ROOT / name).resolve().is_relative_to(ROOT), name
    return files


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--publish", action="store_true")
    args = parser.parse_args()
    assets = check()
    if args.publish:
        output = ROOT / "dist"
        if output.exists() and os.environ.get("NETLIFY") == "true":
            # Keep cached builds out of the new publish directory.
            import tempfile
            output.rename(Path(tempfile.mkdtemp(dir=ROOT)) / "previous")
        output.mkdir()
        for asset in assets:
            (output / asset).parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(ROOT / asset, output / asset)
        if os.environ.get("CONTEXT") != "production":
            with (output / "_headers").open("a") as headers:
                headers.write("/*\n  X-Robots-Tag: noindex\n")
    print(f"Verified {len(assets)} gallery files")
