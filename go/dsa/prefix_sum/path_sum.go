package prefixsum

import (
	. "gocode/dsa/types"
)

/**
 * 437. Path Sum III
 *
 * Given the root of a binary tree and an integer targetSum, return the number
 * of paths whose values sum to targetSum. A path need not start at the root
 * or end at a leaf, but it must go downwards, from parent nodes to child nodes.
 *
 * Walking down, count each root-to-node prefix sum on the current path. A
 * path ending at node sums to targetSum when some ancestor's prefix sum is
 * currSum - targetSum. Undo the node's count on the way back up, so a sibling
 * subtree never pairs with it.
 *
 * Time: O(n)
 * Space: O(n) for the prefix map and the recursion
 */
func pathSum(root *TreeNode, targetSum int) int {
	// prefixCount[sum] = number of paths from root with this prefix sum
	prefixCount := map[int]int{0: 1} // base case: empty path
	res := 0

	var dfs func(node *TreeNode, currSum int)
	dfs = func(node *TreeNode, currSum int) {
		if node == nil {
			return
		}

		currSum += node.Val

		// how many paths ending at current node sum to targetSum?
		// currSum - targetSum = prefix sum we need to have seen before
		res += prefixCount[currSum-targetSum]

		// record current prefix sum
		prefixCount[currSum]++

		dfs(node.Left, currSum)
		dfs(node.Right, currSum)

		// undo — remove current node's prefix sum when backtracking
		prefixCount[currSum]--
	}

	dfs(root, 0)
	return res
}
