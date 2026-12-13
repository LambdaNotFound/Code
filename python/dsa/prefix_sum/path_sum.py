"""
LeetCode prefix sum problems: path sum III

translated from go/dsa/prefix_sum/path_sum.go
"""

from collections import defaultdict
from typing import Optional

from dsa.types import TreeNode


class Solution:
    """
    437. Path Sum III

    Given the root of a binary tree and an integer targetSum, return the number
    of paths whose values sum to targetSum. A path need not start at the root
    or end at a leaf, but it must go downwards, from parent nodes to child nodes.

    Walking down, count each root-to-node prefix sum on the current path. A
    path ending at node sums to targetSum when some ancestor's prefix sum is
    curr_sum - targetSum: prefixSum[j] - prefixSum[i] = targetSum. Undo the
    node's count on the way back up, so a sibling subtree never pairs with it.

    Time: O(n)
    Space: O(n) for the prefix map and the stack
    translated from go/dsa/prefix_sum/path_sum.go
    """

    def pathSum(self, root: Optional[TreeNode], targetSum: int) -> int:
        prefix_counts = defaultdict(int)
        prefix_counts[0] = 1   # empty path base case
        count = 0

        # An explicit stack instead of recursion: a 1000-node chain, LeetCode's
        # largest tree, passes Python's default limit of 1000 frames.
        # (node, sum above it) enters a node; (None, its sum) leaves one.
        stack = [(root, 0)] if root else []
        while stack:
            node, curr_sum = stack.pop()
            if node is None:
                prefix_counts[curr_sum] -= 1   # backtrack
                continue

            curr_sum += node.val

            # how many paths ending here sum to target
            count += prefix_counts[curr_sum - targetSum]

            # explore children with updated prefix; the leave marker goes
            # under them, so it pops once both subtrees are done
            prefix_counts[curr_sum] += 1
            stack.append((None, curr_sum))
            if node.right:
                stack.append((node.right, curr_sum))
            if node.left:
                stack.append((node.left, curr_sum))

        return count
