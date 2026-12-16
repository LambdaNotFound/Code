package matrix

import "fmt"

func ExampleSpiralOrder() {
	fmt.Println(SpiralOrder([][]int{{1, 2, 3, 4}, {5, 6, 7, 8}, {9, 10, 11, 12}}))
	fmt.Println(SpiralOrder([][]int{{1}, {2}, {3}}))
	// Output:
	// [1 2 3 4 8 12 11 10 9 5 6 7]
	// [1 2 3]
}

func ExampleRotate() {
	m := [][]int{{1, 2, 3}, {4, 5, 6}, {7, 8, 9}}
	Rotate(m)
	fmt.Println(m)
	// Output: [[7 4 1] [8 5 2] [9 6 3]]
}

func ExampleSetZeroes() {
	m := [][]int{{0, 1, 2, 0}, {3, 4, 5, 2}, {1, 3, 1, 5}}
	SetZeroes(m)
	fmt.Println(m)
	// Output: [[0 0 0 0] [0 4 5 0] [0 3 1 0]]
}

func ExampleSearchSorted() {
	m := [][]int{{1, 4, 7, 11}, {2, 5, 8, 12}, {3, 6, 9, 16}, {10, 13, 14, 17}}
	fmt.Println(SearchSorted(m, 5), SearchSorted(m, 15))
	// Output: true false
}
