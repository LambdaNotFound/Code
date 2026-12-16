package design

import "fmt"

func ExampleLRUCache() {
	c := NewLRUCache(2)
	c.Put(1, 1)
	c.Put(2, 2)
	fmt.Println(c.Get(1)) // 1 is now most recent
	c.Put(3, 3)           // evicts 2
	fmt.Println(c.Get(2))
	c.Put(4, 4) // evicts 1
	fmt.Println(c.Get(1), c.Get(3), c.Get(4))
	// Output:
	// 1
	// -1
	// -1 3 4
}

func ExampleRandomizedSet() {
	s := NewRandomizedSet()
	fmt.Println(s.Insert(1), s.Remove(2), s.Insert(2), s.Insert(2))
	fmt.Println(s.Remove(1), s.GetRandom()) // only 2 is left
	fmt.Println(s.Remove(2), s.Insert(3), s.GetRandom())
	// Output:
	// true false true false
	// true 2
	// true true 3
}

func ExampleTimeMap() {
	m := NewTimeMap()
	m.Set("foo", "bar", 1)
	m.Set("foo", "bar2", 4)
	fmt.Printf("%q %q %q %q\n", m.Get("foo", 0), m.Get("foo", 3), m.Get("foo", 4), m.Get("foo", 9))
	// Output: "" "bar" "bar2" "bar2"
}
