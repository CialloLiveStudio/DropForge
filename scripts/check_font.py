"""Verify every UI codepoint. Use --source to extend the shipped open font subset."""
import argparse
from pathlib import Path

from fontTools import subset
from fontTools.ttLib import TTFont
from fontTools.varLib.instancer import instantiateVariableFont

ROOT = Path(__file__).resolve().parents[1]
DEST = ROOT / "godot/assets/DropForgeSansSC.ttf"


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--source", type=Path, help="Full Noto Sans SC font")
    args = parser.parse_args()
    points = set(range(32, 127))
    for path in (ROOT / "godot").rglob("*"):
        if ".godot" not in path.parts and path.suffix in {".gd", ".tscn", ".tres", ".godot"}:
            points.update(ord(c) for c in path.read_text(encoding="utf-8-sig") if ord(c) >= 128)

    if args.source:
        with TTFont(DEST) as existing:
            keep = points | existing.getBestCmap().keys()
        with TTFont(args.source) as source:
            missing = keep - source.getBestCmap().keys()
            if missing:
                parser.error("The source is missing " + ", ".join(f"U+{n:04X}" for n in sorted(missing)))
            if "fvar" in source:
                instantiateVariableFont(source, {"wght": 500}, inplace=True)
            selection = subset.Subsetter()
            selection.populate(unicodes=keep)
            selection.subset(source)
            source.save(DEST)

    with TTFont(DEST) as font:
        missing = points - font.getBestCmap().keys()
    if missing:
        print("Missing glyphs:", " ".join(f"{chr(n)} U+{n:04X}" for n in sorted(missing)))
        return 1
    print(f"Verified {len(points)} UI codepoints in {DEST.name}, 0 missing glyphs")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
