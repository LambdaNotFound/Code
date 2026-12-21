package math

/**
 * 9. Palindrome Number
 *
 * Return whether x reads the same backward, without converting it to a string.
 *
 * Move digits from the end of x to reversedHalf until it is at least as large
 * as what is left, which happens at the middle. Reversing only half can't
 * overflow.
 *
 *     x = 1221: 1221|0 -> 122|1 -> 12|12, equal
 *     x = 12321: 12321|0 -> 1232|1 -> 123|12 -> 12|123, equal without the 3
 *
 * Time: O(log x), one step per digit
 * Space: O(1)
 */
func isPalindrome(x int) bool {
	// A trailing zero would need a leading one, which only 0 itself has.
	if x < 0 || (x%10 == 0 && x != 0) {
		return false
	}
	reversedHalf := 0
	for x > reversedHalf {
		reversedHalf = reversedHalf*10 + x%10
		x /= 10
	}
	// With an odd digit count, the middle digit ends reversedHalf.
	return x == reversedHalf || x == reversedHalf/10
}
