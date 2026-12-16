// Package binarysearch holds the binary search templates: lower bound on a
// sorted slice, first true over a monotone predicate (search on the answer),
// and search and minimum in a rotated sorted slice.
// Lines marked SLOT change from problem to problem.
package binarysearch

// LowerBound returns the first index i with nums[i] >= target, or len(nums).
// Half-open [lo, hi): the answer always lies inside, and the loop ends when
// the range is empty. For the upper bound, change >= to >. 34, 35, 704, 278.
// The standard library has sort.SearchInts and slices.BinarySearch.
func LowerBound(nums []int, target int) int {
	lo, hi := 0, len(nums)
	for lo < hi {
		mid := int(uint(lo+hi) >> 1) // what sort.Search does: no overflow
		if nums[mid] >= target {     // SLOT: the predicate, false…false true…true
			hi = mid
		} else {
			lo = mid + 1
		}
	}
	return lo
}

// FirstTrue returns the smallest x in [lo, hi] for which pred holds, or hi+1
// when none does. pred must be monotone: false … false true … true. This is
// binary search on the answer: guess a value and check whether it is
// feasible. 875, 1011, 410, 475, 778.
func FirstTrue(lo, hi int, pred func(int) bool) int {
	hi++ // make the range half-open: [lo, hi)
	for lo < hi {
		mid := lo + (hi-lo)/2
		if pred(mid) {
			hi = mid
		} else {
			lo = mid + 1
		}
	}
	return lo
}

// SearchRotated returns the index of target in a rotated sorted slice of
// distinct values, or -1. One half of [lo, hi] is always sorted: if target
// lies in that half keep it, otherwise keep the other. 33; for 81
// (duplicates), lo++ when nums[lo] == nums[mid].
func SearchRotated(nums []int, target int) int {
	lo, hi := 0, len(nums)-1
	for lo <= hi {
		mid := lo + (hi-lo)/2
		switch {
		case nums[mid] == target:
			return mid
		case nums[lo] <= nums[mid]: // left half sorted
			if nums[lo] <= target && target < nums[mid] {
				hi = mid - 1
			} else {
				lo = mid + 1
			}
		default: // right half sorted
			if nums[mid] < target && target <= nums[hi] {
				lo = mid + 1
			} else {
				hi = mid - 1
			}
		}
	}
	return -1
}

// FindMinRotated returns the minimum of a rotated sorted slice of distinct
// values. Compare with the right end: nums[mid] > nums[hi] means the drop is
// right of mid. 153; for 154 (duplicates), hi-- on a tie.
func FindMinRotated(nums []int) int {
	lo, hi := 0, len(nums)-1
	for lo < hi {
		mid := lo + (hi-lo)/2
		if nums[mid] > nums[hi] {
			lo = mid + 1
		} else {
			hi = mid
		}
	}
	return nums[lo]
}
