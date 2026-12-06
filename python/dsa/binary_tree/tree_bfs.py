"""
LeetCode binary tree problems: breadth-first

Each method walks the tree level by level with a deque, so none of them
recurses except 863's parent-pointer pass.

translated from go/dsa/binary_tree/tree_bfs.go
"""

from collections import deque

from dsa.types import TreeNode


class Solution:
    """
    199. Binary Tree Right Side View

    The last node of each level is the one seen from the right.

    Time: O(n) Space: O(w), the widest level
    translated from go/dsa/binary_tree/tree_bfs.go
    """

    def rightSideView(self, root: TreeNode | None) -> list[int]:
        if root is None:
            return []

        queue = deque([root])
        result: list[int] = []
        while queue:
            result.append(queue[-1].val)  # the queue holds exactly one level here
            for _ in range(len(queue)):
                node = queue.popleft()
                if node.left:
                    queue.append(node.left)
                if node.right:
                    queue.append(node.right)
        return result

    """
    102. Binary Tree Level Order Traversal

    Time: O(n) Space: O(w), the widest level
    translated from go/dsa/binary_tree/tree_bfs.go
    """

    def levelOrder(self, root: TreeNode | None) -> list[list[int]]:
        if root is None:
            return []

        levels: list[list[int]] = []
        queue = deque([root])
        while queue:
            level = []
            for _ in range(len(queue)):
                node = queue.popleft()
                level.append(node.val)
                if node.left:
                    queue.append(node.left)
                if node.right:
                    queue.append(node.right)
            levels.append(level)
        return levels

    """
    103. Binary Tree Zigzag Level Order Traversal

    Level order, with every second level reversed.

    Time: O(n) Space: O(w), the widest level
    translated from go/dsa/binary_tree/tree_bfs.go
    """

    def zigzagLevelOrder(self, root: TreeNode | None) -> list[list[int]]:
        if root is None:
            return []

        levels: list[list[int]] = []
        queue = deque([root])
        while queue:
            level = []
            for _ in range(len(queue)):
                node = queue.popleft()
                level.append(node.val)
                if node.left:
                    queue.append(node.left)
                if node.right:
                    queue.append(node.right)
            if len(levels) % 2 == 1:
                level.reverse()
            levels.append(level)
        return levels

    """
    863. All Nodes Distance K in Binary Tree

    Record each node's parent, then BFS from target as if the tree were an
    undirected graph. After k levels the queue holds the answer.

    Time: O(n) Space: O(n)
    translated from go/dsa/binary_tree/tree_bfs.go
    """

    def distanceK(self, root: TreeNode, target: TreeNode, k: int) -> list[int]:
        parent: dict[TreeNode, TreeNode] = {}  # TreeNode hashes by identity

        def link(node: TreeNode) -> None:
            for child in (node.left, node.right):
                if child:
                    parent[child] = node
                    link(child)

        link(root)

        queue = deque([target])
        visited = {target}
        for _ in range(k):
            if not queue:
                break
            for _ in range(len(queue)):
                node = queue.popleft()
                for neighbor in (node.left, node.right, parent.get(node)):
                    if neighbor and neighbor not in visited:
                        visited.add(neighbor)
                        queue.append(neighbor)
        return [node.val for node in queue]

    # The same BFS, with one list per level instead of a deque, and the
    # parent pass recording the root's parent as None.
    def distanceKClaude(self, root: TreeNode, target: TreeNode, k: int) -> list[int]:
        parent: dict[TreeNode, TreeNode | None] = {}

        def link(node: TreeNode | None, up: TreeNode | None) -> None:
            if node is None:
                return
            parent[node] = up
            link(node.left, node)
            link(node.right, node)

        link(root, None)

        level, visited = [target], {target}
        for _ in range(k):
            next_level = []
            for node in level:
                for neighbor in (node.left, node.right, parent[node]):
                    if neighbor and neighbor not in visited:
                        visited.add(neighbor)
                        next_level.append(neighbor)
            level = next_level
        return [node.val for node in level]

    """
    958. Check Completeness of a Binary Tree

    BFS that enqueues missing children as None. In a complete tree every
    node comes before the first None.

    Time: O(n) Space: O(w), the widest level
    translated from go/dsa/binary_tree/tree_bfs.go
    """

    def isCompleteTree(self, root: TreeNode) -> bool:
        queue: deque[TreeNode | None] = deque([root])
        found_none = False
        while queue:
            node = queue.popleft()
            if node is None:
                found_none = True
            elif found_none:
                return False
            else:
                queue.append(node.left)
                queue.append(node.right)
        return True
