// Package bitmask holds the subset-as-integer templates: DP over subsets
// ending at a node (traveling salesman), DP over subsets that fill groups,
// and enumerating the submasks of a mask. They fit when n is at most about
// 20, so that 2^n states fit in memory. Lines marked SLOT change from problem
// to problem.
package bitmask

import (
	"iter"
	"math"
)

const inf = math.MaxInt / 2 // room to add a cost without overflowing

// ShortestTour returns the length of the shortest route that starts at city
// 0, visits every city once and returns to 0, given a full distance matrix.
// dp[mask][last] is the cheapest way to visit exactly the cities in mask,
// ending at last. O(2^n · n²). 943, 1125; 847 runs BFS over (mask, node).
func ShortestTour(dist [][]int) int {
	n := len(dist)
	full := 1<<n - 1
	dp := make([][]int, 1<<n)
	for mask := range dp {
		dp[mask] = make([]int, n)
		for i := range dp[mask] {
			dp[mask][i] = inf
		}
	}
	dp[1][0] = 0 // SLOT: start states (city 0 visited, standing on it)
	for mask := 1; mask <= full; mask++ {
		for last := range n {
			if mask&(1<<last) == 0 || dp[mask][last] == inf {
				continue
			}
			for next := range n {
				if mask&(1<<next) != 0 {
					continue
				}
				nm := mask | 1<<next
				dp[nm][next] = min(dp[nm][next], dp[mask][last]+dist[last][next]) // SLOT: transition cost
			}
		}
	}
	best := inf
	for last := range n {
		best = min(best, dp[full][last]+dist[last][0]) // SLOT: close the tour; drop the edge for a path
	}
	return best
}

// CanPartitionKSubsets reports whether nums splits into k groups of equal
// sum. dp[mask] is how full the current group is once the numbers in mask are
// used, or -1 if no order reaches mask. Groups fill one at a time, so order
// within a group never matters. O(2^n · n). 698, 473.
func CanPartitionKSubsets(nums []int, k int) bool {
	total := 0
	for _, v := range nums {
		total += v
	}
	if total%k != 0 {
		return false
	}
	target, n := total/k, len(nums)
	dp := make([]int, 1<<n)
	for i := range dp {
		dp[i] = -1
	}
	dp[0] = 0
	for mask := range 1 << n {
		if dp[mask] < 0 {
			continue
		}
		for i, v := range nums {
			next := mask | 1<<i
			if mask&(1<<i) == 0 && dp[next] < 0 && dp[mask]+v <= target { // SLOT: may i join the current group?
				dp[next] = (dp[mask] + v) % target // a full group wraps to 0
			}
		}
	}
	return dp[1<<n-1] == 0
}

// Submasks yields every non-empty submask of mask, largest first.
// sub = (sub-1) & mask steps to the next smaller submask, and enumerating the
// submasks of every mask costs O(3^n) in total. Use it to split a set into
// two parts in DP: 1723, 1986, 2305.
func Submasks(mask int) iter.Seq[int] {
	return func(yield func(int) bool) {
		for sub := mask; sub > 0; sub = (sub - 1) & mask {
			if !yield(sub) {
				return
			}
		}
	}
}
