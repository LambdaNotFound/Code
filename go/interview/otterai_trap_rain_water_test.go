package interview

import (
	"math"
	"math/rand"
	"testing"

	"github.com/stretchr/testify/assert"
)

func Test_trapRainWater(t *testing.T) {
	tests := []struct {
		name      string
		heightMap [][]int
		want      int
	}{
		{
			name: "leetcode_example_1",
			heightMap: [][]int{
				{1, 4, 3, 1, 3, 2},
				{3, 2, 1, 3, 2, 4},
				{2, 3, 3, 2, 3, 1},
			},
			want: 4,
		},
		{
			name: "leetcode_example_2",
			heightMap: [][]int{
				{3, 3, 3, 3, 3},
				{3, 2, 2, 2, 3},
				{3, 2, 1, 2, 3},
				{3, 2, 2, 2, 3},
				{3, 3, 3, 3, 3},
			},
			want: 10,
		},
		{
			name: "flat_surface_no_water",
			heightMap: [][]int{
				{1, 1, 1},
				{1, 1, 1},
				{1, 1, 1},
			},
			want: 0,
		},
		{
			name: "single_row_no_water",
			heightMap: [][]int{
				{1, 2, 3, 4, 5},
			},
			want: 0,
		},
		{
			name: "single_column_no_water",
			heightMap: [][]int{
				{1}, {2}, {3}, {4}, {5},
			},
			want: 0,
		},
		{
			name: "too_small_no_interior",
			heightMap: [][]int{
				{5, 5},
				{5, 5},
			},
			want: 0,
		},
		{
			name: "single_cell",
			heightMap: [][]int{
				{7},
			},
			want: 0,
		},
	}
	for _, tt := range tests {
		t.Run(tt.name, func(t *testing.T) {
			assert.Equal(t, tt.want, trapRainWater(tt.heightMap))
		})
	}
}

// trapRainWaterNaive relaxes each cell's water level to a fixpoint: a border
// cell holds nothing above its height, and an inner cell's level is the
// higher of its own height and its lowest neighbour's level. O((mn)^2).
func trapRainWaterNaive(heightMap [][]int) int {
	m, n := len(heightMap), len(heightMap[0])
	level := make([][]int, m)
	for i := range level {
		level[i] = make([]int, n)
		for j := range level[i] {
			if i == 0 || i == m-1 || j == 0 || j == n-1 {
				level[i][j] = heightMap[i][j]
			} else {
				level[i][j] = math.MaxInt
			}
		}
	}
	for changed := true; changed; {
		changed = false
		for i := 1; i < m-1; i++ {
			for j := 1; j < n-1; j++ {
				low := min(level[i-1][j], level[i+1][j], level[i][j-1], level[i][j+1])
				if next := max(heightMap[i][j], low); next < level[i][j] {
					level[i][j], changed = next, true
				}
			}
		}
	}
	water := 0
	for i := range level {
		for j := range level[i] {
			water += level[i][j] - heightMap[i][j]
		}
	}
	return water
}

func randomHeightMap(rng *rand.Rand, m, n, maxHeight int) [][]int {
	heightMap := make([][]int, m)
	for i := range heightMap {
		heightMap[i] = make([]int, n)
		for j := range heightMap[i] {
			heightMap[i][j] = rng.Intn(maxHeight + 1)
		}
	}
	return heightMap
}

func Test_trapRainWater_matchesNaive(t *testing.T) {
	rng := rand.New(rand.NewSource(407))
	for trial := 0; trial < 500; trial++ {
		heightMap := randomHeightMap(rng, 1+rng.Intn(8), 1+rng.Intn(8), rng.Intn(10))
		assert.Equal(t, trapRainWaterNaive(heightMap), trapRainWater(heightMap), "%v", heightMap)
	}
}

func Test_trapRainWater_largeInputs(t *testing.T) {
	// LeetCode's limits: m, n <= 200, heights <= 2*10^4.
	t.Run("bowl_200x200", func(t *testing.T) {
		const size, wall = 200, 20000
		heightMap := make([][]int, size)
		for i := range heightMap {
			heightMap[i] = make([]int, size)
			for j := range heightMap[i] {
				if i == 0 || i == size-1 || j == 0 || j == size-1 {
					heightMap[i][j] = wall
				}
			}
		}
		assert.Equal(t, (size-2)*(size-2)*wall, trapRainWater(heightMap))
	})
	t.Run("random_60x60_matches_naive", func(t *testing.T) {
		heightMap := randomHeightMap(rand.New(rand.NewSource(1)), 60, 60, 20000)
		assert.Equal(t, trapRainWaterNaive(heightMap), trapRainWater(heightMap))
	})
	t.Run("random_200x200_runs", func(t *testing.T) {
		heightMap := randomHeightMap(rand.New(rand.NewSource(2)), 200, 200, 20000)
		assert.GreaterOrEqual(t, trapRainWater(heightMap), 0)
	})
}
