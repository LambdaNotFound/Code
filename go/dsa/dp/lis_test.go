package dp

import (
	"math/rand/v2"
	"testing"

	"github.com/stretchr/testify/assert"
)

func Test_lengthOfLIS(t *testing.T) {
	tests := []struct {
		name     string
		nums     []int
		expected int
	}{
		{name: "example1", nums: []int{10, 9, 2, 5, 3, 7, 101, 18}, expected: 4},
		{name: "example2", nums: []int{0, 1, 0, 3, 2, 3}, expected: 4},
		{name: "example3", nums: []int{7, 7, 7, 7, 7}, expected: 1},
		{name: "single", nums: []int{5}, expected: 1},
		{name: "strictly_increasing", nums: []int{1, 2, 3, 4, 5}, expected: 5},
		{name: "strictly_decreasing", nums: []int{5, 4, 3, 2, 1}, expected: 1},
		{name: "two_elements_increasing", nums: []int{1, 2}, expected: 2},
		{name: "two_elements_equal", nums: []int{3, 3}, expected: 1},
		{name: "mixed", nums: []int{3, 5, 6, 2, 5, 4, 19, 5, 6, 7, 12}, expected: 6},
	}

	for _, tt := range tests {
		t.Run(tt.name, func(t *testing.T) {
			assert.Equal(t, tt.expected, lengthOfLIS(tt.nums))
			assert.Equal(t, tt.expected, lengthOfLISBinarySearch(tt.nums))
		})
	}
}

func Test_lengthOfLIS_versionsAgree(t *testing.T) {
	r := rand.New(rand.NewPCG(300, 0))
	for trial := 0; trial < 300; trial++ {
		nums := make([]int, 1+r.IntN(30))
		for i := range nums {
			nums[i] = r.IntN(21) - 10
		}
		assert.Equal(t, lengthOfLIS(nums), lengthOfLISBinarySearch(nums), "%v", nums)
	}
}

func Test_lengthOfLIS_largestInput(t *testing.T) {
	// LeetCode's largest array, 2500 values; a zigzag 0, 2, 1, 3, 2, 4, ...
	// rises by one every two steps
	nums := make([]int, 2500)
	for i := range nums {
		nums[i] = i/2 + i%2*2
	}
	want := lengthOfLIS(nums)
	assert.Equal(t, want, lengthOfLISBinarySearch(nums))
	assert.GreaterOrEqual(t, want, 1250)
}
