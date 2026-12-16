package dfs

import "fmt"

func ExampleNumIslands() {
	grid := [][]byte{
		[]byte("11000"),
		[]byte("11000"),
		[]byte("00100"),
		[]byte("00011"),
	}
	fmt.Println(NumIslands(grid))
	// Output: 3
}

func ExampleMaxAreaOfIsland() {
	grid := [][]int{
		{0, 1, 1, 0},
		{0, 1, 0, 0},
		{1, 0, 1, 1},
	}
	fmt.Println(MaxAreaOfIsland(grid))
	// Output: 3
}

func ExampleCountComponents() {
	fmt.Println(CountComponents(5, [][]int{{0, 1}, {1, 2}, {3, 4}}))
	fmt.Println(CountComponents(4, nil))
	// Output:
	// 2
	// 4
}
