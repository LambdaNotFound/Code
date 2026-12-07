package dp

import (
	"math/rand/v2"
	"testing"

	"github.com/stretchr/testify/assert"
)

func Test_maxSubArray(t *testing.T) {
	testCases := []struct {
		name     string
		nums     []int
		expected int
	}{
		{"case 1", []int{-2, 1, -3, 4, -1, 2, 1, -5, 4}, 6},
		{"case 2", []int{1}, 1},
		{"case 3", []int{5, 4, -1, 7, 8}, 23},
		{name: "all_negative", nums: []int{-3, -1, -2}, expected: -1},
		{name: "single_negative", nums: []int{-5}, expected: -5},
		{name: "two_elements", nums: []int{-1, 2}, expected: 2},
		{name: "all_same_positive", nums: []int{3, 3, 3}, expected: 9},
		{name: "alternating_signs", nums: []int{2, -1, 2, -1, 3}, expected: 5},
	}

	for _, tc := range testCases {
		t.Run(tc.name, func(t *testing.T) {
			assert.Equal(t, tc.expected, maxSubArray(tc.nums))
			assert.Equal(t, tc.expected, maxSubArrayAlt(tc.nums))
		})
	}
}

func Test_maxProduct(t *testing.T) {
	tests := []struct {
		name     string
		nums     []int
		expected int
	}{
		{name: "example1", nums: []int{2, 3, -2, 4}, expected: 6},
		{name: "example2", nums: []int{-2, 0, -1}, expected: 0},
		{name: "single", nums: []int{5}, expected: 5},
		{name: "single_negative", nums: []int{-3}, expected: -3},
		{name: "all_positive", nums: []int{1, 2, 3, 4}, expected: 24},
		{name: "two_negatives", nums: []int{-2, -3}, expected: 6},
		{name: "zero_in_middle", nums: []int{3, -1, 4, 0, 2}, expected: 4},
		{name: "all_negative_even", nums: []int{-1, -2, -3, -4}, expected: 24},
		{name: "all_negative_odd", nums: []int{-1, -2, -3}, expected: 6},
	}

	for _, tt := range tests {
		t.Run(tt.name, func(t *testing.T) {
			assert.Equal(t, tt.expected, maxProduct(tt.nums))
		})
	}
}

func Test_canPartition(t *testing.T) {
	testCases := []struct {
		name     string
		nums     []int
		expected bool
	}{
		{"case 1", []int{1, 5, 11, 5}, true},
		{"case 2", []int{1, 2, 3, 5}, false},
		{"case 3", []int{1, 2, 5}, false},
		{name: "two_equal", nums: []int{4, 4}, expected: true},
		{name: "two_unequal", nums: []int{1, 3}, expected: false},
		{name: "odd_sum", nums: []int{1, 2, 3, 4, 5}, expected: false},
		{name: "all_same_even_count", nums: []int{2, 2, 2, 2}, expected: true},
		{name: "large_partition", nums: []int{3, 3, 3, 4, 5}, expected: true},
		{name: "single_large_num_exceeds_target", nums: []int{1, 10}, expected: false},
	}

	for _, tc := range testCases {
		t.Run(tc.name, func(t *testing.T) {
			assert.Equal(t, tc.expected, canPartition(tc.nums))
			assert.Equal(t, tc.expected, canPartitionMemoization(tc.nums))
		})
	}
}

// canPartitionMemoization_cacheHit verifies the memoization cache-hit path.
// To trigger it we need overlapping subproblems: two distinct recursion paths
// must reach the same (target, idx) pair.  With nums=[3,3,3,3,4]:
//
//	VP(8,3) evaluates VP(5,4) and caches it as false.
//	VP(5,3), called when VP(8,3) returns false, immediately hits VP(5,4) in cache.
//
// The overall answer is false (no subset of [3,3,3,3,4] sums to 8).
func Test_canPartitionMemoization_cacheHit(t *testing.T) {
	assert.False(t, canPartitionMemoization([]int{3, 3, 3, 3, 4}))
}

func Test_findTargetSumWays(t *testing.T) {
	testCases := []struct {
		name     string
		nums     []int
		target   int
		expected int
	}{
		{"case 1", []int{1, 1, 1, 1, 1}, 3, 5},
		{"case 2", []int{1}, 1, 1},
		{name: "single_negative_target", nums: []int{1}, target: -1, expected: 1},
		{name: "no_way", nums: []int{1}, target: 2, expected: 0},
		{name: "target_zero", nums: []int{1, 1}, target: 0, expected: 2},
		{name: "all_plus", nums: []int{2, 3}, target: 5, expected: 1},
		{name: "all_minus", nums: []int{2, 3}, target: -5, expected: 1},
		{name: "multiple_ways", nums: []int{1, 2, 1}, target: 2, expected: 2},
	}

	for _, tc := range testCases {
		t.Run(tc.name, func(t *testing.T) {
			assert.Equal(t, tc.expected, findTargetSumWays(tc.nums, tc.target))
			assert.Equal(t, tc.expected, findTargetSumWaysMemoization(tc.nums, tc.target))
		})
	}
}

func Test_knapsack_versionsAgree(t *testing.T) {
	r := rand.New(rand.NewPCG(416, 0))
	for trial := 0; trial < 300; trial++ {
		nums := make([]int, 1+r.IntN(12))
		for i := range nums {
			nums[i] = 1 + r.IntN(10)
		}
		assert.Equal(t, canPartition(nums), canPartitionMemoization(nums), "416: %v", nums)

		target := r.IntN(21) - 10
		assert.Equal(t, findTargetSumWays(nums, target), findTargetSumWaysMemoization(nums, target),
			"494: %v target=%d", nums, target)

		signed := make([]int, len(nums))
		for i := range nums {
			signed[i] = nums[i] - 5 // -4..5
		}
		assert.Equal(t, maxSubArray(signed), maxSubArrayAlt(signed), "53: %v", signed)
	}
}

func Test_knapsack_largestInputs(t *testing.T) {
	// 416 at LeetCode's limits: 200 numbers up to 100. Both versions agree on
	// a partitionable set and on one whose sum is even but can't be split.
	pairs := make([]int, 200)
	for i := range pairs {
		pairs[i] = 2 * (1 + i%50) // four copies of 2..100: two copies of each per side
	}
	assert.True(t, canPartition(pairs))
	assert.True(t, canPartitionMemoization(pairs))
	// 199 × 98 + 100 = 19,602, half 9,801: odd, and every number is even, so
	// no subset reaches it, after the memoized version tries ~2 × 10⁶ states
	unsplittable := []int{100}
	for len(unsplittable) < 200 {
		unsplittable = append(unsplittable, 98)
	}
	assert.False(t, canPartition(unsplittable))
	assert.False(t, canPartitionMemoization(unsplittable))

	// 494 at LeetCode's limits: 20 numbers summing to at most 1000; zeros
	// double the count, since +0 and -0 are different assignments
	nums := []int{0, 0, 1, 2, 3, 5, 8, 13, 21, 34, 55, 89, 144, 233, 0, 1, 1, 2, 3, 5}
	want := findTargetSumWays(nums, 0)
	assert.Positive(t, want)
	assert.Equal(t, want, findTargetSumWaysMemoization(nums, 0))
	assert.Equal(t, 4, findTargetSumWays([]int{0, 0, 1}, 1)) // 2 × 2 signs for the zeros × one for the 1
}
