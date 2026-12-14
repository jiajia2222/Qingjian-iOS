#!/usr/bin/env python3
"""Stage checksum-verified upstream data and licensed Emoji tables for the iOS app bundle."""

from __future__ import annotations

import shutil
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
GENERATED = ROOT / "data/generated"
EMOJI = ROOT / "assets/emoji"
DESTINATION = ROOT / "apps/ios/Resources/Data"


def main() -> None:
    if not (GENERATED / "dict.qj").is_file():
        raise SystemExit("data/generated/dict.qj is missing; run tools/release/data-fetch.sh first")
    DESTINATION.mkdir(parents=True, exist_ok=True)
    for source in GENERATED.rglob("*"):
        if source.is_file():
            target = DESTINATION / source.relative_to(GENERATED)
            target.parent.mkdir(parents=True, exist_ok=True)
            shutil.copy2(source, target)
    for name in ("emoji-zh.tsv", "emoji-en.tsv", "LICENSE-unicode.txt"):
        source = EMOJI / name
        if source.is_file():
            shutil.copy2(source, DESTINATION / name)
    if not (DESTINATION / "dict.qj").is_file():
        raise SystemExit("iOS resource staging did not produce dict.qj")


if __name__ == "__main__":
    main()
