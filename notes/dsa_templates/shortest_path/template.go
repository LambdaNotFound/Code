// Package shortestpath holds weighted shortest paths: Dijkstra with lazy
// deletion, its minimax form on a grid, Bellman-Ford limited to k edges,
// and 0-1 BFS. Unweighted graphs use plain BFS (../bfs). Lines marked SLOT
// change from problem to problem.
package shortestpath

import (
	"container/heap"
	"container/list"
	"math"
	"slices"
)

// Inf marks a node no path reaches.
const Inf = math.MaxInt

// Edge is a directed, weighted adjacency-list entry.
type Edge struct{ To, W int }

type item struct{ d, u int } // distance so far, node

type minHeap []item

func (h minHeap) Len() int           { return len(h) }
func (h minHeap) Less(i, j int) bool { return h[i].d < h[j].d }
func (h minHeap) Swap(i, j int)      { h[i], h[j] = h[j], h[i] }
func (h *minHeap) Push(x any)        { *h = append(*h, x.(item)) }
func (h *minHeap) Pop() any {
	old := *h
	x := old[len(old)-1]
	*h = old[:len(old)-1]
	return x
}

// Dijkstra returns the shortest distance from src to every node, Inf where
// unreachable. Weights must be non-negative. Instead of decrease-key, a
// better distance pushes a new entry and the stale one is skipped when
// popped: O((V + E) log E). 743, 1514 (max product: flip the comparison),
// 1976, 505.
func Dijkstra(adj [][]Edge, src int) []int {
	dist := make([]int, len(adj))
	for i := range dist {
		dist[i] = Inf
	}
	dist[src] = 0
	h := &minHeap{{0, src}}
	for h.Len() > 0 {
		cur := heap.Pop(h).(item)
		if cur.d > dist[cur.u] {
			continue // stale entry
		}
		for _, e := range adj[cur.u] {
			if nd := cur.d + e.W; nd < dist[e.To] { // SLOT: how path costs combine
				dist[e.To] = nd
				heap.Push(h, item{nd, e.To})
			}
		}
	}
	return dist
}

// MinimumEffortPath returns the least possible maximum height step on a
// path from the top-left to the bottom-right cell. Dijkstra still works when
// a path's cost is the max of its edges instead of the sum, since the cost
// never decreases along a path. Cells are numbered r*cols + c. 1631, 778,
// 1102.
func MinimumEffortPath(heights [][]int) int {
	rows, cols := len(heights), len(heights[0])
	target := rows*cols - 1
	effort := make([]int, rows*cols)
	for i := range effort {
		effort[i] = Inf
	}
	effort[0] = 0
	h := &minHeap{{0, 0}}
	dirs := [4][2]int{{0, 1}, {1, 0}, {0, -1}, {-1, 0}}
	for h.Len() > 0 {
		cur := heap.Pop(h).(item)
		if cur.u == target {
			return cur.d // the first pop of a node is final
		}
		if cur.d > effort[cur.u] {
			continue
		}
		r, c := cur.u/cols, cur.u%cols
		for _, d := range dirs {
			nr, nc := r+d[0], c+d[1]
			if nr < 0 || nr >= rows || nc < 0 || nc >= cols {
				continue
			}
			step := heights[nr][nc] - heights[r][c]
			if step < 0 {
				step = -step
			}
			v := nr*cols + nc
			if ne := max(cur.d, step); ne < effort[v] { // SLOT: max, not sum
				effort[v] = ne
				heap.Push(h, item{ne, v})
			}
		}
	}
	return effort[target]
}

// FindCheapestPrice returns the cheapest src→dst cost using at most k stops
// (k+1 edges), or -1. Bellman-Ford's round i finds every path of at most i
// edges, provided each round relaxes from a copy of the previous round, so
// one round can't chain several edges. 787; with no edge limit, run V-1
// rounds, and a change in round V means a negative cycle.
func FindCheapestPrice(n int, flights [][]int, src, dst, k int) int {
	dist := make([]int, n)
	for i := range dist {
		dist[i] = Inf
	}
	dist[src] = 0
	for range k + 1 { // SLOT: number of rounds = max edges
		prev := slices.Clone(dist)
		for _, f := range flights {
			u, v, w := f[0], f[1], f[2]
			if prev[u] != Inf && prev[u]+w < dist[v] {
				dist[v] = prev[u] + w
			}
		}
	}
	if dist[dst] == Inf {
		return -1
	}
	return dist[dst]
}

// ZeroOneBFS returns shortest distances when every weight is 0 or 1: a
// 0-edge goes to the front of a deque and a 1-edge to the back, which keeps
// the deque sorted by distance without a heap. O(V + E). 1368, 2290.
func ZeroOneBFS(adj [][]Edge, src int) []int {
	dist := make([]int, len(adj))
	for i := range dist {
		dist[i] = Inf
	}
	dist[src] = 0
	dq := list.New()
	dq.PushBack(src)
	for dq.Len() > 0 {
		u := dq.Remove(dq.Front()).(int)
		for _, e := range adj[u] {
			if nd := dist[u] + e.W; nd < dist[e.To] {
				dist[e.To] = nd
				if e.W == 0 {
					dq.PushFront(e.To)
				} else {
					dq.PushBack(e.To)
				}
			}
		}
	}
	return dist
}
