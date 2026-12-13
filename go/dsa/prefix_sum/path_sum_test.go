package prefixsum

import (
	"math"
	"math/rand"
	"testing"

	. "gocode/dsa/types"

	"github.com/stretchr/testify/assert"
)

// buildTreePS constructs a binary tree from level-order values.
// math.MinInt is used as a sentinel for nil nodes.
func buildTreePS(vals []int) *TreeNode {
	if len(vals) == 0 || vals[0] == math.MinInt {
		return nil
	}
	root := &TreeNode{Val: vals[0]}
	queue := []*TreeNode{root}
	i := 1
	for len(queue) > 0 && i < len(vals) {
		node := queue[0]
		queue = queue[1:]
		if i < len(vals) && vals[i] != math.MinInt {
			node.Left = &TreeNode{Val: vals[i]}
			queue = append(queue, node.Left)
		}
		i++
		if i < len(vals) && vals[i] != math.MinInt {
			node.Right = &TreeNode{Val: vals[i]}
			queue = append(queue, node.Right)
		}
		i++
	}
	return root
}

// pathSumNaive starts a walk at every node and follows every downward path
// from it, summing as it goes. O(n·h).
func pathSumNaive(root *TreeNode, targetSum int) int {
	if root == nil {
		return 0
	}
	var from func(node *TreeNode, sum int) int
	from = func(node *TreeNode, sum int) int {
		if node == nil {
			return 0
		}
		sum += node.Val
		count := from(node.Left, sum) + from(node.Right, sum)
		if sum == targetSum {
			count++
		}
		return count
	}
	return from(root, 0) + pathSumNaive(root.Left, targetSum) + pathSumNaive(root.Right, targetSum)
}

// randomTree hangs each new node on a free child slot of a random node.
func randomTree(rng *rand.Rand, n, maxAbs int) *TreeNode {
	if n == 0 {
		return nil
	}
	nodes := []*TreeNode{{Val: rng.Intn(2*maxAbs+1) - maxAbs}}
	for len(nodes) < n {
		parent := nodes[rng.Intn(len(nodes))]
		child := &TreeNode{Val: rng.Intn(2*maxAbs+1) - maxAbs}
		if rng.Intn(2) == 0 && parent.Left == nil {
			parent.Left = child
		} else if parent.Right == nil {
			parent.Right = child
		} else {
			continue
		}
		nodes = append(nodes, child)
	}
	return nodes[0]
}

func Test_pathSum(t *testing.T) {
	ni := math.MinInt // nil sentinel

	tests := []struct {
		name      string
		vals      []int
		targetSum int
		expected  int
	}{
		{
			name:      "nil_root",
			vals:      []int{},
			targetSum: 5,
			expected:  0,
		},
		{
			name:      "single_node_match",
			vals:      []int{5},
			targetSum: 5,
			expected:  1,
		},
		{
			name:      "single_node_no_match",
			vals:      []int{1},
			targetSum: 0,
			expected:  0,
		},
		{
			// Tree:   1
			//        / \
			//       2   3
			// Paths summing to 3: [1,2] and [3]
			name:      "simple_tree_two_paths",
			vals:      []int{1, 2, 3},
			targetSum: 3,
			expected:  2,
		},
		{
			// LeetCode example: root=[10,5,-3,3,2,null,11,3,-2,null,1], targetSum=8
			// Paths: 5→3, 5→2→1, -3→11
			name:      "leetcode_example",
			vals:      []int{10, 5, -3, 3, 2, ni, 11, 3, -2, ni, 1},
			targetSum: 8,
			expected:  3,
		},
		{
			// LeetCode example 2, targetSum=22
			// Paths: 5→4→11→2, 5→8→4→5, 4→11→7
			name:      "leetcode_example_2",
			vals:      []int{5, 4, 8, 11, ni, 13, 4, 7, 2, ni, ni, 5, 1},
			targetSum: 22,
			expected:  3,
		},
		{
			name:      "no_matching_paths",
			vals:      []int{1, 2, 3},
			targetSum: 100,
			expected:  0,
		},
		{
			// Tree: 0
			//      / \
			//     1  -1
			// Paths: [0]=0, [1]=1, [-1]=-1, [0,1]=1, [0,-1]=-1
			// Only [0] sums to 0.
			name:      "root_matches_zero",
			vals:      []int{0, 1, -1},
			targetSum: 0,
			expected:  1,
		},
	}

	for _, tt := range tests {
		t.Run(tt.name, func(t *testing.T) {
			root := buildTreePS(tt.vals)
			assert.Equal(t, tt.expected, pathSum(root, tt.targetSum))
		})
	}
}

func Test_pathSum_matchesNaive(t *testing.T) {
	rng := rand.New(rand.NewSource(437))
	for trial := 0; trial < 500; trial++ {
		root := randomTree(rng, rng.Intn(40), 5)
		target := rng.Intn(11) - 5
		assert.Equal(t, pathSumNaive(root, target), pathSum(root, target), "trial %d", trial)
	}
}

func Test_pathSum_largeInputs(t *testing.T) {
	// LeetCode's limits: up to 1000 nodes, values in [-10^9, 10^9].
	t.Run("chain_sums_past_32_bits", func(t *testing.T) {
		// 500 nodes of 10^9, then 500 of -10^9: prefix sums climb to 5*10^11
		// and come back, so each of the 500 sums below the peak repeats once.
		root := &TreeNode{Val: 1_000_000_000}
		node := root
		for i := 1; i < 1000; i++ {
			val := 1_000_000_000
			if i >= 500 {
				val = -val
			}
			node.Right = &TreeNode{Val: val}
			node = node.Right
		}
		assert.Equal(t, 500, pathSum(root, 0))
		assert.Equal(t, 500, pathSumNaive(root, 0))
	})
	t.Run("random_1000_nodes_matches_naive", func(t *testing.T) {
		root := randomTree(rand.New(rand.NewSource(1)), 1000, 3)
		assert.Equal(t, pathSumNaive(root, 2), pathSum(root, 2))
	})
}
