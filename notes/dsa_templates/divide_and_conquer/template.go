// Package divideandconquer holds the split / solve / combine templates: merge
// sort, where the combine step does the work, and quicksort and quickselect,
// where the split step does it. Lines marked SLOT change from problem to
// problem.
package divideandconquer

import (
	"cmp"
	"math/rand/v2"
	"slices"
)

// MergeSort returns a sorted copy of nums. Sort each half, then merge them.
// The merge is also where pair-counting problems count the pairs that cross
// the halves (inversions, 315, 493). Stable; O(n log n) time, O(n) space.
// 912, 148 (lists), 315, 493.
func MergeSort[T cmp.Ordered](nums []T) []T {
	if len(nums) <= 1 {
		return slices.Clone(nums)
	}
	mid := len(nums) / 2
	left, right := MergeSort(nums[:mid]), MergeSort(nums[mid:])
	merged := make([]T, 0, len(nums))
	i, j := 0, 0
	for i < len(left) && j < len(right) {
		if left[i] <= right[j] { // <= keeps equal elements in order (stable)
			merged = append(merged, left[i])
			i++
		} else { // SLOT: right[j] is smaller than left[i:], so count cross pairs here
			merged = append(merged, right[j])
			j++
		}
	}
	merged = append(merged, left[i:]...)
	return append(merged, right[j:]...)
}

// partition3 rearranges nums into < pivot | == pivot | > pivot and returns
// [lt, gt), the bounds of the equal block (Dutch national flag). The equal
// block is why duplicate-heavy input stays O(n log n).
func partition3(nums []int, pivot int) (lt, gt int) {
	lt, gt = 0, len(nums)
	for i := 0; i < gt; {
		switch {
		case nums[i] < pivot:
			nums[lt], nums[i] = nums[i], nums[lt]
			lt++
			i++
		case nums[i] > pivot:
			gt--
			nums[i], nums[gt] = nums[gt], nums[i]
		default:
			i++
		}
	}
	return lt, gt
}

// QuickSort sorts nums in place: random pivot, three-way partition, then
// recurse on the two outer parts. O(n log n) expected time and O(log n)
// expected stack. 912; 75 is a single partition.
func QuickSort(nums []int) {
	if len(nums) <= 1 {
		return
	}
	lt, gt := partition3(nums, nums[rand.IntN(len(nums))])
	QuickSort(nums[:lt])
	QuickSort(nums[gt:])
}

// QuickSelect returns the kth smallest value (k from 0), reordering nums.
// Partition as quicksort does, then keep only the side that holds index k:
// O(n) expected. 215 asks for k = len-k; 973 and 347 select by distance or
// count.
func QuickSelect(nums []int, k int) int {
	for {
		lt, gt := partition3(nums, nums[rand.IntN(len(nums))]) // SLOT: order by a key
		switch {
		case k < lt:
			nums = nums[:lt]
		case k >= gt:
			nums, k = nums[gt:], k-gt
		default:
			return nums[k]
		}
	}
}
