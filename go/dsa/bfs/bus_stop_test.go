package bfs

import (
	"testing"

	"github.com/stretchr/testify/assert"
)

func Test_numBusesToDestination(t *testing.T) {
	tests := []struct {
		name     string
		routes   [][]int
		source   int
		target   int
		expected int
	}{
		{
			name:   "leetcode_example1",
			routes: [][]int{{1, 2, 7}, {3, 6, 7}},
			source: 1, target: 6,
			expected: 2,
		},
		{
			name:   "leetcode_example2",
			routes: [][]int{{7, 12}, {4, 5, 15}, {6}},
			source: 15, target: 12,
			expected: -1,
		},
		{
			name:   "source_equals_target",
			routes: [][]int{{1, 2, 3}},
			source: 1, target: 1,
			expected: 0,
		},
		{
			name:   "direct_route",
			routes: [][]int{{1, 2, 3, 4}},
			source: 1, target: 4,
			expected: 1,
		},
		{
			name:   "two_buses_needed",
			routes: [][]int{{1, 2}, {2, 3}},
			source: 1, target: 3,
			expected: 2,
		},
		{
			name:   "three_buses_needed",
			routes: [][]int{{1, 2}, {2, 3}, {3, 4}},
			source: 1, target: 4,
			expected: 3,
		},
		{
			// stop numbers that are also route indexes
			name:   "stops_numbered_like_routes",
			routes: [][]int{{0, 1}, {1, 2}, {2, 3}, {3, 4}},
			source: 0, target: 4,
			expected: 4,
		},
		{
			name:   "source_equals_target_on_no_route",
			routes: [][]int{{1, 2}},
			source: 5, target: 5,
			expected: 0,
		},
		{
			name:   "unreachable_target",
			routes: [][]int{{1, 2, 3}},
			source: 1, target: 5,
			expected: -1,
		},
	}

	for _, tt := range tests {
		t.Run(tt.name, func(t *testing.T) {
			assert.Equal(t, tt.expected, numBusesToDestination(tt.routes, tt.source, tt.target), "numBusesToDestination")
			assert.Equal(t, tt.expected, numBusesToDestinationClaude(tt.routes, tt.source, tt.target), "numBusesToDestinationClaude")
		})
	}
}
