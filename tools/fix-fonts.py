"""Repair the four embedded RFVP fonts in an isolated build tree."""
import argparse
from io import BytesIO
from pathlib import Path
import unicodedata

from fontTools.ttLib import TTFont

FACES = ("MSGOTHIC.TTF", "MSMINCHO.TTF", "MS-PGothic.ttf", "MS-PMincho-2.ttf")


def repair(raw):
    font = TTFont(BytesIO(raw), recalcTimestamp=False)
    glyf = font["glyf"]
    # A mapped glyph with advance but no outline bypasses RFVP's fallback.
    # Preserve whitespace, format controls, variation selectors and other
    # intentionally invisible marks. Handle visible letters across scripts.
    removed = set()
    for table in font["cmap"].tables:
        if not table.isUnicode() or table.format == 14:
            continue
        for cp, name in list(table.cmap.items()):
            if unicodedata.category(chr(cp)).startswith("L") and glyf[name].numberOfContours == 0:
                del table.cmap[cp]
                removed.add(cp)
    if not removed:
        return raw, removed
    # ab_glyph rasterizes outlines. Bitmap strikes are unused by this renderer.
    for tag in ("DSIG", "EBDT", "EBLC", "EBSC"):
        if tag in font:
            del font[tag]
    out = BytesIO()
    font.save(out)
    data = out.getvalue()
    if len(data) > len(raw):
        raise ValueError("updated font exceeds its original resource")
    updated = TTFont(BytesIO(data))
    for t in updated["cmap"].tables:
        if t.isUnicode() and t.format != 14:
            assert all(glyf[g].numberOfContours != 0 for c, g in t.cmap.items()
                       if unicodedata.category(chr(c)).startswith("L"))
    return data.ljust(len(raw), b"\0"), removed


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--source", type=Path, required=True)
    parser.add_argument("destination", type=Path)
    args = parser.parse_args()
    if args.source.resolve() == args.destination.resolve():
        parser.error("use a separate output directory")
    args.destination.mkdir(parents=True, exist_ok=True)
    for face in FACES:
        replacement, removed = repair((args.source / face).read_bytes())
        (args.destination / face).write_bytes(replacement)
        print(face, "empty letter mappings removed:", len(removed))


if __name__ == "__main__":
    main()
