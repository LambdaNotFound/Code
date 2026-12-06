package counting

/**
 * 169. Majority Element
 *
 * Given an array nums of size n, return the majority element.
 *
 * The majority element is the element that appears more than ⌊n / 2⌋ times.
 * You may assume that the majority element always exists in the array.
 *
 * Boyer-Moore Majority Vote Algorithm: each element votes for the current
 * candidate or against it. The majority element has more votes than all the
 * others together, so it is the candidate left standing.
 *
 * Time: O(n) Space: O(1)
 */
func majorityElement(nums []int) int {
	candidate, votes := nums[0], 1
	for i := 1; i < len(nums); i++ {
		if votes == 0 {
			candidate, votes = nums[i], 1
		} else if nums[i] == candidate {
			votes++
		} else {
			votes--
		}
	}
	return candidate
}
