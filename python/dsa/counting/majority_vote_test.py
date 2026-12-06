"""
Unit tests for majority_vote.py — LeetCode 169
"""

import pytest

from dsa.counting.majority_vote import Solution


@pytest.mark.parametrize("nums, want", [
    # same cases as Test_majorityElement in go/dsa/counting/majority_vote_test.go
    ([3, 2, 3],                    3),
    ([2, 2, 1, 1, 1, 2, 2],        2),
    ([1],                          1),
    ([7, 7, 7],                    7),
    ([1, 2, 2],                    2),
    ([3, 3, 3, 1, 2],              3),
    ([1, 2, 4, 4, 4],              4),
    ([3, 3, 4, 2, 4, 4, 2, 4, 4],  4),
    ([-1, 5, -1],                  -1),
    ([1, 2, 3, 3, 3],              3),  # the candidate changes twice
])
def test_majorityElement(nums, want):
    assert Solution().majorityElement(nums) == want
