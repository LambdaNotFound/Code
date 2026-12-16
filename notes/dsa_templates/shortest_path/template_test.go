package shortestpath

import "fmt"

// show prints Inf as -1 so the expected output stays short.
func show(dist []int) []int {
	out := make([]int, len(dist))
	for i, d := range dist {
		out[i] = d
		if d == Inf {
			out[i] = -1
		}
	}
	return out
}

func ExampleDijkstra() {
	adj := [][]Edge{
		0: {{1, 4}, {2, 1}},
		1: {{3, 1}},
		2: {{1, 2}, {3, 5}},
		3: {},
		4: {}, // unreachable
	}
	fmt.Println(show(Dijkstra(adj, 0)))
	// Output: [0 3 1 4 -1]
}

func ExampleMinimumEffortPath() {
	fmt.Println(MinimumEffortPath([][]int{{1, 2, 2}, {3, 8, 2}, {5, 3, 5}}))
	fmt.Println(MinimumEffortPath([][]int{{1, 2, 3}, {3, 8, 4}, {5, 3, 5}}))
	fmt.Println(MinimumEffortPath([][]int{{7}}))
	// Output:
	// 2
	// 1
	// 0
}

func ExampleFindCheapestPrice() {
	flights := [][]int{{0, 1, 100}, {1, 2, 100}, {2, 0, 100}, {1, 3, 600}, {2, 3, 200}}
	fmt.Println(FindCheapestPrice(4, flights, 0, 3, 1))
	triangle := [][]int{{0, 1, 100}, {1, 2, 100}, {0, 2, 500}}
	fmt.Println(FindCheapestPrice(3, triangle, 0, 2, 1), FindCheapestPrice(3, triangle, 0, 2, 0))
	fmt.Println(FindCheapestPrice(3, [][]int{{0, 1, 5}}, 0, 2, 1))
	// Output:
	// 700
	// 200 500
	// -1
}

func ExampleZeroOneBFS() {
	adj := [][]Edge{
		0: {{1, 1}, {2, 0}},
		1: {{3, 1}},
		2: {{1, 0}, {3, 1}},
		3: {},
	}
	fmt.Println(show(ZeroOneBFS(adj, 0)))
	// Output: [0 0 0 1]
}
