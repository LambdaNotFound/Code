from dsa.types import TreeNode


class Solution:
    """
    285. Inorder Successor in BST

    The smallest value greater than p's: a node greater than p is a candidate,
    and only its left subtree can hold a smaller one.

    Time: O(h) Space: O(1)
    translated from go/dsa/bst/inorder_successor_in_bst.go
    """

    def inorderSuccessor(self, root: TreeNode | None, p: TreeNode) -> TreeNode | None:
        successor = None
        while root:
            if p.val < root.val:
                successor = root
                root = root.left
            else:
                root = root.right
        return successor
