package math

/**
 * 50. Pow(x, n)
 *
 * Binary exponentiation: x^n is the product of x^(2^k) over the set bits k of
 * n. Each step multiplies x into the result when n's lowest bit is set, then
 * squares x and halves n. A negative n inverts x first; Go's int is 64-bit, so
 * -n can't overflow at n = -2³¹ the way LeetCode's 32-bit int would.
 *
 * Time: O(log n)
 * Space: O(1)
 */
func myPow(x float64, n int) float64 {
	if n < 0 {
		x, n = 1/x, -n
	}

	result := 1.0
	for n > 0 {
		if n%2 == 1 {
			result *= x // current bit is set: multiply in x
		}
		x *= x // square x for the next bit
		n /= 2 // shift to the next bit
	}

	return result
}

// The recursive version halves n the same way: x^n = (x^(n/2))², times x when
// n is odd. Each call computes the half power once and squares it.
// Time: O(log n)
// Space: O(log n) for the call stack
func myPowRecursive(x float64, n int) float64 {
	if n < 0 {
		x, n = 1/x, -n
	}

	var pow func(n int) float64
	pow = func(n int) float64 {
		if n == 0 {
			return 1
		}
		half := pow(n / 2)
		if n%2 == 1 {
			return half * half * x
		}
		return half * half
	}
	return pow(n)
}
