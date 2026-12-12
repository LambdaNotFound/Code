package interview

import (
	"container/heap"
)

/**
 * 407. Trapping Rain Water II
 *
 * Water leaves the map only over its edge, so flood inward from the border.
 * A min-heap holds the frontier, each cell with the water level it can hold,
 * the lowest wall between it and the edge. The lowest frontier cell bounds
 * every unvisited neighbour: the neighbour fills up to that level, or stays
 * at its own height when it is taller, and joins the frontier at the higher
 * of the two.
 *
 * Time: O(mn log(mn))
 * Space: O(mn)
 */
type cell struct {
	level, row, col int
}

type cellHeap []cell

func (h cellHeap) Len() int           { return len(h) }
func (h cellHeap) Swap(i, j int)      { h[i], h[j] = h[j], h[i] }
func (h cellHeap) Less(i, j int) bool { return h[i].level < h[j].level }

func (h *cellHeap) Push(item any) { *h = append(*h, item.(cell)) }

func (h *cellHeap) Pop() any {
	old := *h
	item := old[len(old)-1]
	*h = old[:len(old)-1]
	return item
}

func trapRainWater(heightMap [][]int) int {
	m, n := len(heightMap), len(heightMap[0])

	visited := make([][]bool, m)
	frontier := &cellHeap{}
	for i := range heightMap {
		visited[i] = make([]bool, n)
		for j := range heightMap[i] {
			if i == 0 || i == m-1 || j == 0 || j == n-1 {
				visited[i][j] = true
				*frontier = append(*frontier, cell{heightMap[i][j], i, j})
			}
		}
	}
	heap.Init(frontier)

	water := 0
	dirs := [4][2]int{{0, 1}, {0, -1}, {-1, 0}, {1, 0}}
	for frontier.Len() > 0 {
		curr := heap.Pop(frontier).(cell)
		for _, d := range dirs {
			r, c := curr.row+d[0], curr.col+d[1]
			if r < 0 || c < 0 || r >= m || c >= n || visited[r][c] {
				continue
			}
			visited[r][c] = true
			height := heightMap[r][c]
			water += max(0, curr.level-height)
			heap.Push(frontier, cell{max(curr.level, height), r, c})
		}
	}
	return water
}
