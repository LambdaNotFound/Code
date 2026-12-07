package dp

import (
	"math/rand/v2"
	"testing"

	"github.com/stretchr/testify/assert"
)

func Test_canJump(t *testing.T) {
	tests := []struct {
		name     string
		nums     []int
		expected bool
	}{
		{name: "example1", nums: []int{2, 3, 1, 1, 4}, expected: true},
		{name: "example2", nums: []int{3, 2, 1, 0, 4}, expected: false},
		{name: "single_element", nums: []int{0}, expected: true},
		{name: "two_reachable", nums: []int{1, 0}, expected: true},
		{name: "two_unreachable", nums: []int{0, 1}, expected: false},
		{name: "large_first_jump", nums: []int{5, 0, 0, 0, 0}, expected: true},
		{name: "all_ones", nums: []int{1, 1, 1, 1, 1}, expected: true},
		{name: "zero_stuck_in_middle", nums: []int{1, 0, 1, 0}, expected: false},
		{name: "just_barely_reachable", nums: []int{2, 0, 0}, expected: true},
		{name: "all_zeros_single", nums: []int{0}, expected: true},
	}

	for _, tt := range tests {
		t.Run(tt.name, func(t *testing.T) {
			assert.Equal(t, tt.expected, canJump(tt.nums), "table")
			assert.Equal(t, tt.expected, canJumpGreedy(tt.nums), "greedy")
		})
	}
}

func Test_jump(t *testing.T) {
	tests := []struct {
		name     string
		nums     []int
		expected int
	}{
		{name: "leetcode_example1", nums: []int{2, 3, 1, 1, 4}, expected: 2},
		{name: "leetcode_example2", nums: []int{2, 3, 0, 1, 4}, expected: 2},
		{name: "single_element", nums: []int{0}, expected: 0},
		{name: "two_elements", nums: []int{1, 0}, expected: 1},
		{name: "large_jump", nums: []int{5, 0, 0, 0, 0}, expected: 1},
		{name: "all_ones", nums: []int{1, 1, 1, 1, 1}, expected: 4},
	}

	for _, tt := range tests {
		t.Run(tt.name, func(t *testing.T) {
			assert.Equal(t, tt.expected, jump(tt.nums))
		})
	}
}

func Test_canJump_versionsAgree(t *testing.T) {
	r := rand.New(rand.NewPCG(55, 0))
	for trial := 0; trial < 300; trial++ {
		nums := make([]int, 1+r.IntN(15))
		for i := range nums {
			nums[i] = r.IntN(4) // zeros are common, so some arrays get stuck
		}
		assert.Equal(t, canJump(nums), canJumpGreedy(nums), "%v", nums)
	}
}

func Test_jumpGame_largestInputs(t *testing.T) {
	// LeetCode's largest arrays, 10⁴ elements; with jumps of 1000, 45's table
	// does about 10⁷ relaxations
	ones := make([]int, 10_000)
	for i := range ones {
		ones[i] = 1
	}
	assert.True(t, canJump(ones))
	assert.True(t, canJumpGreedy(ones))
	assert.Equal(t, 9_999, jump(ones))

	far := make([]int, 10_000)
	for i := range far {
		far[i] = 1000
	}
	assert.Equal(t, 10, jump(far)) // ceil(9999 / 1000)

	stuck := make([]int, 10_000) // all zeros: stuck at index 0
	assert.False(t, canJump(stuck))
	assert.False(t, canJumpGreedy(stuck))
}
