package monoqueue

import "fmt"

func ExampleMaxSlidingWindow() {
	fmt.Println(MaxSlidingWindow([]int{1, 3, -1, -3, 5, 3, 6, 7}, 3))
	fmt.Println(MaxSlidingWindow([]int{1}, 1))
	// Output:
	// [3 3 5 5 6 7]
	// [1]
}

func ExampleLongestSubarray() {
	fmt.Println(LongestSubarray([]int{8, 2, 4, 7}, 4))
	fmt.Println(LongestSubarray([]int{10, 1, 2, 4, 7, 2}, 5))
	fmt.Println(LongestSubarray([]int{4, 2, 2, 2, 4, 4, 2, 2}, 0))
	// Output:
	// 2
	// 4
	// 3
}

func ExampleShortestSubarray() {
	fmt.Println(ShortestSubarray([]int{1}, 1))
	fmt.Println(ShortestSubarray([]int{1, 2}, 4))
	fmt.Println(ShortestSubarray([]int{2, -1, 2}, 3))
	fmt.Println(ShortestSubarray([]int{1, 1, 1, 1, 1, 10}, 11))
	// Output:
	// 1
	// -1
	// 3
	// 2
}
