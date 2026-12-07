package graph

import (
	. "gocode/dsa/types"
)

/**
 * BFS
 *
 * Breadth-first traversal from start: every node reachable from it, nearest
 * first, each once. A node is marked when it is queued, so none is queued twice.
 *
 * Time: O(V + E)
 * Space: O(V) for the queue and the visited set
 */
func BFS(start *Node) []*Node {
	order := []*Node{}
	if start == nil {
		return order
	}

	visited := map[*Node]bool{start: true}
	queue := []*Node{start}
	for len(queue) > 0 {
		curr := queue[0]
		queue = queue[1:]
		order = append(order, curr)

		for _, neighbor := range curr.Neighbors {
			if !visited[neighbor] {
				visited[neighbor] = true
				queue = append(queue, neighbor)
			}
		}
	}
	return order
}

/**
 * DFS
 *
 * Depth-first traversal from start, in preorder: a node, then everything
 * reachable through its first neighbor, then through its second, and so on,
 * each node once.
 *
 * Time: O(V + E)
 * Space: O(V) for the visited set and the recursion
 */
func DFS(start *Node) []*Node {
	order := []*Node{}
	visited := map[*Node]bool{}

	var visit func(*Node)
	visit = func(node *Node) {
		if node == nil || visited[node] {
			return
		}
		visited[node] = true
		order = append(order, node)
		for _, neighbor := range node.Neighbors {
			visit(neighbor)
		}
	}

	visit(start)
	return order
}

/**
 * 133. Clone Graph - a connected undirected graph
 *
 * Given a reference of a node in a connected undirected graph, return a deep
 * copy (clone) of the graph. Each node holds a value and a list of its
 * neighbors.
 *
 * DFS + HashMap: cloned maps each original node to its copy. A node's copy is
 * stored before its neighbors are visited, so a cycle back to it finds the
 * copy instead of recursing forever.
 *
 * Time: O(V + E)
 * Space: O(V) for the map and the recursion
 */
func cloneGraphDFS(node *Node) *Node {
	cloned := make(map[*Node]*Node)

	var dfs func(*Node) *Node
	dfs = func(node *Node) *Node {
		if node == nil {
			return nil
		}

		if clone, exists := cloned[node]; exists {
			return clone
		}

		clone := &Node{Val: node.Val}
		cloned[node] = clone

		for _, neighbor := range node.Neighbors {
			clone.Neighbors = append(clone.Neighbors, dfs(neighbor))
		}
		return clone
	}

	return dfs(node)
}

// cloneGraphBFS: the same map, filled breadth-first. A node's copy is made
// when the node is first queued; dequeuing the node links its copy to its
// neighbors' copies, making any not seen yet.
// Time: O(V + E)
// Space: O(V) for the map and the queue
func cloneGraphBFS(node *Node) *Node {
	if node == nil {
		return nil
	}

	queue := []*Node{node}
	cloned := make(map[*Node]*Node)
	cloned[node] = &Node{Val: node.Val}

	for len(queue) > 0 {
		original := queue[0]
		queue = queue[1:]
		clone := cloned[original]

		for _, neighbor := range original.Neighbors {
			if _, exists := cloned[neighbor]; !exists {
				cloned[neighbor] = &Node{Val: neighbor.Val}
				queue = append(queue, neighbor)
			}
			clone.Neighbors = append(clone.Neighbors, cloned[neighbor])
		}
	}

	return cloned[node]
}
