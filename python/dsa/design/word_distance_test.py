"""
Unit tests for word_distance.py — LeetCode 244
"""

import pytest

from dsa.design.word_distance import WordDistance


@pytest.mark.parametrize("words, queries", [
    # same cases as the Test_WordDistance* tests in go/dsa/design/word_distance_test.go
    (["practice", "makes", "perfect", "coding", "makes"],
     [("coding", "practice", 3), ("makes", "coding", 1)]),
    (["a", "b", "a", "b"], [("a", "b", 1)]),                          # adjacent duplicates
    (["a", "c", "b", "b", "a"], [("a", "b", 1), ("a", "b", 1), ("a", "c", 1)]),  # repeated queries
    (["x", "y", "z"], [("x", "y", 1), ("x", "z", 2), ("y", "z", 1)]),  # single occurrences

    (["a", "b"], [("b", "a", 1)]),                                    # argument order doesn't matter
    (["a", "x", "x", "x", "b", "a"], [("a", "b", 1)]),                # the closer a comes after b
    (["a", "a", "a", "b"], [("a", "b", 1), ("b", "a", 1)]),
])
def test_shortest(words, queries):
    wd = WordDistance(words)
    for word1, word2, want in queries:
        assert wd.shortest(word1, word2) == want, (word1, word2)
