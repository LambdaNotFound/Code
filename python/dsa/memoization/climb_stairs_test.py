"""
Unit tests for climb_stairs.py — LeetCode 70
"""

import pytest

from dsa.memoization.climb_stairs import Solution

METHODS = ["climbStairs", "climbStairsNaive", "climbStairsBottomUp", "climbStairsTwoVars"]

# keeps the exponential version quick: 2·ways(25) - 1 is about 2.4 × 10⁵ calls
NAIVE_LIMIT = 25


CASES = [
    # same cases as Test_climbStairs in go/dsa/memoization/memoization_test.go
    (1, 1), (2, 2), (3, 3), (4, 5), (5, 8), (6, 13), (10, 89), (20, 10946),
    (45, 1_836_311_903),  # LeetCode's largest
]


@pytest.mark.parametrize("method, n, want", [
    (method, n, want) for method in METHODS for n, want in CASES
    if method != "climbStairsNaive" or n <= NAIVE_LIMIT
])
def test_climb_stairs(method, n, want):
    assert getattr(Solution(), method)(n) == want


@pytest.mark.parametrize("method", METHODS)
def test_climb_stairs_matches_fibonacci(method):
    # ways(n) is the Fibonacci number F(n+1): 1, 1, 2, 3, 5, …
    fib = [1, 1]
    while len(fib) <= 45:
        fib.append(fib[-1] + fib[-2])
    last = NAIVE_LIMIT if method == "climbStairsNaive" else 45  # LeetCode's 1 <= n <= 45
    assert [getattr(Solution(), method)(n) for n in range(1, last + 1)] == fib[1:last + 1]
