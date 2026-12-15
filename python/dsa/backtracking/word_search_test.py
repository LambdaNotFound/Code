"""
Unit tests for word_search.py — LeetCode 79: Word Search and 212: Word Search II
"""

import pytest

from dsa.backtracking.word_search import Solution


METHODS = ["exist", "existClaude"]

GRID = ["ABCE", "SFCS", "ADEE"]


@pytest.mark.parametrize("method", METHODS)
@pytest.mark.parametrize("rows, word, want", [
    # same cases as Test_existClaude in go/dsa/backtracking/word_search_test.go
    (GRID,               "ABCCED", True),
    (GRID,               "SEE",    True),
    (GRID,               "ABCB",   False),  # would reuse B
    (["Z"],              "Z",      True),
    (["Z"],              "A",      False),
    (["A", "B", "C"],    "ABC",    True),   # vertical path
    (["AB", "CD"],       "ABCDE",  False),  # longer than the grid

    # every direction: right, down, left
    (["AB", "CD"],       "ABDC",   True),
    (["AB", "CD"],       "ABCD",   False),  # B to C is diagonal
    (["AA"],             "AAA",    False),  # only two cells
    # the first branch from a cell fails, a later one succeeds
    (["CAA", "AAA", "BCD"], "AAB", True),
    # a cell freed by backtracking is used by a later path
    (["ABCE", "SFES", "ADEE"], "ABCESEEEFS", True),
])
def test_exist(method, rows, word, want):
    board = [list(r) for r in rows]
    assert getattr(Solution(), method)(board, word) is want
    assert board == [list(r) for r in rows]  # the board is left as it was


WORDS_GRID = ["oaan", "etae", "ihkr", "iflv"]
WORDS_METHODS = ["findWords", "findWordsNaive"]


@pytest.mark.parametrize("method", WORDS_METHODS)
@pytest.mark.parametrize("rows, words, want", [
    # same cases as Test_findWords and Test_findWordsNaive in
    # go/dsa/backtracking/word_search_test.go
    (WORDS_GRID,   ["oath", "pea", "eat", "rain"], ["eat", "oath"]),
    (["ab", "cd"], ["abcb"],                       []),
    (["abc", "def"], ["abc"],                      ["abc"]),
    (["ab", "cd"], ["ab", "ab"],                   ["ab"]),  # duplicate word found once
    (["ab"],       ["xyz"],                        []),
    (["z"],        ["z"],                          ["z"]),
    # one word a prefix of another: both found, through one trie path
    (["abc"],      ["ab", "abc"],                  ["ab", "abc"]),
    (["a"],        ["a"],                          ["a"]),
    (["a"],        ["b"],                          []),
    (["aa"],       ["a"],                          ["a"]),  # on the board twice, found once
    (["ab", "dc"], ["abcd"],                       ["abcd"]),  # the path turns corners
])
def test_findWords(method, rows, words, want):
    board = [list(row) for row in rows]
    assert sorted(getattr(Solution(), method)(board, words)) == sorted(want)
    assert board == [list(row) for row in rows]  # every visited cell is restored
