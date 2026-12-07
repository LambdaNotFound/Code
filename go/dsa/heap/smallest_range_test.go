package heap

import (
	"math/rand/v2"
	"slices"
	"testing"

	"github.com/stretchr/testify/assert"
)

func Test_smallestRange(t *testing.T) {
	tests := []struct {
		name     string
		nums     [][]int
		expected []int
	}{
		{
			name:     "leetcode_example",
			nums:     [][]int{{4, 10, 15, 24, 26}, {0, 9, 12, 20}, {5, 18, 22, 30}},
			expected: []int{20, 24},
		},
		{
			name:     "single_list",
			nums:     [][]int{{1, 2, 3}},
			expected: []int{1, 1},
		},
		{
			name:     "two_lists_one_element_each",
			nums:     [][]int{{2}, {4}},
			expected: []int{2, 4},
		},
		{
			name:     "two_lists_same_values",
			nums:     [][]int{{1}, {1}},
			expected: []int{1, 1},
		},
		{
			name:     "two_lists_overlapping",
			nums:     [][]int{{1, 5}, {3, 7}},
			expected: []int{1, 3},
		},
		{
			name:     "three_lists_all_same_start",
			nums:     [][]int{{1, 2, 3}, {1, 4, 5}, {1, 6, 7}},
			expected: []int{1, 1},
		},
	}

	for _, tt := range tests {
		t.Run(tt.name, func(t *testing.T) {
			result := smallestRange(tt.nums)
			assert.Equal(t, tt.expected, result)
		})
	}
}

// smallestRangeBruteForce tries every [a, b] with a and b taken from the
// lists and keeps the narrowest that touches every list, the smallest a on a tie.
func smallestRangeBruteForce(nums [][]int) []int {
	var values []int
	for _, list := range nums {
		values = append(values, list...)
	}
	best := []int{0, -1}
	for _, a := range values {
		for _, b := range values {
			if b < a {
				continue
			}
			covers := true
			for _, list := range nums {
				i, _ := slices.BinarySearch(list, a)
				if i == len(list) || list[i] > b {
					covers = false
					break
				}
			}
			if covers && (best[1] < best[0] || b-a < best[1]-best[0] || (b-a == best[1]-best[0] && a < best[0])) {
				best = []int{a, b}
			}
		}
	}
	return best
}

func Test_smallestRange_matchesBruteForce(t *testing.T) {
	r := rand.New(rand.NewPCG(632, 0))
	for trial := 0; trial < 300; trial++ {
		nums := make([][]int, 1+r.IntN(4))
		for i := range nums {
			list := make([]int, 1+r.IntN(5))
			for j := range list {
				list[j] = r.IntN(21) - 10
			}
			slices.Sort(list)
			nums[i] = list
		}
		assert.Equal(t, smallestRangeBruteForce(nums), smallestRange(nums), "%v", nums)
	}
}
