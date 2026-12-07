package hashtable

import (
	"math/rand/v2"
	"slices"
	"sort"
	"testing"

	"github.com/stretchr/testify/assert"
)

func Test_mostVisitedPattern(t *testing.T) {
	tests := []struct {
		name      string
		username  []string
		timestamp []int
		website   []string
		expected  []string
	}{
		{
			// LeetCode example: joe visits [home, about, career]; james visits [home, cart, maps, home, about]
			// joe's pattern (home,about,career)=1; james's patterns include (home,cart,maps),(home,cart,home)... etc.
			// (home,about,career) appears only for joe; pick lexicographically smallest with max count
			name:      "leetcode_example",
			username:  []string{"joe", "joe", "joe", "james", "james", "james", "james", "mary", "mary", "mary"},
			timestamp: []int{1, 2, 3, 4, 5, 6, 7, 8, 9, 10},
			website:   []string{"home", "about", "career", "home", "cart", "maps", "home", "home", "about", "career"},
			expected:  []string{"home", "about", "career"},
		},
		{
			// Two users share one 3-sequence pattern → count=2 wins
			name:      "shared_pattern_wins",
			username:  []string{"alice", "alice", "alice", "bob", "bob", "bob"},
			timestamp: []int{1, 2, 3, 4, 5, 6},
			website:   []string{"a", "b", "c", "a", "b", "c"},
			expected:  []string{"a", "b", "c"},
		},
		{
			// Single user with exactly 3 visits
			name:      "single_user_3_visits",
			username:  []string{"u", "u", "u"},
			timestamp: []int{3, 1, 2},
			website:   []string{"z", "x", "y"},
			expected:  []string{"x", "y", "z"},
		},
		{
			// Lexicographic tiebreak: two patterns tied at count=1, pick lex smallest
			name:      "lexicographic_tiebreak",
			username:  []string{"alice", "alice", "alice", "bob", "bob", "bob"},
			timestamp: []int{1, 2, 3, 4, 5, 6},
			website:   []string{"a", "b", "c", "d", "e", "f"},
			expected:  []string{"a", "b", "c"},
		},
		{
			// user "bob" has only 2 visits — skipped via the len(sequence) < 3 continue branch
			name:      "user_with_fewer_than_3_visits",
			username:  []string{"alice", "alice", "alice", "bob", "bob"},
			timestamp: []int{1, 2, 3, 4, 5},
			website:   []string{"x", "y", "z", "x", "y"},
			expected:  []string{"x", "y", "z"},
		},
		{
			// Tied patterns share first element but differ on second:
			// alice→(a,b,c), bob→(a,d,e) both count=1 → sort compares second element "b"<"d"
			name:      "tiebreak_same_first_diff_second",
			username:  []string{"alice", "alice", "alice", "bob", "bob", "bob"},
			timestamp: []int{1, 2, 3, 4, 5, 6},
			website:   []string{"a", "b", "c", "a", "d", "e"},
			expected:  []string{"a", "b", "c"},
		},
		{
			// Tied patterns share first and second element but differ on third:
			// alice→(a,b,c), bob→(a,b,d) both count=1 → sort falls through to third element "c"<"d"
			name:      "tiebreak_same_first_second_diff_third",
			username:  []string{"alice", "alice", "alice", "bob", "bob", "bob"},
			timestamp: []int{1, 2, 3, 4, 5, 6},
			website:   []string{"a", "b", "c", "a", "b", "d"},
			expected:  []string{"a", "b", "c"},
		},
		{
			// u1 visits x, y, z twice: four ordered triples of one pattern, but
			// one user, so (x, y, z) scores 1 while (a, b, c) scores 2
			name:      "user_repeating_a_pattern_counts_once",
			username:  []string{"u1", "u1", "u1", "u1", "u1", "u1", "u2", "u2", "u2", "u3", "u3", "u3"},
			timestamp: []int{1, 2, 3, 4, 5, 6, 1, 2, 3, 1, 2, 3},
			website:   []string{"x", "y", "z", "x", "y", "z", "a", "b", "c", "a", "b", "c"},
			expected:  []string{"a", "b", "c"},
		},
	}

	for _, tt := range tests {
		t.Run(tt.name, func(t *testing.T) {
			assert.Equal(t, tt.expected, mostVisitedPattern(tt.username, tt.timestamp, tt.website))
			assert.Equal(t, tt.expected, mostVisitedPatternClaude(tt.username, tt.timestamp, tt.website))
		})
	}
}

func Test_lessPattern(t *testing.T) {
	tests := []struct {
		name     string
		a, b     [3]string
		expected bool
	}{
		{
			name:     "first_element_less",
			a:        [3]string{"a", "z", "z"},
			b:        [3]string{"b", "z", "z"},
			expected: true,
		},
		{
			name:     "first_element_greater",
			a:        [3]string{"b", "z", "z"},
			b:        [3]string{"a", "z", "z"},
			expected: false,
		},
		{
			name:     "second_element_less",
			a:        [3]string{"a", "b", "z"},
			b:        [3]string{"a", "c", "z"},
			expected: true,
		},
		{
			name:     "second_element_greater",
			a:        [3]string{"a", "c", "z"},
			b:        [3]string{"a", "b", "z"},
			expected: false,
		},
		{
			name:     "third_element_less",
			a:        [3]string{"a", "b", "c"},
			b:        [3]string{"a", "b", "d"},
			expected: true,
		},
		{
			name:     "third_element_greater",
			a:        [3]string{"a", "b", "d"},
			b:        [3]string{"a", "b", "c"},
			expected: false,
		},
	}

	for _, tt := range tests {
		t.Run(tt.name, func(t *testing.T) {
			assert.Equal(t, tt.expected, lessPattern(tt.a, tt.b))
		})
	}
}

// mostVisitedReference scores every possible pattern by asking each user
// whether it is a subsequence of their visits in time order.
func mostVisitedReference(username []string, timestamp []int, website []string) []string {
	order := make([]int, len(username))
	for i := range order {
		order[i] = i
	}
	sort.Slice(order, func(a, b int) bool { return timestamp[order[a]] < timestamp[order[b]] })
	visits := map[string][]string{}
	sites := map[string]bool{}
	for _, i := range order {
		visits[username[i]] = append(visits[username[i]], website[i])
		sites[website[i]] = true
	}
	var names []string
	for site := range sites {
		names = append(names, site)
	}
	sort.Strings(names) // patterns are tried in lexicographic order

	isSubsequence := func(pattern []string, seq []string) bool {
		k := 0
		for _, site := range seq {
			if k < len(pattern) && site == pattern[k] {
				k++
			}
		}
		return k == len(pattern)
	}
	var best []string
	bestScore := 0
	for _, a := range names {
		for _, b := range names {
			for _, c := range names {
				pattern := []string{a, b, c}
				score := 0
				for _, seq := range visits {
					if isSubsequence(pattern, seq) {
						score++
					}
				}
				if score > bestScore {
					best, bestScore = pattern, score
				}
			}
		}
	}
	return best
}

func Test_mostVisitedPattern_matchesReference(t *testing.T) {
	r := rand.New(rand.NewPCG(1152, 0))
	users := []string{"ann", "bob", "cid"}
	sites := []string{"a", "b", "c", "d"}
	for trial := 0; trial < 300; trial++ {
		n := 3 + r.IntN(10)
		username, timestamp, website := make([]string, n), r.Perm(n), make([]string, n)
		for i := range username {
			username[i] = users[r.IntN(len(users))]
			website[i] = sites[r.IntN(len(sites))]
		}
		username[0], username[1], username[2] = "ann", "ann", "ann" // someone has 3 visits
		want := mostVisitedReference(username, timestamp, website)
		for name, visited := range map[string]func([]string, []int, []string) []string{
			"original": mostVisitedPattern, "claude": mostVisitedPatternClaude,
		} {
			got := visited(slices.Clone(username), slices.Clone(timestamp), slices.Clone(website))
			assert.Equal(t, want, got, "%s: %v %v %v", name, username, timestamp, website)
		}
	}
}
