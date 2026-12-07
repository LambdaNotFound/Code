package divideandconquer

/**
 * QuickSelect
 *
 * Returns the k-th smallest element (0-indexed) of nums, reordering nums in
 * place. The textbook version: the last element is the pivot, and only the
 * side holding k is searched further. findKthLargest in find_kth_largest.go
 * is the hardened version, with a random pivot and a three-way split.
 *
 * Time average O(n) — each partition eliminates roughly half the remaining
 *                      range, and only the side containing k is recursed into
 * Time worst case O(n²) — bad pivot choices (e.g. already-sorted input with a
 *                          last-element pivot); can use random pivot to avoid
 * Space average O(log n) — recursion stack depth; no extra data is copied
 *                           since nums is partitioned in place
 * Space worst case O(n) — recursion stack depth when partitions are maximally
 *                          unbalanced
 *
 */
func QuickSelect(nums []int, k int) int {
	// quickSelect returns the k-th smallest element (0-indexed) of nums,
	// which lies in nums[lo..hi].
	var quickSelect func(lo, hi int) int
	quickSelect = func(lo, hi int) int {
		if lo == hi {
			return nums[lo]
		}
		// partition: last element as pivot, returns its final sorted index
		pivot := nums[hi]
		i := lo
		for j := lo; j < hi; j++ {
			if nums[j] <= pivot {
				nums[i], nums[j] = nums[j], nums[i]
				i++
			}
		}
		nums[i], nums[hi] = nums[hi], nums[i]
		p := i

		if k == p {
			return nums[p]
		} else if k < p {
			return quickSelect(lo, p-1)
		}
		return quickSelect(p+1, hi)
	}

	return quickSelect(0, len(nums)-1)
}
