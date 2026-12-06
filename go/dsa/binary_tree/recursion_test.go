package binarytree

import (
	. "gocode/dsa/types"
	"testing"

	"github.com/stretchr/testify/assert"
)

func Test_isSameTree(t *testing.T) {
	tests := []struct {
		name     string
		p, q     *TreeNode
		expected bool
	}{
		{"both_nil", nil, nil, true},
		{"one_nil", &TreeNode{Val: 1}, nil, false},
		{"single_equal", &TreeNode{Val: 1}, &TreeNode{Val: 1}, true},
		{"single_different", &TreeNode{Val: 1}, &TreeNode{Val: 2}, false},
		{
			"equal_trees",
			node(1, &TreeNode{Val: 2}, &TreeNode{Val: 3}),
			node(1, &TreeNode{Val: 2}, &TreeNode{Val: 3}),
			true,
		},
		{
			"different_structure",
			node(1, &TreeNode{Val: 2}, nil),
			node(1, nil, &TreeNode{Val: 2}),
			false,
		},
		{
			"different_value",
			node(1, &TreeNode{Val: 2}, &TreeNode{Val: 3}),
			node(1, &TreeNode{Val: 2}, &TreeNode{Val: 4}),
			false,
		},
	}

	for _, tt := range tests {
		t.Run(tt.name, func(t *testing.T) {
			assert.Equal(t, tt.expected, isSameTree(tt.p, tt.q))
		})
	}
}

func Test_isSymmetric(t *testing.T) {
	// LeetCode guarantees at least one node, and isSymmetric reads root.Left,
	// so there is no nil case.
	tests := []struct {
		name     string
		root     *TreeNode
		expected bool
	}{
		{
			"symmetric",
			node(1, node(2, &TreeNode{Val: 3}, &TreeNode{Val: 4}), node(2, &TreeNode{Val: 4}, &TreeNode{Val: 3})),
			true,
		},
		{
			"not_symmetric",
			node(1, node(2, nil, &TreeNode{Val: 3}), node(2, nil, &TreeNode{Val: 3})),
			false,
		},
		{
			"single_node",
			&TreeNode{Val: 1},
			true,
		},
		{
			"two_left_children",
			node(1, &TreeNode{Val: 2}, nil),
			false,
		},
		{
			"equal_children",
			node(1, &TreeNode{Val: 2}, &TreeNode{Val: 2}),
			true,
		},
		{
			"different_child_values",
			node(1, &TreeNode{Val: 2}, &TreeNode{Val: 3}),
			false,
		},
	}

	for _, tt := range tests {
		t.Run(tt.name, func(t *testing.T) {
			assert.Equal(t, tt.expected, isSymmetric(tt.root))
		})
	}
}

func Test_isBalanced(t *testing.T) {
	tests := []struct {
		name     string
		root     *TreeNode
		expected bool
	}{
		{"nil_root", nil, true},
		{"single_node", &TreeNode{Val: 1}, true},
		{
			"balanced",
			node(3, node(9, nil, nil), node(20, &TreeNode{Val: 15}, &TreeNode{Val: 7})),
			true,
		},
		{
			"unbalanced_left",
			node(1, node(2, node(3, nil, nil), nil), nil),
			false,
		},
		{
			// left subtree is itself unbalanced (returns -1), triggering the
			// leftHeight==-1 early exit in parent dfs:
			//   dfs(node(3,nil,node(4,nil,node(5)))) = -1 because |0-2|>1,
			//   so dfs(node(1, left=..., right=node(2))) sees leftHeight=-1
			"unbalanced_left_subtree_bubbles_up",
			node(1, node(3, nil, node(4, nil, &TreeNode{Val: 5})), &TreeNode{Val: 2}),
			false,
		},
		{
			// right subtree itself is unbalanced (returns -1), triggering
			// the rightHeight==-1 early exit in the parent's dfs call:
			//   node(1) has left=node(2) [balanced, height=1] and
			//   right=node(3, nil, node(4, nil, node(5))) where
			//   dfs(3) returns -1 because |0-2|>1 at node(3)
			"unbalanced_right_subtree",
			node(1, &TreeNode{Val: 2}, node(3, nil, node(4, nil, &TreeNode{Val: 5}))),
			false,
		},
		{
			"full_balanced",
			node(1, node(2, &TreeNode{Val: 4}, &TreeNode{Val: 5}), node(3, &TreeNode{Val: 6}, &TreeNode{Val: 7})),
			true,
		},
	}

	for _, tt := range tests {
		t.Run(tt.name, func(t *testing.T) {
			assert.Equal(t, tt.expected, isBalanced(tt.root))
		})
	}
}

func Test_isSubtree(t *testing.T) {
	tests := []struct {
		name     string
		root     *TreeNode
		subRoot  *TreeNode
		expected bool
	}{
		{
			"leetcode_1",
			node(3, node(4, &TreeNode{Val: 1}, &TreeNode{Val: 2}), &TreeNode{Val: 5}),
			node(4, &TreeNode{Val: 1}, &TreeNode{Val: 2}),
			true,
		},
		{
			"not_subtree",
			node(3, node(4, &TreeNode{Val: 1}, node(2, &TreeNode{Val: 0}, nil)), &TreeNode{Val: 5}),
			node(4, &TreeNode{Val: 1}, &TreeNode{Val: 2}),
			false,
		},
		{
			"nil_subroot",
			&TreeNode{Val: 1},
			nil,
			true,
		},
		{
			"nil_root",
			nil,
			&TreeNode{Val: 1},
			false,
		},
		{
			"same_tree",
			node(1, &TreeNode{Val: 2}, &TreeNode{Val: 3}),
			node(1, &TreeNode{Val: 2}, &TreeNode{Val: 3}),
			true,
		},
		{
			// the root matches subRoot's value but not its shape: keep looking
			"match_below_a_false_start",
			node(1, &TreeNode{Val: 1}, nil),
			&TreeNode{Val: 1},
			true,
		},
		{
			// subRoot is a leaf, but the matching value has a child
			"value_match_not_a_leaf",
			node(1, node(2, &TreeNode{Val: 3}, nil), nil),
			&TreeNode{Val: 2},
			false,
		},
	}

	for _, tt := range tests {
		t.Run(tt.name, func(t *testing.T) {
			assert.Equal(t, tt.expected, isSubtree(tt.root, tt.subRoot))
		})
	}
}

func Test_btreeGameWinningMove(t *testing.T) {
	//     1
	//    / \
	//   2   3
	//  / \ /
	// 4  5 6
	build6 := func() *TreeNode {
		return &TreeNode{Val: 1,
			Left: &TreeNode{Val: 2,
				Left:  &TreeNode{Val: 4},
				Right: &TreeNode{Val: 5},
			},
			Right: &TreeNode{Val: 3,
				Left: &TreeNode{Val: 6},
			},
		}
	}

	tests := []struct {
		name     string
		root     *TreeNode
		n        int
		x        int
		expected bool
	}{
		{
			// player 1 takes node 3; parent side has 4 nodes > n/2=3 → player 2 wins
			name:     "player2_wins_via_parent",
			root:     build6(),
			n:        6,
			x:        3,
			expected: true,
		},
		{
			// player 1 takes root (node 1); left=3, right=2, parent=0 → max=3, n/2=3 → not >3 → player 2 loses
			name:     "player2_loses_root_taken",
			root:     build6(),
			n:        6,
			x:        1,
			expected: false,
		},
		{
			// balanced 3-node tree: root=1, left=2, right=3, n=3, x=1
			// leftCount=1, rightCount=1, parentCount=0 → max=1, n/2=1 → not >1 → false
			name:     "balanced_three_nodes",
			root:     &TreeNode{Val: 1, Left: &TreeNode{Val: 2}, Right: &TreeNode{Val: 3}},
			n:        3,
			x:        1,
			expected: false,
		},
		{
			// right-skewed: 1→2→3→4, n=4, x=1
			// leftCount=0, rightCount=3, parentCount=0 → max=3, n/2=2 → 3>2 → true
			name:     "right_skewed_x_root",
			root:     &TreeNode{Val: 1, Right: &TreeNode{Val: 2, Right: &TreeNode{Val: 3, Right: &TreeNode{Val: 4}}}},
			n:        4,
			x:        1,
			expected: true,
		},
	}

	//          1
	//        /   \
	//       2     3
	//      / \   / \
	//     4   5 6   7
	//    / \ / \
	//   8  9 10 11
	build11 := func() *TreeNode {
		return node(1,
			node(2, node(4, &TreeNode{Val: 8}, &TreeNode{Val: 9}), node(5, &TreeNode{Val: 10}, &TreeNode{Val: 11})),
			node(3, &TreeNode{Val: 6}, &TreeNode{Val: 7}),
		)
	}
	tests = append(tests, []struct {
		name     string
		root     *TreeNode
		n        int
		x        int
		expected bool
	}{
		// LeetCode example 1: blue takes 2, cutting red off from 8 nodes
		{"leetcode_1", build11(), 11, 3, true},
		// x=2 leaves the parent side 4 nodes and 2's subtrees 3 each: 4 < 6
		{"no_side_holds_a_majority", build11(), 11, 2, false},
		// a leaf's parent side holds everything else
		{"x_is_a_leaf", build11(), 11, 8, true},
	}...)

	for _, tt := range tests {
		t.Run(tt.name, func(t *testing.T) {
			assert.Equal(t, tt.expected, btreeGameWinningMove(tt.root, tt.n, tt.x))
		})
	}
}
