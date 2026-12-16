package dp

// Tree DP: each subtree returns a small tuple of answers, one per state of
// its root (robbed or not, covered or not), and the parent combines its
// children's tuples. A post-order traversal is the evaluation order, and
// the recursion depth is the tree's height.

// TreeNode is LeetCode's binary tree node.
type TreeNode struct {
	Val         int
	Left, Right *TreeNode
}

// RobTree returns the most money from houses on a tree with no two directly
// linked houses robbed. Each node returns (take, skip): robbing it forces
// both children to be skipped; skipping it lets each child pick its better
// state. 337; 968 (three states: has camera, covered, not covered), 124 and
// 543 (return the best downward path, record the best through the node).
func RobTree(root *TreeNode) int {
	var visit func(n *TreeNode) (take, skip int)
	visit = func(n *TreeNode) (int, int) {
		if n == nil {
			return 0, 0
		}
		lt, ls := visit(n.Left)
		rt, rs := visit(n.Right)
		return n.Val + ls + rs, max(lt, ls) + max(rt, rs) // SLOT: combine the children's states
	}
	take, skip := visit(root)
	return max(take, skip)
}
