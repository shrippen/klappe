#!/usr/bin/env python3
# /// script
# dependencies = ["pyyaml"]
# ///
"""Loads the exports a test wrote with PyYAML, as the VFX pipeline does (Lastenheft, Abnahme).

Usage: EXPORT_DIR=<dir> cargo test -p klappe-datenblatt -- --ignored
       pipx run scripts/check-take-yaml.py <dir>
Checks schema 3: the fixed keys of 6.1 are there, free text loads as text (YAML 1.1 turns
`no`, `1:30` or a date into other types), focus loads as numbers with their unit and ∞ as
infinity (`far.yaml`).
"""
import glob
import sys
import zipfile

import yaml

FIXED_KEYS = ["schema", "klappe", "shot", "drehtag", "uhrzeit", "splat", "hero", "witness"]
UNITS = ("m", "ft")


def check_focus(name, focus):
    """Numbers (or nothing) with their unit; ∞ as infinity in far.yaml."""
    if focus["einheit"] not in UNITS:
        sys.exit(f"{name}: fokus.einheit {focus['einheit']!r}")
    for value in (focus["start"], focus["ende"]):
        if not (value is None or isinstance(value, (int, float))):
            sys.exit(f"{name}: focus {value!r} loads as {type(value).__name__}")
    if name.endswith("far.yaml") and focus["ende"] != float("inf"):
        sys.exit(f"{name}: ∞ loads as {focus['ende']!r}")


def check_take(name, doc):
    for key in FIXED_KEYS:
        if key not in doc:
            sys.exit(f"{name}: key {key} missing")
    if doc["schema"] != 3:
        sys.exit(f"{name}: schema {doc['schema']!r}")
    for group in ("hero", "witness"):
        if "datei" not in doc[group] or doc[group]["datei"] is not None:
            sys.exit(f"{name}: {group}.datei must be null")

    for item in doc.get("filter") or []:
        strength = item["staerke"]
        if not isinstance(item["name"], str) or not (strength is None or isinstance(strength, str)):
            sys.exit(f"{name}: filter {item!r} does not load as name and text")

    check_focus(name, doc["fokus"])

    texts = [
        doc["klappe"]["bild"],
        doc["klappe"]["einstellung"],
        doc["hero"]["shutter"],
    ]
    if "farbraum" in doc["hero"]:
        texts.append(doc["hero"]["farbraum"])
    for value in texts:
        if not isinstance(value, str):
            sys.exit(f"{name}: {value!r} loads as {type(value).__name__}")


def main():
    folder = sys.argv[1]
    files = glob.glob(f"{folder}/*.yaml")
    if not files:
        sys.exit(f"no take.yaml in {folder}")

    for path in files:
        with open(path, encoding="utf-8") as f:
            check_take(path, yaml.safe_load(f))

    with zipfile.ZipFile(f"{folder}/day.zip") as zf:
        bad = zf.testzip()
        if bad:
            sys.exit(f"day.zip: broken entry {bad}")
        names = zf.namelist()
        for name in names:
            if name.endswith("take.yaml"):
                check_take(name, yaml.safe_load(zf.read(name)))
            elif name.endswith((".yaml")):
                yaml.safe_load(zf.read(name))
        for needed in ("drehtag.yaml", "datenblatt.json", "takes.csv"):
            if not any(n.endswith("/" + needed) for n in names):
                sys.exit(f"day.zip: {needed} missing")

    print(f"check-take-yaml: {len(files)} files and day.zip load")


if __name__ == "__main__":
    main()
