package binarysearch

import (
	"testing"

	"github.com/stretchr/testify/assert"
)

func Test_majorityElements(t *testing.T) {
	testCases := []struct {
		name     string
		arr      []int // sorted
		expected []int
	}{
		{"single_element", []int{5}, []int{5}},
		{"two_different_elements", []int{1, 2}, []int{1, 2}},
		{"all_same_reported_once", []int{2, 2, 2, 2}, []int{2}},
		{"exactly_a_third_is_not_enough", []int{1, 2, 3}, nil},
		{"exactly_a_third_next_to_a_majority", []int{1, 1, 2, 2, 2, 3}, []int{2}},
		{"two_majorities", []int{1, 1, 1, 2, 3, 3, 3}, []int{1, 3}},
		{"found_only_at_index_n/3", []int{1, 2, 2, 3, 4}, []int{2}},
		{"found_only_at_index_2n/3", []int{1, 2, 3, 3, 4}, []int{3}},
		{"majority_at_the_end", []int{1, 2, 3, 4, 4, 4}, []int{4}},
		{"no_majority", []int{1, 2, 3, 4, 5, 6}, nil},
		{"negative_numbers", []int{-3, -3, -1, 0}, []int{-3}},
	}

	for _, tc := range testCases {
		t.Run(tc.name, func(t *testing.T) {
			assert.Equal(t, tc.expected, majorityElements(tc.arr))
		})
	}
}
