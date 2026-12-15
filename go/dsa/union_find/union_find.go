package unionfind

/**
 * Union Find Template (string nodes)
 *
 * find creates a node the first time it meets it, then follows parents to
 * the root, pointing each node on the way straight at the root (path
 * compression). union links one root under the other and reports whether
 * the two were apart. Returns the number of components.
 *
 * To finalize the map, call find on every node after all unions:
 *
 * for x := range parent {
 *     find(x)
 * }
 *
 */
func unionFindString(graph [][2]string) int {
	parent := map[string]string{}

	var find func(x string) string
	find = func(x string) string {
		if _, ok := parent[x]; !ok {
			parent[x] = x
		}
		if x != parent[x] {
			parent[x] = find(parent[x])
		}
		return parent[x]
	}

	union := func(x, y string) bool {
		rootX, rootY := find(x), find(y)
		if rootX == rootY {
			return false
		}
		parent[rootX] = rootY
		return true
	}

	for _, edge := range graph {
		union(edge[0], edge[1])
	}

	roots := map[string]bool{}
	for x := range parent {
		roots[find(x)] = true
	}
	return len(roots)
}

/**
 * Union Find Template
 *
 * Nodes 0..n-1, each its own parent at first, with path compression in
 * find. Returns the number of components: n, less one for every union
 * that joins two.
 */
func unionFind(n int, graph [][2]int) int {
	parent := make([]int, n)
	for i := range parent {
		parent[i] = i
	}

	var find func(x int) int
	find = func(x int) int {
		if x != parent[x] {
			parent[x] = find(parent[x])
		}
		return parent[x]
	}

	union := func(x, y int) bool {
		rootX, rootY := find(x), find(y)
		if rootX == rootY {
			return false
		}
		parent[rootX] = rootY
		return true
	}

	components := n
	for _, edge := range graph {
		if union(edge[0], edge[1]) {
			components--
		}
	}
	return components
}

// unionFindByRank: union hangs the root of lower rank (a bound on its
// tree's height) under the other, so trees stay O(log n) tall even
// without path compression.
func unionFindByRank(n int, graph [][2]int) int {
	parent := make([]int, n)
	for i := range parent {
		parent[i] = i
	}

	rank := make([]int, n)

	var find func(x int) int
	find = func(x int) int {
		if x != parent[x] {
			parent[x] = find(parent[x])
		}
		return parent[x]
	}

	union := func(x, y int) bool {
		rootX, rootY := find(x), find(y)
		if rootX == rootY {
			return false
		}
		if rank[rootX] < rank[rootY] {
			parent[rootX] = rootY
		} else if rank[rootX] > rank[rootY] {
			parent[rootY] = rootX
		} else {
			parent[rootY] = rootX
			rank[rootX]++
		}
		return true
	}

	components := n
	for _, edge := range graph {
		if union(edge[0], edge[1]) {
			components--
		}
	}
	return components
}

// unionFindBySize: union hangs the smaller tree under the larger, which
// gives the same O(log n) height bound.
func unionFindBySize(n int, graph [][2]int) int {
	parent := make([]int, n)
	for i := range parent {
		parent[i] = i
	}

	size := make([]int, n)
	for i := range size {
		size[i] = 1
	}

	var find func(x int) int
	find = func(x int) int {
		if x != parent[x] {
			parent[x] = find(parent[x])
		}
		return parent[x]
	}

	union := func(x, y int) bool {
		rootX, rootY := find(x), find(y)
		if rootX == rootY {
			return false
		}
		if size[rootX] < size[rootY] {
			parent[rootX] = rootY
			size[rootY] += size[rootX]
		} else {
			parent[rootY] = rootX
			size[rootX] += size[rootY]
		}
		return true
	}

	components := n
	for _, edge := range graph {
		if union(edge[0], edge[1]) {
			components--
		}
	}
	return components
}

/**
 * 323. Number of Connected Components in an Undirected Graph
 *
 * Return the number of connected components among nodes 0..n-1.
 *
 * Union find with path compression and union by size: start with n
 * components, and each edge that joins two of them removes one.
 *
 * Time:
 * initialize parent/size:   O(n)
 * process each edge:        O(e · α(n))   ← e unions, each costs α(n) amortized
 *
 * total:                    O(n + e · α(n)), in practice this is O(n + e).
 *
 * Amortized find cost, union by rank/size only: O(log n)
 *
 * Space: O(n)
 */
func countComponents(n int, edges [][]int) int {
	parent := make([]int, n)
	for i := range parent {
		parent[i] = i
	}
	size := make([]int, n)
	for i := range size {
		size[i] = 1
	}

	var find func(x int) int
	find = func(x int) int {
		if parent[x] != x {
			parent[x] = find(parent[x])
		}
		return parent[x]
	}

	union := func(x, y int) bool {
		rootX, rootY := find(x), find(y)
		if rootX == rootY {
			return false
		}
		if size[rootX] < size[rootY] {
			parent[rootX] = rootY
			size[rootY] += size[rootX]
		} else {
			parent[rootY] = rootX
			size[rootX] += size[rootY]
		}
		return true
	}

	components := n
	for _, edge := range edges {
		if union(edge[0], edge[1]) {
			components--
		}
	}
	return components
}

// countComponentsBFS: a BFS from each node not yet visited marks one
// whole component.
// Time: O(n + e)
// Space: O(n + e)
func countComponentsBFS(n int, edges [][]int) int {
	// build adjacency list
	adjList := make(map[int][]int)
	for _, edge := range edges {
		adjList[edge[0]] = append(adjList[edge[0]], edge[1])
		adjList[edge[1]] = append(adjList[edge[1]], edge[0])
	}

	visited := make([]bool, n)
	components := 0

	for node := 0; node < n; node++ {
		if visited[node] {
			continue
		}
		// BFS from unvisited node — explores entire component
		components++
		queue := []int{node}
		visited[node] = true

		for len(queue) > 0 {
			cur := queue[0]
			queue = queue[1:]
			for _, neighbor := range adjList[cur] {
				if !visited[neighbor] {
					visited[neighbor] = true
					queue = append(queue, neighbor)
				}
			}
		}
	}

	return components
}

// countComponentsDFS: the same with a recursive DFS, which goes as deep as
// the longest path, up to n = 2000 calls.
// Time: O(n + e)
// Space: O(n + e)
func countComponentsDFS(n int, edges [][]int) int {
	adjList := make(map[int][]int)
	for _, edge := range edges {
		adjList[edge[0]] = append(adjList[edge[0]], edge[1])
		adjList[edge[1]] = append(adjList[edge[1]], edge[0])
	}

	visited := make([]bool, n)

	var dfs func(node int)
	dfs = func(node int) {
		visited[node] = true
		for _, neighbor := range adjList[node] {
			if !visited[neighbor] {
				dfs(neighbor)
			}
		}
	}

	components := 0
	for node := 0; node < n; node++ {
		if !visited[node] {
			components++
			dfs(node)
		}
	}

	return components
}

/**
 * 128. Longest Consecutive Sequence
 *
 * Return the length of the longest run of consecutive integers in nums,
 * in O(n) time.
 *
 * HashSet is strictly simpler for this problem — Union Find shines when the problem has dynamic updates
 * (adding numbers one by one and querying max sequence length after each insertion).
 * go/dsa/hash_table/set.go has the hash-set version.
 *
 * Each number is a node; union it with num+1 when that is present, and
 * keep each component's size at its root. The answer is the largest size.
 *
 * Time: O(n · α(n))
 * Space: O(n)
 */
type UnionFind struct {
	parent map[int]int
	rank   map[int]int
	size   map[int]int // size of each component
}

func NewUnionFind() *UnionFind {
	return &UnionFind{
		parent: map[int]int{},
		rank:   map[int]int{},
		size:   map[int]int{},
	}
}

func (uf *UnionFind) Add(x int) {
	if _, exists := uf.parent[x]; !exists {
		uf.parent[x] = x
		uf.rank[x] = 0
		uf.size[x] = 1
	}
}

func (uf *UnionFind) Find(x int) int {
	if uf.parent[x] != x {
		uf.parent[x] = uf.Find(uf.parent[x]) // path compression
	}
	return uf.parent[x]
}

func (uf *UnionFind) Union(x, y int) {
	px, py := uf.Find(x), uf.Find(y)
	if px == py {
		return
	}
	// union by rank
	if uf.rank[px] < uf.rank[py] {
		px, py = py, px
	}
	uf.parent[py] = px
	uf.size[px] += uf.size[py]
	if uf.rank[px] == uf.rank[py] {
		uf.rank[px]++
	}
}

func (uf *UnionFind) MaxSize() int {
	best := 0
	for x, px := range uf.parent {
		if x == px { // only check roots
			best = max(best, uf.size[px])
		}
	}
	return best
}

func longestConsecutive(nums []int) int {
	if len(nums) == 0 {
		return 0
	}

	uf := NewUnionFind()
	numSet := map[int]bool{}

	for _, num := range nums {
		uf.Add(num)
		numSet[num] = true
	}

	for _, num := range nums {
		if numSet[num+1] {
			uf.Union(num, num+1) // union consecutive neighbors
		}
	}

	return uf.MaxSize()
}
