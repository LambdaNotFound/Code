"""
LeetCode binary tree problems: vertical order

translated from go/dsa/binary_tree/vertical_traversal.go
"""

from collections import defaultdict, deque

from dsa.types import TreeNode


class Solution:
    """
    987. Vertical Order Traversal of a Binary Tree

    Record (row, value) for every node under its column, then sort the
    columns, and each column by row and then by value.

    Time: O(n log n) Space: O(n); the DFS version also uses O(h) call stack
    translated from go/dsa/binary_tree/vertical_traversal.go (verticalTraversalDFS)
    """

    def verticalTraversal(self, root: TreeNode | None) -> list[list[int]]:
        columns: dict[int, list[tuple[int, int]]] = defaultdict(list)

        def dfs(node: TreeNode | None, row: int, col: int) -> None:
            if node is None:
                return
            columns[col].append((row, node.val))
            dfs(node.left, row + 1, col - 1)
            dfs(node.right, row + 1, col + 1)

        dfs(root, 0, 0)
        return [[val for _, val in sorted(columns[col])] for col in sorted(columns)]

    # The same, gathering the nodes breadth-first.
    def verticalTraversalBFS(self, root: TreeNode | None) -> list[list[int]]:
        columns: dict[int, list[tuple[int, int]]] = defaultdict(list)
        queue = deque([(root, 0, 0)] if root else [])
        while queue:
            node, row, col = queue.popleft()
            columns[col].append((row, node.val))
            if node.left:
                queue.append((node.left, row + 1, col - 1))
            if node.right:
                queue.append((node.right, row + 1, col + 1))
        return [[val for _, val in sorted(columns[col])] for col in sorted(columns)]
