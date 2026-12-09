"""Download a freely licensed image for every animal, with its credits.

For each animal this asks Wikipedia for the lead image of the species' article
(free licences only), reads the file's author and licence from Wikimedia
Commons, keeps it only if the licence is CC0, public domain, CC BY or CC BY-SA,
and saves a small (250px) and a large (500px) copy in static/animals/.
It then writes src/images.rs, which builds the images into the program
together with their credits.

Usage:
    curl -s http://localhost:8080/api/animals > animals.json
    python tools/fetch_images.py animals.json

Animals without a suitable image are listed at the end; the site shows a
placeholder for them. To swap an image, add the animal's slug and a
"File:..." title to OVERRIDES and run the script again.
"""

import html
import json
import re
import sys
import time
import urllib.error
import urllib.parse
import urllib.request
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
OUT_DIR = ROOT / "static" / "animals"
RUST_OUT = ROOT / "src" / "images.rs"
API = "https://en.wikipedia.org/w/api.php"
# Wikimedia asks automated clients to identify themselves.
USER_AGENT = "animal-classifier-image-fetch/1.0 (educational open-source project)"
SIZES = {"small": 250, "large": 500}
FREE = ("cc0", "cc by", "cc-by", "public domain", "pd")
NOT_FREE = ("nc", "nd")

# slug -> "File:..." to use instead of the article's lead image.
OVERRIDES: dict[str, str] = {}


def get(url: str) -> bytes:
    """Fetch a URL, waiting and retrying when Wikimedia asks us to slow down."""
    req = urllib.request.Request(url, headers={"User-Agent": USER_AGENT})
    for attempt in range(6):
        try:
            with urllib.request.urlopen(req, timeout=30) as r:
                return r.read()
        except urllib.error.HTTPError as e:
            if e.code not in (429, 503) or attempt == 5:
                raise
            wait = int(e.headers.get("Retry-After") or 0) or 10 * (attempt + 1)
            print(f"     (rate limited, waiting {wait}s)")
            time.sleep(wait)
    raise RuntimeError("unreachable")


def api(**params) -> dict:
    params |= {"format": "json", "formatversion": "2"}
    time.sleep(1.0)  # be polite
    return json.loads(get(API + "?" + urllib.parse.urlencode(params)))


def lead_image(title: str) -> str | None:
    """The article's main image, if it is freely licensed."""
    data = api(action="query", prop="pageimages", piprop="name", pilicense="free", titles=title, redirects=1)
    for page in data.get("query", {}).get("pages", []):
        if page.get("pageimage"):
            return "File:" + page["pageimage"]
    return None


def plain(value: str) -> str:
    """HTML from Commons metadata as one line of plain text."""
    text = html.unescape(re.sub(r"<[^>]+>", " ", value or ""))
    return re.sub(r"\s+", " ", text).strip()


def info(file_title: str, width: int) -> dict | None:
    data = api(action="query", prop="imageinfo", titles=file_title, iiprop="url|extmetadata|mime", iiurlwidth=width)
    pages = data.get("query", {}).get("pages", [])
    if not pages or "imageinfo" not in pages[0]:
        return None
    return pages[0]["imageinfo"][0]


def is_free(licence: str) -> bool:
    l = licence.lower()
    return l.startswith(FREE) and not any(f"-{x}" in l or f" {x}" in l for x in NOT_FREE)


def rust_str(s: str) -> str:
    return '"' + s.replace("\\", "\\\\").replace('"', '\\"') + '"'


def main() -> None:
    sys.stdout.reconfigure(encoding="utf-8")  # file names and authors aren't all ASCII
    animals = json.loads(Path(sys.argv[1]).read_text(encoding="utf-8"))
    OUT_DIR.mkdir(parents=True, exist_ok=True)
    found, missing = [], []

    for a in animals:
        slug, name, species = a["slug"], a["common_name"], a["taxonomy"]["species"]
        title = OVERRIDES.get(slug) or lead_image(species) or lead_image(name)
        if not title:
            missing.append((name, "no free lead image"))
            continue
        meta = info(title, SIZES["small"])
        ext = meta and meta.get("extmetadata", {})
        licence = plain(ext.get("LicenseShortName", {}).get("value", "")) if ext else ""
        if not meta or not is_free(licence):
            missing.append((name, f"licence not accepted: {licence or 'unknown'}"))
            continue

        files = {}
        for size, width in SIZES.items():
            existing = list(OUT_DIR.glob(f"{slug}-{width}.*"))
            if existing:
                files[size] = existing[0].name
                continue
            m = meta if size == "small" else info(title, width)
            url = m["thumburl"] if m and "thumburl" in m else meta["url"]
            suffix = Path(urllib.parse.urlparse(url).path).suffix.lower().replace(".jpeg", ".jpg")
            fname = f"{slug}-{width}{suffix}"
            path = OUT_DIR / fname
            if not path.exists():  # already downloaded on an earlier run
                path.write_bytes(get(url))
                time.sleep(1.5)
            files[size] = fname

        author = plain(ext.get("Artist", {}).get("value", "")) or plain(ext.get("Credit", {}).get("value", ""))
        found.append(
            {
                "slug": slug,
                "small": files["small"],
                "large": files["large"],
                "title": title,
                "author": (author or "Unknown author")[:120],
                "license": licence,
                "license_url": ext.get("LicenseUrl", {}).get("value", ""),
                "source_url": meta["descriptionurl"],
            }
        )
        print(f"ok   {name}: {title} ({licence})")

    write_rust(found)
    print(f"\n{len(found)} images saved, {len(missing)} without one:")
    for name, why in missing:
        print(f"  - {name}: {why}")


def write_rust(images: list[dict]) -> None:
    mime = {".jpg": "image/jpeg", ".png": "image/png", ".gif": "image/gif", ".webp": "image/webp"}
    entries = "\n".join(
        "    Image {\n"
        + "".join(f"        {k}: {rust_str(img[k])},\n" for k in ("slug", "small", "large", "title", "author", "license", "license_url", "source_url"))
        + "    },"
        for img in images
    )
    arms = "\n".join(
        f'        {rust_str(img[k])} => Some((include_bytes!("../static/animals/{img[k]}"), {rust_str(mime[Path(img[k]).suffix])})),'
        for img in images
        for k in ("small", "large")
    )
    RUST_OUT.write_text(
        f"""//! Animal images and their credits, built into the program.
//!
//! Generated by `tools/fetch_images.py` from Wikimedia Commons: re-run it
//! rather than editing this file by hand. Every image is CC0, public domain,
//! CC BY or CC BY-SA, and is shown with its author and licence.

/// One animal's image: a 250px copy for cards and a 500px copy for its page.
#[derive(serde::Serialize, Debug)]
pub struct Image {{
    pub slug: &'static str,
    pub small: &'static str,
    pub large: &'static str,
    /// The file's title on Wikimedia Commons, e.g. "File:Lion.jpg".
    pub title: &'static str,
    pub author: &'static str,
    pub license: &'static str,
    /// Empty for public-domain images that have no licence page.
    pub license_url: &'static str,
    pub source_url: &'static str,
}}

pub static IMAGES: &[Image] = &[
{entries}
];

/// The image for an animal's slug, if it has one.
pub fn for_slug(slug: &str) -> Option<&'static Image> {{
    IMAGES.iter().find(|i| i.slug == slug)
}}

/// An image file's bytes and content type, by file name.
pub fn file(name: &str) -> Option<(&'static [u8], &'static str)> {{
    match name {{
{arms}
        _ => None,
    }}
}}
""",
        encoding="utf-8",
    )


if __name__ == "__main__":
    main()
