package binarytree

import (
	. "gocode/dsa/types"
	"gocode/dsa/utils"
	"testing"

	"github.com/stretchr/testify/assert"
)

func Test_lowestCommonAncestor(t *testing.T) {
	/*
	       6
	      / \
	     2   8
	    / \ / \
	   0  4 7  9
	     / \
	    3   5
	*/
	bst := utils.BuildBST([]int{6, 2, 8, 0, 4, 7, 9, 3, 5})

	/*
	        3
	      /   \
	     5     1
	    / \   / \
	   6   2 0   8
	      / \
	     7   4
	*/
	n7, n4 := &TreeNode{Val: 7}, &TreeNode{Val: 4}
	n2 := node(2, n7, n4)
	n6 := &TreeNode{Val: 6}
	n5 := node(5, n6, n2)
	n0, n8 := &TreeNode{Val: 0}, &TreeNode{Val: 8}
	n1 := node(1, n0, n8)
	plain := node(3, n5, n1) // LeetCode's example: not a BST

	tests := []struct {
		name     string
		root     *TreeNode
		p, q     *TreeNode
		expected int
	}{
		{"LCA of 2 and 8 is 6", bst, bst.Left, bst.Right, 6},
		{"LCA of 2 and 4 is 2", bst, bst.Left, bst.Left.Right, 2},
		{"LCA of 3 and 5 is 4", bst, bst.Left.Right.Left, bst.Left.Right.Right, 4},
		{"LCA of 0 and 5 is 2", bst, bst.Left.Left, bst.Left.Right.Right, 2},
		{"LCA of 7 and 9 is 8", bst, bst.Right.Left, bst.Right.Right, 8},

		// LeetCode examples 1 and 2, on a tree that is not a BST
		{"LCA of 5 and 1 is 3", plain, n5, n1, 3},
		{"LCA of 5 and 4 is 5, an ancestor of 4", plain, n5, n4, 5},
		{"LCA of 7 and 8 is the root", plain, n7, n8, 3},
		{"LCA of 6 and 4 is 5", plain, n6, n4, 5},
		{"LCA of 0 and 1 is 1", plain, n0, n1, 1},
	}

	for _, tt := range tests {
		t.Run(tt.name, func(t *testing.T) {
			result := lowestCommonAncestor(tt.root, tt.p, tt.q)
			assert.NotNil(t, result)
			assert.Equal(t, tt.expected, result.Val)
		})
	}
}

func Test_maxAncestorDiff(t *testing.T) {
	tests := []struct {
		name     string
		root     *TreeNode
		expected int
	}{
		{
			name:     "nil_root",
			root:     nil,
			expected: 0,
		},
		{
			name:     "single_node",
			root:     &TreeNode{Val: 5},
			expected: 0,
		},
		{
			// path 8→3→1: |8-1|=7
			name:     "left_skewed",
			root:     node(8, node(3, node(1, nil, nil), nil), nil),
			expected: 7,
		},
		{
			// LC example: max diff is |8-1|=7
			name: "balanced",
			root: node(8,
				node(3, node(1, nil, nil), node(6, node(4, nil, nil), node(7, nil, nil))),
				node(10, nil, node(14, node(13, nil, nil), nil)),
			),
			expected: 7,
		},
		{
			// ascending right spine 1→2→3: max ancestor diff = |3-1|=2
			name:     "right_skewed",
			root:     node(1, nil, node(2, nil, node(3, nil, nil))),
			expected: 2,
		},
		{
			// LC example 2: [1,null,2,null,0,3] → |0-3| = 3, the minimum
			// sits above the maximum
			name:     "min_above_max",
			root:     node(1, nil, node(2, nil, node(0, &TreeNode{Val: 3}, nil))),
			expected: 3,
		},
	}

	for _, tt := range tests {
		t.Run(tt.name, func(t *testing.T) {
			assert.Equal(t, tt.expected, maxAncestorDiff(tt.root))
		})
	}
}

// node builds a tree node; copied from bst/BST_test.go when 236 and 1026 moved here.
func node(val int, left, right *TreeNode) *TreeNode {
	return &TreeNode{Val: val, Left: left, Right: right}
}
