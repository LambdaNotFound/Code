package dp

import "fmt"

func ExampleLongestCommonSubsequence() {
	fmt.Println(LongestCommonSubsequence("abcde", "ace"), LongestCommonSubsequence("abc", "def"))
	fmt.Printf("%q %q\n", LCSString("abcde", "ace"), LCSString("abc", "def"))
	// Output:
	// 3 0
	// "ace" ""
}

func ExampleMinDistance() {
	fmt.Println(MinDistance("horse", "ros"), MinDistance("intention", "execution"), MinDistance("", "a"), MinDistance("abc", "abc"))
	// Output: 3 5 1 0
}

func ExampleIsMatch() {
	fmt.Println(IsMatch("aa", "a"), IsMatch("aa", "*"), IsMatch("cb", "?a"), IsMatch("adceb", "*a*b"), IsMatch("acdcb", "a*c?b"), IsMatch("", "**"))
	// Output: false true false true false true
}

func ExampleLengthOfLIS() {
	fmt.Println(LengthOfLIS([]int{10, 9, 2, 5, 3, 7, 101, 18}), LengthOfLIS([]int{0, 1, 0, 3, 2, 3}), LengthOfLIS([]int{7, 7, 7}))
	// Output: 4 4 1
}
