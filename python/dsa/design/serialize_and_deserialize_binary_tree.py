"""
LeetCode design problems: serialize and deserialize a binary tree

translated from go/dsa/design/serialize_and_deserialize_binary_tree.go
"""

from collections import deque

from dsa.types import TreeNode

"""
297. Serialize and Deserialize Binary Tree

Level order (BFS): serialize writes each dequeued node's value, or a
marker for a missing child; deserialize reads the tokens back two at a time
as the children of the next node in its own queue.

Time: O(n) for both
Space: O(n)
translated from go/dsa/design/serialize_and_deserialize_binary_tree.go
"""


class Codec:
    def serialize(self, root: TreeNode | None) -> str:
        """Encodes a tree to a single string."""
        if root is None:
            return ""
        tokens: list[str] = []
        queue: deque[TreeNode | None] = deque([root])
        while queue:
            node = queue.popleft()  # append the token on dequeue
            if node is None:
                tokens.append("nil")
            else:
                tokens.append(str(node.val))
                queue.append(node.left)
                queue.append(node.right)
        return ",".join(tokens)

    def deserialize(self, data: str) -> TreeNode | None:
        """Decodes your encoded data to tree."""
        if not data:
            return None
        tokens = data.split(",")
        root = TreeNode(int(tokens[0]))
        queue = deque([root])
        i = 1
        while i < len(tokens):
            node = queue.popleft()
            node.left = _node_or_none(tokens[i])
            if node.left:
                queue.append(node.left)
            i += 1
            if i < len(tokens):
                node.right = _node_or_none(tokens[i])
                if node.right:
                    queue.append(node.right)
                i += 1
        return root

    # serializeClaude and deserializeClaude: the same level order with LeetCode's
    # "null" marker, read back through a read_next helper.
    def serializeClaude(self, root: TreeNode | None) -> str:
        tokens: list[str] = []
        queue: deque[TreeNode | None] = deque([root])
        while queue:
            node = queue.popleft()
            if node is None:
                tokens.append("null")
            else:
                tokens.append(str(node.val))
                queue.append(node.left)
                queue.append(node.right)
        return ",".join(tokens)

    def deserializeClaude(self, data: str) -> TreeNode | None:
        tokens = iter(data.split(","))

        def read_next() -> TreeNode | None:
            token = next(tokens, "null")  # running out reads as a missing child
            return None if token == "null" else TreeNode(int(token))

        root = read_next()
        queue = deque([root] if root else [])
        while queue:
            node = queue.popleft()
            node.left, node.right = read_next(), read_next()
            queue.extend(child for child in (node.left, node.right) if child)
        return root


def _node_or_none(token: str) -> TreeNode | None:
    # Go's deserialize treats any token that isn't a number as a missing child,
    # so it reads LeetCode's "null" as well as its own "nil"
    return None if token in ("nil", "null") else TreeNode(int(token))
