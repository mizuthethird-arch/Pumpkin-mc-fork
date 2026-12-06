import unittest

from check_walkthrough import missing_headings


class MissingHeadingsTest(unittest.TestCase):
    def test_all_headings_present(self):
        text = "# P00\n\n## What was done\n\n## How to test in game\n\n## Evidence\n"
        self.assertEqual(missing_headings(text), [])

    def test_reports_each_missing_heading(self):
        text = "## What was done\n"
        self.assertEqual(missing_headings(text), ["How to test in game", "Evidence"])

    def test_heading_level_is_ignored(self):
        text = "### What was done\n#### How to test in game\n## Evidence\n"
        self.assertEqual(missing_headings(text), [])


if __name__ == "__main__":
    unittest.main()
