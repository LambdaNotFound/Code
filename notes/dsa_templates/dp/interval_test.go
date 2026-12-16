package dp

import "fmt"

func ExampleCountSubstrings() {
	fmt.Println(CountSubstrings("abc"), CountSubstrings("aaa"))
	// Output: 3 6
}

func ExampleLongestPalindromeSubseq() {
	fmt.Println(LongestPalindromeSubseq("bbbab"), LongestPalindromeSubseq("cbbd"), LongestPalindromeSubseq("a"))
	// Output: 4 2 1
}

func ExampleMaxCoins() {
	fmt.Println(MaxCoins([]int{3, 1, 5, 8}), MaxCoins([]int{1, 5}))
	// Output: 167 10
}
