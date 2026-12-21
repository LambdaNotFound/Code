"""
Unit tests for reverse_integer.py — LeetCode 7: Reverse Integer
"""

import random

import pytest

from dsa.math.reverse_integer import Solution

INT_MIN, INT_MAX = -2**31, 2**31 - 1


@pytest.mark.parametrize("x, want", [
    # LeetCode examples
    (123, 321),
    (-123, -321),
    (120, 21),   # the trailing zero is dropped

    (0, 0),
    (INT_MAX, 0),
    (INT_MIN, 0),
    (1463847412, 2147483641),    # largest result with ten digits
    (-1463847412, -2147483641),  # smallest
    (1563847412, 0),             # 2147483651 is out of range
])
def test_reverse(x, want):
    assert Solution().reverse(x) == want


def _by_string(x: int) -> int:
    result = int(str(abs(x))[::-1]) * (-1 if x < 0 else 1)
    return result if INT_MIN <= result <= INT_MAX else 0


def test_reverse_matches_string():
    rng = random.Random(7)
    xs = list(range(-2000, 2001)) + [rng.randint(INT_MIN, INT_MAX) for _ in range(20000)]
    for x in xs:
        assert Solution().reverse(x) == _by_string(x), x
