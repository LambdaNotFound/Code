package dp

import (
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
			// same rule through the general path, past the two-stone shortcut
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
