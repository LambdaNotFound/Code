package topologicalsort

import "fmt"

// courses is 210's example 2, prerequisites [[1,0],[2,0],[3,1],[3,2]]
// flipped to [before, after].
var courses = [][]int{{0, 1}, {0, 2}, {1, 3}, {2, 3}}

func ExampleTopoSort() {
	fmt.Println(TopoSort(4, courses))
	fmt.Println(TopoSort(2, [][]int{{0, 1}, {1, 0}}) == nil)
	// Output:
	// [0 1 2 3]
	// true
}

func ExampleTopoSortDFS() {
	fmt.Println(TopoSortDFS(4, courses))
	fmt.Println(TopoSortDFS(3, [][]int{{0, 1}, {1, 2}, {2, 1}}))
	// Output:
	// [0 2 1 3] true
	// [] false
}

func ExampleFindMinHeightTrees() {
	fmt.Println(FindMinHeightTrees(4, [][]int{{1, 0}, {1, 2}, {1, 3}}))
	fmt.Println(FindMinHeightTrees(6, [][]int{{3, 0}, {3, 1}, {3, 2}, {3, 4}, {5, 4}}))
	fmt.Println(FindMinHeightTrees(1, nil))
	// Output:
	// [1]
	// [3 4]
	// [0]
}

func ExampleAlienOrder() {
	fmt.Printf("%q %q %q %q\n",
		AlienOrder([]string{"wrt", "wrf", "er", "ett", "rftt"}),
		AlienOrder([]string{"z", "x"}),
		AlienOrder([]string{"z", "x", "z"}),
		AlienOrder([]string{"abc", "ab"}))
	// Output: "wertf" "zx" "" ""
}
