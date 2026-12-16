package dp

import (
	"fmt"
	"strings"
)

func ExampleDecodeWays() {
	fmt.Println(DecodeWays("12"), DecodeWays("226"), DecodeWays("06"), DecodeWays("11106"), DecodeWays("10"))
	// Output: 2 3 0 2 1
}

func ExampleMaxSubArray() {
	fmt.Println(MaxSubArray([]int{-2, 1, -3, 4, -1, 2, 1, -5, 4}), MaxSubArray([]int{-1}), MaxSubArray([]int{5, 4, -1, 7, 8}))
	// Output: 6 -1 23
}

func ExampleMaxProduct() {
	fmt.Println(MaxProduct([]int{2, 3, -2, 4}), MaxProduct([]int{-2, 0, -1}), MaxProduct([]int{-2, 3, -4}))
	// Output: 6 0 24
}

func ExampleWordBreak() {
	fmt.Println(WordBreak("leetcode", []string{"leet", "code"}))
	fmt.Println(WordBreak("catsandog", []string{"cats", "dog", "sand", "and", "cat"}))
	fmt.Println(WordBreak(strings.Repeat("a", 300)+"b", []string{"a", "aa", "aaa"}))
	// Output:
	// true
	// false
	// false
}
