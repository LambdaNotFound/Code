// Package topologicalsort orders the nodes of a directed graph so every edge
// points forward, or reports a cycle. Kahn's algorithm peels nodes with no
// incoming edges; the DFS version emits nodes in reverse post-order. Edges
// here are [u, v] meaning u comes before v; LeetCode's course pairs [a, b]
// mean b before a, so flip them. Lines marked SLOT change per problem.
package topologicalsort

import "slices"

// TopoSort returns a topological order by Kahn's algorithm, or nil if the
// graph has a cycle: nodes on a cycle never reach in-degree 0, so fewer than
// n nodes come out. The queue slice doubles as the output. 207, 210, 1136
// (count levels for the minimum number of semesters), 2392.
func TopoSort(n int, edges [][]int) []int {
	adj := make([][]int, n)
	indeg := make([]int, n)
	for _, e := range edges {
		adj[e[0]] = append(adj[e[0]], e[1])
		indeg[e[1]]++
	}
	queue := make([]int, 0, n)
	for v := range n {
		if indeg[v] == 0 {
			queue = append(queue, v)
		}
	}
	for i := 0; i < len(queue); i++ {
		for _, v := range adj[queue[i]] { // SLOT: per-node work, e.g. a DP over the order
			indeg[v]--
			if indeg[v] == 0 {
				queue = append(queue, v)
			}
		}
	}
	if len(queue) < n {
		return nil
	}
	return queue
}

// TopoSortDFS returns a topological order by depth-first search, and false
// on a cycle. White nodes are unvisited, gray ones are on the current path,
// black ones are finished; reaching a gray node is a back edge, so a cycle.
// A node is appended once everything it points to is finished, so the
// reversed post-order puts every node before its successors. 207, 210, 802.
func TopoSortDFS(n int, edges [][]int) ([]int, bool) {
	adj := make([][]int, n)
	for _, e := range edges {
		adj[e[0]] = append(adj[e[0]], e[1])
	}
	const (
		white int8 = iota
		gray
		black
	)
	color := make([]int8, n)
	order := make([]int, 0, n)
	var visit func(u int) bool
	visit = func(u int) bool {
		color[u] = gray
		for _, v := range adj[u] {
			if color[v] == gray || color[v] == white && !visit(v) {
				return false
			}
		}
		color[u] = black
		order = append(order, u)
		return true
	}
	for u := range n {
		if color[u] == white && !visit(u) {
			return nil, false
		}
	}
	slices.Reverse(order)
	return order, true
}

// FindMinHeightTrees returns the roots giving a tree its minimum height: the
// one or two centre nodes of a longest path. Trim all leaves at once, layer
// by layer, like Kahn's algorithm on degrees, until at most two nodes are
// left. 310.
func FindMinHeightTrees(n int, edges [][]int) []int {
	if n == 1 {
		return []int{0}
	}
	adj := make([][]int, n)
	degree := make([]int, n)
	for _, e := range edges {
		adj[e[0]] = append(adj[e[0]], e[1])
		adj[e[1]] = append(adj[e[1]], e[0])
		degree[e[0]]++
		degree[e[1]]++
	}
	var leaves []int
	for v := range n {
		if degree[v] == 1 {
			leaves = append(leaves, v)
		}
	}
	for remaining := n; remaining > 2; {
		remaining -= len(leaves)
		var next []int
		for _, leaf := range leaves {
			for _, v := range adj[leaf] {
				degree[v]-- // trimmed neighbours drop below 1 and are never re-added
				if degree[v] == 1 {
					next = append(next, v)
				}
			}
		}
		leaves = next
	}
	return leaves
}

// AlienOrder returns an alphabet order consistent with a sorted word list,
// or "" if none exists. Each adjacent pair gives at most one edge, at its
// first differing letter; a word followed by its own proper prefix is
// invalid. Then Kahn's algorithm over the letters present. 269, 953.
func AlienOrder(words []string) string {
	var present [26]bool
	var adj [26][]int
	var indeg [26]int
	for _, w := range words {
		for i := range len(w) {
			present[w[i]-'a'] = true
		}
	}
	for i := 0; i+1 < len(words); i++ { // SLOT: how the edges are derived
		a, b := words[i], words[i+1]
		j := 0
		for j < len(a) && j < len(b) && a[j] == b[j] {
			j++
		}
		switch {
		case j < len(a) && j < len(b):
			adj[a[j]-'a'] = append(adj[a[j]-'a'], int(b[j]-'a'))
			indeg[b[j]-'a']++
		case len(a) > len(b):
			return "" // "abc" before "ab"
		}
	}
	var queue []int
	letters := 0
	for c := range 26 {
		if present[c] {
			letters++
			if indeg[c] == 0 {
				queue = append(queue, c)
			}
		}
	}
	for i := 0; i < len(queue); i++ {
		for _, v := range adj[queue[i]] {
			indeg[v]--
			if indeg[v] == 0 {
				queue = append(queue, v)
			}
		}
	}
	if len(queue) < letters {
		return "" // contradictory pairs form a cycle
	}
	out := make([]byte, len(queue))
	for i, c := range queue {
		out[i] = byte('a' + c)
	}
	return string(out)
}
