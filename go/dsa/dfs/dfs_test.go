package dfs

import (
	"testing"

	"github.com/stretchr/testify/assert"
)

func Test_floodFill(t *testing.T) {
	tests := []struct {
		name     string
		image    [][]int
		sr, sc   int
		color    int
		expected [][]int
	}{
		{
			name: "leetcode_example1",
			image: [][]int{
				{1, 1, 1},
				{1, 1, 0},
				{1, 0, 1},
			},
			sr: 1, sc: 1, color: 2,
			expected: [][]int{
				{2, 2, 2},
				{2, 2, 0},
				{2, 0, 1}, // the bottom-right 1 touches the region only diagonally
			},
		},
		{
			name:  "leetcode_example2_already_the_color",
			image: [][]int{{0, 0, 0}, {0, 0, 0}},
			sr:    0, sc: 0, color: 0,
			expected: [][]int{{0, 0, 0}, {0, 0, 0}},
		},
		{
			name: "no change needed (already new color)",
			image: [][]int{
				{0, 0, 0},
				{0, 1, 1},
			},
			sr: 1, sc: 1, color: 1,
			expected: [][]int{
				{0, 0, 0},
				{0, 1, 1},
			},
		},
		{
			name:  "single pixel image",
			image: [][]int{{0}},
			sr:    0, sc: 0, color: 2,
			expected: [][]int{{2}},
		},
		{
			name: "corner start, diagonal cells stay",
			image: [][]int{
				{1, 0, 1},
				{0, 1, 0},
				{1, 0, 1},
			},
			sr: 0, sc: 0, color: 3,
			expected: [][]int{
				{3, 0, 1},
				{0, 1, 0},
				{1, 0, 1},
			},
		},
		{
			name: "region wraps around a cell of another color",
			image: [][]int{
				{1, 1, 1},
				{1, 0, 1},
				{1, 1, 1},
			},
			sr: 2, sc: 2, color: 5,
			expected: [][]int{
				{5, 5, 5},
				{5, 0, 5},
				{5, 5, 5},
			},
		},
	}

	for _, tc := range tests {
		t.Run(tc.name, func(t *testing.T) {
			got := floodFill(tc.image, tc.sr, tc.sc, tc.color)
			assert.Equal(t, tc.expected, got)
		})
	}
}
