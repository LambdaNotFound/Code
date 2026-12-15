"""
LeetCode 310. Minimum Height Trees, by trimming leaves and by two BFS passes

translated from go/dsa/topological_sort/find_min_height_trees.go
"""

from collections import deque


class Solution:
    """
    310. Minimum Height Trees | NOT classic topo sort, Tree center = optimal root

    Given a tree of n nodes labelled from 0 to n - 1,
    Return a list of all MHTs' root labels.

    The height of a rooted tree is the number of edges on the
    longest downward path between the root and a leaf.

    The best roots are the tree's centre: the middle one or two nodes of a
    longest path. Trim every leaf at once, layer by layer, the way Kahn's
    algorithm removes zero-indegree nodes; each layer takes a node off both
    ends of every longest path. When the nodes left are all leaves of the
    current layer (one or two of them), they are the centre.

    Time: O(n)
    Space: O(n)
    translated from go/dsa/topological_sort/find_min_height_trees.go
    """

    def findMinHeightTrees(self, n: int, edges: list[list[int]]) -> list[int]:
        if n == 1:
            return [0]

        degree = [0] * n
        adj_list: list[list[int]] = [[] for _ in range(n)]
        for a, b in edges:
            degree[a] += 1
            degree[b] += 1
            adj_list[a].append(b)
            adj_list[b].append(a)

        queue = deque(i for i in range(n) if degree[i] == 1)
        nodes_left = n
        while len(queue) < nodes_left:
            size = len(queue)
            nodes_left -= size
            for _ in range(size):
                node = queue.popleft()
                for neighbor in adj_list[node]:
                    degree[neighbor] -= 1
                    if degree[neighbor] == 1:
                        queue.append(neighbor)

        return list(queue)

    # findMinHeightTreesTwoPassBFS finds the centre directly. A BFS from any
    # node ends at one end of a longest path (a diameter), a BFS from that
    # end reaches the other, and the parent links trace the path between
    # them. Its middle one or two nodes are the answer.
    #
    # Time: O(n), two BFS passes
    # Space: O(n)
    def findMinHeightTreesTwoPassBFS(self, n: int, edges: list[list[int]]) -> list[int]:
        if n == 1:
            return [0]

        # build adjacency list
        graph: list[list[int]] = [[] for _ in range(n)]
        for a, b in edges:
            graph[a].append(b)
            graph[b].append(a)

        # BFS from a given start, returns (farthest node, parent list)
        def bfs(start: int) -> tuple[int, list[int]]:
            dist = [-1] * n
            parent = [-1] * n
            dist[start] = 0
            queue = deque([start])
            farthest = start
            while queue:
                node = queue.popleft()
                if dist[node] > dist[farthest]:
                    farthest = node
                for neighbor in graph[node]:
                    if dist[neighbor] == -1:
                        dist[neighbor] = dist[node] + 1
                        parent[neighbor] = node
                        queue.append(neighbor)
            return farthest, parent

        # pass 1: find one endpoint of the diameter
        endpoint1, _ = bfs(0)

        # pass 2: find other endpoint + track path
        endpoint2, parent = bfs(endpoint1)

        # reconstruct diameter path from endpoint2 back to endpoint1
        path: list[int] = []
        node = endpoint2
        while node != -1:
            path.append(node)
            node = parent[node]

        # centers are middle node(s) of diameter path
        mid = len(path) // 2
        if len(path) % 2 == 1:
            return [path[mid]]
        return [path[mid - 1], path[mid]]
