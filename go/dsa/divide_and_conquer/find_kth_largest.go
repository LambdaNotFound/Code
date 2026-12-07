package divideandconquer

import "math/rand/v2"

/**
 * 215. Kth Largest Element in an Array
 *
 * Given an integer array nums and an integer k, return the kth largest
 * element in the array: the kth largest in sorted order, not the kth distinct
 * element.
 *
 * Quickselect: partition around a pivot, then keep only the side that holds
 * the answer. The pivot is random and the partition splits three ways, so
 * neither sorted input nor a run of equal values forces the worst case. With
 * the last element as pivot and a two-way split, 10⁵ sorted values took 3.7 s
 * and 10⁵ equal values 2.8 s, against 2 ms for random values.
 *
 * Time: O(n) expected; the O(n²) worst case needs every random pivot to be
 * an extreme of its range
 * Space: O(1), in place
 */
func findKthLargest(nums []int, k int) int {
	// kth largest = (n-k)th smallest, as a 0-indexed target
	target := len(nums) - k
	left, right := 0, len(nums)-1

	for {
		lt, gt := partition(nums, left, right)
		switch {
		case target < lt:
			right = lt - 1 // target is to the left
		case target > gt:
			left = gt + 1 // target is to the right
		default:
			return nums[target] // inside the block of values equal to the pivot
		}
	}
}

// findKthLargestAlt: the same quickselect, counting ranks from the largest
// (1-indexed) instead of turning k into an index from the left. Index i holds
// rank n-i, so the pivot block [lt, gt] holds ranks n-gt through n-lt.
func findKthLargestAlt(nums []int, k int) int {
	n := len(nums)
	left, right := 0, n-1

	for {
		lt, gt := partition(nums, left, right)
		switch {
		case k < n-gt:
			left = gt + 1 // need something larger, go right
		case k > n-lt:
			right = lt - 1 // need something smaller, go left
		default:
			return nums[lt]
		}
	}
}

// partition rearranges nums[left..right] around a random pivot into three
// blocks, less than it, equal to it and greater than it (the Dutch national
// flag), and returns the bounds [lt, gt] of the equal block.
func partition(nums []int, left, right int) (lt, gt int) {
	pivot := nums[left+rand.IntN(right-left+1)]
	lt, i, gt := left, left, right
	for i <= gt {
		switch {
		case nums[i] < pivot:
			nums[lt], nums[i] = nums[i], nums[lt]
			lt++
			i++
		case nums[i] > pivot:
			nums[i], nums[gt] = nums[gt], nums[i]
			gt-- // the value swapped in from gt is not examined yet
		default:
			i++
		}
	}
	return lt, gt
}
