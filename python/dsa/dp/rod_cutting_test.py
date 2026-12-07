"""
Unit tests for rod_cutting.py — rod cutting, not a LeetCode problem
"""

import random

import pytest

from dsa.dp.rod_cutting import max_profit_rod_cutting, max_total_profit


@pytest.mark.parametrize("length, price, want", [
    # same cases as Test_maxProfitRodCutting in go/dsa/dp/rod_cutting_test.go
    (8, [1, 5, 8, 9, 10, 17, 17, 20], 22),  # cut into 2 + 6: 5 + 17
    (1, [10],                         10),
    (4, [1, 2, 3, 10],                10),  # length 4 unsplit earns 10
    (4, [3, 3, 3, 3],                 12),  # four pieces of length 1
    (4, [2, 5, 6, 7],                 10),  # 2 + 2: 5 + 5
    (0, [1, 5, 8, 9],                 0),
])
def test_max_profit_rod_cutting(length, price, want):
    assert max_profit_rod_cutting(length, price) == want


def test_max_profit_rod_cutting_matches_every_split():
    def best(length: int, price: list[int]) -> int:
        # every first piece, then the best of the rest, without a table
        if length == 0:
            return 0
        return max(price[piece - 1] + best(length - piece, price) for piece in range(1, length + 1))

    rng = random.Random(8)
    for _ in range(100):
        price = [rng.randint(1, 30) for _ in range(rng.randint(1, 9))]
        assert max_profit_rod_cutting(len(price), price) == best(len(price), price), price


@pytest.mark.parametrize("rods, sale_price, cost_per_cut, want", [
    # same cases as Test_maxTotalProfit in go/dsa/dp/rod_cutting_test.go
    ([6],    3.0, 4.0,  18.0),  # sell the whole rod
    ([3, 7], 1.0, 2.0,  7.0),   # length 7: rod 3 is skipped, rod 7 sold whole
    ([5],    1.0, 10.0, 5.0),   # cuts cost too much
    ([4, 6], 2.0, 1.0,  17.0),  # length 2: 7 + 10
    ([2],    1.0, 0.0,  2.0),   # rod shorter than the longer sale lengths
])
def test_max_total_profit(rods, sale_price, cost_per_cut, want):
    assert max_total_profit(rods, sale_price, cost_per_cut) == pytest.approx(want)
