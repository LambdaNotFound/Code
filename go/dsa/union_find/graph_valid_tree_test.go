package unionfind

import (
	"math/rand"
	"slices"
	"testing"

	"github.com/stretchr/testify/assert"
)

var validTreeFuncs = map[string]func(int, [][]int) bool{
	"validTree":    validTree,
	"validTreeDFS": validTreeDFS,
	"validTreeBFS": validTreeBFS,
}

func Test_validTree(t *testing.T) {
	tests := []struct {
		name     string
		n        int
		edges    [][]int
		expected bool
	}{
		{name: "leetcode_example1", n: 5, edges: [][]int{{0, 1}, {0, 2}, {0, 3}, {1, 4}}, expected: true},
		{name: "leetcode_example2", n: 5, edges: [][]int{{0, 1}, {1, 2}, {2, 3}, {1, 3}, {1, 4}}, expected: false},
		{name: "single_node", n: 1, edges: [][]int{}, expected: true},
		{name: "two_nodes_connected", n: 2, edges: [][]int{{0, 1}}, expected: true},
		{name: "two_nodes_disconnected", n: 2, edges: [][]int{}, expected: false},
		{name: "cycle_triangle", n: 3, edges: [][]int{{0, 1}, {1, 2}, {2, 0}}, expected: false},
		{name: "disconnected_forest", n: 4, edges: [][]int{{0, 1}, {2, 3}}, expected: false},
		{name: "chain", n: 4, edges: [][]int{{0, 1}, {1, 2}, {2, 3}}, expected: true},
		{name: "star_graph", n: 5, edges: [][]int{{0, 1}, {0, 2}, {0, 3}, {0, 4}}, expected: true},
		// edge ordering that triggers rank[rootA] < rank[rootB] branch in validTree:
		// union(1,0) → rank[1]=1; then union(2,0): rootA=2 (rank 0) < rootB=1 (rank 1)
		{name: "rank_lt_branch", n: 3, edges: [][]int{{1, 0}, {2, 0}}, expected: true},
		// n-1 edges, but a cycle and an isolated node
		{name: "cycle_with_n_minus_1_edges", n: 4, edges: [][]int{{0, 1}, {1, 2}, {2, 0}}, expected: false},
		{name: "too_many_edges", n: 3, edges: [][]int{{0, 1}, {1, 2}, {2, 0}}, expected: false},
	}

	for _, tt := range tests {
		t.Run(tt.name, func(t *testing.T) {
			for name, fn := range validTreeFuncs {
				assert.Equal(t, tt.expected, fn(tt.n, tt.edges), name)
			}
		})
	}
}

// A tree has n-1 edges and one component.
func validTreeBrute(n int, edges [][]int) bool {
	return len(edges) == n-1 && componentsBrute(n, edges) == 1
}

func Test_validTree_matchesBrute(t *testing.T) {
	r := rand.New(rand.NewSource(6))
	trees, others := 0, 0
	for iter := 0; iter < 3000; iter++ {
		n := 1 + r.Intn(8)
		count := n - 1 + r.Intn(3) - 1 // around n-1, where trees are
		edges := randomGraph(r, n, max(count, 0))
		want := validTreeBrute(n, edges)
		if want {
			trees++
		} else {
			others++
		}
		for name, fn := range validTreeFuncs {
			if !assert.Equal(t, want, fn(n, edges), "%s(%d, %v)", name, n, edges) {
				return
			}
		}
	}
	assert.Greater(t, trees, 300)
	assert.Greater(t, others, 300)
}

func Test_validTree_largeInputs(t *testing.T) {
	r := rand.New(rand.NewSource(7))
	// LeetCode's limits: n = 2000, up to 5000 edges. A 2000-node path takes
	// the DFS 2000 deep. The ring through nodes 1..1999 also has n-1 edges,
	// but it closes a cycle and leaves node 0 alone.
	path := make([][]int, 0, 1999)
	for i := 1; i < 2000; i++ {
		path = append(path, []int{i - 1, i})
	}
	ring := append(slices.Clone(path[1:]), []int{1999, 1})
	edges := randomGraph(r, 2000, 5000)
	for name, fn := range validTreeFuncs {
		t.Run(name, func(t *testing.T) {
			assert.True(t, fn(2000, path))
			assert.False(t, fn(2000, ring))
			assert.False(t, fn(2000, edges))
		})
	}
}
