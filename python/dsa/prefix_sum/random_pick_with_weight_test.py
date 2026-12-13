"""
Unit tests for random_pick_with_weight.py — Random Pick with Weight (LeetCode 528)
"""

import random

from dsa.prefix_sum.random_pick_with_weight import Solution


def test_index_for():
    # w = [1, 3, 2] lays out 0 | 1 2 3 | 4 5
    s = Solution([1, 3, 2])
    assert [s._index_for(r) for r in range(6)] == [0, 1, 1, 1, 2, 2]


def test_index_for_exhaustive():
    """Every r in [0, total): index i must receive exactly w[i] of them, which
    makes pickIndex's odds w[i]/total."""
    rng = random.Random(528)
    for _ in range(300):
        w = [rng.randint(1, 20) for _ in range(rng.randint(1, 20))]
        s = Solution(w)
        got = [0] * len(w)
        for r in range(sum(w)):
            got[s._index_for(r)] += 1
        assert got == w, w


def test_index_for_large():
    # LeetCode's limits: 10^4 weights of up to 10^5, a total near 10^9
    rng = random.Random(1)
    w = [rng.randint(1, 100_000) for _ in range(10_000)]
    s = Solution(w)
    start = 0
    for i, weight in enumerate(w):
        # the first and last r of index i's range
        assert s._index_for(start) == i
        assert s._index_for(start + weight - 1) == i
        start += weight


def test_pick_index():
    assert {Solution([10]).pickIndex() for _ in range(20)} == {0}

    s = Solution([1, 2, 3, 4])
    assert all(0 <= s.pickIndex() < 4 for _ in range(100))

    s = Solution([1, 1])
    assert {s.pickIndex() for _ in range(200)} == {0, 1}
