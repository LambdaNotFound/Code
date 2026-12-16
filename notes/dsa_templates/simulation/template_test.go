package simulation

import "fmt"

// source returns a read4 that serves data four bytes at a time.
func source(data string) func([]byte) int {
	pos := 0
	return func(buf4 []byte) int {
		n := copy(buf4, data[pos:])
		pos += n
		return n
	}
}

func ExampleReader() {
	r := NewReader(source("abcdefghij"))
	buf := make([]byte, 16)
	for _, n := range []int{1, 2, 10, 1} {
		k := r.Read(buf, n)
		fmt.Printf("%d %q\n", k, buf[:k])
	}
	// Output:
	// 1 "a"
	// 2 "bc"
	// 7 "defghij"
	// 0 ""
}

func ExampleGameOfLife() {
	board := [][]int{{0, 1, 0}, {0, 0, 1}, {1, 1, 1}, {0, 0, 0}}
	GameOfLife(board)
	fmt.Println(board)
	// Output: [[0 0 0] [1 0 1] [0 1 1] [0 1 0]]
}

func ExampleIsRobotBounded() {
	fmt.Println(IsRobotBounded("GGLLGG"), IsRobotBounded("GG"), IsRobotBounded("GL"))
	// Output: true false true
}
