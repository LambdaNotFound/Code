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
    Space: O(n) for the prefix map and the recursion
    translated from go/dsa/prefix_sum/path_sum.go
    """

    def pathSum(self, root: Optional[TreeNode], targetSum: int) -> int:
        prefix_counts = defaultdict(int)
        prefix_counts[0] = 1   # empty path base case

        def dfs(node, curr_sum) -> int:
            if not node:
                return 0

            curr_sum += node.val

            # how many paths ending here sum to target
            count = prefix_counts[curr_sum - targetSum]

            # explore children with updated prefix
            prefix_counts[curr_sum] += 1
            count += dfs(node.left, curr_sum)
            count += dfs(node.right, curr_sum)
            prefix_counts[curr_sum] -= 1   # backtrack

            return count

        return dfs(root, 0)
