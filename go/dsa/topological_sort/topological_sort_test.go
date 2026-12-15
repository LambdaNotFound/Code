package topologicalsort

import (
	"math/rand"
	"testing"

	"github.com/stretchr/testify/assert"
)

// hasCycleBrute reports whether the prerequisite graph has a cycle by
// working out which courses can reach which (Floyd–Warshall closure).
func hasCycleBrute(numCourses int, prerequisites [][]int) bool {
	reach := make([][]bool, numCourses)
	for i := range reach {
		reach[i] = make([]bool, numCourses)
	}
	for _, p := range prerequisites {
		reach[p[1]][p[0]] = true
	}
	for k := 0; k < numCourses; k++ {
		for i := 0; i < numCourses; i++ {
			if !reach[i][k] {
				continue
			}
			for j := 0; j < numCourses; j++ {
				if reach[k][j] {
					reach[i][j] = true
				}
			}
		}
	}
	for i := 0; i < numCourses; i++ {
		if reach[i][i] {
			return true
		}
	}
	return false
}

// assertValidOrder checks that order holds every course exactly once and
// puts each prerequisite before the course that needs it.
func assertValidOrder(t *testing.T, numCourses int, prerequisites [][]int, order []int) {
	t.Helper()
	if !assert.Len(t, order, numCourses) {
		return
	}
	pos := make([]int, numCourses)
	for i := range pos {
		pos[i] = -1
	}
	for i, course := range order {
		if !assert.True(t, course >= 0 && course < numCourses, "course %d out of range", course) ||
			!assert.Equal(t, -1, pos[course], "course %d appears twice", course) {
			return
		}
		pos[course] = i
	}
	for _, p := range prerequisites {
		if !assert.Less(t, pos[p[1]], pos[p[0]], "%d must come before %d", p[1], p[0]) {
			return
		}
	}
}

// randomPrerequisites returns distinct pairs [a, b] with a != b. When
// acyclic is true, every pair points forward in a random ranking of the
// courses, so the graph has no cycle.
func randomPrerequisites(r *rand.Rand, numCourses, count int, acyclic bool) [][]int {
	rank := r.Perm(numCourses)
	seen := map[[2]int]bool{}
	prerequisites := [][]int{}
	for tries := 0; len(prerequisites) < count && tries < 20*count; tries++ {
		a, b := r.Intn(numCourses), r.Intn(numCourses)
		if a == b || seen[[2]int{a, b}] || (acyclic && rank[b] > rank[a]) {
			continue
		}
		seen[[2]int{a, b}] = true
		prerequisites = append(prerequisites, []int{a, b})
	}
	return prerequisites
}

func Test_canFinish(t *testing.T) {
	testCases := []struct {
		name          string
		numCourses    int
		prerequisites [][]int
		expected      bool
	}{
		{"leetcode_example1", 2, [][]int{{1, 0}}, true},
		{"leetcode_example2", 2, [][]int{{1, 0}, {0, 1}}, false},
		{name: "no_prereqs", numCourses: 3, prerequisites: [][]int{}, expected: true},
		{name: "single_course", numCourses: 1, prerequisites: [][]int{}, expected: true},
		{name: "linear_chain", numCourses: 4, prerequisites: [][]int{{1, 0}, {2, 1}, {3, 2}}, expected: true},
		{name: "two_separate_cycles", numCourses: 4, prerequisites: [][]int{{0, 1}, {1, 0}, {2, 3}, {3, 2}}, expected: false},
		{name: "self_loop", numCourses: 2, prerequisites: [][]int{{0, 0}}, expected: false},
		// courses 0 -> 1 -> 2 are fine; the cycle 3 -> 4 -> 5 -> 3 hangs off course 2
		{name: "cycle_after_chain", numCourses: 6, prerequisites: [][]int{{1, 0}, {2, 1}, {3, 2}, {4, 3}, {5, 4}, {3, 5}}, expected: false},
		// diamond: two routes to course 3, no cycle
		{name: "diamond", numCourses: 4, prerequisites: [][]int{{1, 0}, {2, 0}, {3, 1}, {3, 2}}, expected: true},
	}

	for _, tc := range testCases {
		t.Run(tc.name, func(t *testing.T) {
			result := canFinish(tc.numCourses, tc.prerequisites)
			assert.Equal(t, tc.expected, result)
		})
	}
}

func Test_findOrder(t *testing.T) {
	testCases := []struct {
		name          string
		numCourses    int
		prerequisites [][]int
		possible      bool
	}{
		{"leetcode_example1", 2, [][]int{{1, 0}}, true},
		{"leetcode_example2", 4, [][]int{{1, 0}, {2, 0}, {3, 1}, {3, 2}}, true},
		{"leetcode_example3", 1, [][]int{}, true},
		{"no_prereqs", 3, [][]int{}, true},
		{"two_cycle", 2, [][]int{{1, 0}, {0, 1}}, false},
		{"cycle_after_chain", 6, [][]int{{1, 0}, {2, 1}, {3, 2}, {4, 3}, {5, 4}, {3, 5}}, false},
	}

	for _, tc := range testCases {
		t.Run(tc.name, func(t *testing.T) {
			result := findOrder(tc.numCourses, tc.prerequisites)
			if tc.possible {
				assertValidOrder(t, tc.numCourses, tc.prerequisites, result)
			} else {
				assert.Equal(t, []int{}, result)
			}
		})
	}

	// a chain admits exactly one order
	t.Run("chain_unique_order", func(t *testing.T) {
		assert.Equal(t, []int{3, 1, 0, 2}, findOrder(4, [][]int{{1, 3}, {0, 1}, {2, 0}}))
	})
}

func Test_courseSchedule_matchesBrute(t *testing.T) {
	r := rand.New(rand.NewSource(1))
	cyclic, acyclic := 0, 0
	for iter := 0; iter < 3000; iter++ {
		numCourses := 1 + r.Intn(7)
		maxPairs := numCourses * (numCourses - 1)
		prerequisites := randomPrerequisites(r, numCourses, r.Intn(maxPairs+1), r.Intn(2) == 0)

		hasCycle := hasCycleBrute(numCourses, prerequisites)
		if hasCycle {
			cyclic++
		} else {
			acyclic++
		}
		if !assert.Equal(t, !hasCycle, canFinish(numCourses, prerequisites), "canFinish(%d, %v)", numCourses, prerequisites) {
			return
		}
		order := findOrder(numCourses, prerequisites)
		if hasCycle {
			if !assert.Equal(t, []int{}, order, "findOrder(%d, %v)", numCourses, prerequisites) {
				return
			}
		} else {
			assertValidOrder(t, numCourses, prerequisites, order)
		}
	}
	// both outcomes must be exercised
	assert.Greater(t, cyclic, 500)
	assert.Greater(t, acyclic, 500)
}

func Test_courseSchedule_largeInputs(t *testing.T) {
	r := rand.New(rand.NewSource(2))

	// 207's limits: 2000 courses, 5000 distinct pairs.
	// A chain through all 2000 courses in random order, plus forward pairs.
	const numCourses = 2000
	chain := r.Perm(numCourses)
	rank := make([]int, numCourses)
	for i, c := range chain {
		rank[c] = i
	}
	seen := map[[2]int]bool{}
	prerequisites := [][]int{}
	for i := 1; i < numCourses; i++ {
		seen[[2]int{chain[i], chain[i-1]}] = true
		prerequisites = append(prerequisites, []int{chain[i], chain[i-1]})
	}
	for len(prerequisites) < 4999 {
		a, b := r.Intn(numCourses), r.Intn(numCourses)
		if rank[b] < rank[a] && !seen[[2]int{a, b}] {
			seen[[2]int{a, b}] = true
			prerequisites = append(prerequisites, []int{a, b})
		}
	}
	assert.True(t, canFinish(numCourses, prerequisites))
	assert.Equal(t, chain, findOrder(numCourses, prerequisites)) // the chain forces the order

	// one back edge, from the chain's last course to its first, closes a cycle
	withCycle := append(append([][]int{}, prerequisites...), []int{chain[0], chain[numCourses-1]})
	assert.False(t, canFinish(numCourses, withCycle))
	assert.Equal(t, []int{}, findOrder(numCourses, withCycle))

	// 210 allows up to numCourses·(numCourses-1) pairs: every forward pair
	// among 1000 courses in random order is 499,500 pairs.
	const dense = 1000
	order := r.Perm(dense)
	all := make([][]int, 0, dense*(dense-1)/2)
	for i := 0; i < dense; i++ {
		for j := i + 1; j < dense; j++ {
			all = append(all, []int{order[j], order[i]})
		}
	}
	r.Shuffle(len(all), func(i, j int) { all[i], all[j] = all[j], all[i] })
	assert.True(t, canFinish(dense, all))
	assert.Equal(t, order, findOrder(dense, all)) // a complete DAG has one order
}
