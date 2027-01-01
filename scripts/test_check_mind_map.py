#!/usr/bin/env python3
"""Tests for check_mind_map.py. Run: python3 scripts/test_check_mind_map.py"""

import unittest

from check_mind_map import check

README = "\n".join([
    "| Problem Tag | Problem Name | LeetCode Link | Go Source | Python Source | Rust Source |",
    "|---|---|---|---|---|---|",
    "| Array | 56. Merge Intervals | x | x |  |  |",
    "| Array | 57. Insert Interval | x | x |  |  |",
    "| String | 5. Longest Palindromic Substring | x | x |  |  |",
])


def block(body):
    return "```mermaid\n---\nconfig:\n  mindmap:\n    maxNodeWidth: 340\n---\nmindmap\n  root((DSA))\n" + body + "\n```"


OVERVIEW = '    Arrays and strings\n      ["`Array · 2\nString · 1`"]'
FAMILY = ('    Array\n      ["`**Merge intervals**\n56 Merge Intervals\n57 Insert Interval`"]\n'
          '    String\n      ["`**Expand around centres**\n5 Longest Palindrome`"]')


def mind_map(overview=OVERVIEW, family=FAMILY):
    return "# DSA mind map\n\n" + block(overview) + "\n\n## Family\n\n" + block(family) + "\n"


class CheckMindMap(unittest.TestCase):
    def test_valid_map(self):
        self.assertEqual(check(README, mind_map()), [])

    def test_problem_missing_from_the_map(self):
        readme = README + "\n| Array | 41. First Missing Positive | x | x |  |  |"
        self.assertEqual(check(readme, mind_map()), ["41 is in README.md but not in the map"])

    def test_problem_missing_from_the_readme(self):
        family = FAMILY.replace("57 Insert Interval", "57 Insert Interval\n41 First Missing")
        self.assertEqual(check(README, mind_map(family=family)), [
            "41 is in the map but not in README.md",
            "the overview counts 2 under 'Array', but its branches list 3",
        ])

    def test_an_unsolved_problem_is_marked_and_counted(self):
        family = FAMILY.replace("57 Insert Interval", "57 Insert Interval\n41 First Missing ○")
        overview = OVERVIEW.replace("Array · 2", "Array · 3")
        self.assertEqual(check(README, mind_map(overview=overview, family=family)), [])
        readme = README + "\n| Array | 41. First Missing Positive | x | x |  |  |"
        self.assertEqual(check(readme, mind_map(overview=overview, family=family)),
                         ["41 is in README.md, so it takes no ○"])

    def test_wrong_count(self):
        overview = OVERVIEW.replace("Array · 2", "Array · 3")
        self.assertEqual(check(README, mind_map(overview=overview)),
                         ["the overview counts 3 under 'Array', but its branches list 2"])

    def test_tag_without_a_count_lists_nothing(self):
        overview = OVERVIEW.replace("String · 1`", "String · 1\nBitmask DP`")
        self.assertEqual(check(README, mind_map(overview=overview)), [])
        family = FAMILY + '\n    Bitmask DP\n      ["`**Mask**\n5 Longest Palindrome ⇄`"]'
        family = family.replace("5 Longest Palindrome`", "5 Longest Palindrome ⇄`")
        self.assertEqual(check(README, mind_map(overview=overview, family=family)),
                         ["the overview counts 0 under 'Bitmask DP', but its branches list 1"])

    def test_split_branches_count_toward_their_tag(self):
        overview = OVERVIEW.replace("Array · 2", "DP · 2")
        family = FAMILY.replace("    Array\n", "    One dimension\n").replace(
            "57 Insert Interval`\"]", "57 Insert Interval`\"]\n    Knapsack\n      [\"`**0/1**\n41 Partition`\"]")
        readme = README + "\n| Dynamic Programming | 41. Partition | x | x |  |  |"
        self.assertEqual(check(readme, mind_map(overview=overview, family=family)),
                         ["the overview counts 2 under 'DP', but its branches list 3"])

    def test_branch_in_no_overview_tag(self):
        family = FAMILY.replace("    String\n", "    Strings\n")
        self.assertEqual(check(README, mind_map(family=family)), [
            "branch 'Strings' is in no overview tag: add it to the overview, or to SPLITS in scripts/check_mind_map.py",
            "the overview counts 1 under 'String', but its branches list 0",
        ])

    def test_a_problem_in_two_boxes_needs_the_arrow_in_both(self):
        family = FAMILY + '\n      ["`**Second way**\n5 Longest Palindrome`"]'
        self.assertEqual(check(README, mind_map(family=family)), ["5 is in 2 boxes, so each needs ⇄"])
        family = family.replace("5 Longest Palindrome`", "5 Longest Palindrome ⇄`")
        self.assertEqual(check(README, mind_map(family=family)), [])

    def test_a_problem_in_one_box_takes_no_arrow(self):
        family = FAMILY.replace("56 Merge Intervals", "56 Merge Intervals ⇄")
        self.assertEqual(check(README, mind_map(family=family)), ["56 is in one box, so it takes no ⇄"])

    def test_no_maps(self):
        self.assertEqual(check(README, "# DSA mind map\n"), ["found no overview and family maps"])


if __name__ == "__main__":
    unittest.main()
