"""
LeetCode union find problems: number of connected components in an
undirected graph, longest consecutive sequence; and four union find
templates, which solve no LeetCode problem

translated from go/dsa/union_find/union_find.go
"""

from collections import defaultdict, deque


def union_find_string(graph: list[tuple[str, str]]) -> int:
    """
    Union Find Template (string nodes)

    find creates a node the first time it meets it, then follows parents to
    the root, pointing each node on the way straight at the root (path
    compression). union links one root under the other and reports whether
    the two were apart. Returns the number of components among the nodes
    the edges name.

    To finalize the map, call find on every node after all unions, as the
    count at the end does.

    find walks up in a loop where Go recurses: with no rank or size, a run
    of unions can build a tree as deep as there are nodes, and Python stops
    recursing near 1000 calls.

    translated from go/dsa/union_find/union_find.go (unionFindString)
    """
    parent: dict[str, str] = {}

    def find(x: str) -> str:
        parent.setdefault(x, x)
        root = x
        while parent[root] != root:
            root = parent[root]
        while parent[x] != root:  # second pass: point the path at the root
            parent[x], x = root, parent[x]
        return root

    def union(x: str, y: str) -> bool:
        root_x, root_y = find(x), find(y)
        if root_x == root_y:
            return False
        parent[root_x] = root_y
        return True

    for x, y in graph:
        union(x, y)

    return len({find(x) for x in parent})


def union_find(n: int, graph: list[tuple[int, int]]) -> int:
    """
    Union Find Template

    Nodes 0..n-1, each its own parent at first, with path compression in
    find. Returns the number of components: n, less one for every union
    that joins two.

    find loops for the same reason as in union_find_string.

    translated from go/dsa/union_find/union_find.go (unionFind)
    """
    parent = list(range(n))

    def find(x: int) -> int:
        root = x
        while parent[root] != root:
            root = parent[root]
        while parent[x] != root:  # second pass: point the path at the root
            parent[x], x = root, parent[x]
        return root

    def union(x: int, y: int) -> bool:
        root_x, root_y = find(x), find(y)
        if root_x == root_y:
            return False
        parent[root_x] = root_y
        return True

    components = n
    for x, y in graph:
        if union(x, y):
            components -= 1
    return components


def union_find_by_rank(n: int, graph: list[tuple[int, int]]) -> int:
    """
    union hangs the root of lower rank (a bound on its tree's height) under
    the other, so trees stay O(log n) tall even without path compression.
    That is also why find can recurse here: no tree is deeper than log2(n).

    translated from go/dsa/union_find/union_find.go (unionFindByRank)
    """
    parent = list(range(n))
    rank = [0] * n

    def find(x: int) -> int:
        if x != parent[x]:
            parent[x] = find(parent[x])
        return parent[x]

    def union(x: int, y: int) -> bool:
        root_x, root_y = find(x), find(y)
        if root_x == root_y:
            return False
        if rank[root_x] < rank[root_y]:
            parent[root_x] = root_y
        elif rank[root_x] > rank[root_y]:
            parent[root_y] = root_x
        else:
            parent[root_y] = root_x
            rank[root_x] += 1
        return True

    components = n
    for x, y in graph:
        if union(x, y):
            components -= 1
    return components


def union_find_by_size(n: int, graph: list[tuple[int, int]]) -> int:
    """
    union hangs the smaller tree under the larger, which gives the same
    O(log n) height bound, so find recurses here too.

    translated from go/dsa/union_find/union_find.go (unionFindBySize)
    """
    parent = list(range(n))
    size = [1] * n

    def find(x: int) -> int:
        if x != parent[x]:
            parent[x] = find(parent[x])
        return parent[x]

    def union(x: int, y: int) -> bool:
        root_x, root_y = find(x), find(y)
        if root_x == root_y:
            return False
        if size[root_x] < size[root_y]:
            parent[root_x] = root_y
            size[root_y] += size[root_x]
        else:
            parent[root_y] = root_x
            size[root_x] += size[root_y]
        return True

    components = n
    for x, y in graph:
        if union(x, y):
            components -= 1
    return components


class Solution:
    """
    323. Number of Connected Components in an Undirected Graph

    Return the number of connected components among nodes 0..n-1.

    Union find with path compression and union by size: start with n
    components, and each edge that joins two of them removes one.

    Time:
    initialize parent/size:   O(n)
    process each edge:        O(e · α(n))   ← e unions, each costs α(n) amortized

    total:                    O(n + e · α(n)), in practice this is O(n + e).

    Amortized find cost, union by rank/size only: O(log n)

    Space: O(n)
    translated from go/dsa/union_find/union_find.go
    """

    def countComponents(self, n: int, edges: list[list[int]]) -> int:
        parent = list(range(n))
        size = [1] * n

        def find(x: int) -> int:  # union by size keeps this O(log n) deep
            if parent[x] != x:
                parent[x] = find(parent[x])
            return parent[x]

        def union(x: int, y: int) -> bool:
            root_x, root_y = find(x), find(y)
            if root_x == root_y:
                return False
            if size[root_x] < size[root_y]:
                root_x, root_y = root_y, root_x
            parent[root_y] = root_x
            size[root_x] += size[root_y]
            return True

        components = n
        for a, b in edges:
            if union(a, b):
                components -= 1
        return components

    # countComponentsBFS: a BFS from each node not yet visited marks one
    # whole component.
    # Time: O(n + e)
    # Space: O(n + e)
    def countComponentsBFS(self, n: int, edges: list[list[int]]) -> int:
        adj_list: defaultdict[int, list[int]] = defaultdict(list)
        for a, b in edges:
            adj_list[a].append(b)
            adj_list[b].append(a)

        visited = [False] * n
        components = 0
        for node in range(n):
            if visited[node]:
                continue
            # BFS from unvisited node — explores entire component
            components += 1
            visited[node] = True
            queue = deque([node])
            while queue:
                cur = queue.popleft()
                for neighbor in adj_list[cur]:
                    if not visited[neighbor]:
                        visited[neighbor] = True
                        queue.append(neighbor)
        return components

    # countComponentsDFS: the same with a recursive DFS, which goes as deep
    # as the longest path, up to n = 2000 calls. Python's default recursion
    # limit stops it near 1000, so submit countComponents.
    # Time: O(n + e)
    # Space: O(n + e)
    def countComponentsDFS(self, n: int, edges: list[list[int]]) -> int:
        adj_list: defaultdict[int, list[int]] = defaultdict(list)
        for a, b in edges:
            adj_list[a].append(b)
            adj_list[b].append(a)

        visited = [False] * n

        def dfs(node: int) -> None:
            visited[node] = True
            for neighbor in adj_list[node]:
                if not visited[neighbor]:
                    dfs(neighbor)

        components = 0
        for node in range(n):
            if not visited[node]:
                components += 1
                dfs(node)
        return components

    """
    128. Longest Consecutive Sequence

    Return the length of the longest run of consecutive integers in nums,
    in O(n) time.

    HashSet is strictly simpler for this problem — Union Find shines when the problem has dynamic updates
    (adding numbers one by one and querying max sequence length after each insertion).
    go/dsa/hash_table/set.go (and python/dsa/hash_table/set.py) has the hash-set version.

    Each number is a node; union it with num+1 when that is present, and
    keep each component's size at its root. The answer is the largest size.

    Time: O(n · α(n))
    Space: O(n)
    translated from go/dsa/union_find/union_find.go
    """

    class UnionFind:
        def __init__(self):
            self.parent: dict[int, int] = {}
            self.rank: dict[int, int] = {}
            self.size: dict[int, int] = {}  # size of each component

        def add(self, x: int) -> None:
            if x not in self.parent:
                self.parent[x], self.rank[x], self.size[x] = x, 0, 1

        def find(self, x: int) -> int:  # union by rank keeps this O(log n) deep
            if self.parent[x] != x:
                self.parent[x] = self.find(self.parent[x])  # path compression
            return self.parent[x]

        def union(self, x: int, y: int) -> None:
            px, py = self.find(x), self.find(y)
            if px == py:
                return
            if self.rank[px] < self.rank[py]:  # union by rank
                px, py = py, px
            self.parent[py] = px
            self.size[px] += self.size[py]
            if self.rank[px] == self.rank[py]:
                self.rank[px] += 1

        def max_size(self) -> int:
            return max((self.size[x] for x, px in self.parent.items() if x == px), default=0)

    def longestConsecutive(self, nums: list[int]) -> int:
        uf = self.UnionFind()
        num_set = set(nums)
        for num in nums:
            uf.add(num)
        for num in nums:
            if num + 1 in num_set:
                uf.union(num, num + 1)  # union consecutive neighbors
        return uf.max_size()
