// Package matrix holds the 2-D array templates: spiral traversal by
// shrinking bounds, rotation as transpose plus reverse, in-place markers in
// the first row and column, and staircase search in a sorted matrix. Lines
// marked SLOT change from problem to problem.
package matrix

// SpiralOrder returns the values in clockwise spiral order. Four bounds
// shrink inward after each side is walked; the two checks in the middle stop
// a single remaining row or column from being walked twice. 54, 59, 885.
func SpiralOrder(m [][]int) []int {
	top, bottom, left, right := 0, len(m)-1, 0, len(m[0])-1
	out := make([]int, 0, len(m)*len(m[0]))
	for top <= bottom && left <= right {
		for c := left; c <= right; c++ {
			out = append(out, m[top][c])
		}
		top++
		for r := top; r <= bottom; r++ {
			out = append(out, m[r][right])
		}
		right--
		if top <= bottom {
			for c := right; c >= left; c-- {
				out = append(out, m[bottom][c])
			}
			bottom--
		}
		if left <= right {
			for r := bottom; r >= top; r-- {
				out = append(out, m[r][left])
			}
			left++
		}
	}
	return out
}

// Rotate rotates a square matrix 90° clockwise in place: transpose across the
// main diagonal, then reverse each row. For counterclockwise, reverse each
// column (or the rows' order) instead. 48, 1886.
func Rotate(m [][]int) {
	n := len(m)
	for i := range n {
		for j := i + 1; j < n; j++ {
			m[i][j], m[j][i] = m[j][i], m[i][j]
		}
	}
	for _, row := range m {
		for l, r := 0, n-1; l < r; l, r = l+1, r-1 { // SLOT: which axis to flip
			row[l], row[r] = row[r], row[l]
		}
	}
}

// SetZeroes zeroes the row and column of every 0, in place with O(1) extra
// space. Row 0 and column 0 record which rows and columns to clear; two flags
// remember whether row 0 and column 0 themselves held a 0. 73, 289.
func SetZeroes(m [][]int) {
	rows, cols := len(m), len(m[0])
	row0, col0 := false, false
	for r := range rows {
		for c := range cols {
			if m[r][c] == 0 {
				row0 = row0 || r == 0
				col0 = col0 || c == 0
				m[r][0], m[0][c] = 0, 0
			}
		}
	}
	for r := 1; r < rows; r++ {
		for c := 1; c < cols; c++ {
			if m[r][0] == 0 || m[0][c] == 0 {
				m[r][c] = 0
			}
		}
	}
	for c := 0; row0 && c < cols; c++ {
		m[0][c] = 0
	}
	for r := 0; col0 && r < rows; r++ {
		m[r][0] = 0
	}
}

// SearchSorted reports whether target is in a matrix whose rows and columns
// both ascend. Start at the top-right corner, where left is smaller and down
// is larger, so each step discards a row or a column: O(rows + cols). 240,
// 1351; 74 (fully sorted) can binary-search the flattened index instead.
func SearchSorted(m [][]int, target int) bool {
	r, c := 0, len(m[0])-1
	for r < len(m) && c >= 0 {
		switch v := m[r][c]; {
		case v == target:
			return true
		case v > target:
			c-- // everything below in this column is larger still
		default:
			r++ // everything left in this row is smaller still
		}
	}
	return false
}
