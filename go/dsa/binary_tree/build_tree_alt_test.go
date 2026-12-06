package binarytree

import (
	. "gocode/dsa/types"
	"testing"

	"github.com/stretchr/testify/assert"
)

func Test_buildTreeAlt(t *testing.T) {
	for _, tc := range buildTreeCases {
		t.Run(tc.name, func(t *testing.T) {
			assert.True(t, treeEqual(tc.expected, buildTreeAlt(tc.preorder, tc.inorder)))
		})
	}
}

// buildTreeCases is shared by both 105 solutions: Test_buildTree in
// tree_traversal_test.go runs it against buildTree.
var buildTreeCases = []struct {
	name     string
	preorder []int
	inorder  []int
	expected *TreeNode
}{
	{
		name:     "leetcode_example",
		preorder: []int{3, 9, 20, 15, 7},
		inorder:  []int{9, 3, 15, 20, 7},
		expected: node(3, &TreeNode{Val: 9}, node(20, &TreeNode{Val: 15}, &TreeNode{Val: 7})),
	},
	{
		name:     "single_node",
		preorder: []int{1},
		inorder:  []int{1},
		expected: &TreeNode{Val: 1},
	},
	{
		name:     "left_skewed",
		preorder: []int{1, 2, 3},
		inorder:  []int{3, 2, 1},
		expected: node(1, node(2, &TreeNode{Val: 3}, nil), nil),
	},
	{
		name:     "right_skewed",
		preorder: []int{1, 2, 3},
		inorder:  []int{1, 2, 3},
		expected: node(1, nil, node(2, nil, &TreeNode{Val: 3})),
	},
	{
		name:     "full_tree",
		preorder: []int{1, 2, 4, 5, 3, 6, 7},
		inorder:  []int{4, 2, 5, 1, 6, 3, 7},
		expected: node(1,
			node(2, &TreeNode{Val: 4}, &TreeNode{Val: 5}),
			node(3, &TreeNode{Val: 6}, &TreeNode{Val: 7}),
		),
	},
	{
		// a left subtree with a right child: each half is sized by the
		// root's position in inorder, not by its value
		name:     "zigzag",
		preorder: []int{1, 2, 3, 4},
		inorder:  []int{2, 4, 3, 1},
		expected: node(1, node(2, nil, node(3, &TreeNode{Val: 4}, nil)), nil),
	},
	{
		name:     "negative_values",
		preorder: []int{-1, -2, -3},
		inorder:  []int{-2, -1, -3},
		expected: node(-1, &TreeNode{Val: -2}, &TreeNode{Val: -3}),
	},
}

// treeEqual is copied from design/serialize_deserialize_test.go, which keeps the original.
func treeEqual(a, b *TreeNode) bool {
	if a == nil && b == nil {
		return true
	}
	if a == nil || b == nil {
		return false
	}
	return a.Val == b.Val && treeEqual(a.Left, b.Left) && treeEqual(a.Right, b.Right)
}
