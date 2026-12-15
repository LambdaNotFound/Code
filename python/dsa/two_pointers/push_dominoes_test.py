"""
Unit tests for push_dominoes.py — LeetCode 838
"""

import random

import pytest

from dsa.two_pointers.push_dominoes import Solution

METHODS = ["pushDominoes", "pushDominoesForces"]


def push_dominoes_brute(dominoes: str) -> str:
    """Play the dominoes one second at a time until nothing changes: a
    standing domino falls toward a single neighbour leaning on it."""
    cur = list(dominoes)
    while True:
        nxt = list(cur)
        for i, ch in enumerate(cur):
            if ch != ".":
                continue
            from_left = i > 0 and cur[i - 1] == "R"
            from_right = i + 1 < len(cur) and cur[i + 1] == "L"
            if from_left and not from_right:
                nxt[i] = "R"
            elif from_right and not from_left:
                nxt[i] = "L"
        if nxt == cur:
            return "".join(cur)
        cur = nxt


def random_dominoes(rng: random.Random, n: int, standing: int) -> str:
    return "".join("." if rng.randrange(standing + 2) < standing else rng.choice("LR")
                   for _ in range(n))


@pytest.mark.parametrize("method", METHODS)
@pytest.mark.parametrize("dominoes, want", [
    # same cases as Test_pushDominoes in go/dsa/two_pointers/push_dominoes_test.go
    ("RR.L", "RR.L"),
    (".L.R...LR..L..", "LL.RR.LLRRLL.."),
    ("R.R.L", "RRR.L"),
    ("L.R", "L.R"),
    ("R.L", "R.L"),
    ("R..L", "RRLL"),
    ("R...L", "RR.LL"),
    (".....", "....."),
    ("LLLLL", "LLLLL"),
    ("RRRRR", "RRRRR"),
    ("R", "R"),
    ("L", "L"),
    (".", "."),
    ("LR", "LR"),
    ("RL", "RL"),
    ("R....L", "RRRLLL"),
    ("..R..", "..RRR"),
    ("..L..", "LLL.."),
])
def test_pushDominoes(method, dominoes, want):
    assert getattr(Solution(), method)(dominoes) == want


def test_pushDominoes_matches_brute():
    rng = random.Random(4)
    sol = Solution()
    for _ in range(3000):
        dominoes = random_dominoes(rng, rng.randint(1, 12), rng.randint(1, 4))
        want = push_dominoes_brute(dominoes)
        for method in METHODS:
            assert getattr(sol, method)(dominoes) == want, (method, dominoes)


@pytest.mark.parametrize("method", METHODS)
def test_pushDominoes_large_inputs(method):
    # LeetCode's limit: 10^5 dominoes
    n = 100000
    solve = getattr(Solution(), method)
    assert solve("R" + "." * (n - 2) + "L") == "R" * (n // 2) + "L" * (n // 2)
    assert solve("R" + "." * (n - 3) + "L") == "R" * (n // 2 - 1) + "." + "L" * (n // 2 - 1)
    small = random_dominoes(random.Random(6), 1000, 8)
    assert solve(small) == push_dominoes_brute(small)
    big = random_dominoes(random.Random(5), n, 8)
    other = METHODS[1 - METHODS.index(method)]
    assert solve(big) == getattr(Solution(), other)(big)
