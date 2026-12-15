package topologicalsort

import (
	"math"
	"math/rand"
	"testing"

	"github.com/stretchr/testify/assert"
)

// longestIncreasingPathBrute tries every strictly increasing path from
// every cell, with no memo. Exponential, so only for small grids.
func longestIncreasingPathBrute(matrix [][]int) int {
	m, n := len(matrix), len(matrix[0])
	var walk func(r, c int) int
	walk = func(r, c int) int {
		best := 1
		for _, d := range [][2]int{{1, 0}, {-1, 0}, {0, 1}, {0, -1}} {
			nr, nc := r+d[0], c+d[1]
			if nr >= 0 && nr < m && nc >= 0 && nc < n && matrix[nr][nc] > matrix[r][c] {
				best = max(best, 1+walk(nr, nc))
			}
		}
		return best
	}
	longest := 0
	for r := 0; r < m; r++ {
		for c := 0; c < n; c++ {
			longest = max(longest, walk(r, c))
		}
	}
	return longest
}

func randomMatrix(r *rand.Rand, m, n, maxValue int) [][]int {
	matrix := make([][]int, m)
	for i := range matrix {
		matrix[i] = make([]int, n)
		for j := range matrix[i] {
			matrix[i][j] = r.Intn(maxValue + 1)
		}
	}
	return matrix
}

// deepPath numbers the cells along one path: row 0 left to right, down
// the last column, back along the bottom row, then a snake up through the
// rest. From each cell the next one is the first larger neighbour in the
// order the memo version tries (right, down, left, up), so its recursion
// follows the whole path: m·n calls deep.
func deepPath(m, n int) [][]int {
	cells := [][2]int{}
	for j := 0; j < n; j++ {
		cells = append(cells, [2]int{0, j})
	}
	for i := 1; i < m; i++ {
		cells = append(cells, [2]int{i, n - 1})
	}
	for j := n - 2; j >= 0; j-- {
		cells = append(cells, [2]int{m - 1, j})
	}
	for k, i := 0, m-2; i > 0; k, i = k+1, i-1 {
		for j := 0; j < n-1; j++ {
			if k%2 == 0 {
				cells = append(cells, [2]int{i, j})
			} else {
				cells = append(cells, [2]int{i, n - 2 - j})
			}
		}
	}
	matrix := make([][]int, m)
	for i := range matrix {
		matrix[i] = make([]int, n)
	}
	for v, cell := range cells {
		matrix[cell[0]][cell[1]] = v + 1 // 0 marks a cell the path missed
	}
	return matrix
}

var longestIncreasingPathFuncs = map[string]func([][]int) int{
	"longestIncreasingPath":            longestIncreasingPath,
	"longestIncreasingPathMemoization": longestIncreasingPathMemoization,
}

func Test_longestIncreasingPath(t *testing.T) {
	testCases := []struct {
		name     string
		matrix   [][]int
		expected int
	}{
		{"leetcode_example1", [][]int{{9, 9, 4}, {6, 6, 8}, {2, 1, 1}}, 4},
		{"leetcode_example2", [][]int{{3, 4, 5}, {3, 2, 6}, {2, 2, 1}}, 4},
		{"leetcode_example3", [][]int{{1}}, 1},
		{"all_equal", [][]int{{7, 7}, {7, 7}}, 1}, // strictly increasing: equal cells don't chain
		{"single_row", [][]int{{1, 2, 3, 2, 1}}, 3},
		{"single_column", [][]int{{5}, {4}, {3}, {4}}, 3},
		{"max_values", [][]int{{0, math.MaxInt32}}, 2},
		// the path turns corners: 1 2 3 4 5 6 7 8 9 spirals in
		{"spiral", [][]int{{1, 2, 3}, {8, 9, 4}, {7, 6, 5}}, 9},
	}

	for name, fn := range longestIncreasingPathFuncs {
		for _, tc := range testCases {
			t.Run(name+"/"+tc.name, func(t *testing.T) {
				assert.Equal(t, tc.expected, fn(tc.matrix))
			})
		}
	}
}

func Test_longestIncreasingPath_matchesBrute(t *testing.T) {
	r := rand.New(rand.NewSource(5))
	for iter := 0; iter < 3000; iter++ {
		matrix := randomMatrix(r, 1+r.Intn(4), 1+r.Intn(4), r.Intn(20))
		expected := longestIncreasingPathBrute(matrix)
		for name, fn := range longestIncreasingPathFuncs {
			if !assert.Equal(t, expected, fn(matrix), "%s(%v)", name, matrix) {
				return
			}
		}
	}
}

func Test_longestIncreasingPath_largeInputs(t *testing.T) {
	const m, n = 200, 200 // LeetCode's limits

	// a snake through every cell, numbered in order: one path of all 40,000
	snake := make([][]int, m)
	for i := range snake {
		snake[i] = make([]int, n)
		for j := range snake[i] {
			if i%2 == 0 {
				snake[i][j] = i*n + j
			} else {
				snake[i][j] = i*n + (n - 1 - j)
			}
		}
	}
	// value i + j: every step right or down climbs, so m + n - 1 cells
	diagonal := make([][]int, m)
	equal := make([][]int, m)
	for i := range diagonal {
		diagonal[i] = make([]int, n)
		equal[i] = make([]int, n)
		for j := range diagonal[i] {
			diagonal[i][j] = i + j
			equal[i][j] = math.MaxInt32
		}
	}
	random := randomMatrix(rand.New(rand.NewSource(6)), m, n, math.MaxInt32)
	deep := deepPath(m, n)
	for i := range deep {
		for j := range deep[i] {
			assert.NotZero(t, deep[i][j], "deepPath missed (%d, %d)", i, j)
		}
	}

	for name, fn := range longestIncreasingPathFuncs {
		t.Run(name, func(t *testing.T) {
			assert.Equal(t, m*n, fn(snake))
			assert.Equal(t, m*n, fn(deep)) // 40,000 nested calls in the memo version
			assert.Equal(t, m+n-1, fn(diagonal))
			assert.Equal(t, 1, fn(equal))
		})
	}
	assert.Equal(t, longestIncreasingPathMemoization(random), longestIncreasingPath(random))
}
