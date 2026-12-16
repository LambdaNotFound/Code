// Package bst holds the binary search tree templates: validation with
// bounds, a value-guided walk (successor), insert and delete, and building a
// balanced tree from sorted values. In-order traversal of a BST is sorted;
// the iterator lives in ../binary_tree. Lines marked SLOT change from problem
// to problem.
package bst

import "math"

// TreeNode is LeetCode's binary tree node.
type TreeNode struct {
	Val         int
	Left, Right *TreeNode
}

// IsValidBST reports whether every node lies strictly inside the bounds its
// ancestors set: going left lowers the upper bound, going right raises the
// lower one. Checking only a node against its children misses a grandchild
// on the wrong side of the root. 98.
func IsValidBST(root *TreeNode) bool {
	var valid func(n *TreeNode, low, high int) bool
	valid = func(n *TreeNode, low, high int) bool {
		if n == nil {
			return true
		}
		if n.Val <= low || n.Val >= high { // SLOT: < and > if duplicates are allowed
			return false
		}
		return valid(n.Left, low, n.Val) && valid(n.Right, n.Val, high)
	}
	return valid(root, math.MinInt, math.MaxInt)
}

// Successor returns the node with the smallest value greater than target, or
// nil; target need not be in the tree. Walk down from the root: going left
// makes the current node a candidate, going right doesn't. O(h), no parent
// pointers. 285; the predecessor, floor and ceiling mirror it; 235 walks the
// same way until p and q split.
func Successor(root *TreeNode, target int) *TreeNode {
	var succ *TreeNode
	for n := root; n != nil; {
		if target < n.Val { // SLOT: which side holds the answer
			succ = n
			n = n.Left
		} else {
			n = n.Right
		}
	}
	return succ
}

// Insert adds val as a new leaf where the search for it falls off the tree
// and returns the root. 701.
func Insert(root *TreeNode, val int) *TreeNode {
	if root == nil {
		return &TreeNode{Val: val}
	}
	if val < root.Val {
		root.Left = Insert(root.Left, val)
	} else {
		root.Right = Insert(root.Right, val)
	}
	return root
}

// Delete removes key, if present, and returns the new root. A node with at
// most one child is replaced by that child; otherwise it takes its successor's
// value (the leftmost of its right subtree), and the successor is deleted
// from the right subtree. 450.
func Delete(root *TreeNode, key int) *TreeNode {
	switch {
	case root == nil:
		return nil
	case key < root.Val:
		root.Left = Delete(root.Left, key)
	case key > root.Val:
		root.Right = Delete(root.Right, key)
	case root.Left == nil:
		return root.Right
	case root.Right == nil:
		return root.Left
	default:
		succ := root.Right
		for succ.Left != nil {
			succ = succ.Left
		}
		root.Val = succ.Val
		root.Right = Delete(root.Right, succ.Val)
	}
	return root
}

// SortedArrayToBST builds a height-balanced BST from sorted values: the
// middle value is the root and each half builds a subtree. 108; 109 does the
// same on a list; 1382 rebalances with an in-order walk followed by this.
func SortedArrayToBST(nums []int) *TreeNode {
	if len(nums) == 0 {
		return nil
	}
	mid := len(nums) / 2
	return &TreeNode{
		Val:   nums[mid],
		Left:  SortedArrayToBST(nums[:mid]),
		Right: SortedArrayToBST(nums[mid+1:]),
	}
}
