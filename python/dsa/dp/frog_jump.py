"""
LeetCode DP problems: frog jump

translated from go/dsa/dp/frog_jump.go
"""

from collections import deque
from functools import cache


class Solution:
    """
    403. Frog Jump

    Given a list of stones positions (in units) in sorted ascending order, determine if the frog can cross the river by landing on the last stone. Initially, the frog is on the first stone and assumes the first jump must be 1 unit.

    If the frog's last jump was k units, its next jump must be either k - 1, k, or k + 1 units. The frog can only jump in the forward direction.

    jumps[pos] is the set of jump sizes that can land the frog on the stone at
    pos. The first stone starts with {0}, so the first jump can only be 1.
    Each size k offers k-1, k and k+1, and those that land on a stone join its
    set. Go indexes its sets by stone number and keeps a position-to-index
    map; a dict keyed by position does both jobs, and membership in it is the
    "is there a stone here" check.

    Time: O(n²), since stone i can be reached with at most i different sizes
    Space: O(n²)
    translated from go/dsa/dp/frog_jump.go
    """

    def canCross(self, stones: list[int]) -> bool:
        jumps: dict[int, set[int]] = {pos: set() for pos in stones}
        jumps[stones[0]].add(0)
        for pos in stones:
            for k in jumps[pos]:
                for step in (k - 1, k, k + 1):
                    if step > 0 and pos + step in jumps:
                        jumps[pos + step].add(step)  # a later stone's set, never this one
        return bool(jumps[stones[-1]])

    # canCrossBFS: the same states, (position, last jump), explored
    # breadth-first from (stones[0], 0) until one reaches the last stone.
    # Time: O(n²)
    # Space: O(n²) for the visited set and the queue
    def canCrossBFS(self, stones: list[int]) -> bool:
        on_stone = set(stones)
        start = (stones[0], 0)
        visited = {start}
        queue = deque([start])
        while queue:
            pos, k = queue.popleft()
            if pos == stones[-1]:
                return True
            for step in (k - 1, k, k + 1):
                nxt = (pos + step, step)
                if step > 0 and pos + step in on_stone and nxt not in visited:
                    visited.add(nxt)
                    queue.append(nxt)
        return False

    # canCrossDFS: the same states depth-first, with functools.cache recording
    # whether each one can still reach the last stone. Each jump nests one call
    # deeper. Python stops at 1,000 nested calls, and on 3.10 the cache wrapper
    # counts as one too: measured on triangular stones (0, 1, 3, 6, ...), where
    # the only way across lands on every stone, it reaches 497 stones on 3.10
    # and 996 on 3.12. Trying the longest jump first keeps the stack short
    # when there are shortcuts. The two versions above cover LeetCode's 2,000.
    # Time: O(n²)
    # Space: O(n²) for the cache, O(n) for the recursion
    def canCrossDFS(self, stones: list[int]) -> bool:
        on_stone = set(stones)

        @cache
        def dfs(pos: int, k: int) -> bool:
            if pos == stones[-1]:
                return True
            for step in (k + 1, k, k - 1):  # a loop, not any(...): one frame per jump, not two
                if step > 0 and pos + step in on_stone and dfs(pos + step, step):
                    return True
            return False

        return dfs(stones[0], 0)
