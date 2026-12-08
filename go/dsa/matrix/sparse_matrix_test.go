package matrix

import (
	"math/rand/v2"
	"testing"

	"github.com/stretchr/testify/assert"
)

func Test_multiplyMatrix(t *testing.T) {
	tests := []struct {
		name     string
		mat1     [][]int
		mat2     [][]int
		expected [][]int
	}{
		{
			name:     "leetcode_example",
			mat1:     [][]int{{1, 0, 0}, {-1, 0, 3}},
			mat2:     [][]int{{7, 0, 0}, {0, 0, 0}, {0, 0, 1}},
			expected: [][]int{{7, 0, 0}, {-7, 0, 3}},
		},
		{
			name:     "identity",
			mat1:     [][]int{{1, 0}, {0, 1}},
			mat2:     [][]int{{1, 0}, {0, 1}},
			expected: [][]int{{1, 0}, {0, 1}},
		},
		{
			name:     "all_zeros_mat1",
			mat1:     [][]int{{0, 0}, {0, 0}},
			mat2:     [][]int{{1, 2}, {3, 4}},
			expected: [][]int{{0, 0}, {0, 0}},
		},
		{
			name:     "1x1",
			mat1:     [][]int{{3}},
			mat2:     [][]int{{4}},
			expected: [][]int{{12}},
		},
		{
			name:     "1x2_times_2x1",
			mat1:     [][]int{{1, 2}},
			mat2:     [][]int{{3}, {4}},
			expected: [][]int{{11}},
		},
		{
			name:     "all_ones",
			mat1:     [][]int{{1, 1}, {1, 1}},
			mat2:     [][]int{{1, 1}, {1, 1}},
			expected: [][]int{{2, 2}, {2, 2}},
		},
	}

	for _, tt := range tests {
		t.Run(tt.name, func(t *testing.T) {
			got := multiply(tt.mat1, tt.mat2)
			assert.Equal(t, tt.expected, got, "multiply")

			got = multiplyCompressed(tt.mat1, tt.mat2)
			assert.Equal(t, tt.expected, got, "multiplyCompressed")
		})
	}
}

// productByDefinition is the plain triple loop, with no zero skipping.
func productByDefinition(mat1, mat2 [][]int) [][]int {
	m, k, n := len(mat1), len(mat2), len(mat2[0])
	result := make([][]int, m)
	for i := range result {
		result[i] = make([]int, n)
		for j := 0; j < n; j++ {
			for t := 0; t < k; t++ {
				result[i][j] += mat1[i][t] * mat2[t][j]
			}
		}
	}
	return result
}

func Test_multiply_matchesDefinition(t *testing.T) {
	r := rand.New(rand.NewPCG(311, 0))
	// randomSparse fills about one cell in nonzeroOneIn with -100..100
	randomSparse := func(rows, cols, nonzeroOneIn int) [][]int {
		mat := make([][]int, rows)
		for i := range mat {
			mat[i] = make([]int, cols)
			for j := range mat[i] {
				if r.IntN(nonzeroOneIn) == 0 {
					mat[i][j] = r.IntN(201) - 100
				}
			}
		}
		return mat
	}
	check := func(mat1, mat2 [][]int) {
		want := productByDefinition(mat1, mat2)
		assert.Equal(t, want, multiply(mat1, mat2), "multiply %v × %v", mat1, mat2)
		assert.Equal(t, want, multiplyCompressed(mat1, mat2), "multiplyCompressed %v × %v", mat1, mat2)
	}

	for trial := 0; trial < 500; trial++ {
		m, k, n := 1+r.IntN(5), 1+r.IntN(5), 1+r.IntN(5)
		check(randomSparse(m, k, 1+r.IntN(3)), randomSparse(k, n, 1+r.IntN(3)))
	}
	// LeetCode's limits: 100 × 100 times 100 × 100, mostly zeros
	check(randomSparse(100, 100, 20), randomSparse(100, 100, 20))
}
