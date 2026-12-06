package binarytree

import (
	. "gocode/dsa/types"
	"testing"

	"github.com/stretchr/testify/assert"
)

func Test_rightSideView(t *testing.T) {
	tests := []struct {
		name     string
		input    []any
		expected []int
	}{
		{
			name:     "Example tree",
			input:    []any{1, 2, 3, nil, 5, nil, 4},
			expected: []int{1, 3, 4},
		},
		{
			name:     "Single node",
			input:    []any{1},
			expected: []int{1},
		},
		{
			name:     "Left-skewed tree",
			input:    []any{1, 2, nil, 3, nil, nil, nil, 4},
			expected: []int{1, 2, 3, 4},
		},
		{
			name:     "Right-skewed tree",
			input:    []any{1, nil, 2, nil, nil, nil, 3},
			expected: []int{1, 2, 3},
		},
		{
			name:     "Complete binary tree",
			input:    []any{1, 2, 3, 4, 5, 6, 7},
			expected: []int{1, 3, 7},
		},
		{
			name:     "Sparse tree",
			input:    []any{1, 2, 3, nil, 5, nil, 4},
			expected: []int{1, 3, 4},
		},
		{
			name:     "Empty tree",
			input:    []any{},
			expected: []int{},
		},
	}

	for _, tc := range tests {
		t.Run(tc.name, func(t *testing.T) {
			root := buildTreeLevelOrder(tc.input)
			got := rightSideView(root)
			assert.Equal(t, tc.expected, got)
		})
	}
}

func Test_levelOrder(t *testing.T) {
	tests := []struct {
		name     string
		input    []any
		expected [][]int
	}{
		{
			name:     "Example tree",
			input:    []any{3, 9, 20, nil, nil, 15, 7},
			expected: [][]int{{3}, {9, 20}, {15, 7}},
		},
		{
			name:     "Single node",
			input:    []any{1},
			expected: [][]int{{1}},
		},
		{
			name:     "Left-skewed tree",
			input:    []any{1, 2, nil, 3, nil, nil, nil, 4},
			expected: [][]int{{1}, {2}, {3}, {4}},
		},
		{
			name:     "Right-skewed tree",
			input:    []any{1, nil, 2, nil, nil, nil, 3},
			expected: [][]int{{1}, {2}, {3}},
		},
		{
			name:     "Complete binary tree",
			input:    []any{1, 2, 3, 4, 5, 6, 7},
			expected: [][]int{{1}, {2, 3}, {4, 5, 6, 7}},
		},
		{
			name:     "Sparse tree",
			input:    []any{1, 2, 3, nil, 5, nil, 4},
			expected: [][]int{{1}, {2, 3}, {5, 4}},
		},
		{
			name:     "Empty tree",
			input:    []any{},
			expected: [][]int{},
		},
	}

	for _, tc := range tests {
		t.Run(tc.name, func(t *testing.T) {
			root := buildTreeLevelOrder(tc.input)
			got := levelOrder(root)
			assert.Equal(t, tc.expected, got)
		})
	}
}

func Test_distanceK(t *testing.T) {
	tests := []struct {
		name     string
		buildFn  func() (*TreeNode, *TreeNode) // returns (root, target)
		k        int
		expected []int
	}{
		{
			name: "leetcode_example",
			buildFn: func() (*TreeNode, *TreeNode) {
				//        3
				//       / \
				//      5   1
				//     / \ / \
				//    6  2 0   8
				//      / \
				//     7   4
				n7 := &TreeNode{Val: 7}
				n4 := &TreeNode{Val: 4}
				n6 := &TreeNode{Val: 6}
				n2 := &TreeNode{Val: 2, Left: n7, Right: n4}
				n0 := &TreeNode{Val: 0}
				n8 := &TreeNode{Val: 8}
				n5 := &TreeNode{Val: 5, Left: n6, Right: n2}
				n1 := &TreeNode{Val: 1, Left: n0, Right: n8}
				root := &TreeNode{Val: 3, Left: n5, Right: n1}
				return root, n5 // target = 5
			},
			k:        2,
			expected: []int{7, 4, 1},
		},
		{
			name: "k_zero_returns_target",
			buildFn: func() (*TreeNode, *TreeNode) {
				root := &TreeNode{Val: 1, Left: &TreeNode{Val: 2}, Right: &TreeNode{Val: 3}}
				return root, root // target = root
			},
			k:        0,
			expected: []int{1},
		},
		{
			name: "k_larger_than_depth",
			buildFn: func() (*TreeNode, *TreeNode) {
				root := &TreeNode{Val: 1, Left: &TreeNode{Val: 2}}
				return root, root
			},
			k:        5,
			expected: []int{},
		},
		{
			// the answer is on both sides of the target: one node below, one
			// reached through the parent
			name: "up_and_down",
			buildFn: func() (*TreeNode, *TreeNode) {
				target := node(2, &TreeNode{Val: 4}, nil)
				root := node(1, target, &TreeNode{Val: 3})
				return root, target
			},
			k:        1,
			expected: []int{4, 1},
		},
		{
			name: "target_is_leaf",
			buildFn: func() (*TreeNode, *TreeNode) {
				leaf := &TreeNode{Val: 4}
				root := &TreeNode{Val: 1, Left: &TreeNode{Val: 2, Left: &TreeNode{Val: 3, Left: leaf}}}
				return root, leaf
			},
			k:        2,
			expected: []int{2},
		},
	}

	for _, tt := range tests {
		t.Run(tt.name, func(t *testing.T) {
			root, target := tt.buildFn()
			assert.ElementsMatch(t, tt.expected, distanceK(root, target, tt.k), "distanceK")
			assert.ElementsMatch(t, tt.expected, distanceKClaude(root, target, tt.k), "distanceKClaude")
		})
	}
}

func Test_zigzagLevelOrder(t *testing.T) {
	tests := []struct {
		name     string
		input    []any
		expected [][]int
	}{
		{
			name:     "leetcode_example",
			input:    []any{3, 9, 20, nil, nil, 15, 7},
			expected: [][]int{{3}, {20, 9}, {15, 7}},
		},
		{
			name:     "single_node",
			input:    []any{1},
			expected: [][]int{{1}},
		},
		{
			name:     "empty_tree",
			input:    []any{},
			expected: [][]int{},
		},
		{
			name:     "complete_3_levels",
			input:    []any{1, 2, 3, 4, 5, 6, 7},
			expected: [][]int{{1}, {3, 2}, {4, 5, 6, 7}},
		},
		{
			name:     "two_levels",
			input:    []any{1, 2, 3},
			expected: [][]int{{1}, {3, 2}},
		},
	}

	for _, tt := range tests {
		t.Run(tt.name, func(t *testing.T) {
			root := buildTreeLevelOrder(tt.input)
			assert.Equal(t, tt.expected, zigzagLevelOrder(root))
		})
	}
}

func Test_isCompleteTree(t *testing.T) {
	tests := []struct {
		name     string
		input    []any
		expected bool
	}{
		{
			name:     "leetcode_example1_complete",
			input:    []any{1, 2, 3, 4, 5, 6},
			expected: true,
		},
		{
			name:     "leetcode_example2_not_complete",
			input:    []any{1, 2, 3, 4, 5, nil, 7},
			expected: false,
		},
		{
			name:     "single_node",
			input:    []any{1},
			expected: true,
		},
		{
			name:     "two_nodes_left_only",
			input:    []any{1, 2},
			expected: true,
		},
		{
			name:     "two_nodes_right_only",
			input:    []any{1, nil, 2},
			expected: false,
		},
		{
			name:     "full_three_levels",
			input:    []any{1, 2, 3, 4, 5, 6, 7},
			expected: true,
		},
		{
			name:     "gap_in_middle",
			input:    []any{1, 2, 3, nil, 5},
			expected: false,
		},
		{
			name:     "last_level_left_filled",
			input:    []any{1, 2, 3, 4},
			expected: true,
		},
	}

	for _, tt := range tests {
		t.Run(tt.name, func(t *testing.T) {
			root := buildTreeLevelOrder(tt.input)
			assert.Equal(t, tt.expected, isCompleteTree(root))
		})
	}
}

// buildTreeLevelOrder builds a tree from a heap-indexed array: the children of
// vals[i] are vals[2i+1] and vals[2i+2], and nil means no node. Unlike
// LeetCode's format, a missing node still takes up its children's slots, so
// the left-skewed tree 1, 2, 3 is {1, 2, nil, 3}, and 4 below it is at index 7.
// Moved from bfs/BFS_test.go and renamed: binary_tree's buildTree is the 105 solution.
func buildTreeLevelOrder(vals []any) *TreeNode {
	if len(vals) == 0 || vals[0] == nil {
		return nil
	}

	nodes := make([]*TreeNode, len(vals))
	for i, v := range vals {
		if v != nil {
			nodes[i] = &TreeNode{Val: v.(int)}
		}
	}

	for i := 0; i < len(vals); i++ {
		if nodes[i] == nil {
			continue
		}
		leftIdx := 2*i + 1
		rightIdx := 2*i + 2
		if leftIdx < len(vals) {
			nodes[i].Left = nodes[leftIdx]
		}
		if rightIdx < len(vals) {
			nodes[i].Right = nodes[rightIdx]
		}
	}
	return nodes[0]
}
