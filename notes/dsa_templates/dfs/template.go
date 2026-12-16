// Package dfs holds the depth-first search templates for grids and graphs:
// counting connected regions, measuring each region, and counting components
// of an edge list. Go's goroutine stacks grow on demand, so recursion is safe
// even for a 10^5-cell region. Lines marked SLOT change from problem to problem.
package dfs

var dirs = [4][2]int{{1, 0}, {-1, 0}, {0, 1}, {0, -1}}

// NumIslands counts groups of edge-connected '1' cells. Each unvisited land
// cell starts a flood fill that sinks its whole island in place, so the grid
// is its own visited set. 200, 733, 1254; 130 floods from the border first.
func NumIslands(grid [][]byte) int {
	rows, cols := len(grid), len(grid[0])
	var sink func(r, c int)
	sink = func(r, c int) {
		if r < 0 || r >= rows || c < 0 || c >= cols || grid[r][c] != '1' { // SLOT: in the region?
			return
		}
		grid[r][c] = '0' // mark before recursing, or neighbors loop back
		for _, d := range dirs {
			sink(r+d[0], c+d[1])
		}
	}
	count := 0
	for r := range rows {
		for c := range cols {
			if grid[r][c] == '1' {
				sink(r, c)
				count++
			}
		}
	}
	return count
}

// MaxAreaOfIsland returns the largest island's cell count. The flood fill
// returns what it measured, here a size, and the caller aggregates it. 695;
// 463 counts water edges instead; 827 labels islands with their sizes.
func MaxAreaOfIsland(grid [][]int) int {
	rows, cols := len(grid), len(grid[0])
	var area func(r, c int) int
	area = func(r, c int) int {
		if r < 0 || r >= rows || c < 0 || c >= cols || grid[r][c] != 1 {
			return 0
		}
		grid[r][c] = 0
		size := 1 // SLOT: what one cell contributes
		for _, d := range dirs {
			size += area(r+d[0], c+d[1])
		}
		return size
	}
	best := 0
	for r := range rows {
		for c := range cols {
			best = max(best, area(r, c))
		}
	}
	return best
}

// CountComponents counts the connected components of an undirected graph
// with n nodes and the given edges. Build an adjacency list once, then
// start a DFS from every node not yet visited. 323, 547, 1971; union-find
// (../union_find) gives the same count without building the graph.
func CountComponents(n int, edges [][]int) int {
	adj := make([][]int, n)
	for _, e := range edges {
		adj[e[0]] = append(adj[e[0]], e[1])
		adj[e[1]] = append(adj[e[1]], e[0]) // SLOT: drop this line for a directed graph
	}
	visited := make([]bool, n)
	var visit func(u int)
	visit = func(u int) {
		visited[u] = true
		for _, v := range adj[u] {
			if !visited[v] {
				visit(v)
			}
		}
	}
	count := 0
	for u := range n {
		if !visited[u] {
			visit(u)
			count++
		}
	}
	return count
}
