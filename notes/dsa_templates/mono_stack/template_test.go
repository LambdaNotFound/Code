package monostack

import "fmt"

func ExampleNextGreater() {
	temps := []int{73, 74, 75, 71, 69, 72, 76, 73}
	next := NextGreater(temps)
	wait := make([]int, len(temps)) // 739: days until a warmer one, 0 if none
	for i, j := range next {
		if j >= 0 {
			wait[i] = j - i
		}
	}
	fmt.Println(next)
	fmt.Println(wait)
	// Output:
	// [1 2 6 5 5 6 -1 -1]
	// [1 1 4 2 1 1 0 0]
}

func ExampleLargestRectangle() {
	fmt.Println(LargestRectangle([]int{2, 1, 5, 6, 2, 3}), LargestRectangle([]int{2, 4}))
	// Output: 10 4
}

func ExampleTrap() {
	fmt.Println(Trap([]int{0, 1, 0, 2, 1, 0, 1, 3, 2, 1, 2, 1}), Trap([]int{4, 2, 0, 3, 2, 5}))
	// Output: 6 9
}

func ExampleRemoveDuplicateLetters() {
	fmt.Println(RemoveDuplicateLetters("bcabc"), RemoveDuplicateLetters("cbacdcbc"))
	// Output: abc acdb
}
