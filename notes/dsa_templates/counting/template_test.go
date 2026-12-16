package counting

import (
	"fmt"
	"slices"
)

func ExampleMajorityElement() {
	fmt.Println(MajorityElement([]int{2, 2, 1, 1, 1, 2, 2}))
	// Output: 2
}

func ExampleMajorityElements() {
	got := MajorityElements([]int{1, 1, 1, 3, 3, 2, 2, 2})
	slices.Sort(got)
	fmt.Println(got, MajorityElements([]int{3, 2, 3}), MajorityElements([]int{1, 2, 3}))
	// Output: [1 2] [3] []
}

func ExampleTopKFrequent() {
	fmt.Println(TopKFrequent([]int{1, 1, 1, 2, 2, 3}, 2))
	// Output: [1 2]
}
