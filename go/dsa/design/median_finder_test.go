package design

import (
	"math/rand"
	"slices"
	"testing"

	"github.com/stretchr/testify/assert"
)

func Test_MedianFinder(t *testing.T) {
	testCases := []struct {
		name    string
		nums    []int
		medians []float64 // FindMedian after each AddNum
	}{
		{"leetcode_example", []int{1, 2, 3}, []float64{1, 1.5, 2}},
		{"single_number", []int{7}, []float64{7}},
		{"descending", []int{5, 4, 3, 2, 1}, []float64{5, 4.5, 4, 3.5, 3}},
		{"negatives", []int{-1, -2, -3, -4}, []float64{-1, -1.5, -2, -2.5}},
		{"duplicates", []int{2, 2, 2, 1, 3}, []float64{2, 2, 2, 2, 2}},
		{"alternating_low_high", []int{10, -10, 20, -20, 0}, []float64{10, 0, 10, 0, 0}},
		{"odd_sum_gives_half", []int{1, 4}, []float64{1, 2.5}},
		{"leetcode_limits", []int{-100_000, 100_000}, []float64{-100_000, 0}},
	}

	for _, tc := range testCases {
		t.Run(tc.name, func(t *testing.T) {
			mf := ConstructorMedianFinder()
			for i, num := range tc.nums {
				mf.AddNum(num)
				assert.Equal(t, tc.medians[i], mf.FindMedian(), "after adding %v", tc.nums[:i+1])
			}
		})
	}
}

// Test_MedianFinder_matchesSort checks every prefix of a random stream against
// the median of the sorted prefix.
func Test_MedianFinder_matchesSort(t *testing.T) {
	r := rand.New(rand.NewSource(295))
	mf := ConstructorMedianFinder()
	var seen []int
	for i := 0; i < 1000; i++ {
		num := r.Intn(201) - 100
		mf.AddNum(num)
		seen = append(seen, num)

		sorted := slices.Clone(seen)
		slices.Sort(sorted)
		n := len(sorted)
		want := float64(sorted[n/2])
		if n%2 == 0 {
			want = float64(sorted[n/2-1]+sorted[n/2]) / 2
		}
		assert.Equal(t, want, mf.FindMedian(), "after %d numbers", n)
	}
}
