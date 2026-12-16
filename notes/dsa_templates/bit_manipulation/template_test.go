package bitmanipulation

import "fmt"

func ExampleHammingWeight() {
	fmt.Println(HammingWeight(0b1011), HammingWeight(0xFFFFFFFD))
	// Output: 3 31
}

func ExampleCountBits() {
	fmt.Println(CountBits(5))
	// Output: [0 1 1 2 1 2]
}

func ExampleMissingNumber() {
	fmt.Println(MissingNumber([]int{3, 0, 1}), MissingNumber([]int{9, 6, 4, 2, 3, 5, 7, 0, 1}))
	// Output: 2 8
}

func ExampleReverseBits() {
	fmt.Println(ReverseBits(0b00000010100101000001111010011100))
	// Output: 964176192
}

func ExampleGetSum() {
	fmt.Println(GetSum(2, 3), GetSum(-2, 3), GetSum(-5, -7))
	// Output: 5 1 -12
}

func ExampleLowestSetBit() {
	fmt.Println(LowestSetBit(12), LowestSetBit(7))
	// Output: 4 1
}
