"""
Unit tests for max_profit.py — LeetCode 121
"""

import random

import pytest

from dsa.dp.max_profit import Solution


@pytest.mark.parametrize("prices, want", [
    # same cases as Test_maxProfit in go/dsa/dp/max_profit_test.go
    ([7, 1, 5, 3, 6, 4],        5),
    ([7, 6, 4, 3, 1],           0),
    ([5],                       0),
    ([1, 10],                   9),
    ([10, 1],                   0),
    ([1, 2, 3, 4, 5],           4),
    ([5, 4, 3, 2, 10],          8),
    ([3, 3, 3, 3],              0),
    ([3, 1, 4, 1, 5, 9, 2, 6],  8),
])
def test_max_profit(prices, want):
    assert Solution().maxProfit(prices) == want


def test_max_profit_matches_every_pair():
    rng = random.Random(121)
    for _ in range(300):
        prices = [rng.randint(0, 20) for _ in range(rng.randint(1, 15))]
        want = max([0] + [prices[j] - prices[i] for i in range(len(prices)) for j in range(i + 1, len(prices))])
        assert Solution().maxProfit(prices) == want, prices


def test_max_profit_largest_input():
    # LeetCode's longest list, 10⁵ prices: falling, then one late rise
    prices = list(range(100_000, 0, -1)) + [100_001]
    assert Solution().maxProfit(prices) == 100_000
