"""Grid DP: dp[r][c] from the cell above and the cell to the left. Row-major
order computes both first, and one row suffices: row[c] still holds the cell
above until overwritten, and row[c-1] already holds the cell to the left.
"""

from math import inf


def unique_paths_with_obstacles(grid: list[list[int]]) -> int:
    """Right/down paths avoiding cells marked 1. 63, 62.

    >>> unique_paths_with_obstacles([[0, 0, 0], [0, 1, 0], [0, 0, 0]])
    2
    >>> unique_paths_with_obstacles([[0, 1], [0, 0]]), unique_paths_with_obstacles([[1]])
    (1, 0)
    """
    row = [1] + [0] * (len(grid[0]) - 1)
    for cells in grid:
        for c, cell in enumerate(cells):
            if cell == 1:  # SLOT: blocked cells
                row[c] = 0
            elif c > 0:
                row[c] += row[c - 1]  # above (old row[c]) + left
    return row[-1]


def min_path_sum(grid: list[list[int]]) -> int:
    """Smallest right/down path sum; a virtual 0 above the start. 64, 120, 931.

    >>> min_path_sum([[1, 3, 1], [1, 5, 1], [4, 2, 1]]), min_path_sum([[1, 2, 3], [4, 5, 6]])
    (7, 12)
    """
    row: list[float] = [0] + [inf] * (len(grid[0]) - 1)
    for cells in grid:
        for c, v in enumerate(cells):
            row[c] = v + min(row[c], row[c - 1] if c else inf)  # SLOT: the combine
    return int(row[-1])


def maximal_square(matrix: list[list[str]]) -> int:
    """Largest square of '1's: side = 1 + min(up, left, up-left). 221, 1277.

    >>> maximal_square([list("10100"), list("10111"), list("11111"), list("10010")])
    4
    >>> maximal_square([list("01"), list("10")]), maximal_square([["0"]])
    (1, 0)
    """
    row = [0] * (len(matrix[0]) + 1)  # row[c+1] is dp[.][c]; row[0] pads the left edge
    best = 0
    for cells in matrix:
        diag = 0
        for c, ch in enumerate(cells):
            up = row[c + 1]
            row[c + 1] = 1 + min(up, row[c], diag) if ch == "1" else 0
            best = max(best, row[c + 1])
            diag = up
    return best * best
