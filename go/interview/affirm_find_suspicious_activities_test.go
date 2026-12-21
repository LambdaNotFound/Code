package interview

import (
	"math/rand"
	"strconv"
	"testing"

	"github.com/stretchr/testify/assert"
)

/**
 * findSuspiciousActivities
 *
 * Each activity is encoded as "name,city,action".
 * The function performs a BFS starting from the seed suspicious activities,
 * expanding to any newActivity that is "similar" (differs in at most k fields).
 * The expected output contains only activities from newActivities that are
 * reachable from the seed set.
 */

func Test_findSuspiciousActivities(t *testing.T) {
	testCases := []struct {
		name                 string
		suspiciousActivities [][]string
		newActivities        [][]string
		k                    int
		expected             [][]string
	}{
		{
			name:                 "empty_new_activities_returns_nil",
			suspiciousActivities: [][]string{{"Brad", "San Francisco", "withdraw"}},
			newActivities:        [][]string{},
			k:                    2,
			expected:             nil,
		},
		{
			name: "example_from_spec",
			suspiciousActivities: [][]string{
				{"Brad", "San Francisco", "withdraw"},
			},
			newActivities: [][]string{
				{"Joe", "Miami", "withdraw"},
				{"John", "San Francisco", "deposit"},
				{"Albert", "London", "withdraw"},
				{"Diana", "London", "withdraw"},
				{"Diana", "San Francisco", "withdraw"},
				{"Joe", "New York", "updateaddress"},
			},
			k: 2,
			expected: [][]string{
				{"Albert", "London", "withdraw"},
				{"Diana", "London", "withdraw"},
				{"Diana", "San Francisco", "withdraw"},
			},
		},
	}

	impls := []struct {
		name string
		fn   func([][]string, [][]string, int) [][]string
	}{
		{"BFS_quadratic", findSuspiciousActivities},
		{"BFS_inverted_index", findSuspiciousActivitiesOpt},
		{"union_find", findSuspiciousActivitiesUF},
	}

	for _, tc := range testCases {
		for _, impl := range impls {
			t.Run(tc.name+"/"+impl.name, func(t *testing.T) {
				result := impl.fn(tc.suspiciousActivities, tc.newActivities, tc.k)
				assert.ElementsMatch(t, tc.expected, result)
			})
		}
	}
}

// The three approaches must agree. The separators in the values would make two
// different activities share a key if comboKey didn't record lengths.
func Test_findSuspiciousActivities_implementationsAgree(t *testing.T) {
	rng := rand.New(rand.NewSource(1))
	values := []string{"a", "b", "c", "a|1:b", "b|1:c", "1:a", ""}
	activities := func(n int) [][]string {
		out := make([][]string, n)
		for i := range out {
			out[i] = []string{values[rng.Intn(len(values))], values[rng.Intn(len(values))], values[rng.Intn(len(values))]}
		}
		return out
	}
	for round := 0; round < 500; round++ {
		seeds, fresh, k := activities(1+rng.Intn(2)), activities(1+rng.Intn(12)), 1+rng.Intn(3)
		want := findSuspiciousActivities(seeds, fresh, k)
		assert.ElementsMatch(t, want, findSuspiciousActivitiesOpt(seeds, fresh, k), "%q %q k=%d", seeds, fresh, k)
		assert.ElementsMatch(t, want, findSuspiciousActivitiesUF(seeds, fresh, k), "%q %q k=%d", seeds, fresh, k)
	}
}

func Test_comboKey_separatorsInValues(t *testing.T) {
	assert.NotEqual(t,
		comboKey([]string{"a|1:b", "c"}, []int{0, 1}),
		comboKey([]string{"a", "b|1:c"}, []int{0, 1}))
}

// 20,000 activities under one key: rescanning the index entry for each of them
// would take 400 million steps.
func Test_findSuspiciousActivitiesOpt_oneSharedKey(t *testing.T) {
	fresh := make([][]string, 20000)
	for i := range fresh {
		fresh[i] = []string{"x", "y", strconv.Itoa(i)}
	}
	assert.Len(t, findSuspiciousActivitiesOpt([][]string{{"x", "y", "z"}}, fresh, 2), len(fresh))
}
