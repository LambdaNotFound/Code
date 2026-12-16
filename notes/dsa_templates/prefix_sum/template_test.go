package prefixsum

import "fmt"

func ExampleNumArray() {
	a := NewNumArray([]int{-2, 0, 3, -5, 2, -1})
	fmt.Println(a.SumRange(0, 2), a.SumRange(2, 5), a.SumRange(0, 5))
	// Output: 1 -1 -3
}

func ExampleNumMatrix() {
	m := NewNumMatrix([][]int{
		{3, 0, 1, 4, 2},
		{5, 6, 3, 2, 1},
		{1, 2, 0, 1, 5},
		{4, 1, 0, 1, 7},
		{1, 0, 3, 0, 5},
	})
	fmt.Println(m.SumRegion(2, 1, 4, 3), m.SumRegion(1, 1, 2, 2), m.SumRegion(1, 2, 2, 4))
	// Output: 8 11 12
}

func ExampleSubarraySum() {
	fmt.Println(SubarraySum([]int{1, 1, 1}, 2), SubarraySum([]int{1, 2, 3}, 3), SubarraySum([]int{1, -1, 0}, 0))
	// Output: 2 2 3
}

func ExampleFindMaxLength() {
	fmt.Println(FindMaxLength([]int{0, 1}), FindMaxLength([]int{0, 1, 0}), FindMaxLength([]int{0, 1, 1, 1, 1, 1, 0, 0, 0}))
	// Output: 2 2 6
}

func ExampleProductExceptSelf() {
	fmt.Println(ProductExceptSelf([]int{1, 2, 3, 4}), ProductExceptSelf([]int{-1, 1, 0, -3, 3}))
	// Output: [24 12 8 6] [0 0 9 0 0]
}

func ExampleRangeAdd() {
	fmt.Println(RangeAdd(5, [][]int{{1, 3, 2}, {2, 4, 3}, {0, 2, -2}}))
	// Output: [-2 0 3 5 3]
}
