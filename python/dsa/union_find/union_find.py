"""
LeetCode union find problems: number of connected components in an
undirected graph, longest consecutive sequence

translated from go/dsa/union_find/union_find.go (its templates, which
solve no LeetCode problem, stay Go only)
"""

from collections import defaultdict, deque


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
