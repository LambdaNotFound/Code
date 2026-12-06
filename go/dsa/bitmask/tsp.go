package bitmask

import "math"

/**
 * Traveling Salesman, open variant: a Hamiltonian path. Start at city 0,
 * visit every other city exactly once, minimize the total distance, and
 * stop at the last city.
 *
 * dp[mask][i] = the shortest path from city 0 that visits exactly the
 * cities in mask and ends at city i
 *
 * Time: O(2ⁿ·n²) Space: O(2ⁿ·n)
 */
func tspOpen(dist [][]int) int {
	n := len(dist)
	full := 1 << n

	dp := make([][]int, full)
	for m := range dp {
		dp[m] = make([]int, n)
		for i := range dp[m] {
			dp[m][i] = math.MaxInt64
		}
	}
	dp[1<<0][0] = 0

	for mask := 1; mask < full; mask++ {
		for i := 0; i < n; i++ {
			if dp[mask][i] == math.MaxInt64 || mask&(1<<i) == 0 {
				continue
			}
			for j := 0; j < n; j++ {
				if mask&(1<<j) != 0 {
					continue
				}
				newMask := mask | (1 << j)
				cost := dp[mask][i] + dist[i][j]
				if cost < dp[newMask][j] {
					dp[newMask][j] = cost
				}
			}
		}
	}

	// OPEN: just find the best ending city
	ans := math.MaxInt64
	allVisited := full - 1
	for i := 0; i < n; i++ {
		if dp[allVisited][i] < ans {
			ans = dp[allVisited][i]
		}
	}
	return ans
}

/**
 * Traveling Salesman, closed variant: a Hamiltonian cycle, the classical
 * TSP. Visit every city exactly once and return to city 0, minimizing the
 * total distance. The same table as tspOpen, plus the leg back to city 0.
 *
 * Time: O(2ⁿ·n²) Space: O(2ⁿ·n)
 */
func tspClosed(dist [][]int) int {
	n := len(dist)
	full := 1 << n

	dp := make([][]int, full)
	for m := range dp {
		dp[m] = make([]int, n)
		for i := range dp[m] {
			dp[m][i] = math.MaxInt64
		}
	}
	dp[1<<0][0] = 0

	for mask := 1; mask < full; mask++ {
		for i := 0; i < n; i++ {
			if dp[mask][i] == math.MaxInt64 || mask&(1<<i) == 0 {
				continue
			}
			for j := 0; j < n; j++ {
				if mask&(1<<j) != 0 {
					continue
				}
				newMask := mask | (1 << j)
				cost := dp[mask][i] + dist[i][j]
				if cost < dp[newMask][j] {
					dp[newMask][j] = cost
				}
			}
		}
	}

	// CLOSED: best ending city + cost to return to city 0
	ans := math.MaxInt64
	allVisited := full - 1
	for i := 0; i < n; i++ {
		if dp[allVisited][i] == math.MaxInt64 {
			continue
		}
		cost := dp[allVisited][i] + dist[i][0]
		if cost < ans {
			ans = cost
		}
	}
	return ans
}
