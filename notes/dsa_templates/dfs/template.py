"""Depth-first search on grids and graphs: counting connected regions,
measuring each region, and counting components of an edge list.

Python stops recursing near 1000 frames, and a 300x300 island is 90000 deep,
so these templates use an explicit stack. The recursive version reads more
naturally; it is safe only when depth is bounded (backtracking, small trees).
Lines marked SLOT change from problem to problem.
"""

DIRS = ((1, 0), (-1, 0), (0, 1), (0, -1))


def num_islands(grid: list[list[str]]) -> int:
    """Count groups of edge-connected "1" cells, sinking each in place. 200, 733.

    >>> num_islands([list("11000"), list("11000"), list("00100"), list("00011")])
    3
    """
    rows, cols = len(grid), len(grid[0])
    count = 0
    for r in range(rows):
        for c in range(cols):
            if grid[r][c] != "1":
                continue
            count += 1
            grid[r][c] = "0"  # mark when pushed, so a cell is pushed once
            stack = [(r, c)]
            while stack:
                cr, cc = stack.pop()
                for dr, dc in DIRS:
                    nr, nc = cr + dr, cc + dc
                    if 0 <= nr < rows and 0 <= nc < cols and grid[nr][nc] == "1":  # SLOT: in the region?
                        grid[nr][nc] = "0"
                        stack.append((nr, nc))
    return count


def max_area_of_island(grid: list[list[int]]) -> int:
    """Largest island's cell count; each fill measures its region. 695, 463, 827.

    >>> max_area_of_island([[0, 1, 1, 0], [0, 1, 0, 0], [1, 0, 1, 1]])
    3
    """
    rows, cols = len(grid), len(grid[0])
    best = 0
    for r in range(rows):
        for c in range(cols):
            if grid[r][c] != 1:
                continue
            grid[r][c] = 0
            stack, size = [(r, c)], 0
            while stack:
                cr, cc = stack.pop()
                size += 1  # SLOT: what one cell contributes
                for dr, dc in DIRS:
                    nr, nc = cr + dr, cc + dc
                    if 0 <= nr < rows and 0 <= nc < cols and grid[nr][nc] == 1:
                        grid[nr][nc] = 0
                        stack.append((nr, nc))
            best = max(best, size)
    return best


def count_components(n: int, edges: list[list[int]]) -> int:
    """Connected components of an undirected graph. 323, 547, 1971.

    >>> count_components(5, [[0, 1], [1, 2], [3, 4]]), count_components(4, [])
    (2, 4)
    """
    adj: list[list[int]] = [[] for _ in range(n)]
    for u, v in edges:
        adj[u].append(v)
        adj[v].append(u)  # SLOT: drop for a directed graph
    seen = [False] * n
    count = 0
    for start in range(n):
        if seen[start]:
            continue
        count += 1
        seen[start] = True
        stack = [start]
        while stack:
            for v in adj[stack.pop()]:
                if not seen[v]:
                    seen[v] = True
                    stack.append(v)
    return count
