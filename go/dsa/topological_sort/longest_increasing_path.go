package topologicalsort

/**
 * 329. Longest Increasing Path in a Matrix
 *
 * Return the length of the longest strictly increasing path in matrix,
 * moving up, down, left or right.
 *
 * 1. BFS w/ in-degrees (Kahn’s algo)
 * 2. DFS + memo: dp[curr] = max(dp[curr], dp[neighbor] + 1)
 *
 * Point every cell at its larger neighbours, which gives a DAG, and peel
 * it with Kahn's algorithm, one BFS layer at a time from the cells with
 * no smaller neighbour. A cell enters the queue only after every smaller
 * neighbour has left it, so the number of layers is the number of cells
 * on the longest path.
 *
 * Time: O(m·n)
 * Space: O(m·n)
 */
func longestIncreasingPath(matrix [][]int) int {
	m, n := len(matrix), len(matrix[0])
	indegree := make([][]int, m)
	for r := range indegree {
		indegree[r] = make([]int, n)
	}

	dirs := [][]int{{1, 0}, {0, 1}, {-1, 0}, {0, -1}}
	for r := 0; r < m; r++ {
		for c := 0; c < n; c++ {
			for _, dir := range dirs {
				row, col := r+dir[0], c+dir[1]
				if row >= 0 && row < m && col >= 0 && col < n &&
					matrix[row][col] > matrix[r][c] {
					indegree[row][col]++
				}
			}
		}
	}

	queue := [][2]int{}
	for r := 0; r < m; r++ {
		for c := 0; c < n; c++ {
			if indegree[r][c] == 0 {
				queue = append(queue, [2]int{r, c})
			}
		}
	}

	level := 0
	for len(queue) > 0 {
		size := len(queue)
		for i := 0; i < size; i++ {
			cell := queue[0]
			queue = queue[1:]

			for _, dir := range dirs {
				row, col := cell[0]+dir[0], cell[1]+dir[1]
				if row >= 0 && row < m && col >= 0 && col < n &&
					matrix[row][col] > matrix[cell[0]][cell[1]] {
					indegree[row][col]--
					if indegree[row][col] == 0 {
						queue = append(queue, [2]int{row, col})
					}
				}
			}
		}
		level++
	}

	return level
}

// longestIncreasingPathMemoization: dfs(cell) is 1 plus the longest path
// from any larger neighbour, memoized so each cell is solved once. The
// recursion can be as deep as the longest path: m·n = 40,000 calls when
// the path runs in the order dfs tries neighbours. Go's goroutine stacks
// grow to fit.
//
// Time: O(m·n)
// Space: O(m·n)
func longestIncreasingPathMemoization(matrix [][]int) int {
	m, n := len(matrix), len(matrix[0])
	memo := make([][]int, m)
	for i := range memo {
		memo[i] = make([]int, n)
	}

	dirs := [][]int{{0, 1}, {1, 0}, {0, -1}, {-1, 0}}

	var dfs func(int, int) int
	dfs = func(row, col int) int {
		if memo[row][col] != 0 {
			return memo[row][col]
		}
		maxLen := 1
		for _, dir := range dirs {
			nextRow, nextCol := row+dir[0], col+dir[1]
			if nextRow >= 0 && nextRow < m && nextCol >= 0 && nextCol < n &&
				matrix[nextRow][nextCol] > matrix[row][col] {
				length := 1 + dfs(nextRow, nextCol)
				if length > maxLen {
					maxLen = length
				}
			}
		}
		memo[row][col] = maxLen
		return maxLen
	}

	longest := 0
	for i := 0; i < m; i++ {
		for j := 0; j < n; j++ {
			longest = max(longest, dfs(i, j))
		}
	}
	return longest
}
