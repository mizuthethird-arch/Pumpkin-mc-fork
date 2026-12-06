#!/usr/bin/env python3
"""Fail unless a phase walkthrough file has the required sections."""

import sys
from pathlib import Path

REQUIRED_HEADINGS = ("What was done", "How to test in game", "Evidence")
DEFAULT_PATH = "docs/walkthroughs/P00.md"


def missing_headings(text: str) -> list[str]:
    found = {line.lstrip("#").strip() for line in text.splitlines() if line.startswith("#")}
    return [heading for heading in REQUIRED_HEADINGS if heading not in found]


def main(argv: list[str]) -> int:
    path = Path(argv[1] if len(argv) > 1 else DEFAULT_PATH)
    if not path.is_file():
        print(f"missing walkthrough: {path}", file=sys.stderr)
        return 1
    missing = missing_headings(path.read_text(encoding="utf-8"))
    if missing:
        print(f"{path}: missing headings: {', '.join(missing)}", file=sys.stderr)
        return 1
    print(f"{path}: all required headings present")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
