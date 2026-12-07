package graph

import (
	"testing"

	. "gocode/dsa/types"
	"gocode/dsa/utils"

	"github.com/stretchr/testify/assert"
)

// buildGraph builds LeetCode's adjacency list, where adj[i] lists the
// neighbors of node i+1, and returns node 1, or nil for an empty list.
func buildGraph(adj [][]int) *Node {
	if len(adj) == 0 {
		return nil
	}
	nodes := make([]*Node, len(adj))
	for i := range nodes {
		nodes[i] = &Node{Val: i + 1}
	}
	for i, neighbors := range adj {
		for _, val := range neighbors {
			nodes[i].Neighbors = append(nodes[i].Neighbors, nodes[val-1])
		}
	}
	return nodes[0]
}

// values lists the nodes' values in order.
func values(nodes []*Node) []int {
	vals := []int{}
	for _, node := range nodes {
		vals = append(vals, node.Val)
	}
	return vals
}

func Test_BFS_DFS(t *testing.T) {
	// 1 → 2 → 4 → 1 and 1 → 3 → 4, with 5 unreachable: BFS takes 3 before 4,
	// DFS follows 2 down to 4 first
	nodes := make([]*Node, 6)
	for i := 1; i <= 5; i++ {
		nodes[i] = &Node{Val: i}
	}
	nodes[1].Neighbors = []*Node{nodes[2], nodes[3]}
	nodes[2].Neighbors = []*Node{nodes[4]}
	nodes[3].Neighbors = []*Node{nodes[4]}
	nodes[4].Neighbors = []*Node{nodes[1]} // a cycle back to the start
	nodes[5].Neighbors = []*Node{nodes[1]} // points in, but nothing points to it

	assert.Equal(t, []int{1, 2, 3, 4}, values(BFS(nodes[1])))
	assert.Equal(t, []int{1, 2, 4, 3}, values(DFS(nodes[1])))

	lone := &Node{Val: 7}
	assert.Equal(t, []int{7}, values(BFS(lone)))
	assert.Equal(t, []int{7}, values(DFS(lone)))

	assert.Empty(t, BFS(nil))
	assert.Empty(t, DFS(nil))

	// LeetCode's square, 1-2-3-4-1: BFS reaches 4 before 3, DFS goes round
	square := buildGraph([][]int{{2, 4}, {1, 3}, {2, 4}, {1, 3}})
	assert.Equal(t, []int{1, 2, 4, 3}, values(BFS(square)))
	assert.Equal(t, []int{1, 2, 3, 4}, values(DFS(square)))
}

var cloneGraphFuncs = map[string]func(*Node) *Node{
	"dfs": cloneGraphDFS,
	"bfs": cloneGraphBFS,
}

func Test_cloneGraph(t *testing.T) {
	complete := make([][]int, 100) // LeetCode's most nodes, each linked to every other
	for i := range complete {
		for j := 1; j <= 100; j++ {
			if j != i+1 {
				complete[i] = append(complete[i], j)
			}
		}
	}

	tests := []struct {
		name string
		adj  [][]int
	}{
		{name: "leetcode_example1_square", adj: [][]int{{2, 4}, {1, 3}, {2, 4}, {1, 3}}},
		{name: "leetcode_example2_lone_node", adj: [][]int{{}}},
		{name: "leetcode_example3_empty", adj: [][]int{}},
		{name: "two_connected_nodes", adj: [][]int{{2}, {1}}},
		{name: "triangle_cycle", adj: [][]int{{2, 3}, {1, 3}, {1, 2}}},
		{name: "path", adj: [][]int{{2}, {1, 3}, {2, 4}, {3}}},
		{name: "complete_100", adj: complete},
	}

	for name, clone := range cloneGraphFuncs {
		for _, tc := range tests {
			t.Run(name+"/"+tc.name, func(t *testing.T) {
				root := buildGraph(tc.adj)
				copied := clone(root)
				if root == nil {
					assert.Nil(t, copied)
					return
				}

				assert.True(t, utils.GraphsEqual(root, copied, map[*Node]*Node{}), "same values and links")

				// a deep copy: no node reachable from the clone is an original
				originals := map[*Node]bool{}
				for _, node := range DFS(root) {
					originals[node] = true
				}
				copies := DFS(copied)
				assert.Len(t, copies, len(originals), "one copy per original")
				for _, node := range copies {
					assert.False(t, originals[node], "node %d is an original, not a copy", node.Val)
				}
			})
		}
	}
}
