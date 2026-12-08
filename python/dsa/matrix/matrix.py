"""
LeetCode matrix problems: spiral order, set matrix zeroes, rotate image

translated from go/dsa/matrix/matrix.go
"""


class Solution:
    """
    54. Spiral Matrix

    Peel the matrix ring by ring: take the top row left to right, the right
    column down, the bottom row right to left and the left column up, moving
    that side's bound inward after each walk. Rows go in as slices. The two
    guards stop the walks back along a last ring that is a single row or
    column, which would read its cells a second time.

    Time: O(m × n)
    Space: O(m + n) for one walk's temporary list, besides the output
    translated from go/dsa/matrix/matrix.go
    """

    def spiralOrder(self, matrix: list[list[int]]) -> list[int]:
        top, bottom, left, right = 0, len(matrix) - 1, 0, len(matrix[0]) - 1
        res = []
        while top <= bottom and left <= right:
            res += matrix[top][left:right + 1]  # top row, left to right
            top += 1
            res += [matrix[r][right] for r in range(top, bottom + 1)]  # right column, down
            right -= 1
            if top <= bottom:
                res += matrix[bottom][left:right + 1][::-1]  # bottom row, right to left
                bottom -= 1
            if left <= right:
                res += [matrix[r][left] for r in range(bottom, top - 1, -1)]  # left column, up
                left += 1
        return res

    """
    73. Set Matrix Zeroes

    Record which rows and columns hold a zero in one pass, then zero them.
    Zeroing during the first pass would spread: each new zero would mark its
    own row and column. A whole row is zeroed with one slice assignment.

    Time: O(m × n)
    Space: O(m + n) for the row and column sets
    translated from go/dsa/matrix/matrix.go
    """

    def setZeroes(self, matrix: list[list[int]]) -> None:
        rows, cols = set(), set()
        for i, row in enumerate(matrix):
            for j, value in enumerate(row):
                if value == 0:
                    rows.add(i)
                    cols.add(j)
        for i, row in enumerate(matrix):
            if i in rows:
                row[:] = [0] * len(row)
            else:
                for j in cols:
                    row[j] = 0

    # setZeroesMarkers, LeetCode's O(1)-space follow-up, keeps the flags in the
    # matrix itself: matrix[i][0] marks row i and matrix[0][j] marks column j.
    # Those cells belong to the first row and column, so whether the first row
    # and column hold a zero of their own is saved before any marking, and they
    # are zeroed last, after the rest has read its markers.
    # Time: O(m × n)
    # Space: O(1)
    def setZeroesMarkers(self, matrix: list[list[int]]) -> None:
        m, n = len(matrix), len(matrix[0])
        first_row_has_zero = 0 in matrix[0]
        first_col_has_zero = any(row[0] == 0 for row in matrix)

        for i in range(1, m):
            for j in range(1, n):
                if matrix[i][j] == 0:
                    matrix[i][0] = matrix[0][j] = 0

        for i in range(1, m):
            for j in range(1, n):
                if matrix[i][0] == 0 or matrix[0][j] == 0:
                    matrix[i][j] = 0

        if first_row_has_zero:
            matrix[0][:] = [0] * n
        if first_col_has_zero:
            for row in matrix:
                row[0] = 0

    """
    48. Rotate Image

    A clockwise quarter turn is a vertical flip and then a transpose. Reversing
    the rows moves matrix[i][j] to [n-1-i][j], and swapping across the main
    diagonal moves it on to [j][n-1-i], where the rotation puts it.
    matrix[:] = map(list, zip(*matrix[::-1])) is the one-liner, but it builds a
    new n × n matrix; LeetCode asks for the rotation in place. Go names this
    rotateImage.

         reverse      transpose
     1, 2, 3    7, 8, 9    7, 4, 1
     4, 5, 6    4, 5, 6    8, 5, 2
     7, 8, 9    1, 2, 3    9, 6, 3

    Time: O(n²)
    Space: O(1)
    translated from go/dsa/matrix/matrix.go
    """

    def rotate(self, matrix: list[list[int]]) -> None:
        matrix.reverse()  # reorders the row lists, not their elements
        for i in range(len(matrix)):
            for j in range(i + 1, len(matrix)):
                matrix[i][j], matrix[j][i] = matrix[j][i], matrix[i][j]
