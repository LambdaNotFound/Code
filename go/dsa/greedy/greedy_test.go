package greedy

import (
	"fmt"
	"math/rand/v2"
	"slices"
	"sort"
	"strings"
	"testing"

	"github.com/stretchr/testify/assert"
)

// Test_videoStitching covers LeetCode 1024 on the sorting and jump-game versions.
func Test_videoStitching(t *testing.T) {
	tests := []struct {
		name  string
		clips [][]int
		time  int
		want  int
	}{
		{
			name:  "leetcode_example1",
			clips: [][]int{{0, 2}, {4, 6}, {8, 10}, {1, 9}, {1, 5}, {5, 9}},
			time:  10,
			want:  3,
		},
		{
			name:  "leetcode_example2_impossible",
			clips: [][]int{{0, 1}, {1, 2}},
			time:  5,
			want:  -1,
		},
		{
			name:  "single_clip_exact_cover",
			clips: [][]int{{0, 10}},
			time:  10,
			want:  1,
		},
		{
			name:  "two_clips_no_overlap",
			clips: [][]int{{0, 5}, {5, 10}},
			time:  10,
			want:  2,
		},
		{
			name:  "gap_in_coverage",
			clips: [][]int{{0, 3}, {5, 10}},
			time:  10,
			want:  -1,
		},
		{
			name:  "no_clip_starts_at_zero",
			clips: [][]int{{1, 5}, {5, 10}},
			time:  10,
			want:  -1,
		},
		{
			name:  "empty_clips",
			clips: [][]int{},
			time:  5,
			want:  -1,
		},
		{
			name:  "time_zero",
			clips: [][]int{{0, 5}},
			time:  0,
			want:  0,
		},
		{
			name:  "redundant_clips_picks_minimum",
			clips: [][]int{{0, 5}, {0, 5}, {0, 10}},
			time:  10,
			want:  1,
		},
		{
			name:  "unsorted_input",
			clips: [][]int{{5, 9}, {1, 5}, {0, 2}, {1, 9}},
			time:  9,
			want:  2,
		},
	}

	for _, tt := range tests {
		t.Run(tt.name, func(t *testing.T) {
			assert.Equal(t, tt.want, videoStitching(tt.clips, tt.time))
			assert.Equal(t, tt.want, videoStitchingJumpGame(tt.clips, tt.time))
		})
	}
}

func Test_videoStitchingWithinRange(t *testing.T) {
	tests := []struct {
		name      string
		clips     [][]int
		timeRange []int
		want      int
	}{
		{
			name:      "range_zero_to_ten_same_as_original",
			clips:     [][]int{{0, 2}, {4, 6}, {8, 10}, {1, 9}, {1, 5}, {5, 9}},
			timeRange: []int{0, 10},
			want:      3,
		},
		{
			name:      "range_starts_mid_two_clips",
			clips:     [][]int{{0, 4}, {2, 6}, {5, 9}},
			timeRange: []int{2, 8},
			want:      2,
		},
		{
			name:      "clip_before_range_start_reaches_in",
			clips:     [][]int{{0, 5}, {3, 9}},
			timeRange: []int{2, 9},
			want:      2,
		},
		{
			name:      "no_clip_reaches_range_start",
			clips:     [][]int{{4, 8}},
			timeRange: []int{2, 8},
			want:      -1,
		},
		{
			name:      "single_clip_exact_cover",
			clips:     [][]int{{3, 7}},
			timeRange: []int{3, 7},
			want:      1,
		},
		{
			name:      "clip_extends_beyond_range_end",
			clips:     [][]int{{2, 15}},
			timeRange: []int{2, 10},
			want:      1,
		},
		{
			name:      "two_clips_sequential",
			clips:     [][]int{{3, 6}, {5, 9}},
			timeRange: []int{3, 9},
			want:      2,
		},
		{
			name:      "gap_within_range",
			clips:     [][]int{{0, 4}, {6, 10}},
			timeRange: []int{0, 10},
			want:      -1,
		},
		{
			name:      "empty_clips",
			clips:     [][]int{},
			timeRange: []int{0, 5},
			want:      -1,
		},
		{
			name:      "range_start_equals_end",
			clips:     [][]int{{3, 7}},
			timeRange: []int{5, 5},
			want:      0,
		},
		{
			name:      "unsorted_input",
			clips:     [][]int{{5, 9}, {1, 5}, {0, 2}, {1, 9}},
			timeRange: []int{0, 9},
			want:      2,
		},
	}

	for _, tt := range tests {
		t.Run(tt.name, func(t *testing.T) {
			assert.Equal(t, tt.want, videoStitchingWithinRange(tt.clips, tt.timeRange))
		})
	}
}

// Test_canJump covers LeetCode 55 — Jump Game (greedy reachability).
//
// Branch coverage:
//   - early return false: i > reachablePosition (blocked midway)
//   - reachablePosition update: i+nums[i] > reachablePosition
//   - return true: reached end without being blocked
func Test_canJump(t *testing.T) {
	tests := []struct {
		name     string
		nums     []int
		expected bool
	}{
		// LeetCode canonical examples.
		{name: "leetcode_example1_true", nums: []int{2, 3, 1, 1, 4}, expected: true},
		{name: "leetcode_example2_false", nums: []int{3, 2, 1, 0, 4}, expected: false},
		// Single element — already at the last index.
		{name: "single_element", nums: []int{0}, expected: true},
		// Zero at the start with two elements — can't move.
		{name: "zero_first_two_elements", nums: []int{0, 1}, expected: false},
		// Large first jump clears the whole array.
		{name: "large_first_jump", nums: []int{5, 0, 0, 0, 0}, expected: true},
		// Blocked in the middle by a zero.
		{name: "blocked_by_zero_middle", nums: []int{1, 0, 2}, expected: false},
		// Every step is exactly 1 — just barely reaches the end.
		{name: "all_ones", nums: []int{1, 1, 1, 1}, expected: true},
		// Reachable position updated multiple times before blocked.
		{name: "reachable_update_then_pass", nums: []int{2, 0, 1, 0, 1}, expected: false},
	}

	for _, tt := range tests {
		t.Run(tt.name, func(t *testing.T) {
			assert.Equal(t, tt.expected, canJump(tt.nums))
		})
	}
}

func Test_canCompleteCircuit(t *testing.T) {
	testCases := []struct {
		name     string
		gas      []int
		cost     []int
		expected int
	}{
		{"case 1", []int{1, 2, 3, 4, 5}, []int{3, 4, 5, 1, 2}, 3},
		{"case 2", []int{2, 3, 4}, []int{3, 4, 3}, -1},
		{"single_station", []int{5}, []int{4}, 0},
		{"all_equal", []int{2, 2, 2}, []int{2, 2, 2}, 0},
		{"impossible", []int{1, 1, 1}, []int{2, 2, 2}, -1},
		{"start_at_zero", []int{3, 1, 1}, []int{1, 2, 2}, 0},
	}

	for _, tc := range testCases {
		t.Run(tc.name, func(t *testing.T) {
			result := canCompleteCircuit(tc.gas, tc.cost)
			assert.Equal(t, tc.expected, result)

			result = canCompleteCircuitNaive(tc.gas, tc.cost)
			assert.Equal(t, tc.expected, result)
		})
	}
}

func Test_jump(t *testing.T) {
	testCases := []struct {
		name     string
		nums     []int
		expected int
	}{
		{"case 1", []int{2, 3, 1, 1, 4}, 2},
		{"case 2", []int{2, 3, 0, 1, 4}, 2},
		{"single_element", []int{0}, 0},
		{"already_at_end", []int{5}, 0},
		{"linear_steps", []int{1, 1, 1, 1}, 3},
		{"three_jumps", []int{1, 2, 1, 1, 1}, 3},
	}

	for _, tc := range testCases {
		t.Run(tc.name, func(t *testing.T) {
			assert.Equal(t, tc.expected, jump(tc.nums))
		})
	}
}

func Test_leastInterval(t *testing.T) {
	testCases := []struct {
		name     string
		tasks    []byte
		n        int
		expected int
	}{
		{"case 1", []byte{'A', 'A', 'A', 'B', 'B', 'B'}, 2, 8},
		{"case 2", []byte{'A', 'C', 'A', 'B', 'D', 'B'}, 1, 6},
		{"case 3", []byte{'A', 'A', 'A', 'B', 'B', 'B'}, 3, 10},
		{"single_task", []byte{'A'}, 5, 1},
		{"no_idle_needed", []byte{'A', 'B', 'C', 'A', 'B', 'C'}, 2, 6},
		{"many_max_freq_tasks", []byte{'A', 'A', 'A', 'B', 'B', 'B', 'C', 'C', 'C'}, 2, 9},
	}

	for _, tc := range testCases {
		t.Run(tc.name, func(t *testing.T) {
			result := leastInterval(tc.tasks, tc.n)
			assert.Equal(t, tc.expected, result)
		})
	}
}

// jumpsBFS is the fewest jumps from index 0 to each index, by BFS over
// indices, or -1 where none reaches; it checks 55 and 45.
func jumpsBFS(nums []int) []int {
	dist := make([]int, len(nums))
	for i := range dist {
		dist[i] = -1
	}
	dist[0] = 0
	queue := []int{0}
	for len(queue) > 0 {
		i := queue[0]
		queue = queue[1:]
		for j := i + 1; j <= i+nums[i] && j < len(nums); j++ {
			if dist[j] == -1 {
				dist[j] = dist[i] + 1
				queue = append(queue, j)
			}
		}
	}
	return dist
}

func Test_jumpGame_matchesBFS(t *testing.T) {
	r := rand.New(rand.NewPCG(45, 0))
	for trial := 0; trial < 300; trial++ {
		nums := make([]int, 1+r.IntN(15))
		for i := range nums {
			nums[i] = r.IntN(4)
		}
		last := jumpsBFS(nums)[len(nums)-1]
		assert.Equal(t, last != -1, canJump(nums), "55: %v", nums)
		if last != -1 {
			assert.Equal(t, last, jump(nums), "45: %v", nums)
		}
	}
}

// gasStationWorks reports whether starting at start gets all the way round.
func gasStationWorks(gas, cost []int, start int) bool {
	tank := 0
	for k := range gas {
		i := (start + k) % len(gas)
		if tank += gas[i] - cost[i]; tank < 0 {
			return false
		}
	}
	return true
}

func Test_canCompleteCircuit_matchesNaive(t *testing.T) {
	r := rand.New(rand.NewPCG(134, 0))
	for trial := 0; trial < 300; trial++ {
		n := 1 + r.IntN(8)
		gas, cost := make([]int, n), make([]int, n)
		for i := range gas {
			gas[i], cost[i] = r.IntN(5), r.IntN(5)
		}
		got := canCompleteCircuit(gas, cost)
		if canCompleteCircuitNaive(gas, cost) == -1 {
			assert.Equal(t, -1, got, "%v %v", gas, cost)
		} else {
			// LeetCode promises a unique start, but random inputs can have
			// several, so check that the one returned works
			assert.True(t, gasStationWorks(gas, cost, got), "%v %v start %d", gas, cost, got)
		}
	}
}

// fewestClips tries every set of clips and returns the smallest that covers
// [from, to], or -1.
func fewestClips(clips [][]int, from, to int) int {
	best := -1
	for mask := 1; mask < 1<<len(clips); mask++ {
		var chosen [][]int
		for i, clip := range clips {
			if mask&(1<<i) != 0 {
				chosen = append(chosen, clip)
			}
		}
		sort.Slice(chosen, func(i, j int) bool { return chosen[i][0] < chosen[j][0] })
		reach := from
		for _, clip := range chosen {
			if clip[0] <= reach {
				reach = max(reach, clip[1])
			}
		}
		if reach >= to && (best == -1 || len(chosen) < best) {
			best = len(chosen)
		}
	}
	return best
}

func Test_videoStitching_matchesBruteForce(t *testing.T) {
	r := rand.New(rand.NewPCG(1024, 0))
	for trial := 0; trial < 300; trial++ {
		clips := make([][]int, 1+r.IntN(8))
		for i := range clips {
			start := r.IntN(10)
			clips[i] = []int{start, start + 1 + r.IntN(5)}
		}
		copyClips := func() [][]int { // the versions sort their input
			out := make([][]int, len(clips))
			for i, c := range clips {
				out[i] = []int{c[0], c[1]}
			}
			return out
		}
		time := 1 + r.IntN(10)
		want := fewestClips(clips, 0, time)
		assert.Equal(t, want, videoStitching(copyClips(), time), "%v time=%d", clips, time)
		assert.Equal(t, want, videoStitchingJumpGame(copyClips(), time), "%v time=%d", clips, time)

		from := r.IntN(5)
		to := from + 1 + r.IntN(6)
		assert.Equal(t, fewestClips(clips, from, to), videoStitchingWithinRange(copyClips(), []int{from, to}),
			"%v range=[%d,%d]", clips, from, to)
	}
}

// leastIntervalSearch finds the fewest intervals by trying, at every step,
// each task that is off cooldown, or idling, with the results cached.
func leastIntervalSearch(tasks []byte, n int) int {
	counts := map[byte]int{}
	for _, task := range tasks {
		counts[task]++
	}
	left := []int{}
	for _, count := range counts {
		left = append(left, count)
	}
	wait := make([]int, len(left)) // intervals until each task may run again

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
		tick := func() { // one interval passes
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
		assert.Equal(t, leastIntervalSearch(tasks, n), leastInterval(tasks, n), "%s n=%d", tasks, n)
	}
}

func Test_greedy_largestInputs(t *testing.T) {
	// 55 and 45: LeetCode's 10⁴ elements
	ones := make([]int, 10_000)
	for i := range ones {
		ones[i] = 1
	}
	assert.True(t, canJump(ones))
	assert.Equal(t, 9_999, jump(ones))
	ones[5_000] = 0
	assert.False(t, canJump(ones))

	// 134: 10⁵ stations, each a loss of 1 but the last, which gains enough for all
	n := 100_000
	gas, cost := make([]int, n), make([]int, n)
	for i := range gas {
		gas[i], cost[i] = 1, 2
	}
	gas[n-1] = n + 1 // gains n - 1 + 1 > the n - 1 lost elsewhere
	assert.Equal(t, n-1, canCompleteCircuit(gas, cost))

	// 621: 10⁴ copies of one task with cooldown 100 idle 100 between each pair
	same := []byte(strings.Repeat("A", 10_000))
	assert.Equal(t, 10_000+9_999*100, leastInterval(same, 100))
	// every letter equally often with cooldown 25: never idle
	mixed := []byte(strings.Repeat("ABCDEFGHIJKLMNOPQRSTUVWXYZ", 384))
	assert.Equal(t, len(mixed), leastInterval(mixed, 25))
}
