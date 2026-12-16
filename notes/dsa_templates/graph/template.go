// Package graph holds the graph-modeling templates: building adjacency lists
// from an edge list, two-coloring (bipartite check), and deep-copying a graph
// of pointers. Traversal orders live in ../bfs, ../dfs, ../topological_sort
// and ../shortest_path. Lines marked SLOT change from problem to problem.
package graph

// Node is LeetCode's graph node for 133.
type Node struct {
	Val       int
	Neighbors []*Node
}

// BuildAdjacency turns an edge list over nodes 0..n-1 into adjacency lists.
// Most graph problems start here. For weighted edges, store {to, weight}
// pairs instead. 261, 323, 547, 1971.
func BuildAdjacency(n int, edges [][]int, directed bool) [][]int {
	adj := make([][]int, n)
	for _, e := range edges {
		adj[e[0]] = append(adj[e[0]], e[1])
		if !directed {
			adj[e[1]] = append(adj[e[1]], e[0])
		}
	}
	return adj
}

// IsBipartite reports whether nodes can be split into two sides with every
// edge crossing between them. BFS from each uncolored node, giving each
// neighbor the opposite color; meeting a neighbor with the same color proves
// an odd cycle. 785, 886.
func IsBipartite(adj [][]int) bool {
	color := make([]int, len(adj)) // 0 uncolored, 1 and -1 the two sides
	for start := range adj {
		if color[start] != 0 {
			continue
		}
		color[start] = 1
		queue := []int{start}
		for head := 0; head < len(queue); head++ {
			u := queue[head]
			for _, v := range adj[u] {
				switch color[v] {
				case 0:
					color[v] = -color[u]
					queue = append(queue, v)
				case color[u]: // SLOT: the conflict rule
					return false
				}
			}
		}
	}
	return true
}

// CloneGraph deep-copies the graph reachable from node. The map from each
// original to its clone is both the visited set and how a cycle finds the
// clone it already made; register the clone before visiting its neighbors.
// 133; 138 copies a list with random pointers the same way.
func CloneGraph(node *Node) *Node {
	clones := make(map[*Node]*Node)
	var clone func(n *Node) *Node
	clone = func(n *Node) *Node {
		if n == nil {
			return nil
		}
		if c, ok := clones[n]; ok {
			return c
		}
		c := &Node{Val: n.Val}
		clones[n] = c // before the neighbors: a cycle comes back here
		for _, nb := range n.Neighbors {
			c.Neighbors = append(c.Neighbors, clone(nb))
		}
		return c
	}
	return clone(node)
}
