// Package binarytree holds the binary tree templates: bottom-up recursion
// with a global answer, top-down recursion with state passed down, level
// order, an iterative in-order iterator, lowest common ancestor, and building
// a tree from two traversals. Lines marked SLOT change from problem to problem.
package binarytree

import (
	"iter"
	"math"
	"slices"
)

// TreeNode is LeetCode's binary tree node.
type TreeNode struct {
	Val         int
	Left, Right *TreeNode
}

// MaxPathSum returns the largest sum over any path between two nodes.
// Bottom-up (post-order): each call returns the best path that starts at its
// node and goes down one side, which is all a parent can extend, and updates
// the global best with the path that bends through the node. 124; 543 and
// 110 return heights instead of sums.
func MaxPathSum(root *TreeNode) int {
	best := math.MinInt
	var gain func(n *TreeNode) int
	gain = func(n *TreeNode) int {
		if n == nil {
			return 0
		}
		left, right := max(gain(n.Left), 0), max(gain(n.Right), 0) // SLOT: combine children
		best = max(best, n.Val+left+right)                         // SLOT: an answer that bends through n
		return n.Val + max(left, right)                            // SLOT: what the parent can extend
	}
	gain(root)
	return best
}

// PathSum returns every root-to-leaf path whose values sum to target.
// Top-down (pre-order): state flows down as arguments, here the remaining sum
// and the path, and the path is backtracked on the way up. 113, 112, 257;
// 1026 passes the min and max seen so far.
func PathSum(root *TreeNode, target int) [][]int {
	var res [][]int
	var path []int
	var dfs func(n *TreeNode, remain int)
	dfs = func(n *TreeNode, remain int) {
		if n == nil {
			return
		}
		path = append(path, n.Val)
		remain -= n.Val
		if n.Left == nil && n.Right == nil && remain == 0 { // SLOT: what to check at a leaf
			res = append(res, slices.Clone(path))
		}
		dfs(n.Left, remain)
		dfs(n.Right, remain)
		path = path[:len(path)-1]
	}
	dfs(root, target)
	return res
}

// LevelOrder returns the values level by level. Each round processes exactly
// one level and builds the next. 102; 103 reverses odd levels, 199 keeps the
// last of each, 958 looks for a nil before a node.
func LevelOrder(root *TreeNode) [][]int {
	var res [][]int
	if root == nil {
		return res
	}
	for level := []*TreeNode{root}; len(level) > 0; {
		var vals []int
		var next []*TreeNode
		for _, n := range level {
			vals = append(vals, n.Val) // SLOT: per-node work
			if n.Left != nil {
				next = append(next, n.Left)
			}
			if n.Right != nil {
				next = append(next, n.Right)
			}
		}
		res = append(res, vals) // SLOT: per-level work
		level = next
	}
	return res
}

// Inorder yields the values in order with an explicit stack: push the left
// spine, pop and yield one node, then go right. As an iter.Seq it can stop
// early: 230 (kth smallest) stops at the kth value, 173 (BST iterator) and
// 98 (validate) compare each value with the one before.
func Inorder(root *TreeNode) iter.Seq[int] {
	return func(yield func(int) bool) {
		var stack []*TreeNode
		for n := root; n != nil || len(stack) > 0; {
			for ; n != nil; n = n.Left {
				stack = append(stack, n)
			}
			n = stack[len(stack)-1]
			stack = stack[:len(stack)-1]
			if !yield(n.Val) { // SLOT: visit
				return
			}
			n = n.Right
		}
	}
}

// LowestCommonAncestor returns the deepest node that has both p and q in its
// subtree, counting a node as its own descendant. Both must be in the tree.
// Each call returns p or q if its subtree holds one, nil otherwise; the first
// node to hear back from both sides is the answer. 236, 1650; 1644 has to
// count the finds because p or q may be absent.
func LowestCommonAncestor(root, p, q *TreeNode) *TreeNode {
	if root == nil || root == p || root == q {
		return root
	}
	left := LowestCommonAncestor(root.Left, p, q)
	right := LowestCommonAncestor(root.Right, p, q)
	switch {
	case left != nil && right != nil:
		return root
	case left != nil:
		return left
	default:
		return right
	}
}

// BuildTree rebuilds a tree of unique values from its preorder and inorder
// traversals. The next preorder value is the root, and its inorder position
// splits the rest into left and right subtrees; an index map makes each split
// O(1). 105; 106 reads postorder from the back and builds right first.
func BuildTree(preorder, inorder []int) *TreeNode {
	pos := make(map[int]int, len(inorder))
	for i, v := range inorder {
		pos[v] = i
	}
	next := 0
	var build func(lo, hi int) *TreeNode // builds inorder[lo:hi]
	build = func(lo, hi int) *TreeNode {
		if lo == hi {
			return nil
		}
		root := &TreeNode{Val: preorder[next]}
		next++
		mid := pos[root.Val]
		root.Left = build(lo, mid) // left first: preorder lists it first
		root.Right = build(mid+1, hi)
		return root
	}
	return build(0, len(inorder))
}
