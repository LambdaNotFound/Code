package prefixsum

import (
	"math/rand/v2"
	"sort"
)

/**
 * 528. Random Pick with Weight
 *
 * prefixSum + binarySearch: lay the weights end to end on [0, total), so
 * index i owns the w[i] integers in [prefixSum[i], prefixSum[i+1]). Draw r
 * uniformly from [0, total) and binary-search for the range that holds it.
 *
 * w          [1,  3,        2]
 * prefixSum  [0,  1,        4,     6]
 * r           0 | 1  2  3 | 4  5
 * index       0 |    1    |   2
 *
 * Time: O(n) to build, O(log n) per pick
 * Space: O(n)
 */
type Solution struct {
	prefixSum []int // prefixSum[i] = w[0] + ... + w[i-1]
}

func Constructor(w []int) Solution {
	prefixSum := make([]int, len(w)+1)
	for i := 1; i < len(prefixSum); i++ {
		prefixSum[i] = prefixSum[i-1] + w[i-1]
	}

	return Solution{prefixSum: prefixSum}
}

func (s *Solution) PickIndex() int {
	return s.indexFor(rand.IntN(s.prefixSum[len(s.prefixSum)-1]))
}

// indexFor returns the index whose range holds r: the last i with
// prefixSum[i] <= r, one before the first prefixSum[i] > r. Weights are at
// least 1, so the ranges are never empty.
func (s *Solution) indexFor(r int) int {
	return sort.SearchInts(s.prefixSum, r+1) - 1
}
