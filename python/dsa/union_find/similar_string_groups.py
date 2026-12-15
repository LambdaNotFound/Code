"""
LeetCode 839. Similar String Groups, by BFS and by union find

translated from go/dsa/union_find/similar_string_groups.go
"""

from collections import deque


class Solution:
    """
    839. Similar String Groups

    Two strings are similar if they are equal or one swap of two letters
    turns one into the other, and similarity chains into groups. Return the
    number of groups. Every string in strs is an anagram of every other, so
    exactly two differing positions always mean one swap.

    1. BFS
        a). optimized isSimilar(a, b string)
        b). index based visited array, e.g. strs = ["abc","abc"]

    2. union-find

    A BFS from each string not yet grouped compares it with every other
    string; each BFS is one group.

    Time: O(n² · L), n strings of length L
    Space: O(n)
    translated from go/dsa/union_find/similar_string_groups.go
    """

    def numSimilarGroups(self, strs: list[str]) -> int:
        def is_similar(a: str, b: str) -> bool:
            diffs = 0
            for x, y in zip(a, b):
                if x != y:
                    diffs += 1
                    if diffs > 2:
                        return False  # early exit
            return diffs in (0, 2)  # identical or exactly one swap apart

        n = len(strs)
        visited = [False] * n
        groups = 0
        for i in range(n):
            if visited[i]:
                continue
            groups += 1
            visited[i] = True
            queue = deque([i])
            while queue:
                cur = queue.popleft()
                for j in range(n):
                    if not visited[j] and is_similar(strs[cur], strs[j]):
                        visited[j] = True
                        queue.append(j)
        return groups

    # numSimilarGroupsUF: union every similar pair; groups start at n and
    # drop by one for each union that joins two. find has no rank, so it can
    # go n = 300 calls deep, inside Python's limit.
    # Time: O(n² · L)
    # Space: O(n)
    def numSimilarGroupsUF(self, strs: list[str]) -> int:
        def is_similar(a: str, b: str) -> bool:
            diffs = 0
            for x, y in zip(a, b):
                if x != y:
                    diffs += 1
                    if diffs > 2:
                        return False
            return diffs in (0, 2)

        n = len(strs)
        parent = list(range(n))

        def find(x: int) -> int:
            if parent[x] != x:
                parent[x] = find(parent[x])  # path compression
            return parent[x]

        def union(x: int, y: int) -> bool:
            root_x, root_y = find(x), find(y)
            if root_x == root_y:
                return False
            parent[root_x] = root_y
            return True

        groups = n
        for i in range(n):
            for j in range(i + 1, n):
                if is_similar(strs[i], strs[j]) and union(i, j):
                    groups -= 1  # one fewer independent group after merging
        return groups
