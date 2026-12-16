package array

import "fmt"

func ExampleMerge() {
	fmt.Println(Merge([][]int{{8, 10}, {1, 3}, {2, 6}, {15, 18}}))
	// Output: [[1 6] [8 10] [15 18]]
}

func ExampleIntersect() {
	a := [][]int{{0, 2}, {5, 10}, {13, 23}, {24, 25}}
	b := [][]int{{1, 5}, {8, 12}, {15, 24}, {25, 26}}
	fmt.Println(Intersect(a, b))
	// Output: [[1 2] [5 5] [8 10] [15 23] [24 24] [25 25]]
}

func ExampleMaxOverlap() {
	fmt.Println(MaxOverlap([][]int{{0, 30}, {5, 10}, {15, 20}}))
	fmt.Println(MaxOverlap([][]int{{1, 5}, {5, 10}}))
	// Output:
	// 2
	// 1
}

func ExampleFirstMissingPositive() {
	fmt.Println(FirstMissingPositive([]int{3, 4, -1, 1}), FirstMissingPositive([]int{1, 2, 0}))
	// Output: 2 3
}

func ExampleRotate() {
	nums := []int{1, 2, 3, 4, 5, 6, 7}
	Rotate(nums, 3)
	fmt.Println(nums)
	// Output: [5 6 7 1 2 3 4]
}
