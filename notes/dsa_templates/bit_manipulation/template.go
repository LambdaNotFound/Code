// Package bitmanipulation holds the bit tricks: clearing the lowest set bit,
// counting bits with DP, XOR cancellation, reversing bits, and addition
// without +. The standard library's math/bits has OnesCount, Reverse32,
// TrailingZeros and Len; these show what they do.
package bitmanipulation

// HammingWeight counts set bits. x & (x-1) clears exactly the lowest set bit,
// so the loop runs once per set bit (Kernighan). 191; 231 is a power of two
// test, x > 0 && x&(x-1) == 0; 461 is the weight of x^y.
func HammingWeight(x uint32) int {
	n := 0
	for ; x != 0; x &= x - 1 {
		n++
	}
	return n
}

// CountBits returns the set-bit count of every i in [0, n]. i>>1 is smaller
// and already known, and i&1 is the bit the shift dropped. 338.
func CountBits(n int) []int {
	res := make([]int, n+1)
	for i := 1; i <= n; i++ {
		res[i] = res[i>>1] + (i & 1)
	}
	return res
}

// MissingNumber returns the one value of [0, n] absent from nums. XOR
// cancels pairs (a^a == 0, a^0 == a), so XOR-ing every index and every value
// leaves the missing one. 268; 136 and 389 cancel the same way.
func MissingNumber(nums []int) int {
	x := len(nums)
	for i, v := range nums {
		x ^= i ^ v
	}
	return x
}

// ReverseBits reverses the 32 bits of x: shift the result left, move in x's
// lowest bit, shift x right. 190.
func ReverseBits(x uint32) uint32 {
	var r uint32
	for range 32 {
		r = r<<1 | x&1
		x >>= 1
	}
	return r
}

// GetSum adds a and b without + or -. a^b is the sum without carries and
// (a&b)<<1 is the carries; repeat until there are none. Two's complement
// makes negative numbers work in a fixed-width int. 371.
func GetSum(a, b int) int {
	for b != 0 {
		a, b = a^b, (a&b)<<1
	}
	return a
}

// LowestSetBit isolates the lowest set bit: in two's complement, -x flips
// every bit above it. It's the step in a Fenwick tree and the split in 260.
func LowestSetBit(x int) int {
	return x & -x
}
