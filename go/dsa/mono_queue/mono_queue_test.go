package monoqueue

import (
	"math/rand/v2"
	"slices"
	"testing"

	"github.com/stretchr/testify/assert"
)

func Test_maxSlidingWindow(t *testing.T) {
	tests := []struct {
		name     string
		nums     []int
		k        int
		expected []int
	}{
		{"leetcode_1", []int{1, 3, -1, -3, 5, 3, 6, 7}, 3, []int{3, 3, 5, 5, 6, 7}},
		{"leetcode_2", []int{1}, 1, []int{1}},
		{"k_equals_len", []int{4, 2, 5, 1}, 4, []int{5}},
		{"k_one", []int{3, 1, 2}, 1, []int{3, 1, 2}},
		{"all_same", []int{5, 5, 5, 5}, 2, []int{5, 5, 5}},
		{"decreasing", []int{10, 9, 8, 7}, 2, []int{10, 9, 8}},
		{"increasing", []int{1, 2, 3, 4}, 2, []int{2, 3, 4}},
	}

	for _, tt := range tests {
		t.Run(tt.name, func(t *testing.T) {
			assert.Equal(t, tt.expected, maxSlidingWindow(tt.nums, tt.k))
		})
	}
}

// windowMaxes takes the max of every window of k separately.
func windowMaxes(nums []int, k int) []int {
	maxes := make([]int, 0, len(nums)-k+1)
	for i := 0; i+k <= len(nums); i++ {
		maxes = append(maxes, slices.Max(nums[i:i+k]))
	}
	return maxes
}

func Test_maxSlidingWindow_matchesBruteForce(t *testing.T) {
	r := rand.New(rand.NewPCG(239, 0))
	randomNums := func(n, lo, hi int) []int {
		nums := make([]int, n)
		for i := range nums {
			nums[i] = lo + r.IntN(hi-lo+1)
		}
		return nums
	}

	for trial := 0; trial < 500; trial++ {
		nums := randomNums(1+r.IntN(30), -5, 5) // small values, so maxes repeat
		k := 1 + r.IntN(len(nums))
		assert.Equal(t, windowMaxes(nums, k), maxSlidingWindow(nums, k), "%v, k = %d", nums, k)
	}

	// LeetCode's limits: 10⁵ values in [-10⁴, 10⁴]
	nums := randomNums(100_000, -10_000, 10_000)
	for _, k := range []int{1, 100, 100_000} {
		assert.Equal(t, windowMaxes(nums, k), maxSlidingWindow(nums, k), "k = %d", k)
	}
}

func Test_longestSubarray(t *testing.T) {
	tests := []struct {
		name     string
		nums     []int
		limit    int
		expected int
	}{
		{"leetcode_1", []int{8, 2, 4, 7}, 4, 2},
		{"leetcode_2", []int{10, 1, 2, 4, 7, 2}, 5, 4},
		{"leetcode_3", []int{4, 2, 2, 2, 4, 4, 2, 2}, 0, 3},
		{"single_element", []int{5}, 0, 1},
		{"all_same", []int{3, 3, 3, 3}, 0, 4},
		{"limit_zero_all_diff", []int{1, 2, 3}, 0, 1},
		{"entire_array_valid", []int{1, 3, 2, 4}, 10, 4},
		{"large_limit", []int{1, 100, 1, 100}, 99, 4},
	}

	for _, tt := range tests {
		t.Run(tt.name, func(t *testing.T) {
			assert.Equal(t, tt.expected, longestSubarray(tt.nums, tt.limit), "longestSubarray")
			assert.Equal(t, tt.expected, longestSubarrayNaive(tt.nums, tt.limit), "longestSubarrayNaive")
		})
	}
}

func Test_longestSubarray_matchesNaive(t *testing.T) {
	r := rand.New(rand.NewPCG(1438, 0))
	randomNums := func(n, hi int) []int {
		nums := make([]int, n)
		for i := range nums {
			nums[i] = 1 + r.IntN(hi)
		}
		return nums
	}

	// values 1..6, so most windows hold repeats of their max and min
	for trial := 0; trial < 500; trial++ {
		nums, limit := randomNums(1+r.IntN(30), 6), r.IntN(6)
		assert.Equal(t, longestSubarrayNaive(nums, limit), longestSubarray(nums, limit), "%v, limit = %d", nums, limit)
	}
	nums := randomNums(2000, 1_000_000_000) // LeetCode's value range
	assert.Equal(t, longestSubarrayNaive(nums, 300_000_000), longestSubarray(nums, 300_000_000))
}

func Test_longestSubarray_largestInputs(t *testing.T) {
	// LeetCode's 10⁵ values
	same := make([]int, 100_000)
	rising := make([]int, 100_000)
	for i := range same {
		same[i] = 1_000_000_000
		rising[i] = i + 1
	}
	assert.Equal(t, 100_000, longestSubarray(same, 0))
	assert.Equal(t, 1000, longestSubarray(rising, 999)) // any 1000 consecutive values
}
