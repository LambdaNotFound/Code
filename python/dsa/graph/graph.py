"""
Graph traversals, and LeetCode graph problems: clone graph

translated from go/dsa/graph/graph.go
"""

from collections import deque


class Node:
    """LeetCode's node for 133: a value and the list of its neighbors."""

    def __init__(self, val: int = 0, neighbors: "list[Node] | None" = None):
        self.val = val
        self.neighbors = neighbors if neighbors is not None else []


def bfs(start: Node | None) -> list[Node]:
    """
    BFS

    Breadth-first traversal from start: every node reachable from it, nearest
    first, each once. A node is marked when it is queued, so none is queued
    twice.

    Time: O(V + E)
    Space: O(V) for the queue and the visited set
    translated from go/dsa/graph/graph.go (BFS)
    """
    if start is None:
        return []
    order = []
    visited = {start}
    queue = deque([start])
    while queue:
        node = queue.popleft()
        order.append(node)
        for neighbor in node.neighbors:
            if neighbor not in visited:
                visited.add(neighbor)
                queue.append(neighbor)
    return order


def dfs(start: Node | None) -> list[Node]:
    """
    DFS

    Depth-first traversal from start, in preorder: a node, then everything
    reachable through its first neighbor, then through its second, and so on,
    each node once.

    Go recurses; a long path would pass Python's limit of 1,000 nested calls,
    so this keeps its own stack. A node is marked when it is popped, and its
    neighbors are pushed in reverse, so the first neighbor is popped first:
    the same order as the recursion.

    Time: O(V + E)
    Space: O(V + E) for the stack, since a node can be pushed once per edge
    into it
    translated from go/dsa/graph/graph.go (DFS)
    """
    order: list[Node] = []
    visited: set[Node] = set()
    stack = [start] if start is not None else []
    while stack:
        node = stack.pop()
        if node in visited:
            continue
        visited.add(node)
        order.append(node)
        stack.extend(reversed(node.neighbors))
    return order


class Solution:
    """
    133. Clone Graph - a connected undirected graph

    Given a reference of a node in a connected undirected graph, return a deep
    copy (clone) of the graph. Each node holds a value and a list of its
    neighbors.

    DFS + HashMap: cloned maps each original node to its copy. A node's copy is
    stored before its neighbors are visited, so a cycle back to it finds the
    copy instead of recursing forever. LeetCode's graphs have at most 100
    nodes, so the recursion stays shallow.

    Time: O(V + E)
    Space: O(V) for the map and the recursion
    translated from go/dsa/graph/graph.go
    """

    def cloneGraphDFS(self, node: Node | None) -> Node | None:
        cloned: dict[Node, Node] = {}

        def clone(original: Node) -> Node:
            if original in cloned:
                return cloned[original]
            copy = cloned[original] = Node(original.val)
            copy.neighbors = [clone(neighbor) for neighbor in original.neighbors]
            return copy

        return clone(node) if node is not None else None

    # cloneGraphBFS: the same map, filled breadth-first. A node's copy is made
    # when the node is first queued; dequeuing the node links its copy to its
    # neighbors' copies, making any not seen yet.
    # Time: O(V + E)
    # Space: O(V) for the map and the queue
    def cloneGraphBFS(self, node: Node | None) -> Node | None:
        if node is None:
            return None
        cloned = {node: Node(node.val)}
        queue = deque([node])
        while queue:
            original = queue.popleft()
            for neighbor in original.neighbors:
                if neighbor not in cloned:
                    cloned[neighbor] = Node(neighbor.val)
                    queue.append(neighbor)
                cloned[original].neighbors.append(cloned[neighbor])
        return cloned[node]
