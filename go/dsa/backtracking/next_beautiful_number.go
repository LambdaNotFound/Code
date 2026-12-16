package backtracking

import "slices"

/**
 * 2048. Next Greater Numerically Balanced Number
 * An integer x is numerically balanced if every digit d in it occurs exactly
 * d times. Return the smallest numerically balanced number strictly greater
 * than n, for 0 <= n <= 10^6.
 *
 * Input: n = 1000
 * Output: 1333
 *
 * Backtracking
 *     1224444 is balanced, so the answer has at most 7 digits, and only the
 *     digits 1-7 can appear in it. Build numbers digit by digit, using digit
 *     d at most d times. owed counts the digits the number still needs: for
 *     each digit d in use, d minus its count. A number is balanced when owed
 *     is 0, and a prefix whose owed no longer fits in 7 digits is cut. That
 *     cut takes the search from 656,082 calls down to 787.
 *     Collect the 278 balanced numbers, sort them, and binary search for the
 *     first one above n.
 *
 * Time: O(1), a fixed 787 calls and 278 numbers whatever n is
 * Space: O(1), for the same reason
 */
func nextBeautifulNumber(n int) int {
	const maxDigits = 7
	var count [maxDigits + 1]int // count[d]: copies of digit d used so far
	var nums []int

	var generate func(num, length, owed int)
	generate = func(num, length, owed int) {
		if num > 0 && owed == 0 {
			nums = append(nums, num)
		}
		for d := 1; d <= maxDigits; d++ {
			if count[d] == d {
				continue
			}
			nextOwed := owed - 1
			if count[d] == 0 {
				nextOwed = owed + d - 1
			}
			if length+1+nextOwed > maxDigits {
				continue // the digits still owed no longer fit
			}
			count[d]++
			generate(num*10+d, length+1, nextOwed)
			count[d]--
		}
	}

	generate(0, 0, 0)
	slices.Sort(nums)
	i, _ := slices.BinarySearch(nums, n+1)
	return nums[i]
}

// nextBeautifulNumberNaive tests each number above n in turn. The answer is at
// most 1224444, so it tries at most about 560,000 numbers (n = 666666).
// Time: O((answer - n) × digits)
// Space: O(1)
func nextBeautifulNumberNaive(n int) int {
	for x := n + 1; ; x++ {
		if isBalanced(x) {
			return x
		}
	}
}

func isBalanced(x int) bool {
	var count [10]int
	for ; x > 0; x /= 10 {
		count[x%10]++
	}
	for d, c := range count {
		if c != 0 && c != d {
			return false
		}
	}
	return true
}
