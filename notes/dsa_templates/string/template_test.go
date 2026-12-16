package string

import "fmt"

func ExampleLongestPalindrome() {
	fmt.Println(LongestPalindrome("babad"), LongestPalindrome("cbbd"), LongestPalindrome("a"))
	// Output: bab bb a
}

func ExampleValidPalindrome() {
	fmt.Println(ValidPalindrome("aba"), ValidPalindrome("abca"), ValidPalindrome("abc"), ValidPalindrome("deeee"))
	// Output: true true false true
}

func ExampleAddStrings() {
	fmt.Println(AddStrings("11", "123", 10), AddStrings("456", "77", 10), AddStrings("0", "0", 10))
	fmt.Println(AddStrings("11", "1", 2), AddStrings("1010", "1011", 2))
	// Output:
	// 134 533 0
	// 100 10101
}

func ExampleMyAtoi() {
	for _, s := range []string{"42", "   -042", "1337c0d3", "0-1", "words and 987", "-91283472332", "2147483648", "+-12", ""} {
		fmt.Print(MyAtoi(s), " ")
	}
	fmt.Println()
	// Output: 42 -42 1337 0 0 -2147483648 2147483647 0 0
}

func ExampleCompress() {
	for _, s := range []string{"aabbccc", "a", "abbbbbbbbbbbb"} {
		chars := []byte(s)
		n := Compress(chars)
		fmt.Print(n, " ", string(chars[:n]), "; ")
	}
	fmt.Println()
	// Output: 6 a2b2c3; 1 a; 4 ab12;
}

func ExampleLargestNumber() {
	fmt.Println(LargestNumber([]int{10, 2}), LargestNumber([]int{3, 30, 34, 5, 9}), LargestNumber([]int{0, 0}))
	// Output: 210 9534330 0
}
