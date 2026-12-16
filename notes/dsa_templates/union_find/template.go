// Package unionfind holds the disjoint-set union: a forest where each set is
// a tree named by its root. Path compression (here, path halving) and union
// by size together make each operation O(α(n)), effectively constant. It
// answers "are these connected?" while edges only ever get added. Lines
// marked SLOT change from problem to problem.
package unionfind

// DSU is a disjoint-set union over 0..n-1.
type DSU struct {
	parent, size []int
	count        int // number of sets
}

// NewDSU returns n singleton sets.
func NewDSU(n int) *DSU {
	d := &DSU{parent: make([]int, n), size: make([]int, n), count: n}
	for i := range n {
		d.parent[i], d.size[i] = i, 1
	}
	return d
}

// Find returns x's root. Path halving points every other node on the way
// at its grandparent: iterative, so no recursion depth to worry about.
func (d *DSU) Find(x int) int {
	for d.parent[x] != x {
		d.parent[x] = d.parent[d.parent[x]]
		x = d.parent[x]
	}
	return x
}

// Union merges the sets of a and b and reports whether they were separate.
// The smaller tree goes under the larger one, keeping trees shallow.
func (d *DSU) Union(a, b int) bool {
	ra, rb := d.Find(a), d.Find(b)
	if ra == rb {
		return false
	}
	if d.size[ra] < d.size[rb] { // SLOT: or pick the root by a rule, as 1061 does
		ra, rb = rb, ra
	}
	d.parent[rb] = ra
	d.size[ra] += d.size[rb]
	d.count--
	return true
}

// Size returns the number of elements in x's set.
func (d *DSU) Size(x int) int { return d.size[d.Find(x)] }

// Count returns the number of sets. 323, 547, 200.
func (d *DSU) Count() int { return d.count }

// MapDSU is a disjoint-set union over arbitrary comparable keys, added on
// first sight: strings (721, 839), coordinates as [2]int (947), or sparse
// integers (128).
type MapDSU[T comparable] struct {
	parent map[T]T
	size   map[T]int
	count  int
}

// NewMapDSU returns an empty MapDSU.
func NewMapDSU[T comparable]() *MapDSU[T] {
	return &MapDSU[T]{parent: map[T]T{}, size: map[T]int{}}
}

// Find returns x's root, adding x as a singleton if it is new.
func (d *MapDSU[T]) Find(x T) T {
	if _, ok := d.parent[x]; !ok {
		d.parent[x], d.size[x] = x, 1
		d.count++
	}
	for d.parent[x] != x {
		d.parent[x] = d.parent[d.parent[x]]
		x = d.parent[x]
	}
	return x
}

// Union merges the sets of a and b and reports whether they were separate.
func (d *MapDSU[T]) Union(a, b T) bool {
	ra, rb := d.Find(a), d.Find(b)
	if ra == rb {
		return false
	}
	if d.size[ra] < d.size[rb] {
		ra, rb = rb, ra
	}
	d.parent[rb] = ra
	d.size[ra] += d.size[rb]
	d.count--
	return true
}

// Count returns the number of sets among the keys seen so far.
func (d *MapDSU[T]) Count() int { return d.count }

// ValidTree reports whether the edges form one tree over n nodes: exactly
// n-1 edges and none of them closes a cycle. 261.
func ValidTree(n int, edges [][]int) bool {
	if len(edges) != n-1 {
		return false
	}
	d := NewDSU(n)
	for _, e := range edges {
		if !d.Union(e[0], e[1]) {
			return false
		}
	}
	return true
}

// FindRedundantConnection returns the edge that closes a cycle in a tree
// with one extra edge, nodes 1..n: the first edge whose ends are already
// connected. 684; 1319 counts such edges as spare cables.
func FindRedundantConnection(edges [][]int) []int {
	d := NewDSU(len(edges) + 1)
	for _, e := range edges {
		if !d.Union(e[0], e[1]) {
			return e
		}
	}
	return nil
}

// CalcEquation answers a/b queries from known ratios. A weighted DSU stores,
// for each node, ratio[x] = x / parent[x]; find returns the root and
// x / root, multiplying ratios as it compresses the path. Two variables in
// one set divide through their shared root. 399; 990 and 2307 are the same
// idea with equality or a consistency check.
func CalcEquation(equations [][]string, values []float64, queries [][]string) []float64 {
	parent := map[string]string{}
	ratio := map[string]float64{}
	var find func(x string) (string, float64)
	find = func(x string) (string, float64) {
		p := parent[x]
		if p == x {
			return x, 1
		}
		root, toRoot := find(p) // toRoot = p / root
		parent[x], ratio[x] = root, ratio[x]*toRoot
		return root, ratio[x]
	}
	for i, eq := range equations {
		a, b := eq[0], eq[1]
		for _, v := range eq {
			if _, ok := parent[v]; !ok {
				parent[v], ratio[v] = v, 1
			}
		}
		ra, wa := find(a) // a = wa·ra
		rb, wb := find(b) // b = wb·rb
		if ra != rb {
			// a/b = values[i] gives ra/rb = values[i]·wb/wa.
			parent[ra], ratio[ra] = rb, values[i]*wb/wa
		}
	}
	out := make([]float64, len(queries))
	for i, q := range queries {
		_, okA := parent[q[0]]
		_, okB := parent[q[1]]
		if !okA || !okB {
			out[i] = -1
			continue
		}
		ra, wa := find(q[0])
		rb, wb := find(q[1])
		if ra != rb {
			out[i] = -1
			continue
		}
		out[i] = wa / wb
	}
	return out
}
