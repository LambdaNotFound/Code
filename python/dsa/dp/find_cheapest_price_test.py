"""
Unit tests for find_cheapest_price.py — LeetCode 787
"""

import itertools
import random

import pytest

from dsa.dp.find_cheapest_price import Solution


@pytest.mark.parametrize("n, flights, src, dst, k, want", [
    # same cases as Test_findCheapestPrice in go/dsa/dp/find_cheapest_price_test.go
    (4, [[0, 1, 100], [1, 2, 100], [2, 0, 100], [1, 3, 600], [2, 3, 200]], 0, 3, 1, 700),
    (3, [[0, 1, 100], [1, 2, 100], [0, 2, 500]], 0, 2, 1, 200),
    (3, [[0, 1, 100], [1, 2, 100], [0, 2, 500]], 0, 2, 0, 500),  # direct flights only
    (3, [[0, 1, 100]], 0, 2, 1, -1),                             # unreachable
    (2, [[0, 1, 50]], 0, 0, 0, 0),                               # src == dst
    # the cheap route needs 3 stops, one more than allowed
    (5, [[0, 1, 1], [1, 2, 1], [2, 3, 1], [3, 4, 1], [0, 4, 100]], 0, 4, 2, 100),
])
def test_find_cheapest_price(n, flights, src, dst, k, want):
    assert Solution().findCheapestPrice(n, flights, src, dst, k) == want


def test_find_cheapest_price_matches_brute_force():
    # try every route of at most k + 1 flights that never revisits a city
    rng = random.Random(787)
    for _ in range(200):
        n = rng.randint(2, 5)
        pairs = [(u, v) for u in range(n) for v in range(n) if u != v]
        flights = [[u, v, rng.randint(1, 20)] for u, v in rng.sample(pairs, rng.randint(1, len(pairs)))]
        src, dst = rng.sample(range(n), 2)
        k = rng.randint(0, n - 1)
        price = {(u, v): p for u, v, p in flights}
        best = -1
        for stops in range(k + 1):
            for middle in itertools.permutations([c for c in range(n) if c not in (src, dst)], stops):
                route = [src, *middle, dst]
                legs = list(zip(route, route[1:]))
                if all(leg in price for leg in legs):
                    cost = sum(price[leg] for leg in legs)
                    best = cost if best == -1 else min(best, cost)
        assert Solution().findCheapestPrice(n, flights, src, dst, k) == best, (n, flights, src, dst, k)
