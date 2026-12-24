"""Encode missing or outdated AVIF copies of the gallery previews. Requires Pillow."""

from pathlib import Path

from PIL import Image

ROOT = Path(__file__).resolve().parents[1]

if __name__ == "__main__":
    for series in ("noir", "folio"):
        for path in sorted((ROOT / "docs/images" / series).glob("*.jpg")):
            copy = path.with_suffix(".avif")
            if (
                copy.exists()
                and copy.stat().st_size
                and copy.stat().st_mtime >= path.stat().st_mtime
            ):
                continue
            part = copy.with_suffix(".part")
            with Image.open(path) as image:
                image.save(part, "AVIF", quality=60, speed=6)
            part.replace(copy)
            print(copy.relative_to(ROOT), path.stat().st_size, copy.stat().st_size)
