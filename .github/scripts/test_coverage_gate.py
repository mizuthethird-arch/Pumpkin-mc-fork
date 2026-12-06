"""Unit tests for the new-code coverage gate. Pure logic only: no disk, no network."""

import unittest

import coverage_gate


def lcov_for(path, hits_by_line):
    lines = [f"SF:{path}"]
    lines += [f"DA:{line},{hits}" for line, hits in sorted(hits_by_line.items())]
    lines.append("end_of_record")
    return "\n".join(lines) + "\n"


def diff_adding(path, first_line, count):
    return (
        f"diff --git a/{path} b/{path}\n"
        f"+++ b/{path}\n"
        f"@@ -0,0 +{first_line},{count} @@\n"
        + "".join(f"+line {n}\n" for n in range(first_line, first_line + count))
    )


class CoverageGateTests(unittest.TestCase):
    def test_passes_at_exactly_80_percent_of_new_lines(self):
        hits = {n: (1 if n <= 80 else 0) for n in range(1, 101)}
        result = coverage_gate.evaluate(
            lcov_for("crates/a/src/lib.rs", hits), diff_adding("crates/a/src/lib.rs", 1, 100)
        )
        self.assertTrue(result.passed)
        self.assertEqual(result.percent, 80.0)

    def test_fails_at_79_percent_of_new_lines(self):
        hits = {n: (1 if n <= 79 else 0) for n in range(1, 101)}
        result = coverage_gate.evaluate(
            lcov_for("crates/a/src/lib.rs", hits), diff_adding("crates/a/src/lib.rs", 1, 100)
        )
        self.assertFalse(result.passed)
        self.assertEqual(result.percent, 79.0)

    def test_only_added_lines_are_counted(self):
        # Line 1 is untouched and unhit; only line 2 was added and it is hit.
        result = coverage_gate.evaluate(
            lcov_for("crates/a/src/lib.rs", {1: 0, 2: 3}), diff_adding("crates/a/src/lib.rs", 2, 1)
        )
        self.assertTrue(result.passed)
        self.assertEqual(result.total, 1)

    def test_added_lines_not_instrumented_are_ignored(self):
        # Line 5 was added but has no DA record (comment or blank): it is not counted.
        result = coverage_gate.evaluate(
            lcov_for("crates/a/src/lib.rs", {4: 1}), diff_adding("crates/a/src/lib.rs", 4, 2)
        )
        self.assertEqual(result.total, 1)
        self.assertTrue(result.passed)

    def test_excluded_generated_code_is_not_gated(self):
        result = coverage_gate.evaluate(
            lcov_for("crates/pumpkin-data/src/generated/x.rs", {1: 0}),
            diff_adding("crates/pumpkin-data/src/generated/x.rs", 1, 1),
        )
        self.assertEqual(result.total, 0)
        self.assertTrue(result.passed)

    def test_no_added_instrumented_lines_passes(self):
        result = coverage_gate.evaluate("", "")
        self.assertEqual(result.total, 0)
        self.assertTrue(result.passed)


if __name__ == "__main__":
    unittest.main()
