package twopointers

/**
 * 31. Next Permutation
 *
 * Rearrange nums in place into the next lexicographically greater
 * permutation, or into the smallest one (sorted ascending) when nums is
 * the largest.
 *
 * Narayana's algorithm:
 * 1. Search max j: nums[j] > nums[j-1]
 * 2. Search max l: l >= j && nums[l] > nums[j-1]
 * 3. Swap nums[j-1], nums[l]
 * 4. Reverse nums[j:]
 * For example:
 * 123654 -> 124653 -> 124356
 *
 * nums[j:] is the longest non-increasing suffix, already the last
 * arrangement of its numbers. Swapping nums[j-1] with the smallest number
 * in the suffix that is larger raises the prefix by the least step, and
 * reversing the suffix, still non-increasing, makes it the first
 * arrangement. With no such j, nums is the last permutation, and the
 * reverse alone wraps it to the first.
 *
 * Time: O(n)
 * Space: O(1)
 */
func nextPermutation(nums []int) {
	j := len(nums) - 1
	for ; j > 0 && nums[j-1] >= nums[j]; j-- {
	}
	if j != 0 {
		l := len(nums) - 1
		for ; l > j-1 && nums[j-1] >= nums[l]; l-- {
		}
		nums[j-1], nums[l] = nums[l], nums[j-1]
	}
	for k := len(nums) - 1; j < k; j, k = j+1, k-1 {
		nums[j], nums[k] = nums[k], nums[j]
	}
}
