"""
Unit tests for prefix_suffix_search.py — LeetCode 745
"""

import random

import pytest

from dsa.design.prefix_suffix_search import WordFilter, WordFilterMap

CLASSES = [WordFilter, WordFilterMap]


@pytest.mark.parametrize("cls", CLASSES)
@pytest.mark.parametrize("words, queries", [
    # same cases as Test_WordFilter in go/dsa/design/prefix_suffix_search_test.go:
    # (pref, suff, want)
    (["apple"], [("a", "e", 0), ("apple", "apple", 0), ("ap", "le", 0),
                 ("b", "e", -1), ("a", "b", -1)]),
    (["ab", "ab"], [("a", "b", 1), ("ab", "ab", 1)]),                 # largest index wins
    (["abc", "xyz"], [("a", "c", 0), ("x", "z", 1), ("a", "z", -1)]),
    (["caab", "ccbca"], [("c", "a", 1), ("c", "b", 0), ("z", "a", -1)]),
    (["a"], [("a", "a", 0), ("b", "a", -1), ("a", "b", -1)]),
    (["ba", "ab", "ab"], [("a", "b", 2), ("b", "a", 0)]),
    (["ab"], [("abc", "b", -1), ("a", "cab", -1)]),                   # longer than every word
])
def test_f(cls, words, queries):
    wf = cls(words)
    for pref, suff, want in queries:
        assert wf.f(pref, suff) == want, (pref, suff)


@pytest.mark.parametrize("cls", CLASSES)
def test_matches_brute_force(cls):
    # as random_dictionary_matches_brute_force in Test_WordFilter
    rng = random.Random(745)

    def word() -> str:
        return "".join(rng.choice("abc") for _ in range(rng.randrange(1, 5)))

    words = [word() for _ in range(200)]
    wf = cls(words)
    for _ in range(500):
        pref, suff = word(), word()
        want = max((i for i, w in enumerate(words)
                    if w.startswith(pref) and w.endswith(suff)), default=-1)
        assert wf.f(pref, suff) == want, (pref, suff)
