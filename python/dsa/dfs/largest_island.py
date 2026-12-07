"""
LeetCode DFS problems: making a large island

translated from go/dsa/dfs/largest_island.go
"""


class Solution:
    """
    827. Making A Large Island

    Pass 1 labels every island with its own id and records its size. Pass 2
    tries flipping each water cell: the new island is the cell plus the sizes
    of the distinct islands around it, and a set of ids makes them distinct.
    With no water to flip, pass 1's single island of n² cells is the answer.
    Islands reach 500 × 500 cells, so the flood fill keeps its own stack.

    Time: O(n²)
    Space: O(n²) for the stack and the island sizes
    translated from go/dsa/dfs/largest_island.go
    """

    def largestIsland(self, grid: list[list[int]]) -> int:
        n = len(grid)

        def neighbors(row: int, col: int):
            for r, c in ((row, col + 1), (row, col - 1), (row + 1, col), (row - 1, col)):
                if 0 <= r < n and 0 <= c < n:
                    yield r, c

        def flood_fill(row: int, col: int, island_id: int) -> int:
            """Stamps every cell of one island with island_id; returns its size."""
            grid[row][col] = island_id  # overwriting the 1 doubles as the visited mark
            stack, size = [(row, col)], 0
            while stack:
                size += 1
                for r, c in neighbors(*stack.pop()):
                    if grid[r][c] == 1:
                        grid[r][c] = island_id
                        stack.append((r, c))
            return size

        # Pass 1: label each island with a unique id (>= 2) and record its size.
        island_size: dict[int, int] = {}
        for row in range(n):
            for col in range(n):
                if grid[row][col] == 1:
                    island_id = len(island_size) + 2
                    island_size[island_id] = flood_fill(row, col, island_id)
        best = max(island_size.values(), default=0)

        # Pass 2: flipping a water cell fuses all DISTINCT islands around it.
        for row in range(n):
            for col in range(n):
                if grid[row][col] == 0:
                    ids = {grid[r][c] for r, c in neighbors(row, col) if grid[r][c] >= 2}
                    best = max(best, 1 + sum(island_size[i] for i in ids))
        return best
