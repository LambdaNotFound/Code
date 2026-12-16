package trie

import (
	"fmt"
	"slices"
)

func ExampleTrie() {
	var t Trie
	for _, w := range []string{"apple", "app", "apply", "bat"} {
		t.Insert(w)
	}
	fmt.Println(t.Search("app"), t.Search("ap"), t.StartsWith("ap"), t.StartsWith("c"))
	fmt.Println(t.CountPrefix("app"), t.CountPrefix("b"), t.CountPrefix(""), t.CountPrefix("x"))
	// Output:
	// true false true false
	// 3 1 4 0
}

func ExampleTrie_Match() {
	var t Trie
	for _, w := range []string{"bad", "dad", "mad"} {
		t.Insert(w)
	}
	fmt.Println(t.Match("pad"), t.Match("bad"), t.Match(".ad"), t.Match("b.."), t.Match("b."))
	// Output: false true true true false
}

func ExampleFindWords() {
	board := [][]byte{
		[]byte("oaan"),
		[]byte("etae"),
		[]byte("ihkr"),
		[]byte("iflv"),
	}
	found := FindWords(board, []string{"oath", "pea", "eat", "rain"})
	slices.Sort(found)
	fmt.Println(found, FindWords([][]byte{[]byte("ab"), []byte("cd")}, []string{"abcb"}))
	// Output: [eat oath] []
}

func ExampleFindMaximumXOR() {
	fmt.Println(FindMaximumXOR([]int{3, 10, 5, 25, 2, 8}))
	fmt.Println(FindMaximumXOR([]int{14, 70, 53, 83, 49, 91, 36, 80, 92, 51, 66, 70}))
	// Output:
	// 28
	// 127
}
