class Solution:
    """
    37. Sudoku Solver

    Fill the first empty cell with each digit that is valid there, recurse,
    and undo on failure. Validity scans the cell's row, column and 3 x 3 box.
    translated from go/dsa/backtracking/grid_paths_2d.go
    """

    def solveSudoku(self, board: list[list[str]]) -> None:
        def is_valid(row: int, col: int, num: str) -> bool:
            # the cell itself is still '.', so it never matches num
            if any(board[row][i] == num or board[i][col] == num for i in range(9)):
                return False
            start_row, start_col = row // 3 * 3, col // 3 * 3  # sub 3 x 3 board
            return all(
                board[r][c] != num
                for r in range(start_row, start_row + 3)
                for c in range(start_col, start_col + 3)
            )

        def backtrack() -> bool:
            for row in range(9):
                for col in range(9):
                    if board[row][col] == ".":
                        for num in "123456789":  # enumerate
                            if is_valid(row, col, num):
                                board[row][col] = num
                                if backtrack():
                                    return True
                                board[row][col] = "."
                        return False
            return True

        backtrack()

    # Bitmask alternative: rows[r], cols[c] and boxes[b] are 9-bit masks of the
    # digits already placed, so checking a digit is one AND against their
    # union instead of a 27-cell scan. The empty cells are listed once up front
    # and backtrack(k) fills empties[k], so no call re-scans the board.
    def solveSudokuBitmask(self, board: list[list[str]]) -> None:
        rows, cols, boxes = [0] * 9, [0] * 9, [0] * 9
        empties = []
        for r in range(9):
            for c in range(9):
                if board[r][c] == ".":
                    empties.append((r, c))
                    continue
                bit = 1 << (int(board[r][c]) - 1)
                rows[r] |= bit
                cols[c] |= bit
                boxes[r // 3 * 3 + c // 3] |= bit

        def backtrack(k: int) -> bool:
            if k == len(empties):
                return True
            r, c = empties[k]
            b = r // 3 * 3 + c // 3
            used = rows[r] | cols[c] | boxes[b]  # every digit this cell can't take

            for d in range(9):
                bit = 1 << d
                if used & bit:
                    continue
                rows[r] |= bit
                cols[c] |= bit
                boxes[b] |= bit
                board[r][c] = str(d + 1)

                if backtrack(k + 1):
                    return True

                rows[r] &= ~bit  # undo: clear the bit
                cols[c] &= ~bit
                boxes[b] &= ~bit
            board[r][c] = "."
            return False

        backtrack(0)

    """
    51. N-Queens

    Place one queen per row; a column is valid when no earlier row has a queen
    in the same column or on either diagonal through it.
    translated from go/dsa/backtracking/grid_paths_2d.go
    """

    def solveNQueens(self, n: int) -> list[list[str]]:
        result: list[list[str]] = []
        board = [["."] * n for _ in range(n)]  # mutable rows; Go rebuilds strings instead

        def is_valid(row: int, col: int) -> bool:
            # check all rows above
            if any(board[i][col] == "Q" for i in range(row)):
                return False
            # to upper-left diagonal, then upper-right: zip stops at the board edge
            for cells in (zip(range(row - 1, -1, -1), range(col - 1, -1, -1)),
                          zip(range(row - 1, -1, -1), range(col + 1, n))):
                if any(board[i][j] == "Q" for i, j in cells):
                    return False
            return True

        def backtrack(row: int) -> None:
            if row == n:
                result.append(["".join(line) for line in board])
                return
            for col in range(n):
                if is_valid(row, col):
                    board[row][col] = "Q"
                    backtrack(row + 1)
                    board[row][col] = "."

        backtrack(0)
        return result

    # Lookup alternative: cols, diag (row + col) and anti_diag (row - col)
    # record which column and diagonals already hold a queen, since every cell
    # on one diagonal shares row + col and on the other row - col. A placement
    # check is three set lookups instead of walking up the board, and strings
    # are built only for a finished board.
    def solveNQueensLookup(self, n: int) -> list[list[str]]:
        result: list[list[str]] = []
        queens = [0] * n  # queens[row] = column of that row's queen
        cols: set[int] = set()
        diag: set[int] = set()
        anti_diag: set[int] = set()

        def backtrack(row: int) -> None:
            if row == n:
                result.append(["." * c + "Q" + "." * (n - c - 1) for c in queens])
                return
            for col in range(n):
                if col in cols or row + col in diag or row - col in anti_diag:
                    continue
                queens[row] = col
                cols.add(col)
                diag.add(row + col)
                anti_diag.add(row - col)
                backtrack(row + 1)
                cols.remove(col)
                diag.remove(row + col)
                anti_diag.remove(row - col)

        backtrack(0)
        return result
