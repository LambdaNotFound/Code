package graph

import "fmt"

func ExampleBuildAdjacency() {
	edges := [][]int{{0, 1}, {1, 2}}
	fmt.Println(BuildAdjacency(3, edges, false), BuildAdjacency(3, edges, true))
	// Output: [[1] [0 2] [1]] [[1] [2] []]
}

func ExampleIsBipartite() {
	square := [][]int{{1, 3}, {0, 2}, {1, 3}, {0, 2}}
	triangle := BuildAdjacency(3, [][]int{{0, 1}, {1, 2}, {2, 0}}, false)
	fmt.Println(IsBipartite(square), IsBipartite(triangle))
	// Output: true false
}

func ExampleCloneGraph() {
	// 133's example: a 4-cycle 1-2-3-4-1.
	n := []*Node{{Val: 1}, {Val: 2}, {Val: 3}, {Val: 4}}
	for i := range n {
		n[i].Neighbors = []*Node{n[(i+1)%4], n[(i+3)%4]}
	}
	c := CloneGraph(n[0])
	fmt.Println(c != n[0], c.Val, c.Neighbors[0].Val, c.Neighbors[1].Val)
	fmt.Println(c.Neighbors[0].Neighbors[1] == c) // the cycle closes on the clone
	// Output:
	// true 1 2 4
	// true
}
