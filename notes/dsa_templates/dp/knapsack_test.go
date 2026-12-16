package dp

import "fmt"

func ExampleKnapsack01() {
	fmt.Println(Knapsack01([]int{1, 3, 4, 5}, []int{1, 4, 5, 7}, 7))
	fmt.Println(Knapsack01([]int{5}, []int{10}, 4))
	// Output:
	// 9
	// 0
}

func ExampleCanPartition() {
	fmt.Println(CanPartition([]int{1, 5, 11, 5}), CanPartition([]int{1, 2, 3, 5}))
	// Output: true false
}

func ExampleFindTargetSumWays() {
	fmt.Println(FindTargetSumWays([]int{1, 1, 1, 1, 1}, 3), FindTargetSumWays([]int{1}, 1), FindTargetSumWays([]int{1}, 2))
	fmt.Println(FindTargetSumWays([]int{0, 0, 1}, 1), FindTargetSumWays([]int{1, 2}, -1))
	// Output:
	// 5 1 0
	// 4 1
}

func ExampleCoinChange() {
	fmt.Println(CoinChange([]int{1, 2, 5}, 11), CoinChange([]int{2}, 3), CoinChange([]int{1}, 0))
	// Output: 3 -1 0
}

func ExampleCountCombinations() {
	fmt.Println(CountCombinations([]int{1, 2, 5}, 5), CountCombinations([]int{2}, 3), CountOrderings([]int{1, 2, 3}, 4))
	// Output: 4 0 7
}
