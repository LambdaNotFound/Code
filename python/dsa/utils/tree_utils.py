from dsa.types import TreeNode


def build_tree(values: list) -> "TreeNode":
    """Build a binary tree from a level-order list; None means no node."""
    if not values:
        return None
    root = TreeNode(values[0])
    queue = [root]
    i = 1
    for node in queue:
        if i < len(values) and values[i] is not None:
            node.left = TreeNode(values[i])
            queue.append(node.left)
        i += 1
        if i < len(values) and values[i] is not None:
            node.right = TreeNode(values[i])
            queue.append(node.right)
        i += 1
    return root


def tree_to_vals(root: "TreeNode | None") -> list:
    """The inverse of build_tree: level order, None for no node, none trailing."""
    vals: list = []
    queue = [root]
    for node in queue:
        vals.append(node.val if node else None)
        if node:
            queue += (node.left, node.right)
    while vals and vals[-1] is None:
        vals.pop()
    return vals


def find_node(root: "TreeNode | None", val: int) -> "TreeNode | None":
    """The node holding val, in any binary tree; None if there is none."""
    stack = [root]
    while stack:
        node = stack.pop()
        if node:
            if node.val == val:
                return node
            stack += (node.left, node.right)
    return None
