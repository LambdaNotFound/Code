package heap

import (
	"math/rand/v2"
	"testing"

	"github.com/stretchr/testify/assert"
)

func Test_smallestChair(t *testing.T) {
	tests := []struct {
		name         string
		times        [][]int
		targetFriend int
		want         int
	}{
		{
			// Friend 1 arrives at 2, friends 0 and 2 arrive at 1 and 4.
			// Friend 0 takes chair 0. Friend 1 arrives at 2 (chair 0 still occupied until 3), takes chair 1.
			name:         "leetcode_example_1",
			times:        [][]int{{1, 4}, {2, 3}, {4, 6}},
			targetFriend: 1,
			want:         1,
		},
		{
			// Friend 1 arrives at 2; friend 0 leaves at 1 so chair 0 is free.
			name:         "leetcode_example_2",
			times:        [][]int{{3, 10}, {1, 5}, {2, 6}},
			targetFriend: 0,
			want:         2,
		},
		{
			// Only one friend — always gets chair 0.
			name:         "single_friend",
			times:        [][]int{{1, 5}},
			targetFriend: 0,
			want:         0,
		},
		{
			// Friends arrive sequentially, each after the previous leaves.
			// All reuse chair 0 in turn; target is the last one.
			name:         "sequential_reuse_chair_0",
			times:        [][]int{{1, 2}, {3, 4}, {5, 6}},
			targetFriend: 2,
			want:         0,
		},
		{
			// Friends 0 and 1 overlap (0→[5,10], 1→[1,20]).
			// After sorting: friend 1 arrives at 1 (chair 0), friend 0 arrives at 5 (chair 1).
			// Target is friend 0 (arrival 5) → chair 1.
			name:         "target_gets_second_chair",
			times:        [][]int{{5, 10}, {1, 20}},
			targetFriend: 0,
			want:         1,
		},
		{
			// Friends 0,1,2 all arrive before target and all leave before target arrives.
			// Sorted: [1,5],[2,6],[3,7],[10,15]
			// At target arrival (10) all three chairs (0,1,2) pile into availableHeap together,
			// forcing the heap comparator to run for the 2nd and 3rd pushes before picking chair 0.
			name:         "multiple_freed_seats_comparator_invoked",
			times:        [][]int{{1, 5}, {2, 6}, {3, 7}, {10, 15}},
			targetFriend: 3,
			want:         0,
		},
	}

	for _, tt := range tests {
		t.Run(tt.name, func(t *testing.T) {
			assert.Equal(t, tt.want, smallestChair(tt.times, tt.targetFriend))
		})
	}
}

// chairBySimulation steps through time: at each moment people leave first,
// then each arrival takes the smallest empty chair.
func chairBySimulation(times [][]int, targetFriend int) int {
	end := 0
	for _, t := range times {
		end = max(end, t[1])
	}
	var chairs []int // chairs[c] = the friend sitting there, or -1
	for moment := 0; moment <= end; moment++ {
		for c, friend := range chairs {
			if friend != -1 && times[friend][1] == moment {
				chairs[c] = -1
			}
		}
		for friend, t := range times {
			if t[0] != moment {
				continue
			}
			c := 0
			for c < len(chairs) && chairs[c] != -1 {
				c++
			}
			if c == len(chairs) {
				chairs = append(chairs, -1)
			}
			chairs[c] = friend
			if friend == targetFriend {
				return c
			}
		}
	}
	return -1
}

func Test_smallestChair_matchesSimulation(t *testing.T) {
	r := rand.New(rand.NewPCG(1942, 0))
	for trial := 0; trial < 300; trial++ {
		n := 2 + r.IntN(8)
		arrivals := r.Perm(20)[:n] // distinct arrival times, as LeetCode promises
		times := make([][]int, n)
		for i, a := range arrivals {
			times[i] = []int{a, a + 1 + r.IntN(8)}
		}
		target := r.IntN(n)
		want := chairBySimulation(times, target)
		copied := make([][]int, n)
		for i, t := range times {
			copied[i] = []int{t[0], t[1]}
		}
		assert.Equal(t, want, smallestChair(copied, target), "%v target=%d", times, target)
	}
}
