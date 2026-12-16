package memoization

import (
	"fmt"
	"strings"
)

func ExampleMemo() {
	fib := Memo(func(self func(int) int, n int) int {
		if n < 2 {
			return n
		}
		return self(n-1) + self(n-2)
	})
	fmt.Println(fib(90))
	// Output: 2880067194370816120
}

func ExampleClimbStairs() {
	fmt.Println(ClimbStairs(2), ClimbStairs(5), ClimbStairs(45))
	// Output: 2 8 1836311903
}

func ExampleWordBreak() {
	fmt.Println(WordBreak("leetcode", []string{"leet", "code"}))
	fmt.Println(WordBreak("catsandog", []string{"cats", "dog", "sand", "and", "cat"}))
	// Without the memo this input takes exponential time.
	fmt.Println(WordBreak(strings.Repeat("a", 200)+"b", []string{"a", "aa", "aaa", "aaaa"}))
	// Output:
	// true
	// false
	// false
}

func ExampleUniquePaths() {
	fmt.Println(UniquePaths(3, 7), UniquePaths(3, 2))
	// Output: 28 3
}
