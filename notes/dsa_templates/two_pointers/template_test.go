package twopointers

import "fmt"

func ExamplePairWithSum() {
	fmt.Println(PairWithSum([]int{2, 7, 11, 15}, 9))
	fmt.Println(PairWithSum([]int{1, 2}, 7))
	// Output:
	// 0 1 true
	// 0 0 false
}

func ExampleThreeSum() {
	fmt.Println(ThreeSum([]int{-1, 0, 1, 2, -1, -4}))
	// Output: [[-1 -1 2] [-1 0 1]]
}

func ExampleRemoveDuplicates() {
	nums := []int{1, 1, 1, 2, 2, 3}
	n := RemoveDuplicates(nums, 2)
	fmt.Println(nums[:n])
	// Output: [1 1 2 2 3]
}

func ExampleSortColors() {
	nums := []int{2, 0, 2, 1, 1, 0}
	SortColors(nums)
	fmt.Println(nums)
	// Output: [0 0 1 1 2 2]
}

func ExampleIsSubsequence() {
	fmt.Println(IsSubsequence("abc", "ahbgdc"), IsSubsequence("axc", "ahbgdc"))
	// Output: true false
}
