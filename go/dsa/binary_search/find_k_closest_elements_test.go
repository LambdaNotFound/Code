package binarysearch

import (
	"math/rand/v2"
	"slices"
	"testing"

	"github.com/stretchr/testify/assert"
)

// closestBySorting applies 658's definition: order by distance, then by value.
func closestBySorting(arr []int, k int, x int) []int {
	distance := func(a int) int { return max(a-x, x-a) }
	sorted := slices.Clone(arr)
	slices.SortFunc(sorted, func(a, b int) int {
		if distance(a) != distance(b) {
			return distance(a) - distance(b)
		}
		return a - b
	})
	closest := sorted[:k]
	slices.Sort(closest)
	return closest
}

func Test_findClosestElements(t *testing.T) {
	tests := []struct {
		name     string
		arr      []int
		k, x     int
		expected []int
	}{
		{"example 1: a tie takes the smaller", []int{1, 2, 3, 4, 5}, 4, 3, []int{1, 2, 3, 4}},
		{"example 2: x left of the array", []int{1, 1, 2, 3, 4, 5}, 4, -1, []int{1, 1, 2, 3}},
		{"x right of the array", []int{1, 2, 3, 4, 5}, 2, 9, []int{4, 5}},
		{"k is the whole array", []int{1, 2, 3}, 3, 100, []int{1, 2, 3}},
		{"one element", []int{5}, 1, 0, []int{5}},
		{"x falls in a gap, where 1 ties with 51", []int{0, 1, 50, 51}, 2, 26, []int{1, 50}},
		{"equal elements need signed distances", []int{1, 1, 2, 2, 2, 2, 2, 3, 3}, 3, 3, []int{2, 3, 3}},
	}

	for _, tc := range tests {
		t.Run(tc.name, func(t *testing.T) {
			assert.Equal(t, tc.expected, findClosestElements(tc.arr, tc.k, tc.x))
		})
	}
}

func Test_findClosestElements_matchesSorting(t *testing.T) {
	r := rand.New(rand.NewPCG(658, 0))
	for range 5000 {
		arr := make([]int, 1+r.IntN(10))
		for i := range arr {
			arr[i] = r.IntN(12) - 4 // a small range, so many elements repeat
		}
		slices.Sort(arr)
		k, x := 1+r.IntN(len(arr)), r.IntN(18)-7
		assert.Equal(t, closestBySorting(arr, k, x), findClosestElements(arr, k, x), "arr=%v k=%d x=%d", arr, k, x)
	}
}
