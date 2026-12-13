package shortestpath

import (
	"math/rand"
	"testing"

	"gocode/dsa/utils"

	"github.com/stretchr/testify/assert"
)

func Test_swimInWater(t *testing.T) {
	testCases := []struct {
		name     string
		grid     [][]int
		expected int
	}{
		{
			name:     "leetcode example 1 — 2x2",
			grid:     [][]int{{0, 2}, {1, 3}},
			expected: 3,
		},
		{
			name: "leetcode example 2 — 5x5",
			grid: [][]int{
				{0, 1, 2, 3, 4},
				{24, 23, 22, 21, 5},
				{12, 13, 14, 15, 16},
				{11, 17, 18, 19, 20},
				{10, 9, 8, 7, 6},
			},
			expected: 16,
		},
		{
			name:     "1x1 grid — already at destination",
			grid:     [][]int{{0}},
			expected: 0,
		},
		{
			name:     "straight path — bottleneck is max along path",
			grid:     [][]int{{0, 3}, {1, 2}},
			expected: 2, // path (0,0)→(1,0)→(1,1): max(0,1,2)=2
		},
		{
			name: "must go around high peak",
			grid: [][]int{
				{0, 7, 1},
				{6, 8, 2},
				{5, 4, 3},
			},
			expected: 6, // path (0,0)→(1,0)→(2,0)→(2,1)→(2,2): max(0,6,5,4,3)=6
		},
		{
			name: "diagonal obstacle forces high t",
			grid: [][]int{
				{0, 1, 2},
				{3, 8, 4},
				{7, 6, 5},
			},
			expected: 5, // path (0,0)→(0,1)→(0,2)→(1,2)→(2,2): max(0,1,2,4,5)=5
		},
		{
			name: "already sorted — answer equals bottom-right",
			grid: [][]int{
				{0, 1, 2},
				{3, 4, 5},
				{6, 7, 8},
			},
			expected: 8,
		},
		{
			name: "reverse sorted — greedy picks lowest elevation path",
			grid: [][]int{
				{8, 7, 6},
				{5, 4, 3},
				{2, 1, 0},
			},
			expected: 8, // must start at 8; no way to avoid it
		},
	}

	for _, tc := range testCases {
		t.Run(tc.name, func(t *testing.T) {
			assert.Equal(t, tc.expected, swimInWater(utils.DeepCopyMatrix(tc.grid)))
			assert.Equal(t, tc.expected, swimInWaterDFS(utils.DeepCopyMatrix(tc.grid)))
			assert.Equal(t, tc.expected, swimInWaterDijkstra(utils.DeepCopyMatrix(tc.grid)))
		})
	}
}

// swimInWaterBrute floods from (0, 0) at t = 0, 1, 2, ... until the flood
// reaches (n-1, n-1).
func swimInWaterBrute(grid [][]int) int {
	n := len(grid)
	for t := 0; ; t++ {
		if grid[0][0] > t {
			continue
		}
		seen := make([]bool, n*n)
		seen[0] = true
		stack := []int{0}
		for len(stack) > 0 {
			r, c := stack[len(stack)-1]/n, stack[len(stack)-1]%n
			stack = stack[:len(stack)-1]
			for _, d := range dirs4 {
				nr, nc := r+d[0], c+d[1]
				if nr >= 0 && nr < n && nc >= 0 && nc < n && !seen[nr*n+nc] && grid[nr][nc] <= t {
					seen[nr*n+nc] = true
					stack = append(stack, nr*n+nc)
				}
			}
		}
		if seen[n*n-1] {
			return t
		}
	}
}

// randomSwimGrid shuffles 0..n²-1 into an n x n grid, as LeetCode promises.
func randomSwimGrid(rng *rand.Rand, n int) [][]int {
	perm := rng.Perm(n * n)
	grid := make([][]int, n)
	for r := range grid {
		grid[r] = perm[r*n : (r+1)*n]
	}
	return grid
}

func Test_swimInWater_matchesBrute(t *testing.T) {
	rng := rand.New(rand.NewSource(778))
	for range 300 {
		grid := randomSwimGrid(rng, 1+rng.Intn(6))
		want := swimInWaterBrute(grid)
		assert.Equal(t, want, swimInWater(grid), "%v", grid)
		assert.Equal(t, want, swimInWaterDFS(grid), "%v", grid)
		assert.Equal(t, want, swimInWaterDijkstra(grid), "%v", grid)
	}
}

func Test_swimInWater_largeInputs(t *testing.T) {
	// LeetCode's limit is n = 50.
	rng := rand.New(rand.NewSource(50))
	for range 3 {
		grid := randomSwimGrid(rng, 50)
		want := swimInWaterBrute(grid)
		assert.Equal(t, want, swimInWater(grid))
		assert.Equal(t, want, swimInWaterDFS(grid))
		assert.Equal(t, want, swimInWaterDijkstra(grid))
	}
}
