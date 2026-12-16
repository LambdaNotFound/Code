package hashtable

import "fmt"

func ExampleTwoSum() {
	fmt.Println(TwoSum([]int{2, 7, 11, 15}, 9))
	fmt.Println(TwoSum([]int{3, 3}, 6))
	fmt.Println(TwoSum([]int{3}, 6))
	// Output:
	// 0 1 true
	// 0 1 true
	// 0 0 false
}

func ExampleGroupAnagrams() {
	fmt.Println(GroupAnagrams([]string{"eat", "tea", "tan", "ate", "nat", "bat"}))
	// Output: [[eat tea ate] [tan nat] [bat]]
}

func ExampleLongestConsecutive() {
	fmt.Println(LongestConsecutive([]int{100, 4, 200, 1, 3, 2}), LongestConsecutive(nil))
	// Output: 4 0
}

func ExampleCanConstruct() {
	fmt.Println(CanConstruct("aa", "aab"), CanConstruct("aa", "ab"))
	// Output: true false
}
