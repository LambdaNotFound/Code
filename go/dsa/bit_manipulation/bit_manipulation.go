package bitmanipulation

/**
 * 371. Sum of Two Integers
 *
 * a ^ b stands for the sum of each digit (w/o carry)
 * a & b stands for carry bit at each position
 *
 * add carry over (a & b) << 1 repeatedly into the higher bit
 * until no carry over occurred
 *
 * A negative operand ends too: each round moves the carry one bit left,
 * and after at most 64 rounds it shifts out of Go's 64-bit int.
 *
 * Time: O(1), at most 64 rounds Space: O(1)
 */
func getSum(a int, b int) int {
	sum, carry := a^b, a&b
	for carry != 0 {
		carry = carry << 1 // shift all bits to the left, to be added next
		sum, carry = sum^carry, sum&carry
	}
	return sum
}

/**
 * 191. Number of 1 Bits
 *
 * LeetCode guarantees 1 <= n <= 2^31 - 1. A negative n would never reach
 * 0, since >> copies the sign bit.
 *
 * Time: O(log n), one round per bit up to the highest set one Space: O(1)
 */
func hammingWeight(n int) int {
	count := 0
	for n != 0 {
		if n&1 == 1 {
			count += 1
		}
		n = n >> 1
	}

	return count
}

/**
 * 338. Counting Bits
 *
 * i has the bits of i>>1, plus its own lowest bit.
 *
 * 0  --> 0    --> 0
 * 1  --> 1    --> 1
 * 2  --> 10   --> 1
 * 3  --> 11   --> 2
 * 4  --> 100  --> 1
 * 5  --> 101  --> 2
 * 6  --> 110  --> 2
 * 7  --> 111  --> 3
 * 8  --> 1000 --> 1
 * 9  --> 1001 --> 2
 * 10 --> 1010 --> 2
 * 11 --> 1011 --> 3
 * 12 --> 1100 --> 2
 * 13 --> 1101 --> 3
 *
 * Time: O(n) Space: O(1) besides the output
 */
func countBits(n int) []int {
	ans := make([]int, n+1)
	for i := 1; i <= n; i++ {
		ans[i] = ans[i>>1] + (i & 1)
	}
	return ans
}

/**
 * 268. Missing Number
 *
 * The key insight is that XOR has a special property: a ^ a = 0
 * and a ^ 0 = a. If we XOR all numbers from 0 to n
 * with all numbers in the array, the duplicates will cancel out,
 * leaving only the missing number.
 *
 * Time: O(n) Space: O(1)
 */
func missingNumber(nums []int) int {
	n := len(nums)
	ans := 0
	for i := 1; i <= n; i++ {
		ans ^= i
		ans ^= nums[i-1]
	}
	return ans
}

/**
 * 190. Reverse Bits
 *
 * bitwise OR: res |= (n & 1) << (31 - i)
 *
 * Reverses the low 32 bits of n. LeetCode now limits n to even values
 * below 2^31, so the result fits in an int32 too.
 *
 * Time: O(1), 32 rounds Space: O(1)
 */
func reverseBits(n int) int {
	ans := 0
	for i := 0; i < 32; i++ {
		ans |= (n & 1) << (31 - i)
		n >>= 1
	}
	return ans
}
