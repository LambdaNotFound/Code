package bfs

import "fmt"

func ExampleShortestPathGrid() {
	fmt.Println(ShortestPathGrid([][]int{{0, 0, 0}, {1, 1, 0}, {1, 1, 0}}))
	fmt.Println(ShortestPathGrid([][]int{{0, 1}, {1, 0}}))
	// Output:
	// 4
	// -1
}

func ExampleMultiSourceDistances() {
	fmt.Println(MultiSourceDistances([][]int{{0, 0, 0}, {0, 1, 0}, {1, 1, 1}}))
	// Output: [[0 0 0] [0 1 0] [1 2 1]]
}

func ExampleShortestPath() {
	// Fewest +1 or ×2 moves from 0 to 10: 0 → 1 → 2 → 4 → 5 → 10.
	next := func(x int) []int { return []int{x + 1, x * 2} }
	fmt.Println(ShortestPath(0, func(x int) bool { return x == 10 }, next))
	// Output: 5
}

// ladder returns word-ladder neighbors: words in dict one letter away.
func ladder(dict ...string) func(string) []string {
	words := map[string]bool{}
	for _, w := range dict {
		words[w] = true
	}
	return func(w string) []string {
		var out []string
		b := []byte(w)
		for i, orig := range b {
			for ch := byte('a'); ch <= 'z'; ch++ {
				b[i] = ch
				if ch != orig && words[string(b)] {
					out = append(out, string(b))
				}
			}
			b[i] = orig
		}
		return out
	}
}

func ExampleBidirectionalBFS() {
	next := ladder("hot", "dot", "dog", "lot", "log", "cog")
	fmt.Println(BidirectionalBFS("hit", "cog", next)) // 127 counts words: moves + 1
	fmt.Println(BidirectionalBFS("hit", "cog", ladder("hot", "dot", "lot")))
	// Output:
	// 4
	// -1
}
