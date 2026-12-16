// Package memoization holds top-down DP: a recursive function over a small
// state, with each state's answer cached the first time it is computed. Lines
// marked SLOT change from problem to problem.
package memoization

// Memo wraps a recursive function so each key is computed once. f receives
// self, the cached version of itself, and must recurse through it. The key
// can be any comparable type, such as an int, a [2]int or a struct.
func Memo[K comparable, V any](f func(self func(K) V, k K) V) func(K) V {
	cache := make(map[K]V)
	var self func(K) V
	self = func(k K) V {
		if v, ok := cache[k]; ok {
			return v
		}
		v := f(self, k)
		cache[k] = v
		return v
	}
	return self
}

// ClimbStairs counts the ways to climb n steps taking 1 or 2 at a time. A
// dense integer state gets a slice, not a map; 0 marks "not computed" because
// every real answer is at least 1. 70, 746, 509.
func ClimbStairs(n int) int {
	memo := make([]int, n+1)
	var ways func(i int) int
	ways = func(i int) int {
		if i <= 1 { // SLOT: base cases
			return 1
		}
		if memo[i] == 0 {
			memo[i] = ways(i-1) + ways(i-2) // SLOT: recurrence
		}
		return memo[i]
	}
	return ways(n)
}

// WordBreak reports whether s splits into dictionary words. The state is the
// start index; a boolean answer needs a third value for "unknown", so the
// memo is int8: 0 unknown, 1 true, -1 false. 139, 140, 472.
func WordBreak(s string, words []string) bool {
	dict := make(map[string]bool, len(words))
	for _, w := range words {
		dict[w] = true
	}
	memo := make([]int8, len(s))
	var can func(i int) bool
	can = func(i int) bool {
		if i == len(s) {
			return true
		}
		if memo[i] == 0 {
			memo[i] = -1
			for j := i + 1; j <= len(s); j++ {
				if dict[s[i:j]] && can(j) { // SLOT: transition
					memo[i] = 1
					break
				}
			}
		}
		return memo[i] == 1
	}
	return can(0)
}

// UniquePaths counts right/down paths across an m×n grid, a 2-D state keyed
// by [2]int through Memo. 62, 63, 64.
func UniquePaths(m, n int) int {
	paths := Memo(func(self func([2]int) int, at [2]int) int {
		r, c := at[0], at[1]
		if r == 0 || c == 0 {
			return 1
		}
		return self([2]int{r - 1, c}) + self([2]int{r, c - 1})
	})
	return paths([2]int{m - 1, n - 1})
}
