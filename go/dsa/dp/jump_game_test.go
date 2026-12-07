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
			assert.Equal(t, tt.expected, canJump(tt.nums))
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

// jumpsBFS is the fewest jumps from index 0 to each index, by BFS over
// indices, or -1 where none reaches; it checks 55 and 45.
func jumpsBFS(nums []int) []int {
	dist := make([]int, len(nums))
	for i := range dist {
		dist[i] = -1
	}
	dist[0] = 0
	queue := []int{0}
	for len(queue) > 0 {
		i := queue[0]
		queue = queue[1:]
		for j := i + 1; j <= i+nums[i] && j < len(nums); j++ {
			if dist[j] == -1 {
				dist[j] = dist[i] + 1
				queue = append(queue, j)
			}
		}
	}
	return dist
}

func Test_jumpGame_matchesBFS(t *testing.T) {
	r := rand.New(rand.NewPCG(55, 0))
	for trial := 0; trial < 300; trial++ {
		nums := make([]int, 1+r.IntN(15))
		for i := range nums {
			nums[i] = r.IntN(4) // zeros are common, so some arrays get stuck
		}
		last := jumpsBFS(nums)[len(nums)-1]
		assert.Equal(t, last != -1, canJump(nums), "55: %v", nums)
		if last != -1 {
			assert.Equal(t, last, jump(nums), "45: %v", nums)
		}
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
	assert.Equal(t, 9_999, jump(ones))

	far := make([]int, 10_000)
	for i := range far {
		far[i] = 1000
	}
	assert.Equal(t, 10, jump(far)) // ceil(9999 / 1000)

	stuck := make([]int, 10_000) // all zeros: stuck at index 0
	assert.False(t, canJump(stuck))
}
