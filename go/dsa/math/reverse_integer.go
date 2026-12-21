package math

import "math"

/**
 * 7. Reverse Integer
 *
 * Reverse the digits of a signed 32-bit integer, or return 0 if the result
 * doesn't fit in one. 64-bit integers are not allowed.
 *
 * Move the last digit of x to the end of reversed until x runs out. Go's /
 * and % truncate toward zero, so a negative x yields negative digits and needs
 * no separate case.
 *
 * Time: O(log x), one step per digit
 * Space: O(1)
 */
func reverse(x int) int {
	reversed := 0
	for ; x != 0; x /= 10 {
		// Would reversed*10 leave the 32-bit range? Adding the digit can't: when
		// reversed is exactly MaxInt32/10, this is the tenth digit, which is x's
		// first, and a 32-bit x with ten digits starts with 1 or 2.
		if reversed > math.MaxInt32/10 || reversed < math.MinInt32/10 {
			return 0
		}
		reversed = reversed*10 + x%10
	}
	return reversed
}
