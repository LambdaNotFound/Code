"""
Unit tests for bidirectional_bfs.py — LeetCode 127: Word Ladder and
1197: Minimum Knight Moves
"""

import pytest

from dsa.bfs.bidirectional_bfs import Solution


@pytest.mark.parametrize("begin, end, words, want", [
    # same cases as Test_ladderLengthBidirectionalBFS in
    # go/dsa/bfs/bidirectional_bfs_test.go
    ("hit", "cog", ["hot", "dot", "dog", "lot", "log", "cog"], 5),
    ("hit", "cog", ["hot", "dot", "dog", "lot", "log"],        0),  # no "cog"
    ("abc", "xyz", ["xyz"],                                    0),  # no path to it
    ("ymain", "oecij",
     ["ymann", "yycrj", "oecij", "ymcnj", "yzcrj", "yycij",
      "xecij", "yecij", "ymanj", "yzcnj", "ymain"],            10),

    ("a", "c", ["a", "b", "c"],                                2),  # one step
])
def test_ladderLengthBidirectionalBFS(begin, end, words, want):
    assert Solution().ladderLengthBidirectionalBFS(begin, end, words) == want


@pytest.mark.parametrize("x, y, want", [
    # same cases as Test_minKnightMoves in go/dsa/bfs/bidirectional_bfs_test.go
    (0, 0, 0),
    (2, 1, 1),
    (5, 5, 4),
    (-2, -1, 1),
    (100, 100, 68),
    (1, 1, 2),  # (0,0) → (2,-1) → (1,1): leaves the first quadrant

    (1, 0, 3),
    (0, -300, 150),  # as far as the constraints allow
])
def test_minKnightMoves(x, y, want):
    assert Solution().minKnightMoves(x, y) == want
