package heap

import (
	"fmt"
	"math/rand/v2"
	"slices"
	"strings"
	"testing"

	"github.com/stretchr/testify/assert"
)

func Test_leastInterval(t *testing.T) {
	tests := []struct {
		name     string
		tasks    []byte
		n        int
		expected int
	}{
		{name: "leetcode_example1", tasks: []byte("AAABBB"), n: 2, expected: 8},
		{name: "leetcode_example2", tasks: []byte("AAABBB"), n: 0, expected: 6},
		{name: "leetcode_example3", tasks: []byte("AAAAAABCDEFG"), n: 2, expected: 16},
		{name: "single_task", tasks: []byte("A"), n: 5, expected: 1},
		{name: "no_cooldown_all_different", tasks: []byte("ABC"), n: 2, expected: 3},
		{name: "triple_a_cooldown_2", tasks: []byte("AAA"), n: 2, expected: 7},
		{name: "all_same_no_cooldown", tasks: []byte("AAA"), n: 0, expected: 3},
		{name: "two_tasks_equal_freq", tasks: []byte("AABB"), n: 2, expected: 5},
	}

	for _, tt := range tests {
		t.Run(tt.name, func(t *testing.T) {
			result := leastInterval(tt.tasks, tt.n)
			assert.Equal(t, tt.expected, result)

			result = leastIntervalClaude(tt.tasks, tt.n)
			assert.Equal(t, tt.expected, result)
		})
	}
}

// leastIntervalSearch tries, at every interval, each task off cooldown or
// idling, with results cached; copied from go/dsa/greedy/greedy_test.go.
func leastIntervalSearch(tasks []byte, n int) int {
	counts := map[byte]int{}
	for _, task := range tasks {
		counts[task]++
	}
	left := []int{}
	for _, count := range counts {
		left = append(left, count)
	}
	wait := make([]int, len(left))
	memo := map[string]int{}
	var search func() int
	search = func() int {
		if slices.Max(left) == 0 {
			return 0
		}
		key := fmt.Sprint(left, wait)
		if v, ok := memo[key]; ok {
			return v
		}
		saved := slices.Clone(wait)
		tick := func() {
			for i := range wait {
				wait[i] = max(0, wait[i]-1)
			}
		}
		best := -1
		if slices.Max(wait) > 0 { // idling with nothing cooling down returns to this same state
			tick()
			best = 1 + search()
			copy(wait, saved)
		}
		for i := range left {
			if left[i] > 0 && wait[i] == 0 {
				left[i]--
				tick()
				wait[i] = n
				if steps := 1 + search(); best == -1 || steps < best {
					best = steps
				}
				copy(wait, saved)
				left[i]++
			}
		}
		memo[key] = best
		return best
	}
	return search()
}

func Test_leastInterval_matchesSearch(t *testing.T) {
	r := rand.New(rand.NewPCG(621, 0))
	for trial := 0; trial < 200; trial++ {
		var b strings.Builder
		for range 1 + r.IntN(7) {
			b.WriteByte('A' + byte(r.IntN(3)))
		}
		tasks := []byte(b.String())
		n := r.IntN(4)
		want := leastIntervalSearch(tasks, n)
		assert.Equal(t, want, leastInterval(tasks, n), "%s n=%d", tasks, n)
		assert.Equal(t, want, leastIntervalClaude(tasks, n), "claude: %s n=%d", tasks, n)
	}
	// LeetCode's 10⁴ tasks: one kind with cooldown 100, then every letter evenly
	same := []byte(strings.Repeat("A", 10_000))
	assert.Equal(t, 10_000+9_999*100, leastInterval(same, 100))
	assert.Equal(t, 10_000+9_999*100, leastIntervalClaude(same, 100))
	mixed := []byte(strings.Repeat("ABCDEFGHIJKLMNOPQRSTUVWXYZ", 384))
	assert.Equal(t, len(mixed), leastIntervalClaude(mixed, 25))
}
