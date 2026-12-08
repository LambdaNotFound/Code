"""
Unit tests for pow.py — LeetCode 50
"""

import random

import pytest

from dsa.math.pow import Solution

METHODS = ["myPow", "myPowRecursive"]


def close_to(want: float):
    # a relative error of 1e-9: each squaring roughly doubles the rounding
    # error, so x^n's error grows with n, not with x^n's size
    return pytest.approx(want, rel=1e-9, abs=0)


@pytest.mark.parametrize("method", METHODS)
@pytest.mark.parametrize("x, n, want", [
    # same cases as Test_myPow in go/dsa/math/pow_test.go
    (2.0, 10, 1024.0),
    (2.0, 0, 1.0),
    (5.0, 1, 5.0),
    (2.0, -2, 0.25),
    (1.0, 1000, 1.0),
    (0.0, 5, 0.0),
    (0.5, 3, 0.125),
    (-2.0, 4, 16.0),
    (-2.0, 3, -8.0),
    (1.00001, 100_000, 1.00001 ** 100_000),
    # LeetCode's extreme n: -2³¹ overflows when negated in 32 bits
    (1.0, -2**31, 1.0),
    (-1.0, -2**31, 1.0),
    (2.0, -2**31, 0.0),
    (-1.0, 2**31 - 1, -1.0),
])
def test_my_pow(method, x, n, want):
    assert getattr(Solution(), method)(x, n) == close_to(want)


@pytest.mark.parametrize("method", METHODS)
def test_my_pow_matches_builtin(method):
    rng = random.Random(50)
    checked = 0
    for trial in range(2000):
        if trial % 2 == 0:
            x, n = rng.uniform(-2, 2), rng.randint(-200, 200)
        else:
            x, n = rng.uniform(0.99, 1.01), rng.randint(-10_000, 10_000)  # x near 1
        try:
            want = x ** n
        except OverflowError:  # ** raises where Go's math.Pow returns ±Inf
            continue
        if want == 0 or abs(want) > 1e4:  # LeetCode: |x^n| <= 10⁴
            continue
        checked += 1
        assert getattr(Solution(), method)(x, n) == close_to(want), (x, n)
    assert checked > 1000
