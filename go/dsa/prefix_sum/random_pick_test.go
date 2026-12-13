package prefixsum

import (
	"math/rand"
	"testing"

	"github.com/stretchr/testify/assert"
)

func Test_indexFor(t *testing.T) {
	// w = [1, 3, 2] lays out 0 | 1 2 3 | 4 5.
	s := Constructor([]int{1, 3, 2})
	want := []int{0, 1, 1, 1, 2, 2}
	for r, idx := range want {
		assert.Equal(t, idx, s.indexFor(r), "r=%d", r)
	}
}

// Test_indexFor_exhaustive feeds indexFor every r in [0, total): index i must
// receive exactly w[i] of them, which makes PickIndex's odds w[i]/total.
func Test_indexFor_exhaustive(t *testing.T) {
	rng := rand.New(rand.NewSource(528))
	for trial := 0; trial < 300; trial++ {
		w := make([]int, 1+rng.Intn(20))
		total := 0
		for i := range w {
			w[i] = 1 + rng.Intn(20)
			total += w[i]
		}
		s := Constructor(w)
		got := make([]int, len(w))
		for r := 0; r < total; r++ {
			got[s.indexFor(r)]++
		}
		assert.Equal(t, w, got, "w=%v", w)
	}
}

func Test_indexFor_largeInput(t *testing.T) {
	// LeetCode's limits: 10^4 weights of up to 10^5, a total near 10^9.
	rng := rand.New(rand.NewSource(1))
	w := make([]int, 10_000)
	for i := range w {
		w[i] = 1 + rng.Intn(100_000)
	}
	s := Constructor(w)
	start := 0
	for i, weight := range w {
		// the first and last r of index i's range
		assert.Equal(t, i, s.indexFor(start))
		assert.Equal(t, i, s.indexFor(start+weight-1))
		start += weight
	}
}

func Test_PickIndex(t *testing.T) {
	t.Run("single_weight_always_zero", func(t *testing.T) {
		s := Constructor([]int{10})
		for i := 0; i < 20; i++ {
			assert.Equal(t, 0, s.PickIndex())
		}
	})

	t.Run("returns_valid_index", func(t *testing.T) {
		weights := []int{1, 2, 3, 4}
		s := Constructor(weights)
		for i := 0; i < 100; i++ {
			idx := s.PickIndex()
			assert.True(t, idx >= 0 && idx < len(weights),
				"PickIndex %d out of range [0, %d)", idx, len(weights))
		}
	})

	t.Run("two_equal_weights_both_reachable", func(t *testing.T) {
		s := Constructor([]int{1, 1})
		seen := map[int]bool{}
		for i := 0; i < 200; i++ {
			seen[s.PickIndex()] = true
		}
		assert.True(t, seen[0], "index 0 should be reachable")
		assert.True(t, seen[1], "index 1 should be reachable")
	})
}
