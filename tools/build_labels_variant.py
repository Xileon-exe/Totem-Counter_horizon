#!/usr/bin/env python3
"""Build the `labels` test package: same mod, same wasm, explained setting labels.

Profile `labels`
  - locales: `variants/labels/lang/` (short label + " — " + a 4-5 word hint)
  - package manifest marker: `[properties] label_profile = "explained"`
  - output: `dist/TotemCounter-<version>-labels.hmod`

Only the three locale files are staged while the build runs; the project

manifest is never modified, so the build cache and the normal package are left
alone. The marker is added to the package's own `horizon-mod.toml` after the
build. The normal locales are restored byte for byte in a `finally`, with an
on-disk backup that `--restore` can recover after an interrupted run.

The wasm is built from the same source as the normal package and must come out
byte-identical: only the label text and the manifest marker differ.

Usage: python3 tools/build_labels_variant.py [--restore]
"""

import hashlib
import json
import os
import re
import shutil
import subprocess
import sys
import zipfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
LANG = ROOT / "assets" / "totemcounter" / "lang"
VARIANT = ROOT / "variants" / "labels" / "lang"
MANIFEST = ROOT / "horizon-mod.toml"
BUILD = ROOT / "target" / "horizon-mod" / "totemcounter.hmod"
DIST = ROOT / "dist"
BACKUP = ROOT / "target" / "labels-backup"
STAGED = BACKUP / ".staged"
LOCALES = ("en_us", "de_de", "fr_fr")
PROPERTY = 'label_profile = "explained"'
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


def digest(data: bytes) -> str:
    return hashlib.sha256(data).hexdigest()


def fail(message: str) -> "NoReturn":
    raise SystemExit(f"error: {message}")


def restore() -> bool:
    """Put the normal locales back from the on-disk backup, if one is staged."""
    if not STAGED.is_file():
        return False
    for locale in LOCALES:
        (LANG / f"{locale}.json").write_bytes((BACKUP / f"{locale}.json").read_bytes())
    STAGED.unlink()
    return True


def tool() -> str:
    candidates = (
        os.environ.get("CARGO_HORIZON_MOD"),
        shutil.which("cargo-horizon-mod"),
        str(Path.home() / ".cargo" / "bin" / "cargo-horizon-mod.exe"),
    )
    for candidate in candidates:
        if candidate and Path(candidate).is_file():
            return candidate
    fail("cargo-horizon-mod not found; set CARGO_HORIZON_MOD to its path")


def version() -> str:
    match = re.search(r'(?m)^version = "([^"]+)"$', MANIFEST.read_text(encoding="utf-8"))
    if not match:
        fail("no version in horizon-mod.toml")
    return match.group(1)


def normal_wasm() -> bytes | None:
    for package in (DIST / f"TotemCounter-{version()}.hmod", BUILD):
        if package.is_file():
            with zipfile.ZipFile(package) as archive:
                return archive.read("mod.wasm")
    return None


def add_property(package: Path) -> None:
    """Add the profile marker to the package's manifest, keeping its wasm entry."""
    temporary = package.with_name(package.name + ".tmp")
    with zipfile.ZipFile(package) as source, zipfile.ZipFile(temporary, "w") as target:
        for item in source.infolist():
            data = source.read(item.filename)
            if item.filename == "horizon-mod.toml":
                text = data.decode("utf-8")
                if PROPERTY in text:
                    fail("the package already carries the labels marker")
                marked, count = re.subn(
                    r"(?m)^\[wasm\]$",
                    f"[properties]\n{PROPERTY}\n\n[wasm]",
                    text,
                    count=1,
                )
                if count != 1:
                    fail("the package manifest has no [wasm] table")
                data = marked.encode("utf-8")
            target.writestr(item, data)
    temporary.replace(package)


def verify(package: Path, expected_wasm: bytes | None) -> str:
    with zipfile.ZipFile(package) as archive:
        manifest = archive.read("horizon-mod.toml").decode("utf-8")
        wasm = archive.read("mod.wasm")
        sha = hashlib.sha512(wasm).hexdigest()
        if f'sha512 = "{sha}"' not in manifest:
            fail("the package manifest's sha512 does not match its mod.wasm")
        if 'id = "totemcounter"' not in manifest:
            fail("the variant lost the totemcounter id")
        if PROPERTY not in manifest:
            fail(f"the package manifest is missing {PROPERTY!r}")
        if expected_wasm is not None and wasm != expected_wasm:
            fail("the variant's wasm differs from the normal package's")
        for locale in LOCALES:
            entries = json.loads(
                archive.read(f"assets/totemcounter/lang/{locale}.json").decode("utf-8")
            )
            expected = json.loads((VARIANT / f"{locale}.json").read_text(encoding="utf-8"))
            for key in LABEL_KEYS:
                if entries.get(key) != expected[key]:
                    fail(f"{locale}: {key} is not the explained label")
    return digest(package.read_bytes())


def main() -> int:
    if "--restore" in sys.argv:
        print("normal locales restored" if restore() else "nothing was staged")
        return 0
    if restore():
        print("recovered an interrupted run; normal locales restored")

    for locale in LOCALES:
        if not (VARIANT / f"{locale}.json").is_file():
            fail(f"missing variant locale {locale}")
    subprocess.run(
        [sys.executable, str(ROOT / "tools" / "check_locales.py"), str(VARIANT)],
        check=True,
    )

    checked = version()
    BACKUP.mkdir(parents=True, exist_ok=True)
    for locale in LOCALES:
        (BACKUP / f"{locale}.json").write_bytes((LANG / f"{locale}.json").read_bytes())
    STAGED.write_text("labels\n", encoding="utf-8")

    try:
        for locale in LOCALES:
            shutil.copyfile(VARIANT / f"{locale}.json", LANG / f"{locale}.json")
        subprocess.run([tool(), "build", "--wasm"], cwd=ROOT, check=True)
        if not BUILD.is_file():
            fail("the build produced no .hmod")
        DIST.mkdir(exist_ok=True)
        target = DIST / f"TotemCounter-{checked}-labels.hmod"
        shutil.copyfile(BUILD, target)
        add_property(target)
        sha256 = verify(target, normal_wasm())
    finally:
        restore()

    print()
    print(f"profile: labels ({PROPERTY})")
    print(f"package: {target}")
    print(f"sha256:  {sha256}")
    print("normal locales: restored byte for byte")
    return 0


if __name__ == "__main__":
    sys.exit(main())
