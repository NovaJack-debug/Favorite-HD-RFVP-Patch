"""Rebuild the RFVP 1.22 JP executable's four embedded TrueType resources.

Usage: python fix-fonts.py input.exe upstream-fonts-directory output.exe
Requires fontTools. No instruction or data offsets in the executable move.
"""
from hashlib import sha256
from io import BytesIO
from pathlib import Path
import sys
import unicodedata

from fontTools.ttLib import TTFont

EXPECTED = "9aeaac5b7f7346b8cefee80ba509f43c13a1417eab5d5f6bddfca117132254bd"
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
    if sys.argv[1:2] == ["--source"]:
        src, dest = map(Path, sys.argv[2:])
        dest.mkdir(parents=True, exist_ok=True)
        for face in FACES:
            replacement, removed = repair((src / face).read_bytes())
            (dest / face).write_bytes(replacement)
            print(face, "empty letter mappings removed:", len(removed))
        return
    src, font_dir, dest = map(Path, sys.argv[1:])
    exe = bytearray(src.read_bytes())
    if sha256(exe).hexdigest() != EXPECTED:
        raise ValueError("expected the unmodified 1.22 JP release")
    for face in FACES:
        raw = (font_dir / face).read_bytes()
        start = exe.find(raw)
        if start < 0 or exe.find(raw, start + 1) >= 0:
            raise ValueError("font resource mismatch: " + face)
        replacement, removed = repair(raw)
        exe[start:start+len(raw)] = replacement
        print(face, "empty letter mappings removed:", len(removed))
    dest.write_bytes(exe)


if __name__ == "__main__":
    main()
