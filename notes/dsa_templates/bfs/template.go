// Package bfs holds the breadth-first search templates: grid shortest path,
// multi-source distances, shortest path over an implicit state graph, and
// bidirectional search. Lines marked SLOT change from problem to problem.
package bfs

var dirs = [4][2]int{{1, 0}, {-1, 0}, {0, 1}, {0, -1}} // SLOT: 8 directions for 1091

// ShortestPathGrid returns the fewest steps from the top-left to the
// bottom-right cell through cells equal to 0, or -1. Level by level: every
// cell in queue is steps away. A cell is marked when it is enqueued, not when
// it is dequeued, or it can enter the queue twice. 1091; 1293 adds the
// remaining eliminations to the state.
func ShortestPathGrid(grid [][]int) int {
	rows, cols := len(grid), len(grid[0])
	if grid[0][0] != 0 {
		return -1
	}
	visited := make([][]bool, rows)
	for r := range visited {
		visited[r] = make([]bool, cols)
	}
	visited[0][0] = true
	queue := [][2]int{{0, 0}}
	for steps := 0; len(queue) > 0; steps++ {
		var next [][2]int
		for _, cell := range queue {
			r, c := cell[0], cell[1]
			if r == rows-1 && c == cols-1 { // SLOT: goal test
				return steps
			}
			for _, d := range dirs {
				nr, nc := r+d[0], c+d[1]
				if nr < 0 || nr >= rows || nc < 0 || nc >= cols || grid[nr][nc] != 0 || visited[nr][nc] { // SLOT: passable?
					continue
				}
				visited[nr][nc] = true
				next = append(next, [2]int{nr, nc})
			}
		}
		queue = next
	}
	return -1
}

// MultiSourceDistances returns each cell's distance to the nearest 0 cell.
// Every source goes into the queue at distance 0, so BFS reaches each cell
// first from its nearest source; dist doubles as the visited set. 542; 994,
// 286 and 1162 seed different sources.
func MultiSourceDistances(grid [][]int) [][]int {
	rows, cols := len(grid), len(grid[0])
	dist := make([][]int, rows)
	var queue [][2]int
	for r := range rows {
		dist[r] = make([]int, cols)
		for c := range cols {
			if grid[r][c] == 0 { // SLOT: which cells are sources
				queue = append(queue, [2]int{r, c})
			} else {
				dist[r][c] = -1 // not reached yet
			}
		}
	}
	for head := 0; head < len(queue); head++ { // a moving head instead of queue = queue[1:]
		r, c := queue[head][0], queue[head][1]
		for _, d := range dirs {
			nr, nc := r+d[0], c+d[1]
			if nr >= 0 && nr < rows && nc >= 0 && nc < cols && dist[nr][nc] == -1 {
				dist[nr][nc] = dist[r][c] + 1
				queue = append(queue, [2]int{nr, nc})
			}
		}
	}
	return dist
}

// ShortestPath returns the fewest moves from start to a state where isGoal
// holds, or -1. The graph is implicit: next lists a state's neighbors, and S
// carries whatever the problem needs, such as a word, a pair of jug levels, or
// a cell plus remaining eliminations. 127, 365, 752, 773, 1197, 1293.
func ShortestPath[S comparable](start S, isGoal func(S) bool, next func(S) []S) int {
	seen := map[S]bool{start: true}
	frontier := []S{start}
	for steps := 0; len(frontier) > 0; steps++ {
		var grown []S
		for _, s := range frontier {
			if isGoal(s) {
				return steps
			}
			for _, n := range next(s) {
				if !seen[n] {
					seen[n] = true
					grown = append(grown, n)
				}
			}
		}
		frontier = grown
	}
	return -1
}

// BidirectionalBFS returns the fewest moves between start and goal in an
// undirected implicit graph, or -1. It grows the smaller frontier by one level
// at a time and stops as soon as a neighbor is in the other frontier. With
// branching b and distance d it explores about 2·b^(d/2) states instead of
// b^d. 127, 433, 752.
func BidirectionalBFS[S comparable](start, goal S, next func(S) []S) int {
	if start == goal {
		return 0
	}
	front, back := map[S]bool{start: true}, map[S]bool{goal: true}
	seen := map[S]bool{start: true, goal: true}
	for steps := 1; len(front) > 0 && len(back) > 0; steps++ {
		if len(front) > len(back) {
			front, back = back, front // always grow the smaller side
		}
		grown := map[S]bool{}
		for s := range front {
			for _, n := range next(s) {
				if back[n] {
					return steps // the two searches meet
				}
				if !seen[n] {
					seen[n] = true
					grown[n] = true
				}
			}
		}
		front = grown
	}
	return -1
}
