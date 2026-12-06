#!/usr/bin/env python3
"""Check the mod's locale files against en_us.json.

Every locale must define exactly the reference's keys, none empty, and every
`totemcounter.*` key used in src/lib.rs must exist in the reference. Exits 1 and
lists the differences otherwise.

Run from anywhere: python3 tools/check_locales.py [lang dir]

The optional directory holds a full locale set of another profile (the `labels`
variant); its own en_us.json is the reference.
"""

import json
import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
DEFAULT_LANG = ROOT / "assets" / "totemcounter" / "lang"
LANG = pathlib.Path(sys.argv[1]).resolve() if len(sys.argv) > 1 else DEFAULT_LANG
REFERENCE = LANG / "en_us.json"
SOURCE = ROOT / "src" / "lib.rs"


def load(path):
    """Parse a JSON object and refuse duplicate keys, which json.load hides."""
    def unique(pairs):
        seen = {}
        for key, value in pairs:
            if key in seen:
                raise ValueError(f"duplicate key {key!r}")
            seen[key] = value
        return seen

    with path.open(encoding="utf-8") as handle:
        data = json.load(handle, object_pairs_hook=unique)
    if not isinstance(data, dict):
        raise ValueError("the file is not a JSON object")
    return data


def main():
    failures = []

    try:
        reference = load(REFERENCE)
    except (OSError, ValueError) as error:
        print(f"{REFERENCE}: {error}")
        return 1
    try:
        shown = LANG.relative_to(ROOT)
    except ValueError:
        shown = LANG
    print(f"lang dir: {shown}")
    print(f"reference: {REFERENCE.name} ({len(reference)} keys)")

    for path in sorted(LANG.glob("*.json")):
        name = path.name
        try:
            data = load(path)
        except (OSError, ValueError) as error:
            failures.append(f"{name}: {error}")
            continue
        missing = sorted(set(reference) - set(data))
        extra = sorted(set(data) - set(reference))
        empty = sorted(key for key, value in data.items() if not isinstance(value, str) or not value.strip())
        for key in missing:
            failures.append(f"{name}: missing {key!r}")
        for key in extra:
            failures.append(f"{name}: extra {key!r} (not in {REFERENCE.name})")
        for key in empty:
            failures.append(f"{name}: empty value for {key!r}")
        if not (missing or extra or empty):
            print(f"{name}: ok ({len(data)} keys)")

    try:
        source = SOURCE.read_text(encoding="utf-8")
    except OSError as error:
        failures.append(f"src/lib.rs: {error}")
    else:
        used = sorted(set(re.findall(r'"(totemcounter\.[^"]+)"', source)))
        undefined = [key for key in used if key not in reference]
        for key in undefined:
            failures.append(f"src/lib.rs: uses {key!r}, which {REFERENCE.name} does not define")
        if not undefined:
            print(f"src/lib.rs: {len(used)} keys used, all defined")

    if failures:
        print()
        for failure in failures:
            print(f"FAIL {failure}")
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
