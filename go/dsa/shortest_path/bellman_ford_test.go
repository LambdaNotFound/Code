package shortestpath

import (
	"math"
	"math/rand"
	"testing"

	"github.com/stretchr/testify/assert"
)

func Test_bellmanFord(t *testing.T) {
	tests := []struct {
		name        string
		graph       [][][2]int
		src         int
		dist        []int
		hasNegCycle bool
	}{
		{
			name:  "single_node",
			graph: [][][2]int{{}},
			src:   0,
			dist:  []int{0},
		},
		{
			name: "negative_edge_beats_direct",
			// 0→2 costs 5 directly; 0→1→2 costs 4 + (-3) = 1
			graph: [][][2]int{{{1, 4}, {2, 5}}, {{2, -3}}, {}},
			src:   0,
			dist:  []int{0, 4, 1},
		},
		{
			name:  "unreachable_node",
			graph: [][][2]int{{{1, 2}}, {}, {{0, 1}}},
			src:   0,
			dist:  []int{0, 2, math.MaxInt},
		},
		{
			name: "non_zero_src",
			// 2→0 costs -2; 2→1 costs 3 directly, 2→0→1 costs -2 + 1 = -1
			graph: [][][2]int{{{1, 1}}, {}, {{0, -2}, {1, 3}}},
			src:   2,
			dist:  []int{-2, -1, 0},
		},
		{
			name: "chain_against_scan_order_needs_all_rounds",
			// 3→2→1→0: scanning nodes 0..3, each round settles one more node,
			// so all V-1 = 3 rounds are needed
			graph: [][][2]int{{}, {{0, 1}}, {{1, 1}}, {{2, 1}}},
			src:   3,
			dist:  []int{3, 2, 1, 0},
		},
		{
			name: "zero_weight_cycle_is_not_negative",
			// 1→2→1 sums to 0
			graph: [][][2]int{{{1, 1}}, {{2, -1}}, {{1, 1}}},
			src:   0,
			dist:  []int{0, 1, 0},
		},
		{
			name: "negative_cycle_reachable",
			// 1→2→1 sums to -1
			graph:       [][][2]int{{{1, 1}}, {{2, 1}}, {{1, -2}}},
			src:         0,
			hasNegCycle: true,
		},
		{
			name: "negative_cycle_unreachable_from_src",
			// 1→2→1 sums to -1, but nothing leads there from 0
			graph: [][][2]int{{}, {{2, 1}}, {{1, -2}}},
			src:   0,
			dist:  []int{0, math.MaxInt, math.MaxInt},
		},
	}

	for _, tt := range tests {
		t.Run(tt.name, func(t *testing.T) {
			dist, hasNegCycle := bellmanFord(tt.graph, tt.src)
			assert.Equal(t, tt.hasNegCycle, hasNegCycle)
			assert.Equal(t, tt.dist, dist)
		})
	}
}

func Test_bellmanFord_matchesFloydWarshall(t *testing.T) {
	rng := rand.New(rand.NewSource(6))
	cycles := 0
	for range 1000 {
		n := 1 + rng.Intn(7)
		edges := randomEdges(rng, n, rng.Intn(n*(n-1)+1), -3, 6, false)
		src := rng.Intn(n)
		fw := floydWarshall(n, edges)
		wantCycle := false
		for v := range n {
			if fw[src][v] < unreachable && fw[v][v] < 0 {
				wantCycle = true
			}
		}
		dist, hasNegCycle := bellmanFord(adjacency(n, edges), src)
		assert.Equal(t, wantCycle, hasNegCycle, "%v from %d", edges, src)
		if wantCycle {
			cycles++
			continue
		}
		assert.Equal(t, distancesFrom(fw[src]), dist, "%v from %d", edges, src)
	}
	assert.Greater(t, cycles, 50, "too few negative cycles to test detection")
}

func Test_bellmanFord_largeInput(t *testing.T) {
	// Reweighting by potentials, w + h[u] - h[v], makes many edges negative
	// but keeps every cycle's sum, so there is no negative cycle.
	rng := rand.New(rand.NewSource(7))
	h := make([]int, 100)
	for v := range h {
		h[v] = rng.Intn(101)
	}
	edges := randomEdges(rng, 100, 6000, 0, 100, false)
	for _, e := range edges {
		e[2] += h[e[0]] - h[e[1]]
	}
	fw := floydWarshall(100, edges)
	for _, src := range []int{0, 50} {
		dist, hasNegCycle := bellmanFord(adjacency(100, edges), src)
		assert.False(t, hasNegCycle)
		assert.Equal(t, distancesFrom(fw[src]), dist)
	}
}
