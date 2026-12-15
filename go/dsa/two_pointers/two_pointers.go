package twopointers

import (
	"math"
	"sort"
)

/**
 * Two Pointers
 *
 * 1). Opposite-end pointers (meet in the middle)
 *
 * 2). Same-direction (fast/slow pointers) (Linked List)
 *
 * 3). Sliding window (special case of two pointers) -> Sliding Window Problems
 *
 * 4). Partitioning with two pointers
 */

/**
 * 11. Container With Most Water
 *
 * Choose two lines that, with the x-axis, hold the most water:
 * min(height[i], height[j]) * (j - i).
 *
 *    Always move the shorter side
 *
 * Start with the widest pair. Moving the taller side shrinks the width
 * and can't raise the shorter line, so it never helps; moving the shorter
 * side is the only move that might.
 *
 * Time: O(n)
 * Space: O(1)
 */
func maxArea(height []int) int {
	area := 0
	for left, right := 0, len(height)-1; left < right; {
		currHeight := min(height[left], height[right])
		width := right - left
		area = max(area, currHeight*width)
		if height[left] > height[right] {
			right--
		} else {
			left++
		}
	}
	return area
}

/**
 * 15. 3Sum
 * Given an array nums of n integers, are there elements a, b, c in nums
 * such that a + b + c = 0?
 * Find all unique triplets in the array which gives the sum of zero.
 *
 * Sort, then fix each first element and find pairs for the rest with two
 * pointers moving inward. Skipping a value equal to the one before it,
 * for the first element and after each find, keeps the triplets unique.
 *
 * Time: O(n²)
 * Space: O(log n) for the sort, besides the output
 */
func threeSum(nums []int) [][]int {
	res := make([][]int, 0)
	sort.Ints(nums)

	for i := 0; i < len(nums); i++ {
		if i > 0 && nums[i] == nums[i-1] { // skip previously used num
			continue
		}

		for left, right := i+1, len(nums)-1; left < right; {
			sum := nums[i] + nums[left] + nums[right]
			if sum == 0 {
				res = append(res, []int{nums[i], nums[left], nums[right]})
				left++
				right--
				for ; left < right && nums[left] == nums[left-1]; left++ {
				} // left - 1 >= 0 unnecessary, left is incremented BEFORE the duplicate check
				for ; left < right && nums[right] == nums[right+1]; right-- {
				} // right + 1 <= len(nums)-1 unnecessary, right is decremented BEFORE the duplicate check
			} else if sum > 0 {
				right--
			} else {
				left++
			}
		}
	}
	return res
}

/**
 * 16. 3Sum Closest
 *
 * Return the sum of three integers in nums that is closest to target
 * (LeetCode guarantees exactly one closest sum).
 *
 * As in 15: sort, fix the first element, and move two pointers inward
 * toward target, since a sum below target needs a bigger left value and
 * one above it a smaller right value. Keep the sum nearest target; an
 * exact hit ends the search.
 *
 * Time: O(n²)
 * Space: O(log n) for the sort
 */
func threeSumClosest(nums []int, target int) int {
	sort.Ints(nums)
	abs := func(a int) int {
		if a < 0 {
			return -a
		}
		return a
	}

	minDelta, res := math.MaxInt, 0
	for i := 0; i < len(nums); i++ {
		if i > 0 && nums[i] == nums[i-1] {
			continue
		}
		for left, right := i+1, len(nums)-1; left < right; {
			sum := nums[i] + nums[left] + nums[right]
			if sum == target {
				return target
			}
			if abs(target-sum) < minDelta {
				minDelta = abs(target - sum)
				res = sum
			}
			if sum < target {
				left++
			} else {
				right--
			}
		}
	}
	return res
}

/**
 * 167. Two Sum II - Input Array Is Sorted
 *
 * numbers is sorted ascending; return the 1-based indices of the one
 * pair that sums to target.
 *
 * Pointers at both ends: a sum too small can only grow by moving left
 * up, and a sum too big can only shrink by moving right down, so the
 * search never steps past the pair.
 *
 * Time: O(n)
 * Space: O(1)
 */
func twoSum(numbers []int, target int) []int {
	left := 0
	right := len(numbers) - 1
	for left < right {
		sum := numbers[left] + numbers[right]

		if sum < target {
			left += 1
		} else if sum == target {
			return []int{left + 1, right + 1}
		} else {
			right -= 1
		}
	}

	return nil
}

/**
 * 75. Sort Colors
 *
 * Given an array nums with n objects colored red, white, or blue,
 * sort them in-place so that objects of the same color are adjacent,
 * with the colors in the order red, white, and blue.
 *                              0,   1,         2
 *
 * [0, red)    → all 0s  (sorted)
 * [red, i)    → all 1s  (sorted)
 * [i, blue]   → unknown (unprocessed)
 * (blue, n-1] → all 2s  (sorted)
 *
 * One pass (the Dutch national flag): a 0 swaps down to red, a 2 swaps
 * up to blue, a 1 stays. After a swap with blue, i doesn't advance: the
 * number swapped in hasn't been looked at yet.
 *
 * Time: O(n)
 * Space: O(1)
 */
func sortColors(nums []int) {
	for red, blue, i := 0, len(nums)-1, 0; i <= blue; {
		switch nums[i] {
		case 0: // red
			nums[i], nums[red] = nums[red], nums[i]
			red++
			i++ // advance both of the pointers
		case 2: // blue
			nums[i], nums[blue] = nums[blue], nums[i]
			blue--
		default: // white
			i++
		}
	}
}

/**
 * 977. Squares of a Sorted Array
 *
 * nums is sorted ascending; return the squares of its numbers, sorted
 * ascending.
 *
 * The largest square is at one of the two ends, the most negative number
 * or the most positive. Compare the ends' squares and fill the result
 * from the back.
 *
 * Time: O(n)
 * Space: O(1) besides the output
 */
func sortedSquares(nums []int) []int {
	res := make([]int, len(nums))
	for left, right, i := 0, len(nums)-1, len(nums)-1; left <= right; i-- {
		leftSq, rightSq := nums[left]*nums[left], nums[right]*nums[right]
		if leftSq > rightSq {
			res[i] = leftSq
			left++
		} else {
			res[i] = rightSq
			right--
		}
	}
	return res
}

/**
 * 283. Move Zeroes
 *
 * Move every 0 to the end in place, keeping the other numbers' order.
 *
 * right visits every number and swaps each non-zero down to left, the
 * next slot for a non-zero, so [0, left) holds the non-zeros in order and
 * [left, right) only zeros.
 *
 * Time: O(n)
 * Space: O(1)
 */
func moveZeroes(nums []int) {
	for left, right := 0, 0; right < len(nums); right++ {
		if nums[right] != 0 {
			nums[left], nums[right] = nums[right], nums[left]
			left++
		}
	}
}

/**
 * 27. Remove Element
 *
 * Remove every val from nums in place and return k, the number left; the
 * first k elements must be the kept ones, in any order.
 *
 * Copy each element that isn't val down to writePos, the next free slot.
 *
 * Time: O(n)
 * Space: O(1)
 */
func removeElement(nums []int, val int) int {
	writePos := 0
	for i := 0; i < len(nums); i++ {
		if nums[i] != val {
			nums[writePos] = nums[i]
			writePos += 1
		}
	}

	return writePos
}

/**
 * 408. Valid Word Abbreviation
 *
 * For example, "substitution" could be abbreviated as:
 *
 * "s10n" → s + ubstitutio + n
 * "sub4u4" → sub + stit + u + tion
 *
 * Walk abbr: digits build a count of letters to skip (a leading 0 is
 * invalid), and a letter first applies the pending skip, then must match
 * word at that position. Whatever skip is left must end exactly at the
 * end of word.
 *
 * Time O(n) — single pass over abbr
 * Space O(1)
 */
func validWordAbbreviation(word string, abbr string) bool {
	wordPtr, num := 0, 0

	for _, ch := range abbr {
		if ch >= '0' && ch <= '9' {
			if num == 0 && ch == '0' {
				return false // leading zero
			}
			num = num*10 + int(ch-'0')
		} else {
			wordPtr += num
			num = 0
			if wordPtr >= len(word) || word[wordPtr] != byte(ch) {
				return false
			}
			wordPtr++
		}
	}

	return wordPtr+num == len(word)
}
