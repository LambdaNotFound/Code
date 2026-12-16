package bitmask

import (
	"fmt"
	"slices"
)

func ExampleShortestTour() {
	dist := [][]int{
		{0, 10, 15, 20},
		{10, 0, 35, 25},
		{15, 35, 0, 30},
		{20, 25, 30, 0},
	}
	fmt.Println(ShortestTour(dist))
	// Output: 80
}

func ExampleCanPartitionKSubsets() {
	fmt.Println(CanPartitionKSubsets([]int{4, 3, 2, 3, 5, 2, 1}, 4), CanPartitionKSubsets([]int{1, 2, 3, 4}, 3))
	// Output: true false
}

func ExampleSubmasks() {
	for _, sub := range slices.Collect(Submasks(0b1011)) {
		fmt.Printf("%04b ", sub)
	}
	fmt.Println()
	// Output: 1011 1010 1001 1000 0011 0010 0001
}
