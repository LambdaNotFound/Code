package unionfind

import (
	"math/rand"
	"slices"
	"strconv"
	"testing"

	"github.com/stretchr/testify/assert"
)

func Test_longestConsecutive(t *testing.T) {
	tests := []struct {
		name     string
		nums     []int
		expected int
	}{
		{name: "leetcode_example1", nums: []int{100, 4, 200, 1, 3, 2}, expected: 4},
		{name: "leetcode_example2", nums: []int{0, 3, 7, 2, 5, 8, 4, 6, 0, 1}, expected: 9},
		{name: "empty", nums: []int{}, expected: 0},
		{name: "single_element", nums: []int{5}, expected: 1},
		{name: "all_same", nums: []int{2, 2, 2}, expected: 1},
		{name: "no_consecutive", nums: []int{1, 3, 5, 7}, expected: 1},
		{name: "two_separate_sequences", nums: []int{1, 2, 10, 11, 12}, expected: 3},
	}

	for _, tt := range tests {
		t.Run(tt.name, func(t *testing.T) {
			assert.Equal(t, tt.expected, longestConsecutive(tt.nums))
		})
	}
}

func Test_UnionFind_map(t *testing.T) {
	t.Run("new_union_find_is_empty", func(t *testing.T) {
		uf := NewUnionFind()
		assert.Equal(t, 0, uf.MaxSize())
	})

	t.Run("add_single_element", func(t *testing.T) {
		uf := NewUnionFind()
		uf.Add(42)
		assert.Equal(t, 42, uf.Find(42))
		assert.Equal(t, 1, uf.MaxSize())
	})

	t.Run("add_is_idempotent", func(t *testing.T) {
		uf := NewUnionFind()
		uf.Add(1)
		uf.Add(1) // second Add should be a no-op
		assert.Equal(t, 1, uf.MaxSize())
	})

	t.Run("union_two_elements_merges_sets", func(t *testing.T) {
		uf := NewUnionFind()
		uf.Add(1)
		uf.Add(2)
		assert.Equal(t, 1, uf.MaxSize())
		uf.Union(1, 2)
		assert.Equal(t, 2, uf.MaxSize())
	})

	t.Run("union_same_root_is_noop", func(t *testing.T) {
		uf := NewUnionFind()
		uf.Add(1)
		uf.Add(2)
		uf.Union(1, 2)
		uf.Union(1, 2) // redundant
		assert.Equal(t, 2, uf.MaxSize())
	})

	t.Run("path_compression_via_find", func(t *testing.T) {
		uf := NewUnionFind()
		uf.Add(1)
		uf.Add(2)
		uf.Add(3)
		uf.Union(1, 2)
		uf.Union(2, 3)
		root := uf.Find(1)
		assert.Equal(t, root, uf.Find(2))
		assert.Equal(t, root, uf.Find(3))
		assert.Equal(t, 3, uf.MaxSize())
	})

	t.Run("union_by_rank_higher_rank_wins", func(t *testing.T) {
		uf := NewUnionFind()
		// Build a two-node component (raises rank of root)
		uf.Add(10)
		uf.Add(11)
		uf.Union(10, 11) // root of 10-11 gets rank 1
		// Add an isolated node and union it in — triggers rank[px] > rank[py] or <
		uf.Add(12)
		uf.Union(12, 10)
		assert.Equal(t, uf.Find(10), uf.Find(12))
		assert.Equal(t, 3, uf.MaxSize())
	})
}

// Template functions (unionFind / unionFindByRank / unionFindBySize): each
// returns the number of components. The graphs reach every branch:
//   - a simple path (the basic union and path-compression find)
//   - a triangle (the "already same root" early return in union)
//   - a chain that forces rank promotions (unionFindByRank's equal-rank branch)
//   - a skewed tree (unionFindBySize's two size comparisons)
var unionFindTemplates = map[string]func(int, [][2]int) int{
	"unionFind":       unionFind,
	"unionFindByRank": unionFindByRank,
	"unionFindBySize": unionFindBySize,
}

func Test_unionFind_templates(t *testing.T) {
	tests := []struct {
		name     string
		n        int
		graph    [][2]int
		expected int
	}{
		{"basic_path_graph", 4, [][2]int{{0, 1}, {1, 2}, {2, 3}}, 1},
		{"triangle_has_redundant_edge", 3, [][2]int{{0, 1}, {1, 2}, {0, 2}}, 1},
		{"isolated_nodes_no_edges", 5, [][2]int{}, 5},
		// 0-1 and 2-3 both reach rank 1; joining them takes the equal-rank branch
		{"chain_promotes_rank", 4, [][2]int{{0, 1}, {2, 3}, {0, 2}}, 1},
		{"redundant_edge_same_root", 4, [][2]int{{0, 1}, {1, 2}, {2, 3}, {0, 3}}, 1},
		// union(2,0): rank of root 2 is 0 < rank of root 0 is 1
		{"lower_rank_root_attaches_under_higher", 3, [][2]int{{0, 1}, {2, 0}}, 1},
		// union(3,1): size of root 3 is 1 < size of root 0 is 3
		{"small_root_merges_into_large", 4, [][2]int{{0, 1}, {0, 2}, {3, 1}}, 1},
		{"two_components", 5, [][2]int{{0, 1}, {2, 3}, {3, 4}}, 2},
	}

	for name, fn := range unionFindTemplates {
		for _, tt := range tests {
			t.Run(name+"/"+tt.name, func(t *testing.T) {
				assert.Equal(t, tt.expected, fn(tt.n, tt.graph))
			})
		}
	}
}

// ---------------------------------------------------------------------------
// 839. Similar String Groups
// ---------------------------------------------------------------------------
func Test_numSimilarGroups(t *testing.T) {
	tests := []struct {
		name     string
		strs     []string
		expected int
	}{
		{
			// LeetCode example 1.
			// tars↔rats (pos 0,2 swap), rats↔arts (pos 0,1 swap) → {tars,rats,arts}, {star}
			name:     "leetcode_example1",
			strs:     []string{"tars", "rats", "arts", "star"},
			expected: 2,
		},
		{
			// LeetCode example 2.
			// omv↔ovm: positions 1,2 differ (2 diffs) → similar → 1 group.
			name:     "leetcode_example2",
			strs:     []string{"omv", "ovm"},
			expected: 1,
		},
		{
			// Single string — trivially one group.
			name:     "single_string",
			strs:     []string{"abc"},
			expected: 1,
		},
		{
			// All identical: diffs==0 for every pair → all similar → 1 group.
			// Exercises the diffs==0 branch of isSimilar.
			name:     "all_identical",
			strs:     []string{"abc", "abc", "abc"},
			expected: 1,
		},
		{
			// abcd vs dcba: positions 0,1,2,3 all differ — isSimilar exits early
			// at diffs>2, returns false → 2 separate groups.
			// Exercises the early-exit (diffs > 2) branch.
			name:     "four_diffs_triggers_early_exit",
			strs:     []string{"abcd", "dcba"},
			expected: 2,
		},
		{
			// Transitive chain: abc↔bac (2 diffs), bac↔bca (2 diffs), abc↔bca (3 diffs).
			// abc and bca are not directly similar but are connected via bac → 1 group.
			// Exercises BFS queue re-entry and the visited[i] skip branch.
			name:     "transitive_chain_one_group",
			strs:     []string{"abc", "bac", "bca"},
			expected: 1,
		},
		{
			// Two completely disjoint similar pairs — no cross-pair similarity.
			name:     "two_disjoint_groups",
			strs:     []string{"abc", "bac", "xyz", "yxz"},
			expected: 2,
		},
	}

	for _, tt := range tests {
		t.Run(tt.name, func(t *testing.T) {
			assert.Equal(t, tt.expected, numSimilarGroups(tt.strs))
			assert.Equal(t, tt.expected, numSimilarGroupsUF(tt.strs))
		})
	}
}

// ---------------------------------------------------------------------------
// 1061. Lexicographically Smallest Equivalent String
// ---------------------------------------------------------------------------
func Test_smallestEquivalentString(t *testing.T) {
	tests := []struct {
		name     string
		s1       string
		s2       string
		baseStr  string
		expected string
	}{
		{
			// LeetCode example 1.
			// Equivalence classes after pairing parker/morris:
			//   {m,p}, {a,o}, {k,r,s}, {e,i}
			// baseStr "parser" → p→m, a→a, r→k, s→k, e→e, r→k → "makkek"
			name: "leetcode_example1",
			s1:   "parker", s2: "morris", baseStr: "parser",
			expected: "makkek",
		},
		{
			// LeetCode example 2.
			// Classes after pairing hello/world: {h,w}, {d,e,o}, {l,r}
			// "hold" → h→h, o→d, l→l, d→d → "hdld"
			name: "leetcode_example2",
			s1:   "hello", s2: "world", baseStr: "hold",
			expected: "hdld",
		},
		{
			// Single pair: a↔b. Any 'b' in baseStr maps to 'a'.
			name: "single_pair_maps_to_smaller",
			s1:   "a", s2: "b", baseStr: "b",
			expected: "a",
		},
		{
			// Pair maps a character to itself — no-op union, identity result.
			name: "identity_pair_no_change",
			s1:   "a", s2: "a", baseStr: "a",
			expected: "a",
		},
		{
			// Transitive chain: a=b (pair 1), b=c (pair 2) → {a,b,c}, all map to 'a'.
			name: "transitive_chain_all_map_to_smallest",
			s1:   "ab", s2: "bc", baseStr: "abc",
			expected: "aaa",
		},
		{
			// baseStr contains a character not involved in any pair — returned unchanged.
			name: "baseStr_char_not_in_any_pair",
			s1:   "a", s2: "b", baseStr: "c",
			expected: "c",
		},
		{
			// All three input chars are pairwise equivalent:
			// a=b (pair 1), b=c (pair 2), c=a (pair 3, redundant). "xyz" unchanged.
			name: "three_way_equivalence_baseStr_unrelated",
			s1:   "abc", s2: "bca", baseStr: "xyz",
			expected: "xyz",
		},
	}

	for _, tt := range tests {
		t.Run(tt.name, func(t *testing.T) {
			assert.Equal(t, tt.expected, smallestEquivalentString(tt.s1, tt.s2, tt.baseStr))
		})
	}
}

func Test_countComponents(t *testing.T) {
	tests := []struct {
		name     string
		n        int
		edges    [][]int
		expected int
	}{
		{name: "leetcode_example1", n: 5, edges: [][]int{{0, 1}, {1, 2}, {3, 4}}, expected: 2},
		{name: "leetcode_example2", n: 5, edges: [][]int{{0, 1}, {1, 2}, {2, 3}, {3, 4}}, expected: 1},
		{name: "no_edges", n: 4, edges: [][]int{}, expected: 4},
		{name: "fully_connected", n: 3, edges: [][]int{{0, 1}, {1, 2}, {0, 2}}, expected: 1},
		{name: "single_node", n: 1, edges: [][]int{}, expected: 1},
		{name: "two_nodes_connected", n: 2, edges: [][]int{{0, 1}}, expected: 1},
		{name: "two_nodes_disconnected", n: 2, edges: [][]int{}, expected: 2},
		{name: "star_plus_isolated", n: 5, edges: [][]int{{0, 1}, {0, 2}, {0, 3}}, expected: 2},
		{
			// Build {0,1,2} (size 3), then union(3,1): find(3)=3 (size 1) < find(1)=0 (size 3)
			// → hits the size[rootX] < size[rootY] if-branch in countComponents.
			name: "small_component_merges_into_large", n: 4, edges: [][]int{{0, 1}, {1, 2}, {3, 1}}, expected: 1,
		},
	}

	for _, tt := range tests {
		t.Run(tt.name, func(t *testing.T) {
			assert.Equal(t, tt.expected, countComponents(tt.n, tt.edges))
			assert.Equal(t, tt.expected, countComponentsBFS(tt.n, tt.edges))
			assert.Equal(t, tt.expected, countComponentsDFS(tt.n, tt.edges))
		})
	}
}

func Test_unionFindString(t *testing.T) {
	tests := []struct {
		name     string
		graph    [][2]string
		expected int // components among the nodes the edges name
	}{
		{"empty_graph", [][2]string{}, 0},
		{"single_edge", [][2]string{{"a", "b"}}, 1},
		// the third edge finds a and c already joined
		{"triangle_with_redundant_edge", [][2]string{{"a", "b"}, {"b", "c"}, {"a", "c"}}, 1},
		// a long chain forces recursive path compression: find("a") → "b" → "c" → "d"
		{"chain_path_compression", [][2]string{{"a", "b"}, {"b", "c"}, {"c", "d"}}, 1},
		{"two_components", [][2]string{{"a", "b"}, {"x", "y"}, {"y", "z"}}, 2},
	}

	for _, tt := range tests {
		t.Run(tt.name, func(t *testing.T) {
			assert.Equal(t, tt.expected, unionFindString(tt.graph))
		})
	}
}

// componentsBrute counts components with a BFS over an adjacency list.
func componentsBrute(n int, edges [][]int) int {
	adj := make([][]int, n)
	for _, e := range edges {
		adj[e[0]] = append(adj[e[0]], e[1])
		adj[e[1]] = append(adj[e[1]], e[0])
	}
	seen := make([]bool, n)
	count := 0
	for start := 0; start < n; start++ {
		if seen[start] {
			continue
		}
		count++
		seen[start] = true
		queue := []int{start}
		for len(queue) > 0 {
			node := queue[0]
			queue = queue[1:]
			for _, next := range adj[node] {
				if !seen[next] {
					seen[next] = true
					queue = append(queue, next)
				}
			}
		}
	}
	return count
}

// randomGraph returns up to count distinct edges between distinct nodes.
func randomGraph(r *rand.Rand, n, count int) [][]int {
	seen := map[[2]int]bool{}
	edges := [][]int{}
	for tries := 0; len(edges) < count && tries < 20*count; tries++ {
		a, b := r.Intn(n), r.Intn(n)
		if a == b || seen[[2]int{a, b}] || seen[[2]int{b, a}] {
			continue
		}
		seen[[2]int{a, b}] = true
		edges = append(edges, []int{a, b})
	}
	return edges
}

func toPairs(edges [][]int) [][2]int {
	pairs := make([][2]int, len(edges))
	for i, e := range edges {
		pairs[i] = [2]int{e[0], e[1]}
	}
	return pairs
}

var countComponentsFuncs = map[string]func(int, [][]int) int{
	"countComponents":    countComponents,
	"countComponentsBFS": countComponentsBFS,
	"countComponentsDFS": countComponentsDFS,
}

func Test_components_matchesBrute(t *testing.T) {
	r := rand.New(rand.NewSource(1))
	for iter := 0; iter < 3000; iter++ {
		n := 1 + r.Intn(10)
		edges := randomGraph(r, n, r.Intn(2*n))
		want := componentsBrute(n, edges)
		for name, fn := range countComponentsFuncs {
			if !assert.Equal(t, want, fn(n, edges), "%s(%d, %v)", name, n, edges) {
				return
			}
		}
		for name, fn := range unionFindTemplates {
			if !assert.Equal(t, want, fn(n, toPairs(edges)), "%s(%d, %v)", name, n, edges) {
				return
			}
		}
		// the string template counts only nodes that appear in an edge
		named := map[int]bool{}
		labelled := make([][2]string, len(edges))
		for i, e := range edges {
			named[e[0]], named[e[1]] = true, true
			labelled[i] = [2]string{strconv.Itoa(e[0]), strconv.Itoa(e[1])}
		}
		assert.Equal(t, want-(n-len(named)), unionFindString(labelled), "%v", edges)
	}
}

func Test_longestConsecutive_matchesBrute(t *testing.T) {
	r := rand.New(rand.NewSource(2))
	for iter := 0; iter < 3000; iter++ {
		nums := make([]int, r.Intn(12))
		for i := range nums {
			nums[i] = r.Intn(20) - 10
		}
		// brute force: sort, then count runs of consecutive distinct values
		sorted := slices.Clone(nums)
		slices.Sort(sorted)
		sorted = slices.Compact(sorted)
		best, run := 0, 0
		for i := range sorted {
			if i > 0 && sorted[i] == sorted[i-1]+1 {
				run++
			} else {
				run = 1
			}
			best = max(best, run)
		}
		if !assert.Equal(t, best, longestConsecutive(nums), "%v", nums) {
			return
		}
	}
}

// similarBrute: equal, or exactly two positions that swap into each other.
func similarBrute(a, b string) bool {
	diff := []int{}
	for i := range a {
		if a[i] != b[i] {
			diff = append(diff, i)
		}
	}
	return len(diff) == 0 || (len(diff) == 2 && a[diff[0]] == b[diff[1]] && a[diff[1]] == b[diff[0]])
}

func similarGroupsBrute(strs []string) int {
	edges := [][]int{}
	for i := range strs {
		for j := i + 1; j < len(strs); j++ {
			if similarBrute(strs[i], strs[j]) {
				edges = append(edges, []int{i, j})
			}
		}
	}
	return componentsBrute(len(strs), edges)
}

// anagrams returns count strings, each base with up to swaps random swaps.
func anagrams(r *rand.Rand, base []byte, count, swaps int) []string {
	strs := make([]string, count)
	for i := range strs {
		b := slices.Clone(base)
		for k := r.Intn(swaps + 1); k > 0; k-- {
			x, y := r.Intn(len(b)), r.Intn(len(b))
			b[x], b[y] = b[y], b[x]
		}
		strs[i] = string(b)
	}
	return strs
}

func Test_numSimilarGroups_matchesBrute(t *testing.T) {
	r := rand.New(rand.NewSource(3))
	for iter := 0; iter < 3000; iter++ {
		base := []byte(randomLetters(r, 1+r.Intn(5), "abc"))
		strs := anagrams(r, base, 1+r.Intn(6), 2)
		want := similarGroupsBrute(strs)
		if !assert.Equal(t, want, numSimilarGroups(strs), "%q", strs) ||
			!assert.Equal(t, want, numSimilarGroupsUF(strs), "%q", strs) {
			return
		}
	}
}

func randomLetters(r *rand.Rand, n int, alphabet string) string {
	b := make([]byte, n)
	for i := range b {
		b[i] = alphabet[r.Intn(len(alphabet))]
	}
	return string(b)
}

// smallestEquivalentBrute closes the pairs into classes with a BFS over
// the 26 letters and maps each letter to the smallest in its class.
func smallestEquivalentBrute(s1, s2, baseStr string) string {
	adj := make([][]int, 26)
	for i := range s1 {
		a, b := int(s1[i]-'a'), int(s2[i]-'a')
		adj[a] = append(adj[a], b)
		adj[b] = append(adj[b], a)
	}
	smallest := make([]byte, 26)
	for start := 0; start < 26; start++ {
		seen := make([]bool, 26)
		seen[start] = true
		queue, low := []int{start}, start
		for len(queue) > 0 {
			c := queue[0]
			queue = queue[1:]
			low = min(low, c)
			for _, d := range adj[c] {
				if !seen[d] {
					seen[d] = true
					queue = append(queue, d)
				}
			}
		}
		smallest[start] = byte('a' + low)
	}
	out := []byte(baseStr)
	for i := range out {
		out[i] = smallest[out[i]-'a']
	}
	return string(out)
}

func Test_smallestEquivalentString_matchesBrute(t *testing.T) {
	r := rand.New(rand.NewSource(4))
	for iter := 0; iter < 3000; iter++ {
		m := 1 + r.Intn(6)
		s1, s2 := randomLetters(r, m, "abcdef"), randomLetters(r, m, "abcdef")
		baseStr := randomLetters(r, 1+r.Intn(6), "abcdefg")
		if !assert.Equal(t, smallestEquivalentBrute(s1, s2, baseStr), smallestEquivalentString(s1, s2, baseStr),
			"%q %q %q", s1, s2, baseStr) {
			return
		}
	}
}

func Test_unionFind_largeInputs(t *testing.T) {
	r := rand.New(rand.NewSource(5))

	// 323: n = 2000 with 5000 edges, and a 2000-node path (the DFS goes 2000 deep)
	edges := randomGraph(r, 2000, 5000)
	path := make([][]int, 0, 1999)
	for i := 1; i < 2000; i++ {
		path = append(path, []int{i - 1, i})
	}
	for name, fn := range countComponentsFuncs {
		t.Run(name, func(t *testing.T) {
			assert.Equal(t, componentsBrute(2000, edges), fn(2000, edges))
			assert.Equal(t, 1, fn(2000, path))
			assert.Equal(t, 2000, fn(2000, [][]int{}))
		})
	}

	// 128: 10^5 numbers in [-10^9, 10^9] with a run of 50,000 planted
	nums := make([]int, 100000)
	for i := range nums {
		nums[i] = r.Intn(2_000_000_001) - 1_000_000_000
	}
	for i := 0; i < 50000; i++ {
		nums[2*i] = 1_000_000_000 - i // every other slot, counting down
	}
	assert.GreaterOrEqual(t, longestConsecutive(nums), 50000)
	assert.Equal(t, 100000, longestConsecutive(func() []int {
		run := make([]int, 100000)
		for i := range run {
			run[i] = 100000 - i
		}
		return run
	}()))

	// 839: 300 anagrams of a 66-letter word
	base := []byte(randomLetters(r, 66, "abcdefghijklmnopqrstuvwxyz"))
	strs := anagrams(r, base, 300, 1)
	want := similarGroupsBrute(strs)
	assert.Equal(t, want, numSimilarGroups(strs))
	assert.Equal(t, want, numSimilarGroupsUF(strs))

	// 1061: strings of 1000 letters
	s1, s2 := randomLetters(r, 1000, "abcdefghijklmnopqrstuvwxyz"), randomLetters(r, 1000, "abcdefghijklmnopqrstuvwxyz")
	baseStr := randomLetters(r, 1000, "abcdefghijklmnopqrstuvwxyz")
	assert.Equal(t, smallestEquivalentBrute(s1, s2, baseStr), smallestEquivalentString(s1, s2, baseStr))
}
