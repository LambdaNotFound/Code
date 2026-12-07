"""
Unit tests for analyze_pattern.py — LeetCode 1152
"""

import itertools
import random

import pytest

from dsa.hash_table.analyze_pattern import Solution

METHODS = ["mostVisitedPattern", "mostVisitedPatternClaude"]


@pytest.mark.parametrize("method", METHODS)
@pytest.mark.parametrize("username, timestamp, website, want", [
    # same cases as Test_mostVisitedPattern in go/dsa/hash_table/analyze_pattern_test.go
    (["joe", "joe", "joe", "james", "james", "james", "james", "mary", "mary", "mary"],
     [1, 2, 3, 4, 5, 6, 7, 8, 9, 10],
     ["home", "about", "career", "home", "cart", "maps", "home", "home", "about", "career"],
     ["home", "about", "career"]),
    (["alice"] * 3 + ["bob"] * 3, [1, 2, 3, 4, 5, 6], list("abcabc"), ["a", "b", "c"]),
    (["u"] * 3, [3, 1, 2], ["z", "x", "y"], ["x", "y", "z"]),
    (["alice"] * 3 + ["bob"] * 3, [1, 2, 3, 4, 5, 6], list("abcdef"), ["a", "b", "c"]),
    (["alice"] * 3 + ["bob"] * 2, [1, 2, 3, 4, 5], list("xyzxy"), ["x", "y", "z"]),
    (["alice"] * 3 + ["bob"] * 3, [1, 2, 3, 4, 5, 6], list("abcade"), ["a", "b", "c"]),
    (["alice"] * 3 + ["bob"] * 3, [1, 2, 3, 4, 5, 6], list("abcabd"), ["a", "b", "c"]),
    # u1 repeats x, y, z: one user, so (x, y, z) scores 1 while (a, b, c) scores 2
    (["u1"] * 6 + ["u2"] * 3 + ["u3"] * 3, [1, 2, 3, 4, 5, 6, 1, 2, 3, 1, 2, 3],
     list("xyzxyzabcabc"), ["a", "b", "c"]),
])
def test_most_visited_pattern(method, username, timestamp, website, want):
    assert getattr(Solution(), method)(username, timestamp, website) == want


def most_visited_reference(username, timestamp, website) -> list[str]:
    """Score every possible pattern by asking each user whether it is a subsequence of their visits."""
    visits: dict[str, list[str]] = {}
    for _, user, site in sorted(zip(timestamp, username, website)):
        visits.setdefault(user, []).append(site)

    def has(pattern, seq):
        it = iter(seq)
        return all(site in it for site in pattern)  # `in` advances the iterator

    candidates = itertools.product(sorted(set(website)), repeat=3)
    return list(max(candidates, key=lambda p: (sum(has(p, seq) for seq in visits.values()), [-ord(c) for c in "".join(p)])))


def test_most_visited_pattern_matches_reference():
    rng = random.Random(1152)
    for _ in range(300):
        n = rng.randint(3, 12)
        username = ["ann"] * 3 + [rng.choice(["ann", "bob", "cid"]) for _ in range(n - 3)]
        timestamp = rng.sample(range(n), n)
        website = [rng.choice("abcd") for _ in range(n)]
        want = most_visited_reference(username, timestamp, website)
        for method in METHODS:
            assert getattr(Solution(), method)(username, timestamp, website) == want, (method, username, timestamp, website)
