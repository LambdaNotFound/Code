"""
Unit tests for set.py — LeetCode 128 and 217
"""

import random

import pytest

from dsa.hash_table.set import Solution


@pytest.mark.parametrize("nums, want", [
    # same cases as Test_longestConsecutive in go/dsa/hash_table/set_test.go
    ([100, 4, 200, 1, 3, 2],          4),
    ([0, 3, 7, 2, 5, 8, 4, 6, 0, 1],  9),
    ([],                              0),
    ([5],                             1),
    ([3, 3, 3],                       1),
    ([10, 20, 30],                    1),
    ([-3, -2, -1, 0, 1],              5),
    ([1, 2, 3, 10, 11, 12, 13],       4),
])
def test_longest_consecutive(nums, want):
    assert Solution().longestConsecutive(nums) == want


def longest_run_by_sorting(nums: list[int]) -> int:
    best = run = 0
    previous = None
    for num in sorted(set(nums)):
        run = run + 1 if previous is not None and num == previous + 1 else 1
        best, previous = max(best, run), num
    return best


def test_longest_consecutive_matches_sorting():
    rng = random.Random(128)
    for _ in range(300):
        nums = [rng.randint(-15, 15) for _ in range(rng.randint(0, 25))]
        assert Solution().longestConsecutive(nums) == longest_run_by_sorting(nums), nums


@pytest.mark.parametrize("nums, want", [
    # same cases as TestContainsDuplicate in go/dsa/hash_table/set_test.go
    ([],              False),
    ([1],             False),
    ([1, 2],          False),
    ([1, 1],          True),
    ([1, 2, 3, 4, 5], False),
    ([1, 2, 3, 4, 2], True),
    ([7, 7, 7, 7],    True),
])
def test_contains_duplicate(nums, want):
    assert Solution().containsDuplicate(nums) is want


def test_set_largest_inputs():
    # LeetCode's 10⁵ numbers: one run of 50,000 shuffled among far-apart values
    nums = [v for i in range(50_000) for v in (i, 1_000_000 + 3 * i)]
    random.Random(1).shuffle(nums)
    assert Solution().longestConsecutive(nums) == 50_000
    assert not Solution().containsDuplicate(nums)
    assert Solution().containsDuplicate(nums + [42])
