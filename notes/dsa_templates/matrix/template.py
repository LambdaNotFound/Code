"""2-D arrays: spiral traversal by shrinking bounds, rotation as transpose
plus reverse, in-place markers in the first row and column, and staircase
search in a sorted matrix.

Lines marked SLOT change from problem to problem. zip(*m) transposes, so
list(zip(*m[::-1])) is a rotated copy; the in-place versions below are what
48 and 73 require.
"""


def spiral_order(m: list[list[int]]) -> list[int]:
    """Values in clockwise spiral order; four shrinking bounds. 54, 59, 885.

    >>> spiral_order([[1, 2, 3, 4], [5, 6, 7, 8], [9, 10, 11, 12]])
    [1, 2, 3, 4, 8, 12, 11, 10, 9, 5, 6, 7]
    >>> spiral_order([[1], [2], [3]])
    [1, 2, 3]
    """
    top, bottom, left, right = 0, len(m) - 1, 0, len(m[0]) - 1
    out: list[int] = []
    while top <= bottom and left <= right:
        out.extend(m[top][c] for c in range(left, right + 1))
        top += 1
        out.extend(m[r][right] for r in range(top, bottom + 1))
        right -= 1
        if top <= bottom:  # a single remaining row is walked once
            out.extend(m[bottom][c] for c in range(right, left - 1, -1))
            bottom -= 1
        if left <= right:  # a single remaining column is walked once
            out.extend(m[r][left] for r in range(bottom, top - 1, -1))
            left += 1
    return out


def rotate(m: list[list[int]]) -> None:
    """Rotate a square matrix 90° clockwise in place: transpose, reverse rows. 48.

    >>> m = [[1, 2, 3], [4, 5, 6], [7, 8, 9]]
    >>> rotate(m)
    >>> m
    [[7, 4, 1], [8, 5, 2], [9, 6, 3]]
    """
    n = len(m)
    for i in range(n):
        for j in range(i + 1, n):
            m[i][j], m[j][i] = m[j][i], m[i][j]
    for row in m:
        row.reverse()  # SLOT: which axis to flip


def set_zeroes(m: list[list[int]]) -> None:
    """Zero the row and column of every 0, O(1) extra space. 73, 289.

    >>> m = [[0, 1, 2, 0], [3, 4, 5, 2], [1, 3, 1, 5]]
    >>> set_zeroes(m)
    >>> m
    [[0, 0, 0, 0], [0, 4, 5, 0], [0, 3, 1, 0]]
    """
    rows, cols = len(m), len(m[0])
    row0 = any(v == 0 for v in m[0])
    col0 = any(m[r][0] == 0 for r in range(rows))
    for r in range(1, rows):
        for c in range(1, cols):
            if m[r][c] == 0:
                m[r][0] = m[0][c] = 0  # markers
    for r in range(1, rows):
        for c in range(1, cols):
            if m[r][0] == 0 or m[0][c] == 0:
                m[r][c] = 0
    if row0:
        m[0] = [0] * cols
    if col0:
        for r in range(rows):
            m[r][0] = 0


def search_sorted(m: list[list[int]], target: int) -> bool:
    """Staircase search from the top-right corner, O(rows + cols). 240, 1351, 74.

    >>> m = [[1, 4, 7, 11], [2, 5, 8, 12], [3, 6, 9, 16], [10, 13, 14, 17]]
    >>> search_sorted(m, 5), search_sorted(m, 15)
    (True, False)
    """
    r, c = 0, len(m[0]) - 1
    while r < len(m) and c >= 0:
        if m[r][c] == target:
            return True
        if m[r][c] > target:
            c -= 1  # everything below in this column is larger still
        else:
            r += 1  # everything left in this row is smaller still
    return False
