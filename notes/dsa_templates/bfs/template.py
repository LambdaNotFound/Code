"""Breadth-first search: grid shortest path, multi-source distances, shortest
path over an implicit state graph, and bidirectional search.

Lines marked SLOT change from problem to problem. Always use
collections.deque: list.pop(0) is O(n).
"""

from collections import deque
from collections.abc import Callable, Hashable, Iterable
from typing import TypeVar

S = TypeVar("S", bound=Hashable)

DIRS = ((1, 0), (-1, 0), (0, 1), (0, -1))  # SLOT: 8 directions for 1091


def shortest_path_grid(grid: list[list[int]]) -> int:
    """Fewest steps from top-left to bottom-right through 0 cells, or -1.

    Level by level; mark a cell when it is enqueued. 1091, 1293.

    >>> shortest_path_grid([[0, 0, 0], [1, 1, 0], [1, 1, 0]])
    4
    >>> shortest_path_grid([[0, 1], [1, 0]])
    -1
    """
    rows, cols = len(grid), len(grid[0])
    if grid[0][0] != 0:
        return -1
    visited = {(0, 0)}
    queue = deque([(0, 0)])
    steps = 0
    while queue:
        for _ in range(len(queue)):  # exactly one level
            r, c = queue.popleft()
            if (r, c) == (rows - 1, cols - 1):  # SLOT: goal test
                return steps
            for dr, dc in DIRS:
                nr, nc = r + dr, c + dc
                if 0 <= nr < rows and 0 <= nc < cols and grid[nr][nc] == 0 and (nr, nc) not in visited:  # SLOT: passable?
                    visited.add((nr, nc))
                    queue.append((nr, nc))
        steps += 1
    return -1


def multi_source_distances(grid: list[list[int]]) -> list[list[int]]:
    """Each cell's distance to the nearest 0 cell. 542, 994, 286, 1162.

    >>> multi_source_distances([[0, 0, 0], [0, 1, 0], [1, 1, 1]])
    [[0, 0, 0], [0, 1, 0], [1, 2, 1]]
    """
    rows, cols = len(grid), len(grid[0])
    dist = [[-1] * cols for _ in range(rows)]  # -1: not reached; doubles as visited
    queue: deque[tuple[int, int]] = deque()
    for r in range(rows):
        for c in range(cols):
            if grid[r][c] == 0:  # SLOT: which cells are sources
                dist[r][c] = 0
                queue.append((r, c))
    while queue:
        r, c = queue.popleft()
        for dr, dc in DIRS:
            nr, nc = r + dr, c + dc
            if 0 <= nr < rows and 0 <= nc < cols and dist[nr][nc] == -1:
                dist[nr][nc] = dist[r][c] + 1
                queue.append((nr, nc))
    return dist


def shortest_path(start: S, is_goal: Callable[[S], bool], neighbors: Callable[[S], Iterable[S]]) -> int:
    """Fewest moves from start to a goal state in an implicit graph, or -1.

    The state carries whatever the problem needs. 127, 365, 752, 773, 1197.

    >>> shortest_path(0, lambda x: x == 10, lambda x: (x + 1, x * 2))
    5
    """
    seen = {start}
    queue = deque([(start, 0)])  # carrying the distance replaces the level loop
    while queue:
        state, steps = queue.popleft()
        if is_goal(state):
            return steps
        for nxt in neighbors(state):
            if nxt not in seen:
                seen.add(nxt)
                queue.append((nxt, steps + 1))
    return -1


def bidirectional_bfs(start: S, goal: S, neighbors: Callable[[S], Iterable[S]]) -> int:
    """Fewest moves between start and goal in an undirected graph, or -1.

    Grow the smaller frontier one level at a time; stop when a neighbor is in
    the other frontier. About 2·b^(d/2) states instead of b^d. 127, 433, 752.

    >>> def ladder(*words):
    ...     words = set(words)
    ...     def nxt(w):
    ...         for i in range(len(w)):
    ...             for ch in "abcdefghijklmnopqrstuvwxyz":
    ...                 cand = w[:i] + ch + w[i + 1:]
    ...                 if cand != w and cand in words:
    ...                     yield cand
    ...     return nxt
    >>> bidirectional_bfs("hit", "cog", ladder("hot", "dot", "dog", "lot", "log", "cog"))
    4
    >>> bidirectional_bfs("hit", "cog", ladder("hot", "dot", "lot"))
    -1
    """
    if start == goal:
        return 0
    front, back = {start}, {goal}
    seen = {start, goal}
    steps = 0
    while front and back:
        steps += 1
        if len(front) > len(back):
            front, back = back, front  # always grow the smaller side
        grown = set()
        for state in front:
            for nxt in neighbors(state):
                if nxt in back:
                    return steps  # the two searches meet
                if nxt not in seen:
                    seen.add(nxt)
                    grown.add(nxt)
        front = grown
    return -1
