package binarysearch

import (
	"testing"

	"github.com/stretchr/testify/assert"
)

func Test_bsearchRotatedSortedArray(t *testing.T) {
    testCases := []struct {
        name     string
        nums     []int
        target   int
        expected int
    }{
        {"target_in_right_half", []int{4, 5, 6, 7, 0, 1, 2}, 0, 4},
        {"target_not_found", []int{4, 5, 6, 7, 0, 1, 2}, 3, -1},
        {"single_element_miss", []int{1}, 0, -1},
        {"target_in_left_half", []int{4, 5, 6, 7, 0, 1, 2}, 6, 2},
        {"target_at_pivot", []int{3, 1}, 1, 1},
        {"not_rotated", []int{1, 2, 3, 4, 5}, 3, 2},
        {"single_element_hit", []int{5}, 5, 0},
        {"target_is_first", []int{4, 5, 6, 7, 0, 1, 2}, 4, 0},
        {"target_is_last", []int{4, 5, 6, 7, 0, 1, 2}, 2, 6},
        {"two_values_target_first", []int{2, 0}, 2, 0},
        {"four_values_target_first", []int{6, 0, 2, 4}, 6, 0},
    }

    for _, tc := range testCases {
        t.Run(tc.name, func(t *testing.T) {
            result := searchRotatedSortedArray(tc.nums, tc.target)
            assert.Equal(t, tc.expected, result)
        })
    }
}

func Test_searchRange(t *testing.T) {
    testCases := []struct {
        name     string
        nums     []int
        target   int
        expected []int
    }{
        {"found_range", []int{5, 7, 7, 8, 8, 10}, 8, []int{3, 4}},
        {"not_found", []int{5, 7, 7, 8, 8, 10}, 6, []int{-1, -1}},
        {"empty_array", []int{}, 8, []int{-1, -1}},
        {"single_occurrence", []int{1, 2, 3, 4, 5}, 3, []int{2, 2}},
        {"all_same", []int{2, 2, 2, 2}, 2, []int{0, 3}},
        {"target_at_start", []int{1, 1, 2, 3}, 1, []int{0, 1}},
        {"target_at_end", []int{1, 2, 3, 3}, 3, []int{2, 3}},
        {"single_element_hit", []int{5}, 5, []int{0, 0}},
        {"single_element_miss", []int{5}, 6, []int{-1, -1}},
    }

    for _, tc := range testCases {
        t.Run(tc.name, func(t *testing.T) {
            result := searchRange(tc.nums, tc.target)
            assert.Equal(t, tc.expected, result)
        })
    }
}

func Test_firstBadVersion(t *testing.T) {
    original := isBadVersion
    defer func() { isBadVersion = original }()

    testCases := []struct {
        name     string
        n        int
        firstBad int
    }{
        {"leetcode_example", 5, 4},
        {"first_bad_is_the_first_mid", 5, 3},
        {"only_version", 1, 1},
        {"first_of_two", 2, 1},
        {"second_of_two", 2, 2},
        {"first_is_bad", 100, 1},
        {"last_is_bad", 100, 100},
        {"largest_n", 1<<31 - 1, 1702766719},
    }

    for _, tc := range testCases {
        t.Run(tc.name, func(t *testing.T) {
            isBadVersion = func(version int) bool {
                assert.True(t, 1 <= version && version <= tc.n, "version %d does not exist", version)
                return version >= tc.firstBad
            }
            assert.Equal(t, tc.firstBad, firstBadVersion(tc.n))
        })
    }
}

func Test_binarySearch(t *testing.T) {
    testCases := []struct {
        name     string
        nums     []int
        target   int
        expected int
    }{
        {"found_middle", []int{-1, 0, 3, 5, 9, 12}, 9, 4},
        {"not_found", []int{-1, 0, 3, 5, 9, 12}, 2, -1},
        {"target_first", []int{1, 2, 3, 4, 5}, 1, 0},
        {"target_last", []int{1, 2, 3, 4, 5}, 5, 4},
        {"single_element_hit", []int{7}, 7, 0},
        {"single_element_miss", []int{7}, 3, -1},
        {"negative_numbers", []int{-5, -3, -1, 0, 2}, -3, 1},
    }

    for _, tc := range testCases {
        t.Run(tc.name, func(t *testing.T) {
            result := binarySearch(tc.nums, tc.target)
            assert.Equal(t, tc.expected, result)
        })
    }
}

func Test_searchRangeSearch(t *testing.T) {
	testCases := []struct {
		name     string
		nums     []int
		target   int
		expected []int
	}{
		{"found_range", []int{5, 7, 7, 8, 8, 10}, 8, []int{3, 4}},
		{"not_found", []int{5, 7, 7, 8, 8, 10}, 6, []int{-1, -1}},
		{"empty_array", []int{}, 8, []int{-1, -1}},
		{"single_occurrence", []int{1, 2, 3, 4, 5}, 3, []int{2, 2}},
		{"all_same", []int{2, 2, 2, 2}, 2, []int{0, 3}},
		{"target_at_start", []int{1, 1, 2, 3}, 1, []int{0, 1}},
		{"target_at_end", []int{1, 2, 3, 3}, 3, []int{2, 3}},
		{"single_element_hit", []int{5}, 5, []int{0, 0}},
		{"single_element_miss", []int{5}, 6, []int{-1, -1}},
	}

	for _, tc := range testCases {
		t.Run(tc.name, func(t *testing.T) {
			result := searchRangeSearch(tc.nums, tc.target)
			assert.Equal(t, tc.expected, result)
		})
	}
}
