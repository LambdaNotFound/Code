package matrix

import "slices"

/**
 * 54. Spiral Matrix
 *
 * Peel the matrix ring by ring: walk the top row left to right, the right
 * column down, the bottom row right to left and the left column up, moving
 * that side's bound inward after each walk. The count is checked before every
 * walk: when the last ring is a single row or column, the walk back along it
 * would read its cells a second time.
 *
 * Time: O(m × n)
 * Space: O(1) besides the output
 */
func spiralOrder(matrix [][]int) []int {
	m, n := len(matrix), len(matrix[0])
	res := make([]int, 0, m*n)
	top, bottom, left, right := 0, m-1, 0, n-1

	for dir := 0; len(res) < m*n; dir = (dir + 1) % 4 {
		switch dir {
		case 0: // top row, left to right
			for c := left; c <= right; c++ {
				res = append(res, matrix[top][c])
			}
			top++
		case 1: // right column, downward
			for r := top; r <= bottom; r++ {
				res = append(res, matrix[r][right])
			}
			right--
		case 2: // bottom row, right to left
			for c := right; c >= left; c-- {
				res = append(res, matrix[bottom][c])
			}
			bottom--
		case 3: // left column, upward
			for r := bottom; r >= top; r-- {
				res = append(res, matrix[r][left])
			}
			left++
		}
	}

	return res
}

/**
 * 73. Set Matrix Zeroes
 *
 * Record which rows and columns hold a zero in one pass, then zero every cell
 * whose row or column was recorded. Zeroing during the first pass would
 * spread: each new zero would mark its own row and column.
 *
 * Time: O(m × n)
 * Space: O(m + n) for the row and column flags
 */
func setZeroes(matrix [][]int) {
	m, n := len(matrix), len(matrix[0])
	rows, cols := make([]bool, m), make([]bool, n)

	for i := 0; i < m; i++ {
		for j := 0; j < n; j++ {
			if matrix[i][j] == 0 {
				rows[i] = true
				cols[j] = true
			}
		}
	}

	for i := 0; i < m; i++ {
		for j := 0; j < n; j++ {
			if rows[i] || cols[j] {
				matrix[i][j] = 0
			}
		}
	}
}

// setZeroesMarkers, LeetCode's O(1)-space follow-up, keeps the flags in the
// matrix itself: matrix[i][0] marks row i and matrix[0][j] marks column j.
// Those cells belong to the first row and column, so whether the first row
// and column hold a zero of their own is saved in two bools before any
// marking, and they are zeroed last, after the rest has read its markers.
// Time: O(m × n)
// Space: O(1)
func setZeroesMarkers(matrix [][]int) {
	m, n := len(matrix), len(matrix[0])
	firstRowHasZero, firstColHasZero := false, false
	for i := 0; i < m; i++ {
		if matrix[i][0] == 0 {
			firstColHasZero = true
		}
	}
	for j := 0; j < n; j++ {
		if matrix[0][j] == 0 {
			firstRowHasZero = true
		}
	}

	for i := 1; i < m; i++ {
		for j := 1; j < n; j++ {
			if matrix[i][j] == 0 {
				matrix[i][0] = 0
				matrix[0][j] = 0
			}
		}
	}

	for i := 1; i < m; i++ {
		for j := 1; j < n; j++ {
			if matrix[i][0] == 0 || matrix[0][j] == 0 {
				matrix[i][j] = 0
			}
		}
	}

	if firstRowHasZero {
		for j := 0; j < n; j++ {
			matrix[0][j] = 0
		}
	}
	if firstColHasZero {
		for i := 0; i < m; i++ {
			matrix[i][0] = 0
		}
	}
}

/**
 * 48. Rotate Image
 *
 * A clockwise quarter turn is a vertical flip and then a transpose. Reversing
 * the rows moves matrix[i][j] to [n-1-i][j], and swapping across the main
 * diagonal moves it on to [j][n-1-i], where the rotation puts it.
 *
 *      reverse      transpose
 *  1, 2, 3    7, 8, 9    7, 4, 1
 *  4, 5, 6    4, 5, 6    8, 5, 2
 *  7, 8, 9    1, 2, 3    9, 6, 3
 *
 * Time: O(n²)
 * Space: O(1)
 */
func rotateImage(matrix [][]int) {
	slices.Reverse(matrix) // swaps the row slices, not their elements

	for i := range matrix {
		for j := i + 1; j < len(matrix); j++ {
			matrix[i][j], matrix[j][i] = matrix[j][i], matrix[i][j]
		}
	}
}
