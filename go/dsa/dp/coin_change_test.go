package dp

import (
	"math/rand/v2"
	"testing"

	"github.com/stretchr/testify/assert"
)

var coinChangeFuncs = map[string]func([]int, int) int{
	"tabulation":  coinChange,
	"1d":          coinChange1DDP,
	"2d":          coinChange2DDP,
	"memoization": coinChangeRecursionMemoization,
	"naive":       coinChangeNaive,
}

func Test_coinChange(t *testing.T) {
	testCases := []struct {
		name     string
		coins    []int
		amount   int
		expected int
	}{
		{"case 1", []int{1, 2, 5}, 11, 3},
		{"case 2", []int{2}, 3, -1},
		{"case 3", []int{1}, 0, 0},
		{name: "exact_coin", coins: []int{5}, amount: 5, expected: 1},
		{name: "multiple_ways_pick_min", coins: []int{1, 3, 4}, amount: 6, expected: 2},
		{name: "large_coin_only", coins: []int{10}, amount: 3, expected: -1},
		{name: "single_coin_many", coins: []int{2}, amount: 10, expected: 5},
		{name: "greedy_fails", coins: []int{1, 5, 6, 9}, amount: 11, expected: 2}, // 5+6, not 9+1+1
	}

	for name, fewest := range coinChangeFuncs {
		for _, tc := range testCases {
			t.Run(name+"/"+tc.name, func(t *testing.T) {
				assert.Equal(t, tc.expected, fewest(tc.coins, tc.amount))
			})
		}
	}
}

func Test_coinChange_versionsAgree(t *testing.T) {
	r := rand.New(rand.NewPCG(322, 0))
	for trial := 0; trial < 200; trial++ {
		coins := r.Perm(10)[:1+r.IntN(3)]
		for i := range coins {
			coins[i] += 2 // 2..11, so some amounts can't be made
		}
		amount := r.IntN(25) // small enough for the naive version
		want := coinChangeNaive(coins, amount)
		for name, fewest := range coinChangeFuncs {
			assert.Equal(t, want, fewest(coins, amount), "%s: %v amount=%d", name, coins, amount)
		}
	}
}

func Test_coinChange_largestAmount(t *testing.T) {
	// LeetCode's largest amount, 10⁴, with 12 coins; the naive version would never finish
	coins := []int{186, 419, 83, 408, 7, 13, 29, 31, 37, 41, 43, 47}
	want := coinChange(coins, 10_000)
	assert.Positive(t, want)
	for _, fewest := range []func([]int, int) int{coinChange1DDP, coinChange2DDP, coinChangeRecursionMemoization} {
		assert.Equal(t, want, fewest(coins, 10_000))
	}
}

var changeFuncs = map[string]func(int, []int) int{
	"tabulation":  change,
	"2d":          change2DDP,
	"memoization": changeRecursionMemoization,
	"naive":       changeNaive,
}

func Test_change(t *testing.T) {
	tests := []struct {
		name     string
		amount   int
		coins    []int
		expected int
	}{
		{name: "example1", amount: 5, coins: []int{1, 2, 5}, expected: 4},
		{name: "example2", amount: 3, coins: []int{2}, expected: 0},
		{name: "example3", amount: 10, coins: []int{10}, expected: 1},
		{name: "zero_amount", amount: 0, coins: []int{1, 2, 3}, expected: 1},
		{name: "single_coin_exact", amount: 4, coins: []int{2}, expected: 1},
		{name: "many_ways", amount: 4, coins: []int{1, 2, 3}, expected: 4},
		{name: "no_way", amount: 5, coins: []int{2, 4}, expected: 0},
	}

	for name, ways := range changeFuncs {
		for _, tt := range tests {
			t.Run(name+"/"+tt.name, func(t *testing.T) {
				assert.Equal(t, tt.expected, ways(tt.amount, tt.coins))
			})
		}
	}
}

func Test_change_versionsAgree(t *testing.T) {
	r := rand.New(rand.NewPCG(518, 0))
	for trial := 0; trial < 200; trial++ {
		coins := r.Perm(10)[:1+r.IntN(4)]
		for i := range coins {
			coins[i]++ // 1..10, distinct as LeetCode's are
		}
		amount := r.IntN(25)
		want := changeNaive(amount, coins)
		for name, ways := range changeFuncs {
			assert.Equal(t, want, ways(amount, coins), "%s: %v amount=%d", name, coins, amount)
		}
	}
}

func Test_change_largestAmount(t *testing.T) {
	// LeetCode's largest amount, 5000, with many coins: the tabulated and
	// memoized versions agree
	coins := make([]int, 0, 50)
	for c := 50; c <= 1000; c += 19 {
		coins = append(coins, c)
	}
	want := change(5000, coins)
	assert.Positive(t, want)
	assert.Equal(t, want, change2DDP(5000, coins))
	assert.Equal(t, want, changeRecursionMemoization(5000, coins))
}
