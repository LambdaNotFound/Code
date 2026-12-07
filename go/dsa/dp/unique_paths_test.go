package dp

import (
	"math/rand/v2"
	"testing"

	"gocode/dsa/utils"

	"github.com/stretchr/testify/assert"
)

func Test_uniquePaths(t *testing.T) {
	tests := []struct {
		name     string
		m, n     int
		expected int
	}{
		{name: "example1", m: 3, n: 7, expected: 28},
		{name: "example2", m: 3, n: 2, expected: 3},
		{name: "single_row", m: 1, n: 5, expected: 1},
		{name: "single_col", m: 5, n: 1, expected: 1},
		{name: "one_by_one", m: 1, n: 1, expected: 1},
		{name: "square_2x2", m: 2, n: 2, expected: 2},
		{name: "square_3x3", m: 3, n: 3, expected: 6},
		{name: "large", m: 7, n: 3, expected: 28},
	}

	for _, tt := range tests {
		t.Run(tt.name, func(t *testing.T) {
			assert.Equal(t, tt.expected, uniquePaths(tt.m, tt.n))
			assert.Equal(t, tt.expected, uniquePaths2D(tt.m, tt.n))
		})
	}
}

func Test_minPathSum(t *testing.T) {
	tests := []struct {
		name     string
		grid     [][]int
		expected int
	}{
		{
			name:     "example1",
			grid:     [][]int{{1, 3, 1}, {1, 5, 1}, {4, 2, 1}},
			expected: 7,
		},
		{
			name:     "example2",
			grid:     [][]int{{1, 2, 3}, {4, 5, 6}},
			expected: 12,
		},
		{
			name:     "one_by_one",
			grid:     [][]int{{5}},
			expected: 5,
		},
		{
			name:     "single_row",
			grid:     [][]int{{1, 2, 3}},
			expected: 6,
		},
		{
			name:     "single_col",
			grid:     [][]int{{1}, {2}, {3}},
			expected: 6,
		},
		{
			name:     "all_zeros",
			grid:     [][]int{{0, 0}, {0, 0}},
			expected: 0,
		},
	}

	for _, tt := range tests {
		t.Run(tt.name, func(t *testing.T) {
			// minPathSumNaive does not mutate the grid
			assert.Equal(t, tt.expected, minPathSumNaive(tt.grid))

			// minPathSumBottomUp mutates the grid in-place; deep-copy first
			gridCopy := make([][]int, len(tt.grid))
			for i, row := range tt.grid {
				gridCopy[i] = make([]int, len(row))
				copy(gridCopy[i], row)
			}
			assert.Equal(t, tt.expected, minPathSumBottomUp(gridCopy))
			// space-optimised variant; does not mutate the grid
			assert.Equal(t, tt.expected, minPathSum(tt.grid))
		})
	}
}

func Test_minPathSumDiagonally(t *testing.T) {
	// Allows right, down, AND diagonal moves — gives a shorter path than
	// the standard (right/down-only) variant on grids with off-axis shortcuts.
	tests := []struct {
		name     string
		grid     [][]int
		expected int
	}{
		{name: "example1", grid: [][]int{{1, 3, 1}, {1, 5, 1}, {4, 2, 1}}, expected: 5},
		{name: "example2", grid: [][]int{{1, 2, 3}, {4, 5, 6}}, expected: 9},
		{name: "one_by_one", grid: [][]int{{5}}, expected: 5},
		{name: "single_row", grid: [][]int{{1, 2, 3}}, expected: 6},
		{name: "single_col", grid: [][]int{{1}, {2}, {3}}, expected: 6},
		{name: "all_zeros", grid: [][]int{{0, 0}, {0, 0}}, expected: 0},
	}
	for _, tt := range tests {
		t.Run(tt.name, func(t *testing.T) {
			assert.Equal(t, tt.expected, minPathSumDiagonally(tt.grid))
		})
	}
}

func Test_uniquePaths_matchesBinomial(t *testing.T) {
	// a path is m-1 downs among m+n-2 moves: C(m+n-2, m-1)
	binomial := func(n, k int) int {
		result := 1
		for i := 1; i <= k; i++ {
			result = result * (n - k + i) / i // stays a whole number at every step
		}
		return result
	}
	for m := 1; m <= 17; m++ {
		for n := 1; n <= 17; n++ {
			want := binomial(m+n-2, m-1)
			assert.Equal(t, want, uniquePaths(m, n), "%dx%d", m, n)
			assert.Equal(t, want, uniquePaths2D(m, n), "%dx%d", m, n)
		}
	}
	assert.Equal(t, 193_536_720, uniquePaths(23, 12)) // C(33, 11)
}

func Test_minPathSum_versionsAgree(t *testing.T) {
	r := rand.New(rand.NewPCG(64, 0))
	for trial := 0; trial < 200; trial++ {
		grid := make([][]int, 1+r.IntN(6))
		cols := 1 + r.IntN(6)
		for i := range grid {
			grid[i] = make([]int, cols)
			for j := range grid[i] {
				grid[i][j] = r.IntN(10)
			}
		}
		want := minPathSumNaive(grid)
		assert.Equal(t, want, minPathSum(grid), "%v", grid)
		assert.Equal(t, want, minPathSumBottomUp(utils.DeepCopyMatrix(grid)), "%v", grid)
		assert.LessOrEqual(t, minPathSumDiagonally(grid), want, "diagonal steps only help: %v", grid)
	}
}

func Test_minPathSum_largestGrid(t *testing.T) {
	// LeetCode's largest grid, 200 × 200 with values up to 200
	grid := make([][]int, 200)
	for i := range grid {
		grid[i] = make([]int, 200)
		for j := range grid[i] {
			grid[i][j] = (i*7 + j*13) % 201
		}
	}
	want := minPathSum(grid)
	assert.Equal(t, want, minPathSumBottomUp(utils.DeepCopyMatrix(grid)))

	ones := make([][]int, 200)
	for i := range ones {
		ones[i] = make([]int, 200)
		for j := range ones[i] {
			ones[i][j] = 1
		}
	}
	assert.Equal(t, 399, minPathSum(ones)) // every path visits 399 cells
}
