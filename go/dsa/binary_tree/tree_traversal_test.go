package binarytree

import (
	. "gocode/dsa/types"
	"testing"

	"github.com/stretchr/testify/assert"
)

func Test_preorderTraversal(t *testing.T) {
	tests := []struct {
		name     string
		root     *TreeNode
		expected []int
	}{
		{"nil", nil, []int{}},
		{"single", &TreeNode{Val: 1}, []int{1}},
		{
			"three_nodes",
			node(1, &TreeNode{Val: 2}, &TreeNode{Val: 3}),
			[]int{1, 2, 3},
		},
		{
			"full_tree",
			node(1,
				node(2, &TreeNode{Val: 4}, &TreeNode{Val: 5}),
				node(3, &TreeNode{Val: 6}, &TreeNode{Val: 7}),
			),
			[]int{1, 2, 4, 5, 3, 6, 7},
		},
		{
			"skewed_right",
			&TreeNode{Val: 1, Right: &TreeNode{Val: 2, Right: &TreeNode{Val: 3}}},
			[]int{1, 2, 3},
		},
	}

	for _, tt := range tests {
		t.Run(tt.name, func(t *testing.T) {
			assert.Equal(t, tt.expected, preorderTraversal(tt.root))
		})
	}
}

func Test_inorderTraversal(t *testing.T) {
	tests := []struct {
		name     string
		root     *TreeNode
		expected []int
	}{
		{"nil", nil, []int{}},
		{"single", &TreeNode{Val: 1}, []int{1}},
		{
			"three_nodes",
			node(2, &TreeNode{Val: 1}, &TreeNode{Val: 3}),
			[]int{1, 2, 3},
		},
		{
			"bst_order",
			node(4, node(2, &TreeNode{Val: 1}, &TreeNode{Val: 3}), node(6, &TreeNode{Val: 5}, &TreeNode{Val: 7})),
			[]int{1, 2, 3, 4, 5, 6, 7},
		},
	}

	for _, tt := range tests {
		t.Run(tt.name, func(t *testing.T) {
			assert.Equal(t, tt.expected, inorderTraversal(tt.root))
		})
	}
}

func Test_buildTree(t *testing.T) {
	for _, tc := range buildTreeCases { // in build_tree_alt_test.go
		t.Run(tc.name, func(t *testing.T) {
			assert.True(t, treeEqual(tc.expected, buildTree(tc.preorder, tc.inorder)))
		})
	}
}

func Test_invertTree(t *testing.T) {
	tests := []struct {
		name     string
		root     func() *TreeNode // a fresh tree: both versions invert in place
		expected *TreeNode
	}{
		{"nil", func() *TreeNode { return nil }, nil},
		{"single", func() *TreeNode { return &TreeNode{Val: 1} }, &TreeNode{Val: 1}},
		{
			"leetcode_2",
			func() *TreeNode { return node(2, &TreeNode{Val: 1}, &TreeNode{Val: 3}) },
			node(2, &TreeNode{Val: 3}, &TreeNode{Val: 1}),
		},
		{
			"leetcode_1",
			func() *TreeNode {
				return node(4, node(2, &TreeNode{Val: 1}, &TreeNode{Val: 3}), node(7, &TreeNode{Val: 6}, &TreeNode{Val: 9}))
			},
			node(4, node(7, &TreeNode{Val: 9}, &TreeNode{Val: 6}), node(2, &TreeNode{Val: 3}, &TreeNode{Val: 1})),
		},
		{
			// a lopsided tree: comparing inorder alone would miss a wrong shape
			"lopsided",
			func() *TreeNode { return node(1, node(2, nil, &TreeNode{Val: 3}), nil) },
			node(1, nil, node(2, &TreeNode{Val: 3}, nil)),
		},
	}

	for _, tt := range tests {
		t.Run(tt.name, func(t *testing.T) {
			assert.True(t, treeEqual(tt.expected, invertTree(tt.root())), "invertTree")
			assert.True(t, treeEqual(tt.expected, invertTreeIterative(tt.root())), "invertTreeIterative")
		})
	}
}

func Test_widthOfBinaryTree(t *testing.T) {
	tests := []struct {
		name     string
		root     *TreeNode
		expected int
	}{
		{
			"leetcode_1",
			node(1, node(3, &TreeNode{Val: 5}, &TreeNode{Val: 3}), node(2, nil, &TreeNode{Val: 9})),
			4,
		},
		{
			"leetcode_2",
			node(1, node(3, &TreeNode{Val: 5}, nil), &TreeNode{Val: 2}),
			2,
		},
		{"single", &TreeNode{Val: 1}, 1},
		{
			"nil",
			nil, 0,
		},
		{
			"two_children",
			node(1, &TreeNode{Val: 2}, &TreeNode{Val: 3}),
			2,
		},
		{
			// LeetCode's [1,3,2,5,null,null,9,6,null,7]: the nulls between 6
			// and 7 count toward the width
			"nulls_inside_a_level",
			node(1, node(3, node(5, &TreeNode{Val: 6}, nil), nil), node(2, nil, node(9, &TreeNode{Val: 7}, nil))),
			7,
		},
		{
			// 100 levels: heap indices overflow int64 along the way
			"deeper_than_63_levels",
			deepRightChain(100, node(0, &TreeNode{Val: 1}, &TreeNode{Val: 2})),
			2,
		},
	}

	for _, tt := range tests {
		t.Run(tt.name, func(t *testing.T) {
			assert.Equal(t, tt.expected, widthOfBinaryTree(tt.root))
		})
	}
}

func TestPostorderTraversal(t *testing.T) {
	tests := []struct {
		name     string
		root     *TreeNode
		expected []int
	}{
		{
			name:     "empty tree",
			root:     nil,
			expected: []int{},
		},
		{
			name:     "single node",
			root:     &TreeNode{Val: 1},
			expected: []int{1},
		},
		{
			name: "three nodes skewed right",
			root: &TreeNode{
				Val: 1,
				Right: &TreeNode{
					Val:  2,
					Left: &TreeNode{Val: 3},
				},
			},
			expected: []int{3, 2, 1}, // Left → Right → Root
		},
		{
			name: "full tree",
			root: &TreeNode{
				Val: 1,
				Left: &TreeNode{
					Val:   2,
					Left:  &TreeNode{Val: 4},
					Right: &TreeNode{Val: 5},
				},
				Right: &TreeNode{
					Val:   3,
					Left:  &TreeNode{Val: 6},
					Right: &TreeNode{Val: 7},
				},
			},
			expected: []int{4, 5, 2, 6, 7, 3, 1},
		},
	}

	for _, tc := range tests {
		t.Run(tc.name, func(t *testing.T) {
			got := postorderTraversal(tc.root)

			assert.Equal(t, tc.expected, got)
		})
	}
}

// deepRightChain returns n nodes, each the right child of the one before,
// with bottom as the last node's right child.
func deepRightChain(n int, bottom *TreeNode) *TreeNode {
	root := bottom
	for i := n; i > 0; i-- {
		root = &TreeNode{Val: i, Right: root}
	}
	return root
}
