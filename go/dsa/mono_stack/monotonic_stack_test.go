package monostack

import (
	"math/rand/v2"
	"slices"
	"strings"
	"testing"

	"github.com/stretchr/testify/assert"
)

func Test_trap(t *testing.T) {
	tests := []struct {
		name     string
		height   []int
		expected int
	}{
		{"leetcode_example1", []int{0, 1, 0, 2, 1, 0, 1, 3, 2, 1, 2, 1}, 6},
		{"leetcode_example2", []int{4, 2, 0, 3, 2, 5}, 9},
		{"all_zeros", []int{0, 0, 0}, 0},
		{"no_water", []int{1, 2, 3}, 0},
		{"flat", []int{3, 3, 3}, 0},
		{"single", []int{5}, 0},
		{"two_walls", []int{5, 0, 5}, 5},
	}

	for _, tt := range tests {
		t.Run(tt.name, func(t *testing.T) {
			assert.Equal(t, tt.expected, trap(tt.height))
		})
	}
}

// waterByWalls fills each bar to the lower of the tallest walls on its two
// sides, from prefix and suffix maxima.
func waterByWalls(height []int) int {
	n := len(height)
	leftMax, rightMax := make([]int, n), make([]int, n)
	for i := range n {
		leftMax[i] = height[i]
		if i > 0 {
			leftMax[i] = max(leftMax[i-1], height[i])
		}
	}
	for i := n - 1; i >= 0; i-- {
		rightMax[i] = height[i]
		if i < n-1 {
			rightMax[i] = max(rightMax[i+1], height[i])
		}
	}
	water := 0
	for i := range n {
		water += min(leftMax[i], rightMax[i]) - height[i]
	}
	return water
}

func randomInts(r *rand.Rand, n, lo, hi int) []int {
	nums := make([]int, n)
	for i := range nums {
		nums[i] = lo + r.IntN(hi-lo+1)
	}
	return nums
}

func Test_trap_matchesWalls(t *testing.T) {
	r := rand.New(rand.NewPCG(42, 0))
	for trial := 0; trial < 500; trial++ {
		height := randomInts(r, 1+r.IntN(20), 0, 5)
		assert.Equal(t, waterByWalls(height), trap(height), "%v", height)
	}
	height := randomInts(r, 20_000, 0, 100_000) // LeetCode's limits
	assert.Equal(t, waterByWalls(height), trap(height))
}

func Test_largestRectangleArea(t *testing.T) {
	tests := []struct {
		name     string
		heights  []int
		expected int
	}{
		{"leetcode_example1", []int{2, 1, 5, 6, 2, 3}, 10},
		{"leetcode_example2", []int{2, 4}, 4},
		{"single", []int{7}, 7},
		{"zero_bar", []int{0}, 0},
		{"increasing", []int{1, 2, 3, 4, 5}, 9},
		{"decreasing", []int{5, 4, 3, 2, 1}, 9},
		{"equal", []int{3, 3, 3}, 9},
		{"valley", []int{4, 0, 4}, 4},
	}

	for _, tt := range tests {
		t.Run(tt.name, func(t *testing.T) {
			assert.Equal(t, tt.expected, largestRectangleArea(tt.heights))
		})
	}
}

// rectangleByPairs tries every span [i, j], with the span's lowest bar as the
// rectangle's height.
func rectangleByPairs(heights []int) int {
	best := 0
	for i := range heights {
		low := heights[i]
		for j := i; j < len(heights); j++ {
			low = min(low, heights[j])
			best = max(best, low*(j-i+1))
		}
	}
	return best
}

func Test_largestRectangleArea_matchesPairs(t *testing.T) {
	r := rand.New(rand.NewPCG(84, 0))
	for trial := 0; trial < 500; trial++ {
		heights := randomInts(r, 1+r.IntN(20), 0, 6)
		assert.Equal(t, rectangleByPairs(heights), largestRectangleArea(heights), "%v", heights)
	}
}

func Test_largestRectangleArea_largestInputs(t *testing.T) {
	// LeetCode's limits: 10⁵ bars of height at most 10⁴
	equal := make([]int, 100_000)
	for i := range equal {
		equal[i] = 10_000
	}
	assert.Equal(t, 1_000_000_000, largestRectangleArea(equal))

	rising := make([]int, 10_000) // 1, 2, …, 10⁴: bar i spans to the end
	want := 0
	for i := range rising {
		rising[i] = i + 1
		want = max(want, (i+1)*(len(rising)-i))
	}
	assert.Equal(t, want, largestRectangleArea(rising))
}

func Test_largestRectangleArea_leavesSpareCapacity(t *testing.T) {
	heights := make([]int, 3, 4)
	copy(heights, []int{2, 1, 2})
	heights[:4][3] = 7 // the slot an append would write
	assert.Equal(t, 3, largestRectangleArea(heights))
	assert.Equal(t, 7, heights[:4][3])
}

func Test_dailyTemperatures(t *testing.T) {
	tests := []struct {
		name         string
		temperatures []int
		expected     []int
	}{
		{"leetcode_1", []int{73, 74, 75, 71, 69, 72, 76, 73}, []int{1, 1, 4, 2, 1, 1, 0, 0}},
		{"leetcode_2", []int{30, 40, 50, 60}, []int{1, 1, 1, 0}},
		{"leetcode_3", []int{30, 60, 90}, []int{1, 1, 0}},
		{"all_same", []int{70, 70, 70}, []int{0, 0, 0}},
		{"decreasing", []int{90, 80, 70}, []int{0, 0, 0}},
		{"single", []int{42}, []int{0}},
		{"valley", []int{50, 40, 60}, []int{2, 1, 0}},
	}

	for _, tt := range tests {
		t.Run(tt.name, func(t *testing.T) {
			assert.Equal(t, tt.expected, dailyTemperatures(tt.temperatures), "dailyTemperatures")
			assert.Equal(t, tt.expected, dailyTemperaturesRightToLeft(tt.temperatures), "dailyTemperaturesRightToLeft")
		})
	}
}

// waitsByScanning looks ahead from each day for the first warmer one.
func waitsByScanning(temperatures []int) []int {
	waits := make([]int, len(temperatures))
	for i, temp := range temperatures {
		for j := i + 1; j < len(temperatures); j++ {
			if temperatures[j] > temp {
				waits[i] = j - i
				break
			}
		}
	}
	return waits
}

func Test_dailyTemperatures_matchesScanning(t *testing.T) {
	r := rand.New(rand.NewPCG(739, 0))
	check := func(temperatures []int) {
		want := waitsByScanning(temperatures)
		assert.Equal(t, want, dailyTemperatures(temperatures), "dailyTemperatures %v", temperatures)
		assert.Equal(t, want, dailyTemperaturesRightToLeft(temperatures), "dailyTemperaturesRightToLeft %v", temperatures)
	}
	for trial := 0; trial < 500; trial++ {
		check(randomInts(r, 1+r.IntN(20), 30, 35)) // few values, so ties are common
	}
	check(randomInts(r, 100_000, 30, 100)) // LeetCode's limits

	same := make([]int, 100_000)
	for i := range same {
		same[i] = 70
	}
	assert.Equal(t, make([]int, 100_000), dailyTemperatures(same))
	assert.Equal(t, make([]int, 100_000), dailyTemperaturesRightToLeft(same))
}

func Test_removeDuplicateLetters(t *testing.T) {
	tests := []struct {
		name     string
		s        string
		expected string
	}{
		{"leetcode_example1", "bcabc", "abc"},
		{"leetcode_example2", "cbacdcbc", "acdb"},
		{"single_char", "a", "a"},
		{"all_same", "aaaa", "a"},
		{"already_unique", "abc", "abc"},
		{"reverse_sorted", "dcba", "dcba"},
		{"repeated_pairs", "abacb", "abc"},
	}

	for _, tt := range tests {
		t.Run(tt.name, func(t *testing.T) {
			assert.Equal(t, tt.expected, removeDuplicateLetters(tt.s))
		})
	}
}

// smallestBySubsets tries every subsequence and keeps the smallest that
// holds each distinct letter of s exactly once.
func smallestBySubsets(s string) string {
	distinct := map[byte]bool{}
	for i := range s {
		distinct[s[i]] = true
	}
	best := ""
	for mask := 1; mask < 1<<len(s); mask++ {
		var sub []byte
		seen := map[byte]bool{}
		ok := true
		for i := range s {
			if mask&(1<<i) != 0 {
				if seen[s[i]] {
					ok = false
					break
				}
				seen[s[i]] = true
				sub = append(sub, s[i])
			}
		}
		if ok && len(seen) == len(distinct) && (best == "" || string(sub) < best) {
			best = string(sub)
		}
	}
	return best
}

func Test_removeDuplicateLetters_matchesSubsets(t *testing.T) {
	r := rand.New(rand.NewPCG(316, 0))
	for trial := 0; trial < 300; trial++ {
		b := make([]byte, 1+r.IntN(10))
		for i := range b {
			b[i] = 'a' + byte(r.IntN(4))
		}
		s := string(b)
		assert.Equal(t, smallestBySubsets(s), removeDuplicateLetters(s), "%q", s)
	}
}

func Test_removeDuplicateLetters_largestInputs(t *testing.T) {
	// LeetCode's 10⁴ letters. The alphabet's first copy is already the answer;
	// with the alphabet reversed, a comes from one copy, b from a later one,
	// and so on, which 26 or more copies allow
	alphabet := "abcdefghijklmnopqrstuvwxyz"
	reversed := []byte(alphabet)
	slices.Reverse(reversed)
	assert.Equal(t, alphabet, removeDuplicateLetters(strings.Repeat(alphabet, 384)))
	assert.Equal(t, alphabet, removeDuplicateLetters(strings.Repeat(string(reversed), 384)))
}
