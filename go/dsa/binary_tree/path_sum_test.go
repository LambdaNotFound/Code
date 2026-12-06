package binarytree

import (
	. "gocode/dsa/types"
	"testing"

	"github.com/stretchr/testify/assert"
)

func Test_maxPathSum(t *testing.T) {
	tests := []struct {
		name     string
		root     *TreeNode
		expected int
	}{
		{
			"leetcode_1",
			node(1, &TreeNode{Val: 2}, &TreeNode{Val: 3}),
			6,
		},
		{
			"leetcode_2",
			node(-10, node(9, nil, nil), node(20, &TreeNode{Val: 15}, &TreeNode{Val: 7})),
			42,
		},
		{
			"single_node",
			&TreeNode{Val: 5},
			5,
		},
		{
			"all_negative",
			node(-1, &TreeNode{Val: -2}, &TreeNode{Val: -3}),
			-1,
		},
		{
			"one_positive_child",
			node(-3, nil, &TreeNode{Val: 1}),
			1,
		},
		{
			"left_right_path",
			node(5, node(4, node(11, &TreeNode{Val: 2}, &TreeNode{Val: 7}), nil), node(8, &TreeNode{Val: 13}, node(4, nil, &TreeNode{Val: 1}))),
			48,
		},
	}

	for _, tt := range tests {
		t.Run(tt.name, func(t *testing.T) {
			assert.Equal(t, tt.expected, maxPathSum(tt.root))
		})
	}
}

func Test_pathSum_rootToLeaf(t *testing.T) {
	tests := []struct {
		name      string
		root      *TreeNode
		targetSum int
		expected  [][]int
	}{
		{
			"nil_root",
			nil, 5,
			[][]int{},
		},
		{
			"single_match",
			&TreeNode{Val: 5},
			5,
			[][]int{{5}},
		},
		{
			"single_no_match",
			&TreeNode{Val: 1},
			5,
			[][]int{},
		},
		{
			// LeetCode example 1: [5,4,8,11,null,13,4,7,2,null,null,5,1]
			//          5
			//         / \
			//        4   8
			//       /   / \
			//      11  13  4
			//     /  \    / \
			//    7    2  5   1
			"leetcode_example",
			node(5,
				node(4, node(11, &TreeNode{Val: 7}, &TreeNode{Val: 2}), nil),
				node(8, &TreeNode{Val: 13}, node(4, &TreeNode{Val: 5}, &TreeNode{Val: 1})),
			),
			22,
			[][]int{{5, 4, 11, 2}, {5, 8, 4, 5}},
		},
		{
			// 5+8+4 = 17 at an inner node: a path must end at a leaf
			"sum_reached_above_a_leaf",
			node(5, nil, node(8, nil, node(4, nil, &TreeNode{Val: 1}))),
			17,
			[][]int{},
		},
		{
			// negative values and a negative target
			"negative_values",
			node(-2, nil, &TreeNode{Val: -3}),
			-5,
			[][]int{{-2, -3}},
		},
		{
			"two_paths",
			// Tree: 3
			//      / \
			//     2   2
			// Both leaves sum to 5 with root: [3,2], [3,2]
			node(3, &TreeNode{Val: 2}, &TreeNode{Val: 2}),
			5,
			[][]int{{3, 2}, {3, 2}},
		},
	}

	for _, tt := range tests {
		t.Run(tt.name, func(t *testing.T) {
			got := pathSum(tt.root, tt.targetSum)
			if len(tt.expected) == 0 {
				assert.Empty(t, got)
			} else {
				assert.ElementsMatch(t, tt.expected, got)
			}
		})
	}
}
