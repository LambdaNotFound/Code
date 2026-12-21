package bfs

/**
 * 1730. Shortest Path to Get Food
 *
 * '*' is where you are (exactly one cell), '#' is food, 'O' is free space and
 * 'X' is an obstacle. Moving in four directions, return the length of the
 * shortest path to any food cell, or -1 if there is none.
 *
 * BFS level by level from '*': every step costs 1, so the first food cell
 * reached is the closest one.
 *
 * Marks visited cells as 'X' in the grid.
 *
 * Time: O(m*n)
 * Space: O(m*n), the queue
 */
func getFood(grid [][]byte) int {
	const (
		start    = '*'
		food     = '#'
		obstacle = 'X'
	)
	type cell struct{ row, col int }

	rows, cols := len(grid), len(grid[0])
	queue := []cell{}
	for row := range grid {
		for col := range grid[row] {
			if grid[row][col] == start {
				queue = append(queue, cell{row, col})
				grid[row][col] = obstacle
			}
		}
	}

	dirs := [][2]int{{0, 1}, {1, 0}, {-1, 0}, {0, -1}}
	for steps := 1; len(queue) > 0; steps++ {
		next := []cell{}
		for _, cur := range queue {
			for _, dir := range dirs {
				row, col := cur.row+dir[0], cur.col+dir[1]
				if row < 0 || row >= rows || col < 0 || col >= cols || grid[row][col] == obstacle {
					continue
				}
				if grid[row][col] == food {
					return steps
				}
				grid[row][col] = obstacle
				next = append(next, cell{row, col})
			}
		}
		queue = next
	}
	return -1
}
