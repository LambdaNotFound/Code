package dp

import "fmt"

func ExampleUniquePathsWithObstacles() {
	fmt.Println(UniquePathsWithObstacles([][]int{{0, 0, 0}, {0, 1, 0}, {0, 0, 0}}))
	fmt.Println(UniquePathsWithObstacles([][]int{{0, 1}, {0, 0}}), UniquePathsWithObstacles([][]int{{1}}))
	// Output:
	// 2
	// 1 0
}

func ExampleMinPathSum() {
	fmt.Println(MinPathSum([][]int{{1, 3, 1}, {1, 5, 1}, {4, 2, 1}}), MinPathSum([][]int{{1, 2, 3}, {4, 5, 6}}))
	// Output: 7 12
}

func ExampleMaximalSquare() {
	m := [][]byte{[]byte("10100"), []byte("10111"), []byte("11111"), []byte("10010")}
	fmt.Println(MaximalSquare(m), MaximalSquare([][]byte{[]byte("01"), []byte("10")}), MaximalSquare([][]byte{[]byte("0")}))
	// Output: 4 1 0
}
