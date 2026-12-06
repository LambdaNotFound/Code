"""
LeetCode binary tree problems: 105, by slicing

translated from go/dsa/binary_tree/build_tree_alt.go
"""

from dsa.types import TreeNode


class Solution:
    """
    105. Construct Binary Tree from Preorder and Inorder Traversal

    preorder[0] is the root. Its position i in inorder splits both lists: the
    left subtree is the next i values of preorder and the first i of inorder.

    A Go slice shares its array, but a Python slice copies, so this version
    copies O(n) values per level. tree_traversal.py passes index bounds
    instead.

    Time: O(n²) worst case, for a skewed tree Space: O(n²) worst case
    translated from go/dsa/binary_tree/build_tree_alt.go (buildTreeAlt)
    """

    def buildTree(self, preorder: list[int], inorder: list[int]) -> TreeNode | None:
        if not preorder:
            return None

        i = inorder.index(preorder[0])
        return TreeNode(
            preorder[0],
            self.buildTree(preorder[1 : i + 1], inorder[:i]),
            self.buildTree(preorder[i + 1 :], inorder[i + 1 :]),
        )
