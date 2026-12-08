package memoization

import (
	"testing"

	"github.com/stretchr/testify/assert"
)

var climbStairsVersions = []struct {
	name string
	fn   func(int) int
}{
	{"climbStairs", climbStairs},
	{"climbStairsNaive", climbStairsNaive},
	{"climbStairsBottomUp", climbStairsBottomUp},
	{"climbStairsTwoVars", climbStairsTwoVars},
}

// naiveLimit keeps the exponential version quick: 2·ways(30) - 1 is about
// 2.7 × 10⁶ calls, against 3.7 × 10⁹ at LeetCode's n = 45.
const naiveLimit = 30

func Test_climbStairs(t *testing.T) {
	tests := []struct {
		name     string
		n        int
		expected int
	}{
		{"n_1", 1, 1},
		{"n_2", 2, 2},
		{"n_3", 3, 3},
		{"n_4", 4, 5},
		{"n_5", 5, 8},
		{"n_6", 6, 13},
		{"n_10", 10, 89},
		{"n_20", 20, 10946},
		{"n_45", 45, 1_836_311_903}, // LeetCode's largest; fits in a 32-bit int
	}

	for _, tc := range tests {
		t.Run(tc.name, func(t *testing.T) {
			for _, v := range climbStairsVersions {
				if v.name == "climbStairsNaive" && tc.n > naiveLimit {
					continue
				}
				assert.Equal(t, tc.expected, v.fn(tc.n), "%s(%d)", v.name, tc.n)
			}
		})
	}
}

func Test_climbStairs_matchesFibonacci(t *testing.T) {
	// ways(n) is the Fibonacci number F(n+1): 1, 1, 2, 3, 5, …
	fib := []int{1, 1}
	for len(fib) <= 45 {
		fib = append(fib, fib[len(fib)-1]+fib[len(fib)-2])
	}
	for n := 1; n <= 45; n++ { // LeetCode's 1 <= n <= 45
		for _, v := range climbStairsVersions {
			if v.name == "climbStairsNaive" && n > naiveLimit {
				continue
			}
			assert.Equal(t, fib[n], v.fn(n), "%s(%d)", v.name, n)
		}
	}
}
