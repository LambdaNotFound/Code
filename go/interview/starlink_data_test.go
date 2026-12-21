package interview

import (
	"math/rand"
	"testing"

	"github.com/stretchr/testify/assert"
)

func Test_lastNonOverlapping(t *testing.T) {
	windows := []Window{
		{start: 0, end: 3},
		{start: 2, end: 5},
		{start: 5, end: 8},
		{start: 6, end: 9},
	}

	t.Run("no_prior_non_overlapping", func(t *testing.T) {
		assert.Equal(t, -1, lastNonOverlapping(windows, 1))
	})

	t.Run("finds_non_overlapping_predecessor", func(t *testing.T) {
		// windows[2].start=5, windows[0].end=3<=5 and windows[1].end=5<=5 → last is index 1
		assert.Equal(t, 1, lastNonOverlapping(windows, 2))
	})

	t.Run("first_window_has_no_predecessor", func(t *testing.T) {
		assert.Equal(t, -1, lastNonOverlapping(windows, 0))
	})
}

func Test_maxData(t *testing.T) {
	t.Run("empty_windows", func(t *testing.T) {
		total, chosen := maxData([]Window{})
		assert.Equal(t, 0, total)
		assert.Nil(t, chosen)
	})

	t.Run("single_window", func(t *testing.T) {
		windows := []Window{{start: 0, end: 5, data: 10, satID: 1}}
		total, chosen := maxData(windows)
		assert.Equal(t, 10, total)
		assert.Len(t, chosen, 1)
	})

	t.Run("non_overlapping_all_selected", func(t *testing.T) {
		windows := []Window{
			{start: 0, end: 3, data: 10, satID: 1},
			{start: 3, end: 6, data: 20, satID: 2},
			{start: 6, end: 9, data: 15, satID: 3},
		}
		total, chosen := maxData(windows)
		assert.Equal(t, 45, total)
		assert.Len(t, chosen, 3)
	})

	t.Run("overlapping_best_combination", func(t *testing.T) {
		windows := []Window{
			{start: 0, end: 3, data: 10, satID: 1},
			{start: 1, end: 4, data: 15, satID: 2},
			{start: 5, end: 8, data: 20, satID: 1},
		}
		// windows[1] (15) and windows[2] (20) don't overlap → total 35
		total, _ := maxData(windows)
		assert.Equal(t, 35, total)
	})

	t.Run("driver_example", func(t *testing.T) {
		maxDataTest() // covers the demo driver
	})
}

func Test_maxData_matchesBruteForce(t *testing.T) {
	rng := rand.New(rand.NewSource(1))
	for round := 0; round < 2000; round++ {
		windows := make([]Window, rng.Intn(9))
		for i := range windows {
			start := rng.Intn(15)
			windows[i] = Window{start: start, end: start + 1 + rng.Intn(6), data: 1 + rng.Intn(20), satID: i}
		}
		total := func(set []Window) (sum int, ok bool) {
			for i, a := range set {
				sum += a.data
				for _, b := range set[:i] {
					if a.start < b.end && b.start < a.end {
						return 0, false
					}
				}
			}
			return sum, true
		}
		want := 0
		for mask := 0; mask < 1<<len(windows); mask++ {
			var set []Window
			for i, w := range windows {
				if mask>>i&1 == 1 {
					set = append(set, w)
				}
			}
			if sum, ok := total(set); ok {
				want = max(want, sum)
			}
		}
		got, chosen := maxData(append([]Window{}, windows...))
		assert.Equal(t, want, got, "%v", windows)
		sum, ok := total(chosen)
		assert.True(t, ok, "the chosen windows overlap: %v", chosen)
		assert.Equal(t, got, sum)
	}
}
