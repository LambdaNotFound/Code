package twopointers

import (
	"slices"
	"testing"

	"github.com/stretchr/testify/assert"
)

func Test_nextPermutation(t *testing.T) {
	testCases := []struct {
		name     string
		nums     []int
		expected []int
	}{
		{"leetcode_example_1", []int{1, 2, 3}, []int{1, 3, 2}},
		{"leetcode_example_2", []int{3, 2, 1}, []int{1, 2, 3}}, // last permutation wraps to first
		{"leetcode_example_3", []int{1, 1, 5}, []int{1, 5, 1}},
		{"single_element", []int{1}, []int{1}},
		{"two_elements_ascending", []int{1, 2}, []int{2, 1}},
		{"two_elements_descending", []int{2, 1}, []int{1, 2}},
		{"mid_sequence", []int{1, 3, 2}, []int{2, 1, 3}},
		{"larger_example", []int{1, 2, 3, 6, 5, 4}, []int{1, 2, 4, 3, 5, 6}},
		{"all_equal", []int{2, 2, 2}, []int{2, 2, 2}},
		{"swap_with_rightmost_larger", []int{1, 5, 1}, []int{5, 1, 1}},
	}

	for _, tc := range testCases {
		t.Run(tc.name, func(t *testing.T) {
			nextPermutation(tc.nums)
			assert.Equal(t, tc.expected, tc.nums)
		})
	}
}

// Stepping from the sorted order must visit every distinct permutation in
// increasing order and come back to the start after exactly that many
// steps: 5!/(2!·2!) = 30 for [1,1,2,2,3], and 8! = 40,320 for 1..8.
func Test_nextPermutation_cycle(t *testing.T) {
	for _, tc := range []struct {
		start []int
		count int
	}{
		{[]int{1, 1, 2, 2, 3}, 30},
		{[]int{1, 2, 3, 4, 5, 6, 7, 8}, 40320},
		{[]int{0, 0, 0, 1}, 4},
	} {
		nums := slices.Clone(tc.start)
		prev := slices.Clone(nums)
		steps := 0
		for {
			nextPermutation(nums)
			steps++
			if slices.Equal(nums, tc.start) {
				break
			}
			if !assert.Equal(t, 1, slices.Compare(nums, prev), "%v after %v", nums, prev) ||
				!assert.Less(t, steps, tc.count) {
				return
			}
			prev = slices.Clone(nums)
		}
		assert.Equal(t, tc.count, steps, "%v", tc.start)
	}
}

func Test_nextPermutation_largeInputs(t *testing.T) {
	// LeetCode's limit: 100 numbers
	ascending, descending := make([]int, 100), make([]int, 100)
	for i := range ascending {
		ascending[i], descending[i] = i, 99-i
	}
	nums := slices.Clone(descending)
	nextPermutation(nums)
	assert.Equal(t, ascending, nums) // the last permutation wraps to the first

	nums = slices.Clone(ascending)
	nextPermutation(nums)
	want := slices.Clone(ascending)
	want[98], want[99] = 99, 98
	assert.Equal(t, want, nums)
}
