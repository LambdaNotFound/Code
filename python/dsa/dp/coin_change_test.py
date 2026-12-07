"""
Unit tests for coin_change.py — LeetCode 322 and 518
"""

import random

import pytest

from dsa.dp.coin_change import Solution

FEWEST = ["coinChange", "coinChange1DDP", "coinChange2DDP", "coinChangeRecursionMemoization", "coinChangeNaive"]
WAYS = ["change", "change2DDP", "changeRecursionMemoization", "changeNaive"]


@pytest.mark.parametrize("method", FEWEST)
@pytest.mark.parametrize("coins, amount, want", [
    # same cases as Test_coinChange in go/dsa/dp/coin_change_test.go
    ([1, 2, 5],     11, 3),
    ([2],           3,  -1),
    ([1],           0,  0),
    ([5],           5,  1),
    ([1, 3, 4],     6,  2),
    ([10],          3,  -1),
    ([2],           10, 5),
    ([1, 5, 6, 9],  11, 2),  # 5 + 6; greedy would take 9 + 1 + 1
])
def test_coin_change(method, coins, amount, want):
    assert getattr(Solution(), method)(coins, amount) == want


def test_coin_change_versions_agree():
    rng = random.Random(322)
    for _ in range(200):
        coins = rng.sample(range(2, 12), rng.randint(1, 3))  # no 1, so some amounts fail
        amount = rng.randint(0, 24)  # small enough for the naive version
        want = Solution().coinChangeNaive(coins, amount)
        for method in FEWEST:
            assert getattr(Solution(), method)(coins, amount) == want, (method, coins, amount)


def test_coin_change_largest_amount():
    # LeetCode's largest amount, 10⁴; the memoized version is capped by
    # Python's recursion limit and stays out
    coins = [186, 419, 83, 408, 7, 13, 29, 31, 37, 41, 43, 47]
    want = Solution().coinChange(coins, 10_000)
    assert want > 0
    assert Solution().coinChange1DDP(coins, 10_000) == want
    assert Solution().coinChange2DDP(coins, 10_000) == want


def test_coin_change_memoization_depth():
    # each coin taken nests one call deeper: 300 stays inside Python 3.10's
    # measured limit of 496, with room for pytest's own frames
    assert Solution().coinChangeRecursionMemoization([1], 300) == 300


@pytest.mark.parametrize("method", WAYS)
@pytest.mark.parametrize("amount, coins, want", [
    # same cases as Test_change in go/dsa/dp/coin_change_test.go
    (5,  [1, 2, 5], 4),
    (3,  [2],       0),
    (10, [10],      1),
    (0,  [1, 2, 3], 1),
    (4,  [2],       1),
    (4,  [1, 2, 3], 4),
    (5,  [2, 4],    0),
])
def test_change(method, amount, coins, want):
    assert getattr(Solution(), method)(amount, coins) == want


def test_change_versions_agree():
    rng = random.Random(518)
    for _ in range(200):
        coins = rng.sample(range(1, 11), rng.randint(1, 4))
        amount = rng.randint(0, 24)
        want = Solution().changeNaive(amount, coins)
        for method in WAYS:
            assert getattr(Solution(), method)(amount, coins) == want, (method, coins, amount)


def test_change_largest_amount():
    # LeetCode's largest amount, 5000, with 50 coins
    coins = list(range(50, 1001, 19))
    want = Solution().change(5000, coins)
    assert want > 0
    assert Solution().change2DDP(5000, coins) == want
