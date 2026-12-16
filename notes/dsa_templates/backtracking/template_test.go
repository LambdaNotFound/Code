package backtracking

import "fmt"

func ExampleSubsetsWithDup() {
	fmt.Println(SubsetsWithDup([]int{2, 1, 2}))
	// Output: [[] [1] [1 2] [1 2 2] [2] [2 2]]
}

func ExamplePermuteUnique() {
	fmt.Println(PermuteUnique([]int{1, 2, 1}))
	// Output: [[1 1 2] [1 2 1] [2 1 1]]
}

func ExampleCombinationSum() {
	fmt.Println(CombinationSum([]int{2, 3, 6, 7}, 7))
	// Output: [[2 2 3] [7]]
}

func ExampleExist() {
	board := func() [][]byte {
		return [][]byte{[]byte("ABCE"), []byte("SFCS"), []byte("ADEE")}
	}
	fmt.Println(Exist(board(), "ABCCED"), Exist(board(), "SEE"), Exist(board(), "ABCB"))
	// Output: true true false
}

func ExampleTotalNQueens() {
	fmt.Println(TotalNQueens(4), TotalNQueens(8))
	// Output: 2 92
}
