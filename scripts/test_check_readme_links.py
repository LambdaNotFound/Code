#!/usr/bin/env python3
"""Tests for check_readme_links.py. Run: python3 scripts/test_check_readme_links.py"""

import tempfile
import unittest
from pathlib import Path

from check_readme_links import HEADER, check

LC = "[LeetCode](https://leetcode.com/problems/two-sum/)"
GO = "[array/two_sum.go](go/dsa/array/two_sum.go#L3)"
PY = "[array/two_sum.py](python/dsa/array/two_sum.py#L2)"


def row(*cells):
    return "| " + " | ".join(cells) + " |"


class CheckReadmeLinks(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.repo = Path(tmp.name)
        self.write("go/dsa/array/two_sum.go", "package array\n\n// 1. Two Sum\nfunc twoSum() {}\n")
        self.write("python/dsa/array/two_sum.py", "\n# 1. Two Sum\nclass Solution: ...\n")
        self.write("rust/dsa/array/two_sum.rs", "pub struct Solution;\n")

    def write(self, rel, text):
        path = self.repo / rel
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(text, encoding="utf-8")

    def errors(self, *rows):
        text = "\n".join(["# LeetCode Solutions", "", HEADER, "|---|---|---|---|---|---|", *rows, ""])
        return [message for _, message in check(text, self.repo)]

    def assertOneError(self, r, fragment):
        errors = self.errors(r)
        self.assertEqual(len(errors), 1, errors)
        self.assertIn(fragment, errors[0])

    def test_valid_rows(self):
        self.assertEqual(self.errors(row("Array", "1. Two Sum", LC, GO, PY, "")), [])

    def test_line_one_needs_no_number(self):
        rs = "[array/two_sum.rs](rust/dsa/array/two_sum.rs#L1)"
        self.assertEqual(self.errors(row("Array", "1. Two Sum", LC, "", "", rs)), [])

    def test_stray_pipe_shifts_a_link_into_the_next_column(self):
        # "GO || PY" leaves six cells, but the Python link lands in the Rust column.
        self.assertOneError("| Array | 1. Two Sum | " + LC + " | " + GO + " || " + PY + " |", "not a .rs file under rust/")

    def test_wrong_cell_count(self):
        self.assertOneError(row("Array", "1. Two Sum", LC, GO, PY, "", ""), "7 cells, not 6")
        self.assertOneError(row("Array", "1. Two Sum", LC, GO, PY), "5 cells, not 6")

    def test_no_problem_number(self):
        self.assertOneError(row("Array", "Two Sum", LC, GO, "", ""), "no 'N. ' number")

    def test_bad_leetcode_cell(self):
        self.assertOneError(row("Array", "1. Two Sum", "[LeetCode](https://leetcode.com/two-sum)", GO, "", ""), "LeetCode cell")

    def test_no_source(self):
        self.assertOneError(row("Array", "1. Two Sum", LC, "", "", ""), "no source cell")

    def test_link_in_wrong_column(self):
        self.assertOneError(row("Array", "1. Two Sum", LC, PY, "", ""), "not a .go file under go/")

    def test_two_links_in_one_cell(self):
        self.assertOneError(row("Array", "1. Two Sum", LC, GO + ", " + GO, "", ""), "not one [text](path#Ln) link")

    def test_link_text_mismatch(self):
        go = "[array/other.go](go/dsa/array/two_sum.go#L3)"
        self.assertOneError(row("Array", "1. Two Sum", LC, go, "", ""), "is not the end of its path")

    def test_no_anchor(self):
        self.assertOneError(row("Array", "1. Two Sum", LC, "[array/two_sum.go](go/dsa/array/two_sum.go)", "", ""), "no #L line")

    def test_missing_file(self):
        self.assertOneError(row("Array", "1. Two Sum", LC, "[array/gone.go](go/dsa/array/gone.go#L3)", "", ""), "no such file")

    def test_line_past_end(self):
        self.assertOneError(row("Array", "1. Two Sum", LC, "[array/two_sum.go](go/dsa/array/two_sum.go#L40)", "", ""), "the file has")

    def test_moved_anchor(self):
        # Line 4 is the func; the header comment with "1." is on line 3.
        self.assertOneError(row("Array", "1. Two Sum", LC, "[array/two_sum.go](go/dsa/array/two_sum.go#L4)", "", ""), "did the anchor move?")

    def test_number_must_not_match_inside_another(self):
        self.write("go/dsa/array/two_sum.go", "package array\n\n// 15. 3Sum\n")
        self.assertOneError(row("Array", "1. Two Sum", LC, GO, "", ""), "did the anchor move?")

    def test_anchor_window_is_three_lines(self):
        self.write("go/dsa/array/two_sum.go", "package array\n\n/**\n *\n * 1. Two Sum\n")
        self.assertEqual(self.errors(row("Array", "1. Two Sum", LC, GO, "", "")), [])
        self.write("go/dsa/array/two_sum.go", "package array\n\n/**\n *\n *\n * 1. Two Sum\n")
        self.assertOneError(row("Array", "1. Two Sum", LC, GO, "", ""), "did the anchor move?")

    def test_no_table(self):
        self.assertEqual(
            [m for _, m in check("# LeetCode Solutions\n\n| Tag | Name |\n", self.repo)],
            ["found no problem table; was its header row changed?"],
        )


if __name__ == "__main__":
    unittest.main()
