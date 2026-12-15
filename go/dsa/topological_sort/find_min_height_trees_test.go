package topologicalsort

import (
	"math/rand"
	"testing"

	"github.com/stretchr/testify/assert"
)

// minHeightRootsBrute roots the tree at every node in turn, measures the
// height with a BFS, and returns the roots of least height.
func minHeightRootsBrute(n int, edges [][]int) []int {
	graph := make([][]int, n)
	for _, e := range edges {
		graph[e[0]] = append(graph[e[0]], e[1])
		graph[e[1]] = append(graph[e[1]], e[0])
	}
	heights := make([]int, n)
	best := n
	for root := 0; root < n; root++ {
		dist := make([]int, n)
		for i := range dist {
			dist[i] = -1
		}
		dist[root] = 0
		queue := []int{root}
		for len(queue) > 0 {
			node := queue[0]
			queue = queue[1:]
			heights[root] = max(heights[root], dist[node])
			for _, next := range graph[node] {
				if dist[next] == -1 {
					dist[next] = dist[node] + 1
					queue = append(queue, next)
				}
			}
		}
		best = min(best, heights[root])
	}
	roots := []int{}
	for root, h := range heights {
		if h == best {
			roots = append(roots, root)
		}
	}
	return roots
}

// randomTree joins each node after the first to an earlier one, under a
// random labelling, with each edge's ends in random order.
func randomTree(r *rand.Rand, n int) [][]int {
	label := r.Perm(n)
	edges := make([][]int, 0, n-1)
	for i := 1; i < n; i++ {
		a, b := label[i], label[r.Intn(i)]
		if r.Intn(2) == 0 {
			a, b = b, a
		}
		edges = append(edges, []int{a, b})
	}
	r.Shuffle(len(edges), func(i, j int) { edges[i], edges[j] = edges[j], edges[i] })
	return edges
}

var minHeightTreesFuncs = map[string]func(int, [][]int) []int{
	"findMinHeightTrees":           findMinHeightTrees,
	"findMinHeightTreesTwoPassBFS": findMinHeightTreesTwoPassBFS,
}

func Test_findMinHeightTrees(t *testing.T) {
	testCases := []struct {
		name     string
		n        int
		edges    [][]int
		expected []int
	}{
		{"single_node", 1, [][]int{}, []int{0}},
		{"two_nodes", 2, [][]int{{0, 1}}, []int{0, 1}},
		{"leetcode_example1_star", 4, [][]int{{1, 0}, {1, 2}, {1, 3}}, []int{1}},
		{"leetcode_example2", 6, [][]int{{3, 0}, {3, 1}, {3, 2}, {3, 4}, {5, 4}}, []int{3, 4}},
		{"chain_of_five_one_center", 5, [][]int{{0, 1}, {1, 2}, {2, 3}, {3, 4}}, []int{2}},
		{"chain_of_four_two_centers", 4, [][]int{{0, 1}, {1, 2}, {2, 3}}, []int{1, 2}},
		// the long arm 0-1-2-3-4 decides the centre, not the busy node 5
		{"long_arm_beats_high_degree", 9, [][]int{{0, 1}, {1, 2}, {2, 3}, {3, 4}, {4, 5}, {5, 6}, {5, 7}, {5, 8}}, []int{3}},
	}

	for name, fn := range minHeightTreesFuncs {
		for _, tc := range testCases {
			t.Run(name+"/"+tc.name, func(t *testing.T) {
				assert.ElementsMatch(t, tc.expected, fn(tc.n, tc.edges))
			})
		}
	}
}

func Test_findMinHeightTrees_matchesBrute(t *testing.T) {
	r := rand.New(rand.NewSource(3))
	for iter := 0; iter < 2000; iter++ {
		n := 1 + r.Intn(30)
		edges := randomTree(r, n)
		expected := minHeightRootsBrute(n, edges)
		for name, fn := range minHeightTreesFuncs {
			if !assert.ElementsMatch(t, expected, fn(n, edges), "%s(%d, %v)", name, n, edges) {
				return
			}
		}
	}
}

func Test_findMinHeightTrees_largeInputs(t *testing.T) {
	r := rand.New(rand.NewSource(4))
	const n = 20000 // LeetCode's limit

	// a path of 20,000 nodes in random order: its two middle nodes
	path := r.Perm(n)
	pathEdges := make([][]int, 0, n-1)
	for i := 1; i < n; i++ {
		pathEdges = append(pathEdges, []int{path[i-1], path[i]})
	}
	// a star: the hub
	starEdges := make([][]int, 0, n-1)
	for i := 1; i < n; i++ {
		starEdges = append(starEdges, []int{i, 0})
	}
	// a random tree, checked against the brute force at 2000 nodes and
	// the two versions against each other at 20,000
	small := randomTree(r, 2000)
	big := randomTree(r, n)

	for name, fn := range minHeightTreesFuncs {
		t.Run(name, func(t *testing.T) {
			assert.ElementsMatch(t, []int{path[n/2-1], path[n/2]}, fn(n, pathEdges))
			assert.Equal(t, []int{0}, fn(n, starEdges))
			assert.ElementsMatch(t, minHeightRootsBrute(2000, small), fn(2000, small))
		})
	}
	assert.ElementsMatch(t, findMinHeightTreesTwoPassBFS(n, big), findMinHeightTrees(n, big))
}
