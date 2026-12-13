package shortestpath

import (
	"math"
	"math/rand"
	"slices"
	"sort"
	"testing"

	"github.com/stretchr/testify/assert"
)

func Test_dijkstra(t *testing.T) {
	tests := []struct {
		name     string
		graph    [][][2]int
		src      int
		expected []int
	}{
		{
			name: "single_node",
			graph: [][][2]int{
				{}, // node 0: no edges
			},
			src:      0,
			expected: []int{0},
		},
		{
			name: "two_nodes_direct",
			graph: [][][2]int{
				{{1, 5}}, // 0→1 cost 5
				{},       // 1: no outgoing
			},
			src:      0,
			expected: []int{0, 5},
		},
		{
			name: "diamond_graph",
			// 0→1 cost 1, 0→2 cost 4, 1→3 cost 2, 2→3 cost 1
			// shortest: 0→1→3 = 3
			graph: [][][2]int{
				{{1, 1}, {2, 4}}, // 0
				{{3, 2}},         // 1
				{{3, 1}},         // 2
				{},               // 3
			},
			src:      0,
			expected: []int{0, 1, 4, 3},
		},
		{
			name: "stale_entry_pruned",
			// 0→1 via two paths: cost 1 and cost 10
			// stale entry (cost 10) should be skipped
			graph: [][][2]int{
				{{1, 1}, {1, 10}}, // 0→1 twice
				{},
			},
			src:      0,
			expected: []int{0, 1},
		},
		{
			name: "unreachable_node",
			graph: [][][2]int{
				{{1, 3}}, // 0→1
				{},       // 1
				{},       // 2: unreachable
			},
			src:      0,
			expected: []int{0, 3, math.MaxInt},
		},
		{
			name: "non_zero_src",
			// src=2, shortest from node 2: 2→0=10, 2→1=4, 2→2=0, 2→3=6
			graph: [][][2]int{
				{{1, 7}},          // 0→1
				{{3, 2}},          // 1→3
				{{0, 10}, {1, 4}}, // 2→0, 2→1
				{},                // 3
			},
			src:      2,
			expected: []int{10, 4, 0, 6},
		},
		{
			name: "cycle_no_infinite_loop",
			// 0→1→2→0 forms a cycle; Dijkstra must not loop
			// shortest: 0=0, 1=1, 2=3
			graph: [][][2]int{
				{{1, 1}}, // 0→1
				{{2, 2}}, // 1→2
				{{0, 1}}, // 2→0 (cycle back)
			},
			src:      0,
			expected: []int{0, 1, 3},
		},
		{
			name: "equal_cost_paths",
			// Two paths 0→2: via node 1 (1+2=3) and direct (3).
			// Both cost 3; either is valid; result must be 3.
			graph: [][][2]int{
				{{1, 1}, {2, 3}}, // 0→1, 0→2
				{{2, 2}},         // 1→2
				{},               // 2
			},
			src:      0,
			expected: []int{0, 1, 3},
		},
		{
			name: "linear_chain",
			// 0→1→2→3→4, each weight 5
			graph: [][][2]int{
				{{1, 5}}, // 0
				{{2, 5}}, // 1
				{{3, 5}}, // 2
				{{4, 5}}, // 3
				{},       // 4
			},
			src:      0,
			expected: []int{0, 5, 10, 15, 20},
		},
		{
			name: "dense_graph_multiple_relaxations",
			// 0→1=10, 0→2=3, 2→1=4, 1→3=2, 2→3=8
			// shortest: 0=0, 1=7(via 2), 2=3, 3=9
			graph: [][][2]int{
				{{1, 10}, {2, 3}}, // 0
				{{3, 2}},          // 1
				{{1, 4}, {3, 8}},  // 2
				{},                // 3
			},
			src:      0,
			expected: []int{0, 7, 3, 9},
		},
	}

	for _, tt := range tests {
		t.Run(tt.name, func(t *testing.T) {
			assert.Equal(t, tt.expected, dijkstra(tt.graph, tt.src))
		})
	}
}

func Test_findCheapestPrice(t *testing.T) {
	tests := []struct {
		name     string
		n        int
		flights  [][]int
		src, dst int
		k        int
		expected int
	}{
		{
			name:    "leetcode_example1",
			n:       4,
			flights: [][]int{{0, 1, 100}, {1, 2, 100}, {2, 0, 100}, {1, 3, 600}, {2, 3, 200}},
			src:     0, dst: 3, k: 1,
			expected: 700,
		},
		{
			name:    "leetcode_example2",
			n:       3,
			flights: [][]int{{0, 1, 100}, {1, 2, 100}, {0, 2, 500}},
			src:     0, dst: 2, k: 1,
			expected: 200,
		},
		{
			name:    "leetcode_example3_direct_only",
			n:       3,
			flights: [][]int{{0, 1, 100}, {1, 2, 100}, {0, 2, 500}},
			src:     0, dst: 2, k: 0,
			expected: 500,
		},
		{
			name:    "no_path",
			n:       3,
			flights: [][]int{{0, 1, 100}},
			src:     0, dst: 2, k: 1,
			expected: -1,
		},
		{
			name:    "direct_flight",
			n:       2,
			flights: [][]int{{0, 1, 50}},
			src:     0, dst: 1, k: 0,
			expected: 50,
		},
		{
			name:    "k_limits_cheaper_route",
			n:       4,
			flights: [][]int{{0, 1, 1}, {1, 2, 1}, {2, 3, 1}, {0, 3, 100}},
			src:     0, dst: 3, k: 1,
			// 0→1→2→3 needs 2 stops (k=1 allows 1 stop), only 0→3=100 works
			expected: 100,
		},
		{
			name: "dearer_route_with_as_many_stops_is_skipped",
			// 1 is reached via 2 for 2 and via 3 for 6, both with one stop.
			// Both are pushed before 1 pops; the dearer one is skipped.
			n:       5,
			flights: [][]int{{0, 2, 1}, {0, 3, 1}, {2, 1, 1}, {3, 1, 5}, {1, 4, 1}},
			src:     0, dst: 4, k: 2,
			expected: 3, // 0→2→1→4
		},
		{
			name: "k_larger_than_needed",
			// Cheapest is 0→1→2 (1 stop); k=2 shouldn't change the answer.
			n:       3,
			flights: [][]int{{0, 1, 100}, {1, 2, 100}, {0, 2, 500}},
			src:     0, dst: 2, k: 2,
			expected: 200,
		},
		{
			name: "cycle_in_flight_graph",
			// 0→1→2→1 forms a cycle; must terminate via stop-count pruning.
			n:       3,
			flights: [][]int{{0, 1, 10}, {1, 2, 20}, {2, 1, 5}},
			src:     0, dst: 2, k: 2,
			expected: 30, // 0→1→2
		},
		{
			name: "cheaper_path_needs_one_more_stop",
			// Cheap path 0→1→2→3 costs 10 (2 stops); direct 0→3 costs 100 (0 stops).
			// With k=1, cheap path needs 2 stops so only direct works.
			n:       4,
			flights: [][]int{{0, 1, 1}, {1, 2, 4}, {2, 3, 5}, {0, 3, 100}},
			src:     0, dst: 3, k: 1,
			expected: 100,
		},
		{
			name: "k_exactly_enough_for_cheapest",
			// Cheap path 0→1→2→3 costs 10 (2 stops); k=2 allows exactly that.
			n:       4,
			flights: [][]int{{0, 1, 1}, {1, 2, 4}, {2, 3, 5}, {0, 3, 100}},
			src:     0, dst: 3, k: 2,
			expected: 10,
		},
		{
			name:    "k_zero_no_direct_flight",
			n:       3,
			flights: [][]int{{0, 1, 50}, {1, 2, 50}},
			src:     0, dst: 2, k: 0,
			expected: -1, // direct flight doesn't exist, can't use any stop
		},
		{
			name: "multiple_routes_pick_cheapest_within_k",
			// 0→3: via A (0→1→3, cost=15, 1 stop) or via B (0→2→3, cost=8, 1 stop).
			// Both within k=1; should pick cheaper route via B.
			n:       4,
			flights: [][]int{{0, 1, 10}, {1, 3, 5}, {0, 2, 3}, {2, 3, 5}},
			src:     0, dst: 3, k: 1,
			expected: 8,
		},
	}

	for _, tt := range tests {
		t.Run(tt.name, func(t *testing.T) {
			assert.Equal(t, tt.expected, findCheapestPrice(tt.n, tt.flights, tt.src, tt.dst, tt.k))
			assert.Equal(t, tt.expected, findCheapestPriceBellmanFord(tt.n, tt.flights, tt.src, tt.dst, tt.k))
		})
	}
}

func Test_networkDelayTime(t *testing.T) {
	tests := []struct {
		name     string
		times    [][]int
		n, k     int
		expected int
	}{
		{
			name:     "leetcode_example1",
			times:    [][]int{{2, 1, 1}, {2, 3, 1}, {3, 4, 1}},
			n:        4,
			k:        2,
			expected: 2, // signal reaches 1 in 1, 3 in 1, 4 in 2 → max = 2
		},
		{
			name:     "leetcode_example2",
			times:    [][]int{{1, 2, 1}},
			n:        2,
			k:        1,
			expected: 1,
		},
		{
			name:     "single_node",
			times:    [][]int{},
			n:        1,
			k:        1,
			expected: 0, // only source exists, already reached
		},
		{
			name:     "unreachable_node",
			times:    [][]int{{1, 2, 1}},
			n:        3,
			k:        1,
			expected: -1, // node 3 is unreachable from 1
		},
		{
			name:     "source_has_no_outgoing_edges",
			times:    [][]int{{2, 3, 5}},
			n:        3,
			k:        1,
			expected: -1, // k=1 has no outgoing edges; nodes 2 and 3 unreachable
		},
		{
			name: "star_topology",
			// k=1 broadcasts directly to 2,3,4 with different delays
			times:    [][]int{{1, 2, 5}, {1, 3, 3}, {1, 4, 8}},
			n:        4,
			k:        1,
			expected: 8, // bottleneck is node 4 at delay 8
		},
		{
			name: "longer_path_beats_direct",
			// 1→3 direct costs 10; 1→2→3 costs 1+1=2.
			// All nodes reachable; bottleneck = max(dist[2]=1, dist[3]=2) = 2.
			times:    [][]int{{1, 2, 1}, {2, 3, 1}, {1, 3, 10}},
			n:        3,
			k:        1,
			expected: 2,
		},
		{
			name: "linear_chain",
			// 1→2→3→4→5, each weight 1; delay to reach all = 4
			times:    [][]int{{1, 2, 1}, {2, 3, 1}, {3, 4, 1}, {4, 5, 1}},
			n:        5,
			k:        1,
			expected: 4,
		},
		{
			name: "k_is_not_node_1",
			// Source is node 3; nodes 1 and 2 are unreachable from 3.
			times:    [][]int{{1, 2, 1}, {2, 3, 1}},
			n:        3,
			k:        3,
			expected: -1,
		},
		{
			name: "cycle_in_graph",
			// 1→2→3→1 cycle; signal reaches 2 in 1, 3 in 2 → max = 2, no infinite loop
			times:    [][]int{{1, 2, 1}, {2, 3, 1}, {3, 1, 1}},
			n:        3,
			k:        1,
			expected: 2,
		},
	}

	for _, tt := range tests {
		t.Run(tt.name, func(t *testing.T) {
			assert.Equal(t, tt.expected, networkDelayTime(tt.times, tt.n, tt.k))
		})
	}
}

func Test_minimumEffortPath(t *testing.T) {
	tests := []struct {
		name     string
		heights  [][]int
		expected int
	}{
		{
			// Single cell — already at destination.
			name:     "single_cell",
			heights:  [][]int{{5}},
			expected: 0,
		},
		{
			// 1×2: only one path, effort = |1-5| = 4.
			name:     "one_row_two_cols",
			heights:  [][]int{{1, 5}},
			expected: 4,
		},
		{
			// 2×1: only one path, effort = |1-5| = 4.
			name:     "two_rows_one_col",
			heights:  [][]int{{1}, {5}},
			expected: 4,
		},
		{
			// All cells same height — zero effort regardless of path.
			name:     "all_same_height",
			heights:  [][]int{{3, 3, 3}, {3, 3, 3}, {3, 3, 3}},
			expected: 0,
		},
		{
			// LeetCode example 1.
			// Optimal: (0,0)→(1,0)→(2,0)→(2,1)→(2,2)
			// diffs: |1-3|=2, |3-5|=2, |5-3|=2, |3-5|=2 → max = 2.
			name:     "leetcode_example1",
			heights:  [][]int{{1, 2, 2}, {3, 8, 2}, {5, 3, 5}},
			expected: 2,
		},
		{
			// LeetCode example 2.
			// Optimal: (0,0)→(0,1)→(0,2)→(1,2)→(2,2)
			// diffs: 1,1,1,1 → max = 1.
			name:     "leetcode_example2",
			heights:  [][]int{{1, 2, 3}, {3, 8, 4}, {5, 3, 5}},
			expected: 1,
		},
		{
			// LeetCode example 3.
			// A flat corridor exists along the bottom — effort = 0.
			name:     "leetcode_example3",
			heights:  [][]int{{1, 2, 1, 1, 1}, {1, 2, 1, 2, 1}, {1, 2, 1, 2, 1}, {1, 2, 1, 2, 1}, {1, 1, 1, 2, 1}},
			expected: 0,
		},
		{
			// Two candidate paths; going down-then-right beats right-then-down.
			// heights = [[1,10],[2,3]]
			// Path A: (0,0)→(0,1)→(1,1): max(|1-10|,|10-3|) = max(9,7) = 9
			// Path B: (0,0)→(1,0)→(1,1): max(|1-2|,|2-3|)  = max(1,1)  = 1
			name:     "two_paths_pick_lower_effort",
			heights:  [][]int{{1, 10}, {2, 3}},
			expected: 1,
		},
		{
			// Effort is the max of the path, not the sum.
			// heights = [[1,2,10],[1,1,1]]
			name:     "effort_is_max_not_sum",
			heights:  [][]int{{1, 2, 10}, {1, 1, 1}},
			expected: 0, // bottom row is flat: 1→1→1, all diffs = 0
		},
		{
			// 1×n strip — only one path, effort = max diff between any two adjacent cells.
			// heights = [1, 3, 1, 4]
			// diffs: 2, 2, 3 → max = 3.
			name:     "single_row_strip",
			heights:  [][]int{{1, 3, 1, 4}},
			expected: 3,
		},
		{
			// Uniform increase along the direct path, but a flat detour exists.
			// heights = [[1,1,1],[5,5,1],[5,5,1]]
			// Top row then right column: diffs 0,0,0,0,0 → effort 0.
			name:     "flat_detour_exists",
			heights:  [][]int{{1, 1, 1}, {5, 5, 1}, {5, 5, 1}},
			expected: 0,
		},
		{
			// Large cliff in every direction — can't avoid it, effort = cliff height.
			// heights = [[1,100],[100,1]]
			// Path A: (0,0)→(0,1)→(1,1): max(99, 99) = 99
			// Path B: (0,0)→(1,0)→(1,1): max(99, 99) = 99
			name:     "unavoidable_cliff",
			heights:  [][]int{{1, 100}, {100, 1}},
			expected: 99,
		},
	}

	for _, tt := range tests {
		t.Run(tt.name, func(t *testing.T) {
			assert.Equal(t, tt.expected, minimumEffortPath(tt.heights))
		})
	}
}

// ---------------------------------------------------------------------------
// 1514. Path with Maximum Probability
//
// Undirected weighted graph where each edge has a success probability.
// Find the path from start to end that maximises the product of probabilities.
// If no path exists return 0.  Uses a max-heap (Dijkstra on probability).
// ---------------------------------------------------------------------------

func Test_maxProbability(t *testing.T) {
	tests := []struct {
		name     string
		n        int
		edges    [][]int
		succProb []float64
		start    int
		end      int
		expected float64
	}{
		{
			// LeetCode example 1.
			// 0→1→2: 0.5×0.5 = 0.25, direct 0→2: 0.2 → pick 0.25.
			name:     "leetcode_example1",
			n:        3,
			edges:    [][]int{{0, 1}, {1, 2}, {0, 2}},
			succProb: []float64{0.5, 0.5, 0.2},
			start:    0, end: 2,
			expected: 0.25,
		},
		{
			// LeetCode example 2.
			// 0→1→2: 0.25, direct 0→2: 0.3 → direct wins.
			name:     "leetcode_example2",
			n:        3,
			edges:    [][]int{{0, 1}, {1, 2}, {0, 2}},
			succProb: []float64{0.5, 0.5, 0.3},
			start:    0, end: 2,
			expected: 0.3,
		},
		{
			// LeetCode example 3.
			// Node 2 is reachable from 0 only through 1, but no edge from 1 to 2.
			name:     "leetcode_example3_no_path",
			n:        3,
			edges:    [][]int{{0, 1}},
			succProb: []float64{0.5},
			start:    0, end: 2,
			expected: 0.0,
		},
		{
			// Single direct edge — answer equals the edge probability.
			name:     "direct_single_edge",
			n:        2,
			edges:    [][]int{{0, 1}},
			succProb: []float64{0.8},
			start:    0, end: 1,
			expected: 0.8,
		},
		{
			// An edge that always fails is no path at all.
			name:     "zero_probability_edge",
			n:        2,
			edges:    [][]int{{0, 1}},
			succProb: []float64{0},
			start:    0, end: 1,
			expected: 0.0,
		},
		{
			// Indirect path beats direct.
			// 0→1→2: 0.9×0.9 = 0.81 vs direct 0→2: 0.5 → 0.81 wins.
			name:     "indirect_beats_direct",
			n:        3,
			edges:    [][]int{{0, 1}, {1, 2}, {0, 2}},
			succProb: []float64{0.9, 0.9, 0.5},
			start:    0, end: 2,
			expected: 0.81,
		},
		{
			// Disconnected graph: {0,1} and {2,3} are separate components.
			name:     "disconnected_components",
			n:        4,
			edges:    [][]int{{0, 1}, {2, 3}},
			succProb: []float64{0.5, 0.5},
			start:    0, end: 3,
			expected: 0.0,
		},
	}

	for _, tt := range tests {
		t.Run(tt.name, func(t *testing.T) {
			got := maxProbability(tt.n, tt.edges, tt.succProb, tt.start, tt.end)
			assert.InDelta(t, tt.expected, got, 1e-5)
		})
	}
}

// ---------------------------------------------------------------------------
// 505. The Maze II
//
// A ball rolls in one of four directions until it hits a wall or the boundary.
// The distance is the number of cells traversed.  Find the minimum distance
// to reach destination (a cell where the ball stops).  Return -1 if impossible.
// ---------------------------------------------------------------------------

func Test_shortestDistance(t *testing.T) {
	tests := []struct {
		name        string
		maze        [][]int
		start       []int
		destination []int
		expected    int
	}{
		{
			// LeetCode example 1.
			// Ball navigates from (0,4) to (4,4); minimum distance is 12.
			name: "leetcode_example1",
			maze: [][]int{
				{0, 0, 1, 0, 0},
				{0, 0, 0, 0, 0},
				{0, 0, 0, 1, 0},
				{1, 1, 0, 1, 1},
				{0, 0, 0, 0, 0},
			},
			start: []int{0, 4}, destination: []int{4, 4},
			expected: 12,
		},
		{
			// LeetCode example 2.
			// (3,2) is not a valid stopping point — ball always rolls through it.
			name: "leetcode_example2",
			maze: [][]int{
				{0, 0, 1, 0, 0},
				{0, 0, 0, 0, 0},
				{0, 0, 0, 1, 0},
				{1, 1, 0, 1, 1},
				{0, 0, 0, 0, 0},
			},
			start: []int{0, 4}, destination: []int{3, 2},
			expected: -1,
		},
		{
			// LeetCode example 3.
			name: "leetcode_example3",
			maze: [][]int{
				{0, 0, 0, 0, 0},
				{1, 1, 0, 0, 1},
				{0, 0, 0, 0, 0},
				{0, 1, 0, 0, 1},
				{0, 1, 0, 0, 0},
			},
			start: []int{4, 3}, destination: []int{0, 1},
			expected: -1,
		},
		{
			// 1×5 corridor: ball rolls right from col 0 to col 4 in one move.
			// Distance = 4 cells traversed.
			name:        "single_row_roll_to_boundary",
			maze:        [][]int{{0, 0, 0, 0, 0}},
			start:       []int{0, 0},
			destination: []int{0, 4},
			expected:    4,
		},
		{
			// Destination (1,2) lies in an interior cell with open cells on both
			// sides (row 0 and row 2).  The ball always rolls through it without
			// stopping, so the destination is unreachable.
			//
			//   [0, 0, 0]
			//   [0, 1, 0]   ← (1,2) is open but never a stop point
			//   [0, 0, 0]
			name: "destination_never_a_stop_point",
			maze: [][]int{
				{0, 0, 0},
				{0, 1, 0},
				{0, 0, 0},
			},
			start:       []int{0, 0},
			destination: []int{1, 2},
			expected:    -1,
		},
		{
			// Two symmetric paths to the destination; both have distance 4.
			// Verifies that the algorithm finds the optimal (= only) answer
			// without getting trapped in cycles.
			//
			//   [0, 0, 0]   (0,0) → right (2) → (0,2) → down (2) → (2,2)
			//   [0, 1, 0]   (0,0) → down  (2) → (2,0) → right (2) → (2,2)
			//   [0, 0, 0]
			name: "two_symmetric_paths",
			maze: [][]int{
				{0, 0, 0},
				{0, 1, 0},
				{0, 0, 0},
			},
			start:       []int{0, 0},
			destination: []int{2, 2},
			expected:    4,
		},
		{
			// Interior walls force the ball to use the perimeter.
			// Both perimeter routes (top-right then down, or down then bottom-right)
			// cost 6, which is the minimum.
			//
			//   [0, 0, 0, 0, 0]   row 0
			//   [0, 1, 1, 1, 0]   row 1 — walls at cols 1-3
			//   [0, 0, 0, 0, 0]   row 2
			//
			// (0,0) → right (4) → (0,4) → down (2) → (2,4): total 6.
			// (0,0) → down  (2) → (2,0) → right (4) → (2,4): total 6.
			name: "walls_force_perimeter_path",
			maze: [][]int{
				{0, 0, 0, 0, 0},
				{0, 1, 1, 1, 0},
				{0, 0, 0, 0, 0},
			},
			start:       []int{0, 0},
			destination: []int{2, 4},
			expected:    6,
		},
	}

	for _, tt := range tests {
		t.Run(tt.name, func(t *testing.T) {
			assert.Equal(t, tt.expected, shortestDistance(tt.maze, tt.start, tt.destination))
		})
	}
}

// ---------------------------------------------------------------------------
// 499. The Maze III
//
// Same rolling mechanic as Maze II, but the ball drops into a hole if it
// passes through or lands on it during a roll.  Return the lexicographically
// smallest path string (using 'd','l','r','u') that minimises total distance,
// or "impossible" if the hole can never be reached.
// ---------------------------------------------------------------------------

func Test_findShortestWay(t *testing.T) {
	tests := []struct {
		name     string
		maze     [][]int
		ball     []int
		hole     []int
		expected string
	}{
		{
			// LeetCode example 1.
			// ball=[4,3], hole=[0,1] → "lul"
			name: "leetcode_example1",
			maze: [][]int{
				{0, 0, 0, 0, 0},
				{1, 1, 0, 0, 1},
				{0, 0, 0, 0, 0},
				{0, 1, 0, 0, 1},
				{0, 1, 0, 0, 0},
			},
			ball: []int{4, 3}, hole: []int{0, 1},
			expected: "lul",
		},
		{
			// LeetCode example 2.
			// hole=[3,0]: every path from [4,3] that heads left is blocked by
			// walls at col 1 in row 4; the hole is unreachable.
			name: "leetcode_example2",
			maze: [][]int{
				{0, 0, 0, 0, 0},
				{1, 1, 0, 0, 1},
				{0, 0, 0, 0, 0},
				{0, 1, 0, 0, 1},
				{0, 1, 0, 0, 0},
			},
			ball: []int{4, 3}, hole: []int{3, 0},
			expected: "impossible",
		},
		{
			// Ball rolls right in a 1×5 corridor and falls into the hole
			// at (0,2) before reaching the far wall.
			// Only valid move: "r", distance 2.
			name:     "hole_caught_mid_roll",
			maze:     [][]int{{0, 0, 0, 0, 0}},
			ball:     []int{0, 0},
			hole:     []int{0, 2},
			expected: "r",
		},
		{
			// Two paths of equal distance (4); lexicographically smaller wins.
			//
			//   [0, 0, 0]
			//   [0, 1, 0]
			//   [0, 0, 0]
			//
			// ball=[2,0], hole=[0,2].
			//
			// Path "ru": roll right (2,0)→(2,2), then up (2,2)→passes (0,2)=hole. dist=4.
			// Path "ur": roll up   (2,0)→(0,0), then right (0,0)→passes (0,2)=hole. dist=4.
			//
			// 'r' < 'u', so "ru" < "ur" → answer = "ru".
			name:     "lexicographic_tiebreak",
			maze:     [][]int{{0, 0, 0}, {0, 1, 0}, {0, 0, 0}},
			ball:     []int{2, 0},
			hole:     []int{0, 2},
			expected: "ru",
		},
		{
			// Ball must roll right then down to reach the hole; only one reachable path.
			//
			//   [0, 0, 0]
			//   [1, 0, 0]   ← (1,0) is a wall; blocks downward roll from (0,0)
			//   [0, 0, 0]
			//
			// ball=[0,0], hole=[2,2].
			// (0,0) → right (dist 2) → (0,2) → down (dist 2) → passes (2,2)=hole.
			// Downward roll from (0,0) is blocked immediately by the wall at (1,0).
			// Only valid path: "rd", distance 4.
			name: "single_valid_path",
			maze: [][]int{
				{0, 0, 0},
				{1, 0, 0},
				{0, 0, 0},
			},
			ball:     []int{0, 0},
			hole:     []int{2, 2},
			expected: "rd",
		},
	}

	for _, tt := range tests {
		t.Run(tt.name, func(t *testing.T) {
			assert.Equal(t, tt.expected, findShortestWay(tt.maze, tt.ball, tt.hole))
		})
	}
}

// ---------------------------------------------------------------------------
// Brute-force checks and LeetCode-size inputs
// ---------------------------------------------------------------------------

const unreachable = math.MaxInt / 4

// randomEdges returns count edges [u, v, w] with u != v, at most one per
// ordered pair (per unordered pair when undirected), and w in [lo, hi].
func randomEdges(rng *rand.Rand, n, count, lo, hi int, undirected bool) [][]int {
	seen := map[[2]int]bool{}
	var edges [][]int
	for len(edges) < count {
		u, v := rng.Intn(n), rng.Intn(n)
		if u == v || seen[[2]int{u, v}] {
			continue
		}
		seen[[2]int{u, v}] = true
		if undirected {
			seen[[2]int{v, u}] = true
		}
		edges = append(edges, []int{u, v, lo + rng.Intn(hi-lo+1)})
	}
	return edges
}

func adjacency(n int, edges [][]int) [][][2]int {
	graph := make([][][2]int, n)
	for _, e := range edges {
		graph[e[0]] = append(graph[e[0]], [2]int{e[1], e[2]})
	}
	return graph
}

// floydWarshall returns all-pairs shortest distances over directed edges,
// or unreachable. Negative edges are fine; d[v][v] < 0 puts v on a
// negative cycle.
func floydWarshall(n int, edges [][]int) [][]int {
	d := make([][]int, n)
	for i := range d {
		d[i] = make([]int, n)
		for j := range d[i] {
			if i != j {
				d[i][j] = unreachable
			}
		}
	}
	for _, e := range edges {
		d[e[0]][e[1]] = min(d[e[0]][e[1]], e[2])
	}
	for m := range n {
		for i := range n {
			for j := range n {
				if d[i][m] < unreachable && d[m][j] < unreachable {
					d[i][j] = min(d[i][j], d[i][m]+d[m][j])
				}
			}
		}
	}
	return d
}

// distancesFrom turns one Floyd-Warshall row into dijkstra's output.
func distancesFrom(row []int) []int {
	dist := slices.Clone(row)
	for v, d := range dist {
		if d == unreachable {
			dist[v] = math.MaxInt
		}
	}
	return dist
}

// delayFrom is 743's answer from one Floyd-Warshall row.
func delayFrom(row []int) int {
	delay := 0
	for _, d := range row {
		if d == unreachable {
			return -1
		}
		delay = max(delay, d)
	}
	return delay
}

// oneIndexed shifts 0-indexed edges to 743's 1-indexed nodes.
func oneIndexed(edges [][]int) [][]int {
	times := make([][]int, len(edges))
	for i, e := range edges {
		times[i] = []int{e[0] + 1, e[1] + 1, e[2]}
	}
	return times
}

// cheapestPriceBrute tries every route of at most k+1 flights.
func cheapestPriceBrute(flights [][]int, src, dst, k int) int {
	best := math.MaxInt
	var fly func(city, cost, flown int)
	fly = func(city, cost, flown int) {
		if city == dst {
			best = min(best, cost)
			return
		}
		if flown == k+1 {
			return
		}
		for _, f := range flights {
			if f[0] == city {
				fly(f[1], cost+f[2], flown+1)
			}
		}
	}
	fly(src, 0, 0)
	if best == math.MaxInt {
		return -1
	}
	return best
}

var dirs4 = [][2]int{{0, 1}, {1, 0}, {0, -1}, {-1, 0}}

func absInt(a int) int {
	if a < 0 {
		return -a
	}
	return a
}

// minimumEffortByThreshold binary-searches the steps in the grid for the
// smallest limit under which a BFS reaches the bottom-right cell.
func minimumEffortByThreshold(heights [][]int) int {
	m, n := len(heights), len(heights[0])
	steps := []int{0}
	for r := range m {
		for c := range n {
			if r+1 < m {
				steps = append(steps, absInt(heights[r+1][c]-heights[r][c]))
			}
			if c+1 < n {
				steps = append(steps, absInt(heights[r][c+1]-heights[r][c]))
			}
		}
	}
	slices.Sort(steps)
	reaches := func(limit int) bool {
		seen := make([]bool, m*n)
		seen[0] = true
		queue := []int{0}
		for len(queue) > 0 {
			r, c := queue[0]/n, queue[0]%n
			queue = queue[1:]
			for _, d := range dirs4 {
				nr, nc := r+d[0], c+d[1]
				if nr < 0 || nr >= m || nc < 0 || nc >= n || seen[nr*n+nc] ||
					absInt(heights[nr][nc]-heights[r][c]) > limit {
					continue
				}
				seen[nr*n+nc] = true
				queue = append(queue, nr*n+nc)
			}
		}
		return seen[m*n-1]
	}
	return steps[sort.Search(len(steps), func(i int) bool { return reaches(steps[i]) })]
}

// maxProbabilityBrute tries every simple path: a cycle can only lower a product.
func maxProbabilityBrute(n int, edges [][]int, succProb []float64, start, end int) float64 {
	best := 0.0
	onPath := make([]bool, n)
	var walk func(node int, prob float64)
	walk = func(node int, prob float64) {
		if node == end {
			best = max(best, prob)
			return
		}
		onPath[node] = true
		for i, e := range edges {
			for _, uv := range [][2]int{{e[0], e[1]}, {e[1], e[0]}} {
				if uv[0] == node && !onPath[uv[1]] {
					walk(uv[1], prob*succProb[i])
				}
			}
		}
		onPath[node] = false
	}
	walk(start, 1)
	return best
}

// layeredGraph links node 0 to a pair of nodes, each pair to both nodes of
// the next, and the last pair to node n-1: 2^layers routes that tie, over
// 4*layers edges.
func layeredGraph(layers int) (n int, edges [][]int) {
	n = 2*layers + 2
	edges = [][]int{{0, 1}, {0, 2}}
	for l := 1; l < layers; l++ {
		a, b := 2*l-1, 2*l
		edges = append(edges, []int{a, a + 2}, []int{a, b + 2}, []int{b, a + 2}, []int{b, b + 2})
	}
	edges = append(edges, []int{n - 3, n - 1}, []int{n - 2, n - 1})
	return n, edges
}

var mazeMoves = []struct {
	dr, dc int
	ch     string
}{{1, 0, "d"}, {0, -1, "l"}, {0, 1, "r"}, {-1, 0, "u"}}

func openCell(maze [][]int, r, c int) bool {
	return r >= 0 && r < len(maze) && c >= 0 && c < len(maze[0]) && maze[r][c] == 0
}

// mazeBrute tries every route that never stops twice on one cell (a
// repeat only adds distance) and returns the least distance to target,
// and the smallest path at that distance. With hole set, the ball stops
// on target mid-roll (499); without it, only a wall stops it (505).
func mazeBrute(maze [][]int, start, target []int, hole bool) (int, string) {
	bestDist, bestPath := -1, "impossible"
	stopped := map[[2]int]bool{}
	var roll func(r, c, dist int, path string)
	roll = func(r, c, dist int, path string) {
		if r == target[0] && c == target[1] {
			if bestDist == -1 || dist < bestDist || (dist == bestDist && path < bestPath) {
				bestDist, bestPath = dist, path
			}
			return
		}
		stopped[[2]int{r, c}] = true
		for _, mv := range mazeMoves {
			nr, nc, steps := r, c, 0
			for openCell(maze, nr+mv.dr, nc+mv.dc) {
				nr, nc, steps = nr+mv.dr, nc+mv.dc, steps+1
				if hole && nr == target[0] && nc == target[1] {
					break
				}
			}
			if steps > 0 && !stopped[[2]int{nr, nc}] {
				roll(nr, nc, dist+steps, path+mv.ch)
			}
		}
		stopped[[2]int{r, c}] = false
	}
	roll(start[0], start[1], 0, "")
	return bestDist, bestPath
}

// mazeBFS moves the ball one cell per step, so every step costs 1 and a
// BFS by layers finds the least distance. A state is a cell and the
// direction the ball rolls in, or stopped; each layer keeps the smallest
// path per state. Same results as mazeBrute, fast enough for 100 x 100.
func mazeBFS(maze [][]int, start, target []int, hole bool) (int, string) {
	const still = -1
	type state struct{ r, c, dir int }
	// arrive is the state after rolling onto (r, c) in direction dir
	arrive := func(r, c, dir int) state {
		if (hole && r == target[0] && c == target[1]) ||
			!openCell(maze, r+mazeMoves[dir].dr, c+mazeMoves[dir].dc) {
			return state{r, c, still}
		}
		return state{r, c, dir}
	}
	goal := state{target[0], target[1], still}
	seen := map[state]bool{{start[0], start[1], still}: true}
	layer := map[state]string{{start[0], start[1], still}: ""}
	for dist := 0; len(layer) > 0; dist++ {
		if path, ok := layer[goal]; ok {
			return dist, path
		}
		next := map[state]string{}
		offer := func(s state, path string) {
			if old, ok := next[s]; ok {
				next[s] = min(old, path)
			} else if !seen[s] {
				seen[s] = true
				next[s] = path
			}
		}
		for s, path := range layer {
			if s.dir != still {
				mv := mazeMoves[s.dir]
				offer(arrive(s.r+mv.dr, s.c+mv.dc, s.dir), path)
				continue
			}
			for dir, mv := range mazeMoves {
				if openCell(maze, s.r+mv.dr, s.c+mv.dc) {
					offer(arrive(s.r+mv.dr, s.c+mv.dc, dir), path+mv.ch)
				}
			}
		}
		layer = next
	}
	return -1, "impossible"
}

// randomMaze fills a rows x cols maze with walls at the given rate and
// returns its open cells.
func randomMaze(rng *rand.Rand, rows, cols int, wallRate float64) (maze [][]int, open [][]int) {
	maze = make([][]int, rows)
	for r := range maze {
		maze[r] = make([]int, cols)
		for c := range maze[r] {
			if rng.Float64() < wallRate {
				maze[r][c] = 1
			} else {
				open = append(open, []int{r, c})
			}
		}
	}
	return maze, open
}

// reachableStops lists the cells other than start where the ball can come
// to rest, rolling from start.
func reachableStops(maze [][]int, start []int) [][]int {
	seen := map[[2]int]bool{{start[0], start[1]}: true}
	queue := [][2]int{{start[0], start[1]}}
	var stops [][]int
	for len(queue) > 0 {
		r, c := queue[0][0], queue[0][1]
		queue = queue[1:]
		for _, mv := range mazeMoves {
			nr, nc := r, c
			for openCell(maze, nr+mv.dr, nc+mv.dc) {
				nr, nc = nr+mv.dr, nc+mv.dc
			}
			if !seen[[2]int{nr, nc}] {
				seen[[2]int{nr, nc}] = true
				queue = append(queue, [2]int{nr, nc})
				stops = append(stops, []int{nr, nc})
			}
		}
	}
	return stops
}

// twoOpenCells picks two different open cells, or reports there aren't two.
func twoOpenCells(rng *rand.Rand, open [][]int) ([]int, []int, bool) {
	if len(open) < 2 {
		return nil, nil, false
	}
	i, j := rng.Intn(len(open)), rng.Intn(len(open)-1)
	if j >= i {
		j++
	}
	return open[i], open[j], true
}

func Test_dijkstra_matchesFloydWarshall(t *testing.T) {
	rng := rand.New(rand.NewSource(743))
	for range 500 {
		n := 1 + rng.Intn(7)
		edges := randomEdges(rng, n, rng.Intn(n*(n-1)+1), 0, 9, false)
		src := rng.Intn(n)
		fw := floydWarshall(n, edges)
		assert.Equal(t, distancesFrom(fw[src]), dijkstra(adjacency(n, edges), src))
		assert.Equal(t, delayFrom(fw[src]), networkDelayTime(oneIndexed(edges), n, src+1))
	}
}

func Test_findCheapestPrice_matchesBrute(t *testing.T) {
	rng := rand.New(rand.NewSource(787))
	for range 500 {
		n := 2 + rng.Intn(5)
		flights := randomEdges(rng, n, rng.Intn(n*(n-1)+1), 1, 9, false)
		src, dst, k := rng.Intn(n), rng.Intn(n-1), rng.Intn(n)
		if dst >= src {
			dst++
		}
		want := cheapestPriceBrute(flights, src, dst, k)
		assert.Equal(t, want, findCheapestPrice(n, flights, src, dst, k))
		assert.Equal(t, want, findCheapestPriceBellmanFord(n, flights, src, dst, k))
	}
}

func Test_minimumEffortPath_matchesBrute(t *testing.T) {
	rng := rand.New(rand.NewSource(1631))
	for range 500 {
		heights := make([][]int, 1+rng.Intn(5))
		cols := 1 + rng.Intn(5)
		for r := range heights {
			heights[r] = make([]int, cols)
			for c := range heights[r] {
				heights[r][c] = 1 + rng.Intn(10)
			}
		}
		assert.Equal(t, minimumEffortByThreshold(heights), minimumEffortPath(heights))
	}
}

func Test_maxProbability_matchesBrute(t *testing.T) {
	rng := rand.New(rand.NewSource(1514))
	for range 500 {
		n := 2 + rng.Intn(6)
		edges := randomEdges(rng, n, rng.Intn(n*(n-1)/2+1), 0, 4, true)
		succProb := make([]float64, len(edges))
		for i, e := range edges {
			succProb[i] = float64(e[2]) / 4 // quarters, so routes often tie
			edges[i] = e[:2]
		}
		start, end := rng.Intn(n), rng.Intn(n-1)
		if end >= start {
			end++
		}
		assert.InDelta(t, maxProbabilityBrute(n, edges, succProb, start, end),
			maxProbability(n, edges, succProb, start, end), 1e-12)
	}
}

func Test_mazes_matchBrute(t *testing.T) {
	rng := rand.New(rand.NewSource(505))
	for range 1000 {
		maze, open := randomMaze(rng, 1+rng.Intn(4), 1+rng.Intn(4), 0.3)
		a, b, ok := twoOpenCells(rng, open)
		if !ok {
			continue
		}
		dist, _ := mazeBrute(maze, a, b, false)
		assert.Equal(t, dist, shortestDistance(maze, a, b), "505 %v %v -> %v", maze, a, b)
		_, path := mazeBrute(maze, a, b, true)
		assert.Equal(t, path, findShortestWay(maze, a, b), "499 %v %v -> %v", maze, a, b)
		// mazeBFS checks the large mazes below, so check it here too
		bfsDist, _ := mazeBFS(maze, a, b, false)
		_, bfsPath := mazeBFS(maze, a, b, true)
		assert.Equal(t, dist, bfsDist)
		assert.Equal(t, path, bfsPath)
	}
}

func Test_shortestPath_largeInputs(t *testing.T) {
	// LeetCode's limits: 743 has n <= 100 and up to 6000 edges; 787 has
	// n <= 100 and up to n(n-1)/2 flights; 1514 has n <= 10^4 and up to
	// 2*10^4 edges; 1631, 505 and 499 have grids up to 100 x 100.
	t.Run("dijkstra_and_743_dense_100_nodes", func(t *testing.T) {
		rng := rand.New(rand.NewSource(1))
		edges := randomEdges(rng, 100, 6000, 0, 100, false)
		fw := floydWarshall(100, edges)
		graph := adjacency(100, edges)
		for _, src := range []int{0, 37, 99} {
			assert.Equal(t, distancesFrom(fw[src]), dijkstra(graph, src))
			assert.Equal(t, delayFrom(fw[src]), networkDelayTime(oneIndexed(edges), 100, src+1))
		}
	})
	t.Run("787_tied_layers", func(t *testing.T) {
		// 2^49 routes of 50 flights (49 stops), all costing 50
		n, edges := layeredGraph(49)
		flights := make([][]int, len(edges))
		for i, e := range edges {
			flights[i] = []int{e[0], e[1], 1}
		}
		assert.Equal(t, 50, findCheapestPrice(n, flights, 0, n-1, 49))
		assert.Equal(t, -1, findCheapestPrice(n, flights, 0, n-1, 48))
		assert.Equal(t, 50, findCheapestPriceBellmanFord(n, flights, 0, n-1, 49))
		assert.Equal(t, -1, findCheapestPriceBellmanFord(n, flights, 0, n-1, 48))
	})
	t.Run("787_random_100_cities", func(t *testing.T) {
		rng := rand.New(rand.NewSource(2))
		flights := randomEdges(rng, 100, 100*99/2, 1, 10_000, false)
		for _, k := range []int{0, 1, 3, 10, 99} {
			assert.Equal(t, findCheapestPriceBellmanFord(100, flights, 0, 99, k),
				findCheapestPrice(100, flights, 0, 99, k), "k=%d", k)
		}
	})
	t.Run("1514_tied_layers", func(t *testing.T) {
		n, edges := layeredGraph(49)
		half := slices.Repeat([]float64{0.5}, len(edges))
		assert.Equal(t, math.Pow(0.5, 50), maxProbability(n, edges, half, 0, n-1))

		n, edges = layeredGraph(4999) // 10^4 nodes, 19996 edges
		sure := slices.Repeat([]float64{1}, len(edges))
		assert.Equal(t, 1.0, maxProbability(n, edges, sure, 0, n-1))
	})
	t.Run("1631_100x100", func(t *testing.T) {
		rng := rand.New(rand.NewSource(3))
		heights := make([][]int, 100)
		for r := range heights {
			heights[r] = make([]int, 100)
			for c := range heights[r] {
				heights[r][c] = 1 + rng.Intn(1_000_000)
			}
		}
		assert.Equal(t, minimumEffortByThreshold(heights), minimumEffortPath(heights))
	})
	t.Run("505_499_open_100x100", func(t *testing.T) {
		// Only the corners are stops; "dr" and "rd" both cover 198 cells.
		maze, _ := randomMaze(rand.New(rand.NewSource(4)), 100, 100, 0)
		assert.Equal(t, 198, shortestDistance(maze, []int{0, 0}, []int{99, 99}))
		assert.Equal(t, "dr", findShortestWay(maze, []int{0, 0}, []int{99, 99}))
	})
	t.Run("505_499_random_100x100", func(t *testing.T) {
		// A random cell is rarely a stop, so aim at one the ball can reach.
		rng := rand.New(rand.NewSource(5))
		for range 5 {
			maze, open := randomMaze(rng, 100, 100, 0.3)
			start := open[rng.Intn(len(open))]
			stops := reachableStops(maze, start)
			if len(stops) == 0 {
				continue
			}
			target := stops[rng.Intn(len(stops))]
			dist, _ := mazeBFS(maze, start, target, false)
			assert.Positive(t, dist)
			assert.Equal(t, dist, shortestDistance(maze, start, target))
			_, path := mazeBFS(maze, start, target, true)
			assert.NotEqual(t, "impossible", path)
			assert.Equal(t, path, findShortestWay(maze, start, target))
		}
	})
}
