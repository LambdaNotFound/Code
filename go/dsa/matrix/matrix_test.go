package matrix

import (
	"math/rand/v2"
	"testing"

	"gocode/dsa/utils"

	"github.com/stretchr/testify/assert"
)

func Test_setZeroes(t *testing.T) {
	tests := []struct {
		name     string
		matrix   [][]int
		expected [][]int
	}{
		{
			"leetcode_1",
			[][]int{{1, 1, 1}, {1, 0, 1}, {1, 1, 1}},
			[][]int{{1, 0, 1}, {0, 0, 0}, {1, 0, 1}},
		},
		{
			"leetcode_2",
			[][]int{{0, 1, 2, 0}, {3, 4, 5, 2}, {1, 3, 1, 5}},
			[][]int{{0, 0, 0, 0}, {0, 4, 5, 0}, {0, 3, 1, 0}},
		},
		{
			"no_zeros",
			[][]int{{1, 2}, {3, 4}},
			[][]int{{1, 2}, {3, 4}},
		},
		{
			"all_zeros",
			[][]int{{0, 0}, {0, 0}},
			[][]int{{0, 0}, {0, 0}},
		},
		{
			"single_cell_zero",
			[][]int{{0}},
			[][]int{{0}},
		},
		{
			"corner_zero",
			[][]int{{0, 1, 1}, {1, 1, 1}, {1, 1, 1}},
			[][]int{{0, 0, 0}, {0, 1, 1}, {0, 1, 1}},
		},
	}

	for _, tt := range tests {
		t.Run(tt.name, func(t *testing.T) {
			m1 := utils.DeepCopyMatrix(tt.matrix)
			m2 := utils.DeepCopyMatrix(tt.matrix)
			setZeroes(m1)
			assert.Equal(t, tt.expected, m1, "setZeroes")
			setZeroesMarkers(m2)
			assert.Equal(t, tt.expected, m2, "setZeroesMarkers")
		})
	}
}

// zeroedCopy is 73's answer computed from the untouched input: a cell is 0
// when its row or its column holds a 0.
func zeroedCopy(matrix [][]int) [][]int {
	m, n := len(matrix), len(matrix[0])
	want := utils.DeepCopyMatrix(matrix)
	for i := 0; i < m; i++ {
		for j := 0; j < n; j++ {
			for k := 0; k < n && want[i][j] != 0; k++ {
				if matrix[i][k] == 0 {
					want[i][j] = 0
				}
			}
			for k := 0; k < m && want[i][j] != 0; k++ {
				if matrix[k][j] == 0 {
					want[i][j] = 0
				}
			}
		}
	}
	return want
}

func Test_setZeroes_matchesDefinition(t *testing.T) {
	r := rand.New(rand.NewPCG(73, 0))
	randomMatrix := func(m, n, zeroOneIn int) [][]int {
		matrix := make([][]int, m)
		for i := range matrix {
			matrix[i] = make([]int, n)
			for j := range matrix[i] {
				if r.IntN(zeroOneIn) != 0 {
					matrix[i][j] = 1 + r.IntN(9)
				}
			}
		}
		return matrix
	}
	check := func(matrix [][]int) {
		want := zeroedCopy(matrix)
		m1, m2 := utils.DeepCopyMatrix(matrix), utils.DeepCopyMatrix(matrix)
		setZeroes(m1)
		setZeroesMarkers(m2)
		assert.Equal(t, want, m1, "setZeroes %v", matrix)
		assert.Equal(t, want, m2, "setZeroesMarkers %v", matrix)
	}

	for trial := 0; trial < 500; trial++ {
		check(randomMatrix(1+r.IntN(6), 1+r.IntN(6), 2+r.IntN(6)))
	}
	check(randomMatrix(200, 200, 5000)) // LeetCode's largest, a handful of zeros
}

func Test_spiralOrder(t *testing.T) {
	testCases := []struct {
		name     string
		matrix   [][]int
		expected []int
	}{
		{
			"leetcode_example1",
			[][]int{{1, 2, 3}, {4, 5, 6}, {7, 8, 9}},
			[]int{1, 2, 3, 6, 9, 8, 7, 4, 5},
		},
		{
			"leetcode_example2",
			[][]int{{1, 2, 3, 4}, {5, 6, 7, 8}, {9, 10, 11, 12}},
			[]int{1, 2, 3, 4, 8, 12, 11, 10, 9, 5, 6, 7},
		},
		{"single_cell", [][]int{{7}}, []int{7}},
		{"single_row", [][]int{{1, 2, 3}}, []int{1, 2, 3}},
		{"single_column", [][]int{{1}, {2}, {3}}, []int{1, 2, 3}},
		{"tall_3x2", [][]int{{1, 2}, {3, 4}, {5, 6}}, []int{1, 2, 4, 6, 5, 3}},
	}

	for _, tc := range testCases {
		t.Run(tc.name, func(t *testing.T) {
			result := spiralOrder(tc.matrix)
			assert.Equal(t, tc.expected, result)
		})
	}
}

// spiralBySteps walks the spiral one cell at a time, turning clockwise when
// the next cell is off the grid or already visited.
func spiralBySteps(matrix [][]int) []int {
	m, n := len(matrix), len(matrix[0])
	seen := make([][]bool, m)
	for i := range seen {
		seen[i] = make([]bool, n)
	}
	dr, dc := [4]int{0, 1, 0, -1}, [4]int{1, 0, -1, 0}
	var out []int
	r, c, d := 0, 0, 0
	for len(out) < m*n {
		out = append(out, matrix[r][c])
		seen[r][c] = true
		nr, nc := r+dr[d], c+dc[d]
		if nr < 0 || nr >= m || nc < 0 || nc >= n || seen[nr][nc] {
			d = (d + 1) % 4
			nr, nc = r+dr[d], c+dc[d]
		}
		r, c = nr, nc
	}
	return out
}

// distinctMatrix numbers the cells 0, 1, 2, … in row-major order, so a cell
// read in the wrong place or twice shows up in the output.
func distinctMatrix(m, n int) [][]int {
	matrix := make([][]int, m)
	for i := range matrix {
		matrix[i] = make([]int, n)
		for j := range matrix[i] {
			matrix[i][j] = i*n + j
		}
	}
	return matrix
}

func Test_spiralOrder_matchesSteps(t *testing.T) {
	for m := 1; m <= 10; m++ { // every shape up to LeetCode's 10 × 10
		for n := 1; n <= 10; n++ {
			matrix := distinctMatrix(m, n)
			assert.Equal(t, spiralBySteps(matrix), spiralOrder(matrix), "%d × %d", m, n)
		}
	}
}

func Test_rotateImage(t *testing.T) {
	tests := []struct {
		name     string
		matrix   [][]int
		expected [][]int
	}{
		{
			name:     "1x1",
			matrix:   [][]int{{1}},
			expected: [][]int{{1}},
		},
		{
			name:     "2x2",
			matrix:   [][]int{{1, 2}, {3, 4}},
			expected: [][]int{{3, 1}, {4, 2}},
		},
		{
			name: "leetcode_example1_3x3",
			matrix: [][]int{
				{1, 2, 3},
				{4, 5, 6},
				{7, 8, 9},
			},
			expected: [][]int{
				{7, 4, 1},
				{8, 5, 2},
				{9, 6, 3},
			},
		},
		{
			name: "leetcode_example2_4x4",
			matrix: [][]int{
				{5, 1, 9, 11},
				{2, 4, 8, 10},
				{13, 3, 6, 7},
				{15, 14, 12, 16},
			},
			expected: [][]int{
				{15, 13, 2, 5},
				{14, 3, 4, 1},
				{12, 6, 8, 9},
				{16, 7, 10, 11},
			},
		},
		{
			name:     "identity_3x3",
			matrix:   [][]int{{1, 0, 0}, {0, 1, 0}, {0, 0, 1}},
			expected: [][]int{{0, 0, 1}, {0, 1, 0}, {1, 0, 0}},
		},
	}

	for _, tt := range tests {
		t.Run(tt.name, func(t *testing.T) {
			input := utils.DeepCopyMatrix(tt.matrix)
			rotateImage(input)
			assert.Equal(t, tt.expected, input)
		})
	}
}

func Test_rotateImage_matchesFormula(t *testing.T) {
	for n := 1; n <= 20; n++ { // LeetCode's limit
		matrix := distinctMatrix(n, n)
		want := distinctMatrix(n, n)
		for i := 0; i < n; i++ {
			for j := 0; j < n; j++ {
				want[j][n-1-i] = matrix[i][j] // clockwise: row i becomes column n-1-i
			}
		}
		rotateImage(matrix)
		assert.Equal(t, want, matrix, "n = %d", n)
	}
}
