class Solution:
    """
    1730. Shortest Path to Get Food

    '*' is where you are (exactly one cell), '#' is food, 'O' is free space and
    'X' is an obstacle. Moving in four directions, return the length of the
    shortest path to any food cell, or -1 if there is none.

    BFS level by level from '*': every step costs 1, so the first food cell
    reached is the closest one.

    Marks visited cells as 'X' in the grid.

    Time: O(m*n)
    Space: O(m*n), the queue
    """
    def getFood(self, grid: list[list[str]]) -> int:
        rows, cols = len(grid), len(grid[0])
        queue = [(r, c) for r in range(rows) for c in range(cols) if grid[r][c] == '*']
        for r, c in queue:
            grid[r][c] = 'X'

        steps = 0
        while queue:
            steps += 1
            next_queue = []
            for r, c in queue:
                for nr, nc in ((r, c + 1), (r + 1, c), (r - 1, c), (r, c - 1)):
                    if not (0 <= nr < rows and 0 <= nc < cols) or grid[nr][nc] == 'X':
                        continue
                    if grid[nr][nc] == '#':
                        return steps
                    grid[nr][nc] = 'X'
                    next_queue.append((nr, nc))
            queue = next_queue
        return -1
