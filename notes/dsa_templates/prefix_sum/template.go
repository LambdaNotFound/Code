// Package prefixsum holds prefix sums and their inverse, the difference
// array. With prefix[i] the sum of the first i elements, any range sum is
// one subtraction, and "a subarray ending here with property P" becomes "an
// earlier prefix with a matching value", found with a hash map. Lines marked
// SLOT change from problem to problem.
package prefixsum

// NumArray answers inclusive range-sum queries in O(1) after O(n) setup.
// prefix has a leading 0 so no query needs a special case. 303, 1480.
type NumArray struct {
	prefix []int // prefix[i] = nums[0] + ... + nums[i-1]
}

// NewNumArray builds the prefix sums.
func NewNumArray(nums []int) NumArray {
	prefix := make([]int, len(nums)+1)
	for i, x := range nums {
		prefix[i+1] = prefix[i] + x
	}
	return NumArray{prefix}
}

// SumRange returns nums[left] + ... + nums[right].
func (a NumArray) SumRange(left, right int) int {
	return a.prefix[right+1] - a.prefix[left]
}

// NumMatrix answers rectangle-sum queries in O(1) by inclusion-exclusion
// over a 2-D prefix table with a zero row and column in front. 304, 1314.
type NumMatrix struct {
	p [][]int // p[r][c] = sum of m[0:r][0:c]
}

// NewNumMatrix builds the 2-D prefix sums.
func NewNumMatrix(m [][]int) NumMatrix {
	p := make([][]int, len(m)+1)
	for r := range p {
		p[r] = make([]int, len(m[0])+1)
	}
	for r, row := range m {
		for c, v := range row {
			p[r+1][c+1] = v + p[r][c+1] + p[r+1][c] - p[r][c]
		}
	}
	return NumMatrix{p}
}

// SumRegion returns the sum of the rectangle from (r1, c1) to (r2, c2).
func (nm NumMatrix) SumRegion(r1, c1, r2, c2 int) int {
	p := nm.p
	return p[r2+1][c2+1] - p[r1][c2+1] - p[r2+1][c1] + p[r1][c1]
}

// SubarraySum counts subarrays summing to k. A subarray ending at i sums to
// k exactly when some earlier prefix equals sum-k, so count earlier prefixes
// by value. Works with negatives, unlike a sliding window. 560, 930, 974
// (key sum mod k), 437 (prefixes along a root-to-node path).
func SubarraySum(nums []int, k int) int {
	seen := map[int]int{0: 1} // the empty prefix
	count, sum := 0, 0
	for _, x := range nums {
		sum += x
		count += seen[sum-k] // SLOT: the partner prefix
		seen[sum]++
	}
	return count
}

// FindMaxLength returns the longest subarray with equal 0s and 1s. Counting
// 1 as +1 and 0 as -1, it is the widest gap between two equal prefix values,
// so remember where each value first appeared. 525, 325, 523 (key sum mod k,
// length >= 2), 1124.
func FindMaxLength(nums []int) int {
	first := map[int]int{0: -1} // balance -> first index it appeared at
	best, balance := 0, 0
	for i, x := range nums {
		if x == 1 { // SLOT: what the prefix tracks
			balance++
		} else {
			balance--
		}
		if j, ok := first[balance]; ok {
			best = max(best, i-j)
		} else {
			first[balance] = i
		}
	}
	return best
}

// ProductExceptSelf returns, at each i, the product of all other elements,
// without division: a prefix product pass left to right, then a suffix
// product pass right to left into the same slice. 238.
func ProductExceptSelf(nums []int) []int {
	out := make([]int, len(nums))
	left := 1
	for i, x := range nums {
		out[i] = left
		left *= x
	}
	right := 1
	for i := len(nums) - 1; i >= 0; i-- {
		out[i] *= right
		right *= nums[i]
	}
	return out
}

// RangeAdd applies updates [start, end, inc] to a zero array of length n.
// The difference array marks +inc at start and -inc after end, and one
// prefix-sum pass turns the marks into values: O(n + updates). 370, 1109,
// 1094, 2381.
func RangeAdd(n int, updates [][]int) []int {
	diff := make([]int, n+1)
	for _, u := range updates {
		diff[u[0]] += u[2]
		diff[u[1]+1] -= u[2]
	}
	out := make([]int, n)
	run := 0
	for i := range n {
		run += diff[i]
		out[i] = run
	}
	return out
}
