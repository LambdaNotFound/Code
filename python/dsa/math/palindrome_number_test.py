"""
Unit tests for palindrome_number.py — LeetCode 9: Palindrome Number
"""

import random

import pytest

from dsa.math.palindrome_number import Solution


@pytest.mark.parametrize("x, want", [
    # LeetCode examples
    (121, True),
    (-121, False),  # the minus sign counts
    (10, False),    # 01 is not 10

    (0, True),
    (7, True),
    (1221, True),
    (1231, False),
    (1000, False),
    (2147447412, True),  # largest ten-digit palindrome in range
    (2**31 - 1, False),
    (-2**31, False),
])
def test_isPalindrome(x, want):
    assert Solution().isPalindrome(x) is want


def test_isPalindrome_matches_string():
    rng = random.Random(9)
    xs = list(range(-200, 20001)) + [rng.randint(-2**31, 2**31 - 1) for _ in range(5000)]
    for x in xs:
        assert Solution().isPalindrome(x) == (str(x) == str(x)[::-1]), x
