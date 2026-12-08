"""
Unit tests for monotonic_stack.py — LeetCode 42, 84, 739, 316
"""

import random
from itertools import accumulate, combinations

import pytest

from dsa.mono_stack.monotonic_stack import Solution

DAILY_METHODS = ["dailyTemperatures", "dailyTemperaturesRightToLeft"]


@pytest.mark.parametrize("height, want", [
    # same cases as Test_trap in go/dsa/mono_stack/monotonic_stack_test.go
    ([0, 1, 0, 2, 1, 0, 1, 3, 2, 1, 2, 1], 6),
    ([4, 2, 0, 3, 2, 5], 9),
    ([0, 0, 0], 0),
    ([1, 2, 3], 0),
    ([3, 3, 3], 0),
    ([5], 0),
    ([5, 0, 5], 5),
])
def test_trap(height, want):
    assert Solution().trap(height) == want


def water_by_walls(height):
    """Each bar fills to the lower of the tallest walls on its two sides."""
    left_max = list(accumulate(height, max))
    right_max = list(accumulate(reversed(height), max))[::-1]
    return sum(min(left, right) - h for left, right, h in zip(left_max, right_max, height))


def test_trap_matches_walls():
    rng = random.Random(42)
    for _ in range(500):
        height = [rng.randint(0, 5) for _ in range(rng.randint(1, 20))]
        assert Solution().trap(height) == water_by_walls(height), height
    height = [rng.randint(0, 100_000) for _ in range(20_000)]  # LeetCode's limits
    assert Solution().trap(height) == water_by_walls(height)


@pytest.mark.parametrize("heights, want", [
    # same cases as Test_largestRectangleArea in go/dsa/mono_stack/monotonic_stack_test.go
    ([2, 1, 5, 6, 2, 3], 10),
    ([2, 4], 4),
    ([7], 7),
    ([0], 0),
    ([1, 2, 3, 4, 5], 9),
    ([5, 4, 3, 2, 1], 9),
    ([3, 3, 3], 9),
    ([4, 0, 4], 4),
])
def test_largest_rectangle_area(heights, want):
    before = heights[:]
    assert Solution().largestRectangleArea(heights) == want
    assert heights == before, "largestRectangleArea changed its input"


def rectangle_by_pairs(heights):
    """Every span [i, j], with the span's lowest bar as the rectangle's height."""
    best = 0
    for i in range(len(heights)):
        low = heights[i]
        for j in range(i, len(heights)):
            low = min(low, heights[j])
            best = max(best, low * (j - i + 1))
    return best


def test_largest_rectangle_area_matches_pairs():
    rng = random.Random(84)
    for _ in range(500):
        heights = [rng.randint(0, 6) for _ in range(rng.randint(1, 20))]
        assert Solution().largestRectangleArea(heights) == rectangle_by_pairs(heights), heights


def test_largest_rectangle_area_largest_inputs():
    # LeetCode's limits: 10⁵ bars of height at most 10⁴
    assert Solution().largestRectangleArea([10_000] * 100_000) == 1_000_000_000
    rising = list(range(1, 10_001))  # bar i spans to the end
    assert Solution().largestRectangleArea(rising) == max(h * (10_001 - h) for h in rising)


@pytest.mark.parametrize("method", DAILY_METHODS)
@pytest.mark.parametrize("temperatures, want", [
    # same cases as Test_dailyTemperatures in go/dsa/mono_stack/monotonic_stack_test.go
    ([73, 74, 75, 71, 69, 72, 76, 73], [1, 1, 4, 2, 1, 1, 0, 0]),
    ([30, 40, 50, 60], [1, 1, 1, 0]),
    ([30, 60, 90], [1, 1, 0]),
    ([70, 70, 70], [0, 0, 0]),
    ([90, 80, 70], [0, 0, 0]),
    ([42], [0]),
    ([50, 40, 60], [2, 1, 0]),
])
def test_daily_temperatures(method, temperatures, want):
    assert getattr(Solution(), method)(temperatures) == want


def waits_by_scanning(temperatures):
    """Look ahead from each day for the first warmer one."""
    return [next((j - i for j in range(i + 1, len(temperatures)) if temperatures[j] > temp), 0)
            for i, temp in enumerate(temperatures)]


@pytest.mark.parametrize("method", DAILY_METHODS)
def test_daily_temperatures_matches_scanning(method):
    rng = random.Random(739)
    cases = [[rng.randint(30, 35) for _ in range(rng.randint(1, 20))] for _ in range(500)]  # ties are common
    # every day at 100 scans to the end, so the scan stops at 10⁴ days
    cases.append([rng.randint(30, 100) for _ in range(10_000)])
    for temperatures in cases:
        assert getattr(Solution(), method)(temperatures) == waits_by_scanning(temperatures), temperatures
    assert getattr(Solution(), method)([70] * 100_000) == [0] * 100_000


def test_daily_temperatures_versions_agree():
    rng = random.Random(7390)
    temperatures = [rng.randint(30, 100) for _ in range(100_000)]  # LeetCode's limits
    assert Solution().dailyTemperatures(temperatures) == Solution().dailyTemperaturesRightToLeft(temperatures)


@pytest.mark.parametrize("s, want", [
    # LeetCode examples
    ("bcabc",    "abc"),
    ("cbacdcbc", "acdb"),

    # Single character — trivial
    ("a",        "a"),

    # All same — deduplicated to one
    ("aaaa",     "a"),

    # Already the lexicographic minimum, no duplicates
    ("abc",      "abc"),

    # Each character appears once — order is forced (can't improve)
    ("dcba",     "dcba"),

    # Later occurrences allow earlier ones to be dropped
    ("abacb",    "abc"),

    # 'b' appears only before 'a', so 'b' must precede 'a' in result
    ("bbcaac",   "bac"),

    # Two-char deduplicate
    ("ba",       "ba"),
    ("ab",       "ab"),
    ("aabb",     "ab"),

    # Longer cascade: 'c' can be dropped because it reappears later
    ("cbacbca",  "abc"),
])
def test_remove_duplicate_letters(s, want):
    assert Solution().removeDuplicateLetters(s) == want


def smallest_by_subsets(s):
    """The smallest subsequence holding each distinct letter of s exactly once."""
    distinct = len(set(s))
    return min("".join(s[i] for i in picked) for picked in combinations(range(len(s)), distinct)
               if len({s[i] for i in picked}) == distinct)


def test_remove_duplicate_letters_matches_subsets():
    rng = random.Random(316)
    for _ in range(300):
        s = "".join(rng.choice("abcd") for _ in range(rng.randint(1, 10)))
        assert Solution().removeDuplicateLetters(s) == smallest_by_subsets(s), s


def test_remove_duplicate_letters_largest_inputs():
    # LeetCode's 10⁴ letters. The alphabet's first copy is already the answer;
    # with the alphabet reversed, a comes from one copy, b from a later one,
    # and so on, which 26 or more copies allow
    alphabet = "abcdefghijklmnopqrstuvwxyz"
    assert Solution().removeDuplicateLetters(alphabet * 384) == alphabet
    assert Solution().removeDuplicateLetters(alphabet[::-1] * 384) == alphabet
