package orderedset

import "fmt"

func ExampleMultiset() {
	var m Multiset[int]
	for _, x := range []int{5, 1, 3, 3, 9} {
		m.Add(x)
	}
	fmt.Println(m.Min(), m.Max(), m.Len())
	fmt.Println(m.Floor(4))
	fmt.Println(m.Ceiling(4))
	fmt.Println(m.Floor(0))
	fmt.Println(m.Remove(3), m.Remove(4), m.Len())
	// Output:
	// 1 9 5
	// 3 true
	// 5 true
	// 0 false
	// true false 4
}

func ExampleContainsNearbyAlmostDuplicate() {
	fmt.Println(ContainsNearbyAlmostDuplicate([]int{1, 2, 3, 1}, 3, 0))
	fmt.Println(ContainsNearbyAlmostDuplicate([]int{1, 5, 9, 1, 5, 9}, 2, 3))
	// Output:
	// true
	// false
}

func ExampleLongestSubarray() {
	fmt.Println(LongestSubarray([]int{8, 2, 4, 7}, 4), LongestSubarray([]int{10, 1, 2, 4, 7, 2}, 5))
	// Output: 2 4
}

func ExampleMyCalendar() {
	var c MyCalendar
	fmt.Println(c.Book(10, 20), c.Book(15, 25), c.Book(20, 30), c.Book(5, 10), c.Book(5, 11))
	// Output: true false true true false
}
