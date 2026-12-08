package math

import (
	"math/rand/v2"
	"testing"

	"github.com/stretchr/testify/assert"
)

func Test_twoEggDrop(t *testing.T) {
	tests := []struct {
		name     string
		n        int
		expected int
	}{
		{"n_1", 1, 1},
		{"n_2", 2, 2},
		{"n_3", 3, 2},
		{"n_4", 4, 3},
		{"n_6", 6, 3},
		{"n_7", 7, 4},
		{"n_10", 10, 4},
		{"n_14", 14, 5},
		{"n_100", 100, 14},
		{"n_1000", 1000, 45}, // 44·45/2 = 990 < 1000 <= 45·46/2 = 1035
	}

	for _, tt := range tests {
		t.Run(tt.name, func(t *testing.T) {
			assert.Equal(t, tt.expected, twoEggDrop(tt.n))
		})
	}
}

func Test_twoEggDrop_matchesMinimax(t *testing.T) {
	// drops[k] is the fewest drops that always find the critical floor among k
	// floors: try every first floor f; a break leaves f-1 floors for egg 2
	// alone, one drop each, and no break leaves k-f floors and both eggs
	const maxN = 1000 // LeetCode's limit
	drops := make([]int, maxN+1)
	for k := 1; k <= maxN; k++ {
		drops[k] = k
		for f := 1; f <= k; f++ {
			drops[k] = min(drops[k], 1+max(f-1, drops[k-f]))
		}
	}
	for n := 1; n <= maxN; n++ {
		assert.Equal(t, drops[n], twoEggDrop(n), "n = %d", n)
	}
}

func Test_countPoints(t *testing.T) {
	tests := []struct {
		name     string
		points   [][]int
		queries  [][]int
		expected []int
	}{
		{
			name:     "leetcode_example1",
			points:   [][]int{{1, 3}, {3, 3}, {5, 3}, {2, 2}},
			queries:  [][]int{{2, 3, 1}, {4, 3, 1}, {1, 1, 2}},
			expected: []int{3, 2, 2},
		},
		{
			name:     "leetcode_example2",
			points:   [][]int{{1, 1}, {2, 2}, {3, 3}, {4, 4}, {5, 5}},
			queries:  [][]int{{1, 2, 2}, {2, 2, 2}, {4, 3, 2}, {4, 3, 3}},
			expected: []int{2, 3, 2, 4},
		},
		{
			name:     "point_on_boundary",
			points:   [][]int{{1, 0}},
			queries:  [][]int{{0, 0, 1}},
			expected: []int{1},
		},
		{
			name:     "point_outside_circle",
			points:   [][]int{{5, 5}},
			queries:  [][]int{{0, 0, 3}},
			expected: []int{0},
		},
		{
			name:     "single_point_single_query",
			points:   [][]int{{0, 0}},
			queries:  [][]int{{0, 0, 0}},
			expected: []int{1},
		},
		{
			name:     "no_points_in_any_circle",
			points:   [][]int{{10, 10}, {20, 20}},
			queries:  [][]int{{0, 0, 5}},
			expected: []int{0},
		},
		{
			name:     "strip_edges_and_duplicates",
			points:   [][]int{{2, 5}, {8, 5}, {5, 5}, {5, 5}, {1, 5}, {9, 5}},
			queries:  [][]int{{5, 5, 3}},
			expected: []int{4},
		},
	}

	for _, tt := range tests {
		t.Run(tt.name, func(t *testing.T) {
			assert.Equal(t, tt.expected, countPoints(tt.points, tt.queries))
			assert.Equal(t, tt.expected, countPointsSorted(tt.points, tt.queries))
		})
	}
}

func Test_countPointsSorted_matchesBruteForce(t *testing.T) {
	r := rand.New(rand.NewPCG(1828, 0))
	randomInput := func(numPoints, numQueries, maxCoord, maxRadius int) ([][]int, [][]int) {
		points := make([][]int, numPoints)
		for i := range points {
			points[i] = []int{r.IntN(maxCoord + 1), r.IntN(maxCoord + 1)}
		}
		queries := make([][]int, numQueries)
		for i := range queries {
			queries[i] = []int{r.IntN(maxCoord + 1), r.IntN(maxCoord + 1), 1 + r.IntN(maxRadius)}
		}
		return points, queries
	}

	// small coordinates, so points repeat and land on circles and strip edges
	for trial := 0; trial < 300; trial++ {
		points, queries := randomInput(1+r.IntN(20), 1+r.IntN(20), 10, 5)
		before := clonePoints(points)
		assert.Equal(t, countPoints(points, queries), countPointsSorted(points, queries))
		assert.Equal(t, before, points, "countPointsSorted reordered its input")
	}

	// LeetCode's limits: 500 points, 500 circles, coordinates and radii up to 500
	points, queries := randomInput(500, 500, 500, 500)
	assert.Equal(t, countPoints(points, queries), countPointsSorted(points, queries))
}

func clonePoints(points [][]int) [][]int {
	clone := make([][]int, len(points))
	for i, point := range points {
		clone[i] = []int{point[0], point[1]}
	}
	return clone
}
