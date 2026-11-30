package bst

import (
	. "gocode/dsa/types"
	"math"
)

/**
 * 98. Validate Binary Search Tree
 *
 * lower_bound, root.Val, upper_bound
 */
func isValidBST(root *TreeNode) bool {
	var validate func(*TreeNode, int, int) bool
	validate = func(node *TreeNode, lower, upper int) bool {
		if node == nil {
			return true
		}

		if (lower < node.Val) && (node.Val < upper) {
			return validate(node.Left, lower, node.Val) && validate(node.Right, node.Val, upper)
		} else {
			return false
		}
	}

	return validate(root, math.MinInt, math.MaxInt)
}

// Iterative in-order traversal: a BST's values come out strictly increasing.
// prev is a node, not a value, so the first visit needs no sentinel.
func isValidBSTInorder(root *TreeNode) bool {
	stack, ptr := make([]*TreeNode, 0), root
	var prev *TreeNode
	for len(stack) != 0 || ptr != nil {
		if ptr != nil {
			stack = append(stack, ptr)
			ptr = ptr.Left
		} else {
			ptr = stack[len(stack)-1]
			stack = stack[:len(stack)-1]
			if prev != nil && ptr.Val <= prev.Val {
				return false
			}
			prev = ptr
			ptr = ptr.Right
		}
	}
	return true
}

/**
 * 108. Convert Sorted Array to Binary Search Tree
 */
func sortedArrayToBST(nums []int) *TreeNode {
	if len(nums) == 0 {
		return nil
	}

	mid := len(nums) / 2
	left := nums[:mid]
	right := nums[mid+1:]

	root := &TreeNode{Val: nums[mid]}
	root.Left = sortedArrayToBST(left)
	root.Right = sortedArrayToBST(right)

	return root
}

/**
 * 230. Kth Smallest Element in a BST
 */
func kthSmallest(root *TreeNode, k int) int {
	stack, ptr := make([]*TreeNode, 0), root
	for len(stack) != 0 || ptr != nil {
		if ptr != nil {
			stack = append(stack, ptr)
			ptr = ptr.Left
		} else {
			ptr = stack[len(stack)-1]
			stack = stack[:len(stack)-1]
			k -= 1
			if k == 0 {
				return ptr.Val
			}
			ptr = ptr.Right
		}
	}
	return -1
}

func kthSmallestAlt(root *TreeNode, k int) int {
	stack, ptr, array := make([]*TreeNode, 0), root, make([]int, 0)
	for len(stack) != 0 || ptr != nil {
		if ptr != nil {
			stack = append(stack, ptr)
			ptr = ptr.Left
		} else {
			ptr = stack[len(stack)-1]
			stack = stack[:len(stack)-1]
			array = append(array, ptr.Val)
			ptr = ptr.Right
		}
	}
	return array[k-1]
}

/**
 * 235. Lowest Common Ancestor of a Binary Search Tree
 */
func lowestCommonAncestorBST(root, p, q *TreeNode) *TreeNode {
	if p.Val < root.Val && q.Val < root.Val {
		return lowestCommonAncestorBST(root.Left, p, q)
	}
	if p.Val > root.Val && q.Val > root.Val {
		return lowestCommonAncestorBST(root.Right, p, q)
	}
	return root
}

func lowestCommonAncestorIterative(root, p, q *TreeNode) *TreeNode {
	// ensure p.Val <= q.Val so we can reason about one ordering
	if p.Val > q.Val {
		return lowestCommonAncestorIterative(root, q, p)
	}

	for root != nil {
		switch {
		case p.Val <= root.Val && root.Val <= q.Val:
			// root lies between p and q (inclusive) — this is the LCA
			return root
		case q.Val < root.Val:
			// both p and q are in left subtree
			root = root.Left
		default:
			// both p and q are in right subtree
			root = root.Right
		}
	}

	return nil
}

/**
 * 450. Delete Node in a BST
 */
func deleteNode(root *TreeNode, key int) *TreeNode {
	if root == nil {
		return nil
	}
	if key < root.Val {
		root.Left = deleteNode(root.Left, key)
	} else if key > root.Val {
		root.Right = deleteNode(root.Right, key)
	} else {
		if root.Left == nil {
			return root.Right
		}
		if root.Right == nil {
			return root.Left
		}
		// swap in-order successor's value, then delete it from right subtree
		min := root.Right
		for min.Left != nil {
			min = min.Left
		}
		root.Val = min.Val
		root.Right = deleteNode(root.Right, min.Val)
	}
	return root
}
