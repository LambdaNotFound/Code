"""Disjoint-set union: a forest where each set is a tree named by its root.

Path halving plus union by size make each operation O(alpha(n)),
effectively constant. find is iterative, so deep chains never hit Python's
recursion limit. Lines marked SLOT change from problem to problem.
"""

from collections.abc import Hashable
from typing import Generic, TypeVar

K = TypeVar("K", bound=Hashable)


class DSU:
    """Union-find over 0..n-1. 323, 547, 200.

    >>> d = DSU(5)
    >>> d.union(0, 1), d.union(1, 2), d.union(0, 2), d.union(3, 4)
    (True, True, False, True)
    >>> d.count, d.size_of(2), d.size_of(4), d.find(0) == d.find(2), d.find(0) == d.find(3)
    (2, 3, 2, True, False)
    """

    def __init__(self, n: int) -> None:
        self.parent = list(range(n))
        self.size = [1] * n
        self.count = n  # number of sets

    def find(self, x: int) -> int:
        while self.parent[x] != x:
            self.parent[x] = self.parent[self.parent[x]]  # path halving
            x = self.parent[x]
        return x

    def union(self, a: int, b: int) -> bool:
        """Merge; False if a and b were already connected."""
        ra, rb = self.find(a), self.find(b)
        if ra == rb:
            return False
        if self.size[ra] < self.size[rb]:  # SLOT: or pick the root by a rule (1061)
            ra, rb = rb, ra
        self.parent[rb] = ra
        self.size[ra] += self.size[rb]
        self.count -= 1
        return True

    def size_of(self, x: int) -> int:
        return self.size[self.find(x)]


class KeyedDSU(Generic[K]):
    """Union-find over hashable keys, added on first sight. 721, 839, 947, 128.

    >>> d = KeyedDSU()
    >>> d.union("alice@x", "alice@y"), d.union("bob@x", "bob@y"), d.union("alice@y", "alice@x")
    (True, True, False)
    >>> d.count, d.find("carol") == "carol", d.count
    (2, True, 3)
    """

    def __init__(self) -> None:
        self.parent: dict[K, K] = {}
        self.size: dict[K, int] = {}
        self.count = 0

    def find(self, x: K) -> K:
        if x not in self.parent:
            self.parent[x], self.size[x] = x, 1
            self.count += 1
        while self.parent[x] != x:
            self.parent[x] = self.parent[self.parent[x]]
            x = self.parent[x]
        return x

    def union(self, a: K, b: K) -> bool:
        ra, rb = self.find(a), self.find(b)
        if ra == rb:
            return False
        if self.size[ra] < self.size[rb]:
            ra, rb = rb, ra
        self.parent[rb] = ra
        self.size[ra] += self.size[rb]
        self.count -= 1
        return True


def valid_tree(n: int, edges: list[list[int]]) -> bool:
    """Exactly n-1 edges and none closes a cycle. 261.

    >>> valid_tree(5, [[0, 1], [0, 2], [0, 3], [1, 4]]), valid_tree(5, [[0, 1], [1, 2], [2, 3], [1, 3], [1, 4]])
    (True, False)
    >>> valid_tree(4, [[0, 1], [2, 3]])
    False
    """
    if len(edges) != n - 1:
        return False
    d = DSU(n)
    return all(d.union(u, v) for u, v in edges)


def find_redundant_connection(edges: list[list[int]]) -> list[int]:
    """First edge whose ends are already connected; nodes 1..n. 684, 1319.

    >>> find_redundant_connection([[1, 2], [1, 3], [2, 3]])
    [2, 3]
    >>> find_redundant_connection([[1, 2], [2, 3], [3, 4], [1, 4], [1, 5]])
    [1, 4]
    """
    d = DSU(len(edges) + 1)
    return next(e for e in edges if not d.union(*e))


def calc_equation(equations: list[list[str]], values: list[float], queries: list[list[str]]) -> list[float]:
    """a/b queries from known ratios: weighted DSU, ratio[x] = x / parent[x]. 399, 990.

    >>> calc_equation([["a", "b"], ["b", "c"]], [2.0, 3.0], [["a", "c"], ["b", "a"], ["a", "e"], ["a", "a"], ["x", "x"]])
    [6.0, 0.5, -1.0, 1.0, -1.0]
    """
    parent: dict[str, str] = {}
    ratio: dict[str, float] = {}

    def find(x: str) -> tuple[str, float]:
        """Root of x and x / root, compressing the path on the way back."""
        path = []
        while parent[x] != x:
            path.append(x)
            x = parent[x]
        root, to_root = x, 1.0
        for node in reversed(path):  # nearest to the root first
            to_root *= ratio[node]
            parent[node], ratio[node] = root, to_root
        return root, (ratio[path[0]] if path else 1.0)

    for (a, b), v in zip(equations, values):
        for x in (a, b):
            if x not in parent:
                parent[x], ratio[x] = x, 1.0
        (ra, wa), (rb, wb) = find(a), find(b)  # a = wa*ra, b = wb*rb
        if ra != rb:
            parent[ra], ratio[ra] = rb, v * wb / wa  # a/b = v gives ra/rb = v*wb/wa
    out = []
    for a, b in queries:
        if a not in parent or b not in parent:
            out.append(-1.0)
            continue
        (ra, wa), (rb, wb) = find(a), find(b)
        out.append(wa / wb if ra == rb else -1.0)
    return out
