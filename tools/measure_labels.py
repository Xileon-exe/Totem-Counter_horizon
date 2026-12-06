#!/usr/bin/env python3
"""Measure the labels profile's setting labels.

The client splits a tooltip at 170 px (`Measure::split(..., 170)`); a setting's
row is a 310 px button (2 px margin, so 306 px of text) that scrolls a wider
label. Widths here are a character-count estimate at 6 px per character, with
24 px added for the ": value" the row appends, so treat them as probable, not
exact.

Usage: python3 tools/measure_labels.py [lang dir]
"""

import json
import math
import pathlib
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
LANG = pathlib.Path(sys.argv[1]).resolve() if len(sys.argv) > 1 else ROOT / "variants" / "labels" / "lang"
TOOLTIP_PX = 170
ROW_PX = 306
VALUE_PX = 24
PX_PER_CHAR = 6.0

LABEL_KEYS = (
    "totemcounter.config.display.enabled",
    "totemcounter.config.display.x",
    "totemcounter.config.display.y",
    "totemcounter.config.display.defaultTotem",
    "totemcounter.config.colors",
    "totemcounter.config.display.outlineThickness",
    "totemcounter.config.display.coloredXpBar",
    "totemcounter.config.display.alwaysShowBar",
    "totemcounter.config.display.showPopCounter",
    "totemcounter.config.pop.enabled",
    "totemcounter.config.pop.separator",
    "totemcounter.config.pop.colors",
)


def main() -> int:
    for locale in ("en_us", "de_de", "fr_fr"):
        entries = json.loads((LANG / f"{locale}.json").read_text(encoding="utf-8"))
        print(f"== {locale} ==")
        over_tooltip = 0
        over_row = 0
        for key in LABEL_KEYS:
            text = entries[key]
            label_px = math.ceil(len(text) * PX_PER_CHAR)
            row_px = label_px + VALUE_PX
            flags = []
            if label_px > TOOLTIP_PX:
                over_tooltip += 1
                flags.append(">170")
            if row_px > ROW_PX:
                over_row += 1
                flags.append(">306")
            print(f"{len(text):3d} chars  {label_px:4d} px  {row_px:4d} px+value  {' '.join(flags):9s} {key}: {text}")
        print(f"-- {over_tooltip}/12 over 170 px, {over_row}/12 over 306 px including the value")
        print()
    return 0


if __name__ == "__main__":
    sys.exit(main())
