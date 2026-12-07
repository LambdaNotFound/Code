package dp

import (
	"math/rand/v2"
	"testing"

	"github.com/stretchr/testify/assert"
)

func Test_canCross(t *testing.T) {
	tests := []struct {
		name     string
		stones   []int
		expected bool
	}{
		{
			// jumps 1,2,2,3,4,5 land on the last stone
			name:     "leetcode_example1",
			stones:   []int{0, 1, 3, 5, 6, 8, 12, 17},
			expected: true,
		},
		{
			// the gap from 4 to 8 needs a jump of 4, but the frog arrives at 4 with a jump of 1
			name:     "leetcode_example2",
			stones:   []int{0, 1, 2, 3, 4, 8, 9, 11},
			expected: false,
		},
		{
			name:     "two_stones_reachable",
			stones:   []int{0, 1},
			expected: true,
		},
		{
			// the first jump must be exactly 1
			name:     "two_stones_first_jump_too_long",
			stones:   []int{0, 2},
			expected: false,
		},
		{
			// same rule with a stone past the gap
			name:     "no_stone_at_1",
			stones:   []int{0, 2, 3},
			expected: false,
		},
		{
			// speeds up by one every jump: 1,2,3,4,5
			name:     "accelerate_every_jump",
			stones:   []int{0, 1, 3, 6, 10, 15},
			expected: true,
		},
		{
			// speeds up to 4, then slows down: 1,2,3,4,3,2
			name:     "accelerate_then_decelerate",
			stones:   []int{0, 1, 3, 6, 10, 13, 15},
			expected: true,
		},
		{
			// reaching 16 needs a jump of 1 from 15 (arrived with 5) or 6 from 10 (arrived with 4)
			name:     "cannot_slow_down_enough",
			stones:   []int{0, 1, 3, 6, 10, 15, 16},
			expected: false,
		},
		{
			name:     "last_stone_too_far",
			stones:   []int{0, 1, 1000},
			expected: false,
		},
		{
			// only by slowing down: 1, 2, then 1. Above, 15 can also be reached
			// from 10 with a jump of 5, so that case never has to slow down.
			name:     "must_slow_down_once",
			stones:   []int{0, 1, 3, 4},
			expected: true,
		},
		{
			// 1, 2, 3, then 2
			name:     "must_slow_down_late",
			stones:   []int{0, 1, 3, 6, 8},
			expected: true,
		},
	}

	solutions := map[string]func([]int) bool{
		"dp":       canCross,
		"bfs":      canCrossBFS,
		"dfs_memo": canCrossDFS,
	}

	for _, tt := range tests {
		t.Run(tt.name, func(t *testing.T) {
			for name, solve := range solutions {
				assert.Equal(t, tt.expected, solve(tt.stones), name)
			}
		})
	}
}

var canCrossFuncs = map[string]func([]int) bool{
	"dp":       canCross,
	"bfs":      canCrossBFS,
	"dfs_memo": canCrossDFS,
}

func Test_canCross_versionsAgree(t *testing.T) {
	r := rand.New(rand.NewPCG(403, 0))
	for trial := 0; trial < 300; trial++ {
		stones := []int{0}
		for len(stones) < 2+r.IntN(12) {
			stones = append(stones, stones[len(stones)-1]+1+r.IntN(4)) // gaps of 1 to 4
		}
		want := canCross(stones)
		for name, cross := range canCrossFuncs {
			assert.Equal(t, want, cross(stones), "%s: %v", name, stones)
		}
	}
}

func Test_canCross_largestInputs(t *testing.T) {
	// LeetCode's most stones, 2000. Consecutive stones admit the most jump
	// sizes per stone; triangular gaps need the frog to speed up every time.
	consecutive := make([]int, 2000)
	triangular := make([]int, 2000)
	for i := range consecutive {
		consecutive[i] = i
		triangular[i] = i * (i + 1) / 2
	}
	for name, cross := range canCrossFuncs {
		assert.True(t, cross(consecutive), name)
		assert.True(t, cross(triangular), name)
	}
}
