package dp

import "fmt"

func ExampleRob() {
	fmt.Println(Rob([]int{2, 7, 9, 3, 1}), Rob(nil))
	// Output: 12 0
}

func ExampleCoinChange() {
	fmt.Println(CoinChange([]int{1, 2, 5}, 11), CoinChange([]int{2}, 3), CoinChange([]int{1}, 0))
	// Output: 3 -1 0
}

func ExampleCountCombinations() {
	fmt.Println(CountCombinations([]int{1, 2, 5}, 5))
	// Output: 4
}

func ExampleCanPartition() {
	fmt.Println(CanPartition([]int{1, 5, 11, 5}), CanPartition([]int{1, 2, 3, 5}))
	// Output: true false
}

func ExampleLongestCommonSubsequence() {
	fmt.Println(LongestCommonSubsequence("abcde", "ace"), LongestCommonSubsequence("abc", "def"))
	// Output: 3 0
}

func ExampleCountSubstrings() {
	fmt.Println(CountSubstrings("abc"), CountSubstrings("aaa"))
	// Output: 3 6
}

func ExampleLengthOfLIS() {
	fmt.Println(LengthOfLIS([]int{10, 9, 2, 5, 3, 7, 101, 18}), LengthOfLIS([]int{7, 7, 7}))
	// Output: 4 1
}
