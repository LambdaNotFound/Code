"""
Reverse multi-source BFS

If you run BFS forward (from each query cell toward the targets):
    each cell needs its own BFS → O(m×n) BFS runs → O(m²×n²) total, no shared work between cells

If you run BFS backward (from the targets outward):
    one BFS from all targets simultaneously → O(m×n) total, all cells get answered in a single pass
    shared work — the wavefront reaches every cell exactly once

Whenever you have multiple sources and multiple queries, reverse the direction
so the sources become the BFS seeds. Each query cell gets answered the moment
the wavefront reaches it.

translated from go/dsa/bfs/update_matrix.go
"""

from collections import deque


class Solution:
    """
    542. 01 Matrix
    a multi-source BFS approach

    Start the BFS from every zero cell. The first visit to a cell is the
    shortest, so -1 only has to mean "not visited yet".

    Time: O(m * n), each cell is queued once
    Space: O(m * n), queue + dist matrix
    translated from go/dsa/bfs/update_matrix.go
    """

    def updateMatrix(self, mat: list[list[int]]) -> list[list[int]]:
        m, n = len(mat), len(mat[0])
        dist = [[0 if val == 0 else -1 for val in row] for row in mat]
        queue = deque((r, c) for r in range(m) for c in range(n) if mat[r][c] == 0)

        while queue:
            row, col = queue.popleft()
            for dr, dc in ((0, 1), (1, 0), (0, -1), (-1, 0)):
                r, c = row + dr, col + dc
                if 0 <= r < m and 0 <= c < n and dist[r][c] == -1:
                    dist[r][c] = dist[row][col] + 1
                    queue.append((r, c))
        return dist
