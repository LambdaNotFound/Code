"""
LeetCode matrix problems: sparse matrix multiplication

translated from go/dsa/matrix/sparse_matrix_multiplication.go
"""


class Solution:
    """
    311. Sparse Matrix Multiplication

    Given mat1 (m × k) and mat2 (k × n), return their product (m × n), where
    result[i][j] = Σ mat1[i][t] × mat2[t][j] over t in [0, k).

    Loop in i, t, j order: each nonzero mat1[i][t] adds itself times row t of
    mat2 into row i of the result, and a zero mat1[i][t] skips that whole row
    of mat2.

    Time: O(m·k·n) at worst; O(m·k + z·n), with z the nonzeros in mat1
    Space: O(1) besides the result
    translated from go/dsa/matrix/sparse_matrix_multiplication.go
    """

    def multiply(self, mat1: list[list[int]], mat2: list[list[int]]) -> list[list[int]]:
        result = [[0] * len(mat2[0]) for _ in mat1]
        for row, out in zip(mat1, result):
            for a, mat2_row in zip(row, mat2):
                if a:  # a zero skips row t of mat2
                    for j, b in enumerate(mat2_row):
                        out[j] += a * b
        return result

    # multiplyCompressed skips the zeros in mat2 as well: it first stores each
    # row of both matrices as its (column, value) nonzeros, so the inner loop
    # meets only pairs of nonzeros. It pays off when mat2 is sparse too.
    # Time: O(m·k + k·n) to compress, plus one step per pair mat1[i][t],
    # mat2[t][j] that are both nonzero
    # Space: O(nonzeros in mat1 and mat2) for the compressed rows
    def multiplyCompressed(self, mat1: list[list[int]], mat2: list[list[int]]) -> list[list[int]]:
        def compress(mat: list[list[int]]) -> list[list[tuple[int, int]]]:
            return [[(col, val) for col, val in enumerate(row) if val] for row in mat]

        sparse2 = compress(mat2)
        result = [[0] * len(mat2[0]) for _ in mat1]
        for row, out in zip(compress(mat1), result):
            for t, a in row:
                for j, b in sparse2[t]:
                    out[j] += a * b
        return result
