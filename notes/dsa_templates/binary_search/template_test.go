package binarysearch

import "fmt"

func ExampleLowerBound() {
	nums := []int{1, 3, 3, 5}
	fmt.Println(LowerBound(nums, 3), LowerBound(nums, 4), LowerBound(nums, 9))
	// Output: 1 3 4
}

func ExampleFirstTrue() {
	// 875 Koko Eating Bananas: the slowest speed that finishes within h hours.
	piles, h := []int{3, 6, 7, 11}, 8
	canFinish := func(speed int) bool {
		hours := 0
		for _, p := range piles {
			hours += (p + speed - 1) / speed
		}
		return hours <= h
	}
	fmt.Println(FirstTrue(1, 11, canFinish))
	// Output: 4
}

func ExampleSearchRotated() {
	nums := []int{4, 5, 6, 7, 0, 1, 2}
	fmt.Println(SearchRotated(nums, 0), SearchRotated(nums, 3))
	// Output: 4 -1
}

func ExampleFindMinRotated() {
	fmt.Println(FindMinRotated([]int{3, 4, 5, 1, 2}), FindMinRotated([]int{11, 13, 15, 17}))
	// Output: 1 11
}
