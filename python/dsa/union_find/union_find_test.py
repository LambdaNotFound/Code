"""
Unit tests for union_find.py — LeetCode 323 and 128
"""

import random
from collections import deque

import pytest

from dsa.union_find.union_find import Solution

COMPONENT_METHODS = ["countComponents", "countComponentsBFS", "countComponentsDFS"]


def components_brute(n: int, edges: list[list[int]]) -> int:
    """Count components with a BFS over an adjacency list."""
    adj: list[list[int]] = [[] for _ in range(n)]
    for a, b in edges:
        adj[a].append(b)
        adj[b].append(a)
    seen, count = [False] * n, 0
    for start in range(n):
        if seen[start]:
            continue
        count += 1
        seen[start] = True
        queue = deque([start])
        while queue:
            for nxt in adj[queue.popleft()]:
                if not seen[nxt]:
                    seen[nxt] = True
                    queue.append(nxt)
    return count


def random_graph(rng: random.Random, n: int, count: int) -> list[list[int]]:
    """Up to count distinct edges between distinct nodes."""
    seen, edges = set(), []
    for _ in range(20 * count):
        if len(edges) == count:
            break
        a, b = rng.randrange(n), rng.randrange(n)
        if a != b and (a, b) not in seen and (b, a) not in seen:
            seen.add((a, b))
            edges.append([a, b])
    return edges


@pytest.mark.parametrize("method", COMPONENT_METHODS)
@pytest.mark.parametrize("n, edges, want", [
    # same cases as Test_countComponents in go/dsa/union_find/union_find_test.go
    (5, [[0, 1], [1, 2], [3, 4]], 2),
    (5, [[0, 1], [1, 2], [2, 3], [3, 4]], 1),
    (4, [], 4),
    (3, [[0, 1], [1, 2], [0, 2]], 1),
    (1, [], 1),
    (2, [[0, 1]], 1),
    (2, [], 2),
    (5, [[0, 1], [0, 2], [0, 3]], 2),
    (4, [[0, 1], [1, 2], [3, 1]], 1),
])
def test_countComponents(method, n, edges, want):
    assert getattr(Solution(), method)(n, edges) == want


@pytest.mark.parametrize("nums, want", [
    # same cases as Test_longestConsecutive in go/dsa/union_find/union_find_test.go
    ([100, 4, 200, 1, 3, 2], 4),
    ([0, 3, 7, 2, 5, 8, 4, 6, 0, 1], 9),
    ([], 0),
    ([5], 1),
    ([2, 2, 2], 1),
    ([1, 3, 5, 7], 1),
    ([1, 2, 10, 11, 12], 3),
])
def test_longestConsecutive(nums, want):
    assert Solution().longestConsecutive(nums) == want


def test_UnionFind():
    # same checks as Test_UnionFind_map in go/dsa/union_find/union_find_test.go
    uf = Solution.UnionFind()
    assert uf.max_size() == 0
    uf.add(42)
    uf.add(42)  # a second add is a no-op
    assert uf.find(42) == 42 and uf.max_size() == 1
    for x in (1, 2, 3):
        uf.add(x)
    uf.union(1, 2)
    uf.union(1, 2)  # redundant
    assert uf.max_size() == 2
    uf.union(2, 3)
    assert uf.find(1) == uf.find(2) == uf.find(3)
    assert uf.max_size() == 3
    # a single node joins a ranked root
    uf.add(4)
    uf.union(4, 1)
    assert uf.find(4) == uf.find(1) and uf.max_size() == 4


def test_components_matches_brute():
    rng = random.Random(1)
    sol = Solution()
    for _ in range(3000):
        n = rng.randint(1, 10)
        edges = random_graph(rng, n, rng.randrange(2 * n))
        want = components_brute(n, edges)
        for method in COMPONENT_METHODS:
            assert getattr(sol, method)(n, edges) == want, (method, n, edges)


def test_longestConsecutive_matches_brute():
    rng = random.Random(2)
    for _ in range(3000):
        nums = [rng.randint(-10, 10) for _ in range(rng.randrange(12))]
        best, run, prev = 0, 0, None
        for x in sorted(set(nums)):
            run = run + 1 if prev is not None and x == prev + 1 else 1
            best, prev = max(best, run), x
        assert Solution().longestConsecutive(nums) == best, nums


def test_union_find_large_inputs():
    rng = random.Random(3)
    sol = Solution()

    # 323: n = 2000 with 5000 edges, and a 2000-node path
    edges = random_graph(rng, 2000, 5000)
    path = [[i - 1, i] for i in range(1, 2000)]
    for method in ["countComponents", "countComponentsBFS"]:
        assert getattr(sol, method)(2000, edges) == components_brute(2000, edges)
        assert getattr(sol, method)(2000, path) == 1
    # the DFS version recurses once per node of a path; Python stops near
    # 1000 calls, so it gets a 300-node path
    assert sol.countComponentsDFS(300, [[i - 1, i] for i in range(1, 300)]) == 1
    small = random_graph(rng, 300, 750)  # a DFS here is at most 300 calls deep
    assert sol.countComponentsDFS(300, small) == components_brute(300, small)

    # 128: 10^5 numbers in [-10^9, 10^9] with a run of 50,000 planted
    nums = [rng.randint(-10**9, 10**9) for _ in range(100000)]
    for i in range(50000):
        nums[2 * i] = 10**9 - i
    assert sol.longestConsecutive(nums) >= 50000
    assert sol.longestConsecutive(list(range(100000, 0, -1))) == 100000


def test_countComponentsDFS_recursion_limit():
    # the reason countComponents is the one to submit
    with pytest.raises(RecursionError):
        Solution().countComponentsDFS(2000, [[i - 1, i] for i in range(1, 2000)])
