import random

import pytest

from dsa.dp.lis import Solution


@pytest.mark.parametrize(
    "nums, expected",
    [
        ([10, 9, 2, 5, 3, 7, 101, 18], 4),  # example from LC300
        ([0, 1, 0, 3, 2, 3], 4),  # interleaved values
        ([7, 7, 7, 7, 7], 1),  # all equal (strictly increasing)
        ([1], 1),  # single element
        ([1, 2, 3, 4, 5], 5),  # already sorted
        ([5, 4, 3, 2, 1], 1),  # strictly decreasing
    ],
)
def test_lengthOfLIS(nums, expected):
    assert Solution().lengthOfLIS(nums) == expected
    assert Solution().lengthOfLISBinarySearch(nums) == expected


def test_lengthOfLIS_versions_agree():
    rng = random.Random(300)
    for _ in range(300):
        nums = [rng.randint(-10, 10) for _ in range(rng.randint(1, 30))]
        assert Solution().lengthOfLIS(nums) == Solution().lengthOfLISBinarySearch(nums), nums


def test_lengthOfLISBinarySearch_largest_input():
    # LeetCode's longest array, 2500 values: 0, 2, 1, 3, 2, 4, ... has an
    # increasing run of 0 then every odd-index value, 1251 long
    nums = [i // 2 + i % 2 * 2 for i in range(2500)]
    assert Solution().lengthOfLISBinarySearch(nums) == 1251


@pytest.mark.parametrize(
    "nums, expected",
    [
        ([1, 3, 5, 4, 7], [[1, 3, 5, 7], [1, 3, 4, 7]]),
        ([7, 7, 7, 7, 7], [[7], [7], [7], [7], [7]]),
    ],
)
def test_computeLIS(nums, expected):
    assert Solution().computeLIS(nums) == expected


# ── 673. Number of Longest Increasing Subsequences ───────────────────────────

@pytest.mark.parametrize(
    "nums, expected",
    [
        ([1, 3, 5, 4, 7],           2),  # LC example: [1,3,5,7] and [1,3,4,7]
        ([2, 2, 2, 2, 2],           5),  # LC example: every element is its own LIS
        ([1],                       1),  # single element
        ([1, 2, 3, 4, 5],           1),  # fully sorted: exactly one LIS
        ([5, 4, 3, 2, 1],           5),  # fully descending: five LIS of length 1
        ([1, 2, 4, 3, 5, 4, 7, 2],  3),  # three distinct LIS of max length 5
    ],
)
def test_countLIS(nums, expected):
    assert Solution().countLIS(nums) == expected
