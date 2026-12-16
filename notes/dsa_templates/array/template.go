// Package array holds the array templates: interval merge, interval
// intersection, sweep line for peak overlap, cyclic sort, and rotation by
// reversal. Lines marked SLOT change from problem to problem.
package array

import (
	"cmp"
	"slices"
)

// Merge merges overlapping [start, end] intervals, sorting intervals in place.
// Sorted by start, each interval either extends the last merged one or opens
// a new one. 56, 57; 435 counts the ones that would be dropped instead.
func Merge(intervals [][]int) [][]int {
	slices.SortFunc(intervals, func(a, b []int) int { return cmp.Compare(a[0], b[0]) })
	var merged [][]int
	for _, iv := range intervals {
		if n := len(merged); n > 0 && iv[0] <= merged[n-1][1] { // SLOT: overlap test (< if touching ends stay apart)
			merged[n-1][1] = max(merged[n-1][1], iv[1])
		} else {
			merged = append(merged, []int{iv[0], iv[1]}) // copy: don't alias the input
		}
	}
	return merged
}

// Intersect returns the intersections of two sorted lists of disjoint closed
// intervals. The overlap of the current pair is [max(starts), min(ends)];
// then advance whichever interval ends first. 986, 1229.
func Intersect(a, b [][]int) [][]int {
	var res [][]int
	for i, j := 0, 0; i < len(a) && j < len(b); {
		lo, hi := max(a[i][0], b[j][0]), min(a[i][1], b[j][1])
		if lo <= hi { // SLOT: what to do with an overlap
			res = append(res, []int{lo, hi})
		}
		if a[i][1] < b[j][1] {
			i++
		} else {
			j++
		}
	}
	return res
}

// MaxOverlap returns the most half-open [start, end) intervals open at once.
// Sweep line: +1 at each start, -1 at each end, sorted by position with ends
// first on a tie, so a meeting that ends at 10 frees its room for one that
// starts at 10. 253; 1094 weights the deltas; 759 reads the gaps at 0.
func MaxOverlap(intervals [][]int) int {
	events := make([][2]int, 0, 2*len(intervals))
	for _, iv := range intervals {
		events = append(events, [2]int{iv[0], 1}, [2]int{iv[1], -1}) // SLOT: the deltas
	}
	slices.SortFunc(events, func(a, b [2]int) int {
		return cmp.Or(cmp.Compare(a[0], b[0]), cmp.Compare(a[1], b[1]))
	})
	open, best := 0, 0
	for _, e := range events {
		open += e[1]
		best = max(best, open)
	}
	return best
}

// FirstMissingPositive returns the smallest positive int absent from nums in
// O(n) time and O(1) extra space. Cyclic sort: swap each value v in [1, n]
// to index v-1; afterwards the first index i holding something other than
// i+1 names the answer. 41; 268, 442 and 448 use the same placement.
func FirstMissingPositive(nums []int) int {
	n := len(nums)
	for i := range nums {
		for v := nums[i]; v >= 1 && v <= n && nums[v-1] != v; v = nums[i] { // SLOT: which values have a home
			nums[i], nums[v-1] = nums[v-1], v
		}
	}
	for i, v := range nums {
		if v != i+1 {
			return i + 1
		}
	}
	return n + 1
}

// Rotate rotates nums right by k in place with three reversals: the whole
// slice, then the first k, then the rest. 189; 151 reverses words the same way.
func Rotate(nums []int, k int) {
	if len(nums) == 0 {
		return
	}
	k %= len(nums)
	slices.Reverse(nums)
	slices.Reverse(nums[:k])
	slices.Reverse(nums[k:])
}
