package dp

import "math"

// Grid DP: dp[r][c] describes reaching (or ending at) a cell, from the cell
// above and the cell to the left. Row-major order computes both first, and
// one row is enough: before row[c] is overwritten it still holds the cell
// above, and row[c-1] already holds the cell to the left.

// UniquePathsWithObstacles counts right/down paths from the top-left to the
// bottom-right corner avoiding cells marked 1. 63, 62, 980 (all cells:
// backtracking, not DP).
func UniquePathsWithObstacles(grid [][]int) int {
	row := make([]int, len(grid[0]))
	row[0] = 1 // one way to stand on the start
	for _, cells := range grid {
		for c, cell := range cells {
			switch {
			case cell == 1: // SLOT: blocked cells
				row[c] = 0
			case c > 0:
				row[c] += row[c-1] // above (old row[c]) + left
			}
		}
	}
	return row[len(row)-1]
}

// MinPathSum returns the smallest sum along a right/down path. Cells off the
// grid count as unreachable (inf), except a virtual 0 above the start. 64,
// 120 (a triangle, best done bottom-up from the last row), 931.
func MinPathSum(grid [][]int) int {
	const inf = math.MaxInt / 2
	row := make([]int, len(grid[0]))
	for c := range row {
		row[c] = inf
	}
	row[0] = 0
	for _, cells := range grid {
		for c, v := range cells {
			left := inf
			if c > 0 {
				left = row[c-1]
			}
			row[c] = v + min(row[c], left) // SLOT: the combine
		}
	}
	return row[len(row)-1]
}

// MaximalSquare returns the area of the largest square of '1's. dp[r][c] is
// the side of the largest square whose bottom-right corner is (r, c): one
// more than the smallest of its three neighbours up, left and up-left. The
// rolling row needs the up-left value saved, as in MinDistance; a padding
// column of 0 sits at row[0]. 221, 1277 (sum of dp counts the squares),
// 85.
func MaximalSquare(matrix [][]byte) int {
	row := make([]int, len(matrix[0])+1) // row[c+1] is dp[.][c]
	best := 0
	for _, cells := range matrix {
		diag := 0
		for c, ch := range cells {
			up := row[c+1]
			if ch == '1' {
				row[c+1] = 1 + min(up, row[c], diag)
				best = max(best, row[c+1])
			} else {
				row[c+1] = 0
			}
			diag = up
		}
	}
	return best * best
}
