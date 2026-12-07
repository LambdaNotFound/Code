package dp

import (
	"math/rand/v2"
	"testing"

	"github.com/stretchr/testify/assert"
)

func Test_jobScheduling(t *testing.T) {
	testCases := []struct {
		name      string
		startTime []int
		endTime   []int
		profit    []int
		expected  int
	}{
		{
			"case 1",
			[]int{1, 2, 3, 3},
			[]int{3, 4, 5, 6},
			[]int{50, 10, 40, 70},
			120,
		},
		{
			"case 2",
			[]int{1, 2, 3, 4, 6},
			[]int{3, 5, 10, 6, 9},
			[]int{20, 20, 100, 70, 60},
			150,
		},
		{
			"case 3",
			[]int{1, 1, 1},
			[]int{2, 3, 4},
			[]int{5, 6, 4},
			6,
		},
		{
			name:      "single_job",
			startTime: []int{5},
			endTime:   []int{10},
			profit:    []int{42},
			expected:  42,
		},
		{
			name:      "non_overlapping_take_all",
			startTime: []int{1, 3, 5},
			endTime:   []int{3, 5, 7},
			profit:    []int{10, 20, 30},
			expected:  60,
		},
		{
			name:      "all_overlapping_take_best",
			startTime: []int{1, 1, 1},
			endTime:   []int{10, 10, 10},
			profit:    []int{5, 15, 8},
			expected:  15,
		},
	}

	for _, tc := range testCases {
		t.Run(tc.name, func(t *testing.T) {
			result := jobScheduling(tc.startTime, tc.endTime, tc.profit)
			assert.Equal(t, tc.expected, result)

			result = jobSchedulingMemoization(tc.startTime, tc.endTime, tc.profit)
			assert.Equal(t, tc.expected, result)
		})
	}
}

// jobSchedulingBruteForce tries every subset of jobs, keeping those with no overlap.
func jobSchedulingBruteForce(startTime, endTime, profit []int) int {
	best := 0
	for mask := 0; mask < 1<<len(startTime); mask++ {
		total, ok := 0, true
		for i := range startTime {
			if mask&(1<<i) == 0 {
				continue
			}
			total += profit[i]
			for j := i + 1; j < len(startTime) && ok; j++ {
				if mask&(1<<j) != 0 && startTime[i] < endTime[j] && startTime[j] < endTime[i] {
					ok = false // overlapping; a job may start when another ends
				}
			}
		}
		if ok {
			best = max(best, total)
		}
	}
	return best
}

func Test_jobScheduling_matchesBruteForce(t *testing.T) {
	r := rand.New(rand.NewPCG(1235, 0))
	for trial := 0; trial < 300; trial++ {
		n := 1 + r.IntN(10)
		startTime, endTime, profit := make([]int, n), make([]int, n), make([]int, n)
		for i := range n {
			startTime[i] = 1 + r.IntN(10)
			endTime[i] = startTime[i] + 1 + r.IntN(5)
			profit[i] = 1 + r.IntN(20)
		}
		want := jobSchedulingBruteForce(startTime, endTime, profit)
		assert.Equal(t, want, jobScheduling(startTime, endTime, profit), "%v %v %v", startTime, endTime, profit)
		assert.Equal(t, want, jobSchedulingMemoization(startTime, endTime, profit), "%v %v %v", startTime, endTime, profit)
	}
}

func Test_jobScheduling_largestInput(t *testing.T) {
	// LeetCode's most jobs, 5 × 10⁴: back-to-back jobs of profit 1, each one
	// starting when the last ends, take all of them; a long overlapping job is worth less
	const n = 50_000
	startTime, endTime, profit := make([]int, n), make([]int, n), make([]int, n)
	for i := range n {
		startTime[i], endTime[i], profit[i] = i+1, i+2, 1
	}
	startTime[n-1], endTime[n-1], profit[n-1] = 1, n+1, n-2 // spans every other job
	assert.Equal(t, n-1, jobScheduling(startTime, endTime, profit))
	assert.Equal(t, n-1, jobSchedulingMemoization(startTime, endTime, profit))
}
