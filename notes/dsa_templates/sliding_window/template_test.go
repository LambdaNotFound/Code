package slidingwindow

import "fmt"

func ExampleLongestKDistinct() {
	fmt.Println(LongestKDistinct("eceba", 2), LongestKDistinct("aa", 1), LongestKDistinct("abc", 0))
	// Output: 3 2 0
}

func ExampleMinSubArrayLen() {
	fmt.Println(MinSubArrayLen(7, []int{2, 3, 1, 2, 4, 3}), MinSubArrayLen(4, []int{1, 4, 4}), MinSubArrayLen(11, []int{1, 1, 1, 1}))
	// Output: 2 1 0
}

func ExampleMinWindow() {
	fmt.Printf("%q %q %q\n", MinWindow("ADOBECODEBANC", "ABC"), MinWindow("a", "a"), MinWindow("a", "aa"))
	// Output: "BANC" "a" ""
}

func ExampleFindAnagrams() {
	fmt.Println(FindAnagrams("cbaebabacd", "abc"), FindAnagrams("abab", "ab"), FindAnagrams("a", "ab"))
	// Output: [0 6] [0 1 2] []
}
