"""
Unit tests for valid_sudoku.py — LeetCode 36
"""

import random

from dsa.hash_table.valid_sudoku import Solution

SOLVED = [
    "534678912", "672195348", "198342567",
    "859761423", "426853791", "713924856",
    "961537284", "287419635", "345286179",
]

# LeetCode example 1, a valid partial board
EXAMPLE = [
    "53..7....", "6..195...", ".98....6.",
    "8...6...3", "4..8.3..1", "7...2...6",
    ".6....28.", "...419..5", "....8..79",
]


def board_of(rows: list[str]) -> list[list[str]]:
    return [list(row) for row in rows]


def valid_by_units(board: list[list[str]]) -> bool:
    """Check each row, column and box on its own."""
    def unit_ok(cells):
        digits = [board[i][j] for i, j in cells if board[i][j] != "."]
        return len(digits) == len(set(digits))

    for k in range(9):
        row = [(k, m) for m in range(9)]
        col = [(m, k) for m in range(9)]
        box = [(k // 3 * 3 + m // 3, k % 3 * 3 + m % 3) for m in range(9)]
        if not (unit_ok(row) and unit_ok(col) and unit_ok(box)):
            return False
    return True


def test_is_valid_sudoku():
    # like Test_isValidSudoku in go/dsa/hash_table/valid_sudoku_test.go
    assert Solution().isValidSudoku(board_of(EXAMPLE)) is True
    row_dup = board_of(EXAMPLE)
    row_dup[0][0] = "8"  # LeetCode example 2: two 8s in the top-left box and the first column
    assert Solution().isValidSudoku(row_dup) is False
    col_dup = board_of(EXAMPLE)
    col_dup[8][0] = "5"  # a second 5 in the first column
    assert Solution().isValidSudoku(col_dup) is False
    box_dup = board_of(EXAMPLE)
    box_dup[1][2] = "3"  # a second 3 in the top-left box; row 1 and column 2 have none
    assert Solution().isValidSudoku(box_dup) is False
    assert Solution().isValidSudoku(board_of(["." * 9] * 9)) is True
    assert Solution().isValidSudoku(board_of(SOLVED)) is True


def test_is_valid_sudoku_matches_units():
    # the solved board with random cells blanked and a few random digits
    # written over others, which may break it
    rng = random.Random(36)
    for _ in range(300):
        board = [[ch if rng.random() < 0.5 else "." for ch in row] for row in SOLVED]
        for _ in range(rng.randint(0, 2)):
            board[rng.randrange(9)][rng.randrange(9)] = str(rng.randint(1, 9))
        assert Solution().isValidSudoku(board) is valid_by_units(board), board
