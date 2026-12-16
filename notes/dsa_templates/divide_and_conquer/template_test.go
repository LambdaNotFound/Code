package divideandconquer

import "fmt"

func ExampleMergeSort() {
	fmt.Println(MergeSort([]int{5, 2, 3, 1}), MergeSort([]string{"pear", "apple", "fig"}))
	// Output: [1 2 3 5] [apple fig pear]
}

func ExampleQuickSort() {
	nums := []int{5, 1, 1, 2, 0, 0, 5, 5}
	QuickSort(nums)
	fmt.Println(nums)
	// Output: [0 0 1 1 2 5 5 5]
}

func ExampleQuickSelect() {
	nums := []int{3, 2, 3, 1, 2, 4, 5, 5, 6}
	k := 4 // 215: the 4th largest is index len-4 in ascending order
	fmt.Println(QuickSelect(nums, len(nums)-k))
	// Output: 4
}
