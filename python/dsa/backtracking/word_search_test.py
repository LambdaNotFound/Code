"""
Unit tests for word_search.py — LeetCode 79: Word Search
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
