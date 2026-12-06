"""New-code coverage gate.

Reads an lcov file and a `git diff -U0` text, counts only the lines this change
added, and fails when their line coverage is below the threshold.

Usage (from the repo root):
    python3 .github/scripts/coverage_gate.py --lcov lcov.info --diff changes.diff
"""

import argparse
import re
import sys
from dataclasses import dataclass

THRESHOLD = 80.0

# Generated code is not written by hand, so it is not gated.
# pumpkin-data writes its sources from build.rs and codegen.
EXCLUDED_PREFIXES = (
    "crates/pumpkin-data/src/generated/",
    "crates/pumpkin-data/src/blocks.rs",
    "crates/pumpkin-data/src/block_state.rs",
    "crates/pumpkin-data/src/fluid.rs",
)

HUNK_RE = re.compile(r"^@@ -\S+ \+(\d+)(?:,\d+)? @@")


@dataclass
class GateResult:
    covered: int
    total: int
    percent: float
    passed: bool


def parse_lcov(text):
    """Return {path: {line: hits}} from the DA records of an lcov file."""
    files = {}
    current = None
    for raw in text.splitlines():
        if raw.startswith("SF:"):
            current = files.setdefault(raw[3:], {})
        elif raw.startswith("DA:") and current is not None:
            line, hits = raw[3:].split(",")[:2]
            current[int(line)] = int(hits)
    return files


def parse_added_lines(diff_text):
    """Return {path: set(new line numbers)} for every line the diff adds."""
    added = {}
    path = None
    line_no = 0
    for raw in diff_text.splitlines():
        if raw.startswith("+++ "):
            path = raw[6:] if raw.startswith("+++ b/") else None
            continue
        hunk = HUNK_RE.match(raw)
        if hunk:
            line_no = int(hunk.group(1))
            continue
        if path and raw.startswith("+") and not raw.startswith("+++"):
            added.setdefault(path, set()).add(line_no)
            line_no += 1
    return added


def evaluate(lcov_text, diff_text, threshold=THRESHOLD, excluded_prefixes=EXCLUDED_PREFIXES):
    """Count covered and total instrumented lines among the lines this change added."""
    lcov = parse_lcov(lcov_text)
    added = parse_added_lines(diff_text)
    covered = total = 0
    for path, new_lines in added.items():
        if path.startswith(excluded_prefixes):
            continue
        hits = lcov.get(path, {})
        for line in new_lines & hits.keys():
            total += 1
            if hits[line] > 0:
                covered += 1
    percent = 100.0 * covered / total if total else 100.0
    return GateResult(covered, total, percent, percent >= threshold)


def main(argv):
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--lcov", required=True)
    parser.add_argument("--diff", required=True)
    parser.add_argument("--threshold", type=float, default=THRESHOLD)
    args = parser.parse_args(argv)
    with open(args.lcov, encoding="utf-8") as f:
        lcov_text = f.read()
    with open(args.diff, encoding="utf-8") as f:
        diff_text = f.read()
    result = evaluate(lcov_text, diff_text, args.threshold)
    status = "PASS" if result.passed else "FAIL"
    print(f"{status}: new-code line coverage {result.percent:.2f}% "
          f"({result.covered}/{result.total} lines, threshold {args.threshold:.0f}%)")
    return 0 if result.passed else 1


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
