from collections import deque
from collections.abc import Iterator


class Solution:
    """
    417. Pacific Atlantic Water Flow

    multi-source BFS, DFS

    Search uphill from each ocean's border cells. A cell drains to both oceans
    when both searches reach it, which is a set intersection.

    Time: O(m * n) Space: O(m * n)
    translated from go/dsa/bfs/pacific_atlantic.go
    """

    # Go's DFS is recursive. This one keeps its own stack, because on a
    # 200 x 200 grid the recursion can go 40,000 calls deep.
    def pacificAtlanticDFS(self, heights: list[list[int]]) -> list[list[int]]:
        def dfs(border: set[tuple[int, int]]) -> set[tuple[int, int]]:
            reachable = set(border)
            stack = list(border)
            while stack:
                for cell in self._uphill(heights, *stack.pop()):
                    if cell not in reachable:
                        reachable.add(cell)
                        stack.append(cell)
            return reachable

        pacific, atlantic = self._borders(heights)
        return [list(cell) for cell in sorted(dfs(pacific) & dfs(atlantic))]

    # The same search with a queue: cells come out in order of distance.
    def pacificAtlanticBFS(self, heights: list[list[int]]) -> list[list[int]]:
        def bfs(border: set[tuple[int, int]]) -> set[tuple[int, int]]:
            reachable = set(border)  # mark on seed, not on dequeue
            queue = deque(border)
            while queue:
                for cell in self._uphill(heights, *queue.popleft()):
                    if cell not in reachable:
                        reachable.add(cell)
                        queue.append(cell)
            return reachable

        pacific, atlantic = self._borders(heights)
        return [list(cell) for cell in sorted(bfs(pacific) & bfs(atlantic))]

    @staticmethod
    def _borders(
        heights: list[list[int]],
    ) -> tuple[set[tuple[int, int]], set[tuple[int, int]]]:
        """The cells touching the Pacific (top, left) and Atlantic (bottom, right)."""
        m, n = len(heights), len(heights[0]) if heights else 0
        cells = [(r, c) for r in range(m) for c in range(n)]
        pacific = {(r, c) for r, c in cells if r == 0 or c == 0}
        atlantic = {(r, c) for r, c in cells if r == m - 1 or c == n - 1}
        return pacific, atlantic

    @staticmethod
    def _uphill(heights: list[list[int]], row: int, col: int) -> Iterator[tuple[int, int]]:
        """The neighbors at least as high, from which water can flow to this cell."""
        for dr, dc in ((0, 1), (0, -1), (1, 0), (-1, 0)):
            r, c = row + dr, col + dc
            if (
                0 <= r < len(heights)
                and 0 <= c < len(heights[0])
                and heights[r][c] >= heights[row][col]
            ):
                yield r, c
