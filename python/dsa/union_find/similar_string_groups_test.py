"""
Unit tests for similar_string_groups.py — LeetCode 839
"""

import random
import string

import pytest

from dsa.union_find.similar_string_groups import Solution
from dsa.union_find.union_find_test import components_brute

METHODS = ["numSimilarGroups", "numSimilarGroupsUF"]


def similar_brute(a: str, b: str) -> bool:
    """Equal, or exactly two positions that swap into each other."""
    diff = [i for i in range(len(a)) if a[i] != b[i]]
    return not diff or (len(diff) == 2 and a[diff[0]] == b[diff[1]] and a[diff[1]] == b[diff[0]])


def similar_groups_brute(strs: list[str]) -> int:
    edges = [[i, j] for i in range(len(strs)) for j in range(i + 1, len(strs))
             if similar_brute(strs[i], strs[j])]
    return components_brute(len(strs), edges)


def anagrams(rng: random.Random, base: str, count: int, swaps: int) -> list[str]:
    """count strings, each base with up to swaps random swaps."""
    out = []
    for _ in range(count):
        b = list(base)
        for _ in range(rng.randint(0, swaps)):
            x, y = rng.randrange(len(b)), rng.randrange(len(b))
            b[x], b[y] = b[y], b[x]
        out.append("".join(b))
    return out


@pytest.mark.parametrize("method", METHODS)
@pytest.mark.parametrize("strs, want", [
    # same cases as Test_numSimilarGroups in go/dsa/union_find/union_find_test.go
    (["tars", "rats", "arts", "star"], 2),
    (["omv", "ovm"], 1),
    (["abc"], 1),
    (["abc", "abc", "abc"], 1),
    (["abcd", "dcba"], 2),
    (["abc", "bac", "bca"], 1),
    (["abc", "bac", "xyz", "yxz"], 2),
])
def test_numSimilarGroups(method, strs, want):
    assert getattr(Solution(), method)(strs) == want


def test_numSimilarGroups_matches_brute():
    rng = random.Random(3)
    sol = Solution()
    for _ in range(3000):
        base = "".join(rng.choice("abc") for _ in range(rng.randint(1, 5)))
        strs = anagrams(rng, base, rng.randint(1, 6), 2)
        want = similar_groups_brute(strs)
        for method in METHODS:
            assert getattr(sol, method)(strs) == want, (method, strs)


def test_numSimilarGroups_large_inputs():
    # 300 anagrams of a 66-letter word
    rng = random.Random(8)
    base = "".join(rng.choice(string.ascii_lowercase) for _ in range(66))
    strs = anagrams(rng, base, 300, 1)
    want = similar_groups_brute(strs)
    for method in METHODS:
        assert getattr(Solution(), method)(strs) == want
