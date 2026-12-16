package greedy

import "fmt"

func ExampleCanJump() {
	fmt.Println(CanJump([]int{2, 3, 1, 1, 4}), CanJump([]int{3, 2, 1, 0, 4}))
	// Output: true false
}

func ExampleJump() {
	fmt.Println(Jump([]int{2, 3, 1, 1, 4}), Jump([]int{0}))
	// Output: 2 0
}

func ExampleCanCompleteCircuit() {
	fmt.Println(CanCompleteCircuit([]int{1, 2, 3, 4, 5}, []int{3, 4, 5, 1, 2}))
	fmt.Println(CanCompleteCircuit([]int{2, 3, 4}, []int{3, 4, 3}))
	// Output:
	// 3
	// -1
}

func ExampleEraseOverlapIntervals() {
	fmt.Println(EraseOverlapIntervals([][]int{{1, 2}, {2, 3}, {3, 4}, {1, 3}}))
	fmt.Println(EraseOverlapIntervals([][]int{{1, 2}, {1, 2}, {1, 2}}))
	// Output:
	// 1
	// 2
}

func ExampleScheduleCourse() {
	fmt.Println(ScheduleCourse([][]int{{100, 200}, {200, 1300}, {1000, 1250}, {2000, 3200}}))
	// Output: 3
}
