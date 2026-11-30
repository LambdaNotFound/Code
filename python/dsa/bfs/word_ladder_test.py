"""
Unit tests for word_ladder.py — LeetCode 127: Word Ladder
"""

import pytest

from dsa.bfs.word_ladder import Solution


@pytest.mark.parametrize("begin, end, words, want", [
    # same cases as Test_ladderLength and TestLadderLength in
    # go/dsa/bfs/word_ladder_test.go
    ("hit", "cog", ["hot", "dot", "dog", "lot", "log", "cog"], 5),
    ("hit", "cog", ["hot", "dot", "dog", "lot", "log"],        0),  # no "cog"
    ("ymain", "oecij",
     ["ymann", "yycrj", "oecij", "ymcnj", "yzcrj", "yycij",
      "xecij", "yecij", "ymanj", "yzcnj", "ymain"],            10),
    ("a", "a", ["a"],                                          1),
    ("a", "c", ["a", "b", "c"],                                2),
    ("hit", "cog", ["hot", "dot", "tod", "hog", "hop"],        0),
    ("talk", "tail", ["tall", "tail", "balk", "tark"],         3),
])
def test_ladderLength(begin, end, words, want):
    assert Solution().ladderLength(begin, end, words) == want
