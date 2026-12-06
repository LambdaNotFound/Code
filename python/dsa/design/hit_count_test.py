"""
Unit tests for hit_count.py — LeetCode 362
"""

import random

import pytest

from dsa.design.hit_count import CircularBufferHitCounter, HitCounter

CLASSES = [HitCounter, CircularBufferHitCounter]


@pytest.mark.parametrize("cls", CLASSES)
@pytest.mark.parametrize("ops", [
    # same cases as Test_HitCounter and Test_CircularBufferHitCounter in
    # go/dsa/design/hit_count_test.go: ("hit", t) or ("get", t, want)
    [("get", 100, 0)],                                        # no hits
    [("hit", 1), ("get", 1, 1)],
    [("hit", 1), ("hit", 1), ("hit", 1), ("get", 1, 3)],      # same timestamp
    [("hit", 1), ("get", 302, 0)],                            # outside the window
    [("hit", 1), ("get", 301, 0)],                            # window (1, 301] excludes 1
    [("hit", 2), ("get", 301, 1)],                            # and includes 2
    [("hit", 1), ("hit", 1), ("hit", 301), ("get", 301, 1)],  # 1 and 301 share a slot
    [("hit", 1), ("hit", 2), ("hit", 3), ("get", 4, 3)],
    [("hit", 1), ("hit", 100), ("hit", 200), ("get", 302, 2)],
    [("hit", 1), ("hit", 2), ("hit", 3), ("get", 4, 3),      # LeetCode's example
     ("hit", 300), ("get", 300, 4), ("get", 301, 3)],

    [("hit", 5), ("get", 10, 1), ("get", 400, 0), ("hit", 400), ("get", 400, 1)],
    [("hit", 2_000_000_000), ("get", 2_000_000_000, 1)],      # LeetCode's largest timestamp
])
def test_hit_counter(cls, ops):
    hc = cls()
    for i, op in enumerate(ops):
        if op[0] == "hit":
            hc.hit(op[1])
        else:
            assert hc.getHits(op[1]) == op[2], f"step {i}: getHits({op[1]})"


@pytest.mark.parametrize("cls", CLASSES)
def test_matches_scan(cls):
    rng = random.Random(362)
    hc, hits, now = cls(), [], 1
    for _ in range(3000):
        now += rng.choice([0, 0, 1, 7, 150])
        if rng.randrange(2) == 0:
            hc.hit(now)
            hits.append(now)
        else:
            assert hc.getHits(now) == sum(1 for t in hits if t > now - 300), now
