package dp

import "strconv"

// Digit DP counts the integers in [0, n] with some digit property. Build the
// number digit by digit from the left. The state is (position, tight,
// whatever the property needs so far); tight means every digit so far
// equals n's, so the next digit is capped at n's digit. Once a prefix is
// below n's, the rest is free, and those states repeat across prefixes:
// memoize only them. A range [lo, hi] is count(hi) - count(lo - 1).

// CountDigitOne returns the total number of 1 digits in 0..n. The extra
// state is how many 1s the prefix has. Leading zeros add no 1s, so they
// need no state here; properties such as "all digits distinct" (2376,
// 1012) add a started flag. 233, 902, 600, 1067.
func CountDigitOne(n int) int {
	digits := strconv.Itoa(n)
	memo := make([][]int, len(digits))
	for i := range memo {
		memo[i] = make([]int, len(digits)+1)
		for j := range memo[i] {
			memo[i][j] = -1
		}
	}
	var count func(pos, ones int, tight bool) int
	count = func(pos, ones int, tight bool) int {
		if pos == len(digits) {
			return ones // SLOT: what a finished number contributes
		}
		if !tight && memo[pos][ones] >= 0 {
			return memo[pos][ones]
		}
		limit := 9
		if tight {
			limit = int(digits[pos] - '0')
		}
		total := 0
		for d := 0; d <= limit; d++ {
			next := ones
			if d == 1 { // SLOT: how a digit changes the state
				next++
			}
			total += count(pos+1, next, tight && d == limit)
		}
		if !tight {
			memo[pos][ones] = total
		}
		return total
	}
	return count(0, 0, true)
}
