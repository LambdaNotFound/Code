package heap

import "fmt"

func ExampleHeap() {
	h := NewHeap(func(a, b string) bool { return len(a) < len(b) }) // shortest first
	for _, w := range []string{"banana", "fig", "apple"} {
		h.Push(w)
	}
	fmt.Println(h.Pop(), h.Pop(), h.Pop())
	// Output: fig apple banana
}

func ExampleKthLargest() {
	fmt.Println(KthLargest([]int{3, 2, 1, 5, 6, 4}, 2), KthLargest([]int{3, 2, 3, 1, 2, 4, 5, 5, 6}, 4))
	// Output: 5 4
}

func ExampleMergeKSorted() {
	fmt.Println(MergeKSorted([][]int{{1, 4, 5}, {1, 3, 4}, {2, 6}, nil}))
	// Output: [1 1 2 3 4 4 5 6]
}

func ExampleMedianFinder() {
	m := NewMedianFinder()
	m.AddNum(1)
	m.AddNum(2)
	fmt.Println(m.FindMedian())
	m.AddNum(3)
	fmt.Println(m.FindMedian())
	// Output:
	// 1.5
	// 2
}
