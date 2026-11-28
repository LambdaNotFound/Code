"""
Unit tests for grid_paths_2d.py — LeetCode 37: Sudoku Solver and 51: N-Queens
"""

import pytest

from dsa.backtracking.grid_paths_2d import Solution

PUZZLE = [
    "53..7....", "6..195...", ".98....6.",
    "8...6...3", "4..8.3..1", "7...2...6",
    ".6....28.", "...419..5", "....8..79",
]
SOLVED = [
    "534678912", "672195348", "198342567",
    "859761423", "426853791", "713924856",
    "961537284", "287419635", "345286179",
]
# Arto Inkala's "hardest" puzzle, where the search backtracks deeply
HARD = [
    "8........", "..36.....", ".7..9.2..",
    ".5...7...", "....457..", "...1...3.",
    "..1....68", "..85...1.", ".9....4..",
]
HARD_SOLVED = [
    "812753649", "943682175", "675491283",
    "154237896", "369845721", "287169534",
    "521974368", "438526917", "796318452",
]


def grid(rows: list[str]) -> list[list[str]]:
    return [list(row) for row in rows]


@pytest.mark.parametrize("method", ["solveSudoku", "solveSudokuBitmask"])
@pytest.mark.parametrize("puzzle, want", [
    # same cases as Test_solveSudoku in go/dsa/backtracking/grid_paths_2d_test.go
    (PUZZLE, SOLVED),
    (SOLVED, SOLVED),  # already solved
    (HARD, HARD_SOLVED),
])
def test_solveSudoku(method, puzzle, want):
    board = grid(puzzle)
    assert getattr(Solution(), method)(board) is None  # solves in place
    assert board == grid(want)


@pytest.mark.parametrize("method", ["solveNQueens", "solveNQueensLookup"])
@pytest.mark.parametrize("n, want", [
    # same cases as Test_solveNQueens in go/dsa/backtracking/grid_paths_2d_test.go
    (4, [[".Q..", "...Q", "Q...", "..Q."], ["..Q.", "Q...", "...Q", ".Q.."]]),
    (1, [["Q"]]),
    (2, []),
    (3, []),
])
def test_solveNQueens(method, n, want):
    assert getattr(Solution(), method)(n) == want


def test_solveNQueens_versions_agree():
    # 8 has 92 solutions, and both versions list them in the same order
    scan = Solution().solveNQueens(8)
    assert len(scan) == 92
    assert Solution().solveNQueensLookup(8) == scan
