package unionfind

import "fmt"

func ExampleDSU() {
	d := NewDSU(5)
	fmt.Println(d.Union(0, 1), d.Union(1, 2), d.Union(0, 2), d.Union(3, 4))
	fmt.Println(d.Count(), d.Size(2), d.Size(4), d.Find(0) == d.Find(2), d.Find(0) == d.Find(3))
	// Output:
	// true true false true
	// 2 3 2 true false
}

func ExampleMapDSU() {
	d := NewMapDSU[string]()
	d.Union("alice@x", "alice@y")
	d.Union("bob@x", "bob@y")
	fmt.Println(d.Union("alice@y", "alice@x"), d.Count(), d.Find("carol") == "carol", d.Count())
	// Output: false 2 true 3
}

func ExampleValidTree() {
	fmt.Println(ValidTree(5, [][]int{{0, 1}, {0, 2}, {0, 3}, {1, 4}}))
	fmt.Println(ValidTree(5, [][]int{{0, 1}, {1, 2}, {2, 3}, {1, 3}, {1, 4}}))
	fmt.Println(ValidTree(4, [][]int{{0, 1}, {2, 3}}))
	// Output:
	// true
	// false
	// false
}

func ExampleFindRedundantConnection() {
	fmt.Println(FindRedundantConnection([][]int{{1, 2}, {1, 3}, {2, 3}}))
	fmt.Println(FindRedundantConnection([][]int{{1, 2}, {2, 3}, {3, 4}, {1, 4}, {1, 5}}))
	// Output:
	// [2 3]
	// [1 4]
}

func ExampleCalcEquation() {
	eqs := [][]string{{"a", "b"}, {"b", "c"}}
	queries := [][]string{{"a", "c"}, {"b", "a"}, {"a", "e"}, {"a", "a"}, {"x", "x"}}
	fmt.Println(CalcEquation(eqs, []float64{2, 3}, queries))
	// Output: [6 0.5 -1 1 -1]
}
