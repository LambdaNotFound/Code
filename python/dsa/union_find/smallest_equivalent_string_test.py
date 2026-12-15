"""
Unit tests for smallest_equivalent_string.py — LeetCode 1061
"""

import random
import string
from collections import deque

import pytest

from dsa.union_find.smallest_equivalent_string import Solution


def smallest_equivalent_brute(s1: str, s2: str, base: str) -> str:
    """Close the pairs into classes with a BFS over the letters and map each
    letter to the smallest in its class."""
    adj: dict[str, set[str]] = {c: set() for c in string.ascii_lowercase}
    for a, b in zip(s1, s2):
        adj[a].add(b)
        adj[b].add(a)
    smallest = {}
    for start in string.ascii_lowercase:
        seen, queue = {start}, deque([start])
        while queue:
            for nxt in adj[queue.popleft()]:
                if nxt not in seen:
                    seen.add(nxt)
                    queue.append(nxt)
        smallest[start] = min(seen)
    return "".join(smallest[c] for c in base)


@pytest.mark.parametrize("s1, s2, base, want", [
    # same cases as Test_smallestEquivalentString in go/dsa/union_find/union_find_test.go
    ("parker", "morris", "parser", "makkek"),
    ("hello", "world", "hold", "hdld"),
    ("a", "b", "b", "a"),
    ("a", "a", "a", "a"),
    ("ab", "bc", "abc", "aaa"),
    ("a", "b", "c", "c"),
    ("abc", "bca", "xyz", "xyz"),
])
def test_smallestEquivalentString(s1, s2, base, want):
    assert Solution().smallestEquivalentString(s1, s2, base) == want


def test_smallestEquivalentString_matches_brute():
    rng = random.Random(4)
    for _ in range(3000):
        m = rng.randint(1, 6)
        s1 = "".join(rng.choice("abcdef") for _ in range(m))
        s2 = "".join(rng.choice("abcdef") for _ in range(m))
        base = "".join(rng.choice("abcdefg") for _ in range(rng.randint(1, 6)))
        want = smallest_equivalent_brute(s1, s2, base)
        assert Solution().smallestEquivalentString(s1, s2, base) == want, (s1, s2, base)


def test_smallestEquivalentString_large_inputs():
    # LeetCode's limits: strings of 1000 letters
    rng = random.Random(9)
    s1, s2, base = ("".join(rng.choice(string.ascii_lowercase) for _ in range(1000)) for _ in range(3))
    assert Solution().smallestEquivalentString(s1, s2, base) == smallest_equivalent_brute(s1, s2, base)
