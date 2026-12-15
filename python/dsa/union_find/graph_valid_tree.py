"""
LeetCode 261. Graph Valid Tree, by union find, DFS and BFS

translated from go/dsa/union_find/graph_valid_tree.go
"""

from collections import defaultdict, deque


class Solution:
    """
    261. Graph Valid Tree

    Given n nodes labelled 0..n-1 and a list of undirected edges, return
    whether the edges make a valid tree.

     1. a valid tree must have exactly n-1 edges
     2. no cycle in graph
     3. full connectivity

    With exactly n-1 edges, having no cycle is the same as being connected,
    so after the count check, union the ends of every edge: an edge whose
    ends already share a root closes a cycle. Union find with path
    compression and union by rank.

    Time: O(n + e · α(n))
    Space: O(n)
    translated from go/dsa/union_find/graph_valid_tree.go
    """

    def validTree(self, n: int, edges: list[list[int]]) -> bool:
        if len(edges) != n - 1:
            return False

        parent = list(range(n))
        rank = [0] * n

        def find(node: int) -> int:  # union by rank keeps this O(log n) deep
            if parent[node] != node:
                parent[node] = find(parent[node])  # path compression
            return parent[node]

        def union(a: int, b: int) -> bool:
            root_a, root_b = find(a), find(b)
            if root_a == root_b:
                return False  # same root = cycle detected
            # attach smaller rank tree under larger rank tree
            if rank[root_a] > rank[root_b]:
                parent[root_b] = root_a
            elif rank[root_a] < rank[root_b]:
                parent[root_a] = root_b
            else:
                parent[root_b] = root_a
                rank[root_a] += 1
            return True

        return all(union(a, b) for a, b in edges)

    # validTreeDFS: after the count check, a DFS from node 0 that skips the
    # edge back to its parent; reaching any other visited node is a cycle,
    # and a node left unvisited means the graph is disconnected. The
    # recursion goes as deep as the longest path, up to n = 2000 calls, and
    # Python's default recursion limit stops it near 1000, so submit
    # validTree.
    # Time: O(n + e)
    # Space: O(n + e)
    def validTreeDFS(self, n: int, edges: list[list[int]]) -> bool:
        if len(edges) != n - 1:
            return False

        adj_list: defaultdict[int, list[int]] = defaultdict(list)
        for src, dst in edges:
            adj_list[src].append(dst)
            adj_list[dst].append(src)

        visited = [False] * n

        def dfs(node: int, parent: int) -> bool:
            visited[node] = True
            for neighbor in adj_list[node]:
                if neighbor == parent:
                    continue  # skip parent edge — not a cycle in undirected graph
                if visited[neighbor]:
                    return False  # visited non-parent node = cycle detected
                if not dfs(neighbor, node):
                    return False
            return True

        # check no cycle from node 0, then full connectivity
        return dfs(0, -1) and all(visited)

    # validTreeBFS: the same check with a BFS, recording each node's parent.
    # Time: O(n + e)
    # Space: O(n + e)
    def validTreeBFS(self, n: int, edges: list[list[int]]) -> bool:
        # a valid tree must have exactly n-1 edges
        # more edges = cycle, fewer edges = disconnected
        if len(edges) != n - 1:
            return False

        adj_list: defaultdict[int, list[int]] = defaultdict(list)
        for src, dst in edges:
            adj_list[src].append(dst)
            adj_list[dst].append(src)

        visited = [False] * n
        parent = [-1] * n
        visited[0] = True
        queue = deque([0])
        while queue:
            cur = queue.popleft()
            for neighbor in adj_list[cur]:
                if neighbor == parent[cur]:
                    continue  # skip parent edge — not a cycle in undirected graph
                if visited[neighbor]:
                    return False  # visited non-parent node = cycle detected
                visited[neighbor] = True
                parent[neighbor] = cur
                queue.append(neighbor)

        # check all nodes were visited — ensures full connectivity
        return all(visited)
