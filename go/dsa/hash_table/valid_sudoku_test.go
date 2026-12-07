package hashtable

import (
	"math/rand/v2"
	"testing"

	"github.com/stretchr/testify/assert"
)

func Test_isValidSudoku(t *testing.T) {
	tests := []struct {
		name     string
		board    [][]byte
		expected bool
	}{
		{
			name: "leetcode_valid",
			board: [][]byte{
				{'5', '3', '.', '.', '7', '.', '.', '.', '.'},
				{'6', '.', '.', '1', '9', '5', '.', '.', '.'},
				{'.', '9', '8', '.', '.', '.', '.', '6', '.'},
				{'8', '.', '.', '.', '6', '.', '.', '.', '3'},
				{'4', '.', '.', '8', '.', '3', '.', '.', '1'},
				{'7', '.', '.', '.', '2', '.', '.', '.', '6'},
				{'.', '6', '.', '.', '.', '.', '2', '8', '.'},
				{'.', '.', '.', '4', '1', '9', '.', '.', '5'},
				{'.', '.', '.', '.', '8', '.', '.', '7', '9'},
			},
			expected: true,
		},
		{
			name: "leetcode_invalid_row_dup",
			board: [][]byte{
				{'8', '3', '.', '.', '7', '.', '.', '.', '.'},
				{'6', '.', '.', '1', '9', '5', '.', '.', '.'},
				{'.', '9', '8', '.', '.', '.', '.', '6', '.'},
				{'8', '.', '.', '.', '6', '.', '.', '.', '3'},
				{'4', '.', '.', '8', '.', '3', '.', '.', '1'},
				{'7', '.', '.', '.', '2', '.', '.', '.', '6'},
				{'.', '6', '.', '.', '.', '.', '2', '8', '.'},
				{'.', '.', '.', '4', '1', '9', '.', '.', '5'},
				{'.', '.', '.', '.', '8', '.', '.', '7', '9'},
			},
			expected: false,
		},
		{
			name: "duplicate_in_column",
			board: [][]byte{
				{'5', '3', '.', '.', '7', '.', '.', '.', '.'},
				{'5', '.', '.', '1', '9', '5', '.', '.', '.'},
				{'.', '9', '8', '.', '.', '.', '.', '6', '.'},
				{'8', '.', '.', '.', '6', '.', '.', '.', '3'},
				{'4', '.', '.', '8', '.', '3', '.', '.', '1'},
				{'7', '.', '.', '.', '2', '.', '.', '.', '6'},
				{'.', '6', '.', '.', '.', '.', '2', '8', '.'},
				{'.', '.', '.', '4', '1', '9', '.', '.', '5'},
				{'.', '.', '.', '.', '8', '.', '.', '7', '9'},
			},
			expected: false,
		},
		{
			name: "duplicate_in_square",
			board: [][]byte{
				{'5', '3', '.', '.', '7', '.', '.', '.', '.'},
				{'6', '3', '.', '1', '9', '5', '.', '.', '.'},
				{'.', '9', '8', '.', '.', '.', '.', '6', '.'},
				{'8', '.', '.', '.', '6', '.', '.', '.', '3'},
				{'4', '.', '.', '8', '.', '3', '.', '.', '1'},
				{'7', '.', '.', '.', '2', '.', '.', '.', '6'},
				{'.', '6', '.', '.', '.', '.', '2', '8', '.'},
				{'.', '.', '.', '4', '1', '9', '.', '.', '5'},
				{'.', '.', '.', '.', '8', '.', '.', '7', '9'},
			},
			expected: false,
		},
		{
			name: "all_empty",
			board: [][]byte{
				{'.', '.', '.', '.', '.', '.', '.', '.', '.'},
				{'.', '.', '.', '.', '.', '.', '.', '.', '.'},
				{'.', '.', '.', '.', '.', '.', '.', '.', '.'},
				{'.', '.', '.', '.', '.', '.', '.', '.', '.'},
				{'.', '.', '.', '.', '.', '.', '.', '.', '.'},
				{'.', '.', '.', '.', '.', '.', '.', '.', '.'},
				{'.', '.', '.', '.', '.', '.', '.', '.', '.'},
				{'.', '.', '.', '.', '.', '.', '.', '.', '.'},
				{'.', '.', '.', '.', '.', '.', '.', '.', '.'},
			},
			expected: true,
		},
	}

	for _, tt := range tests {
		t.Run(tt.name, func(t *testing.T) {
			result := isValidSudoku(tt.board)
			assert.Equal(t, tt.expected, result)
		})
	}
}

// validByUnits checks each row, column and box on its own.
func validByUnits(board [][]byte) bool {
	unitOK := func(cells [][2]int) bool {
		seen := map[byte]bool{}
		for _, cell := range cells {
			v := board[cell[0]][cell[1]]
			if v == '.' {
				continue
			}
			if seen[v] {
				return false
			}
			seen[v] = true
		}
		return true
	}
	for k := 0; k < 9; k++ {
		var row, col, box [][2]int
		for m := 0; m < 9; m++ {
			row = append(row, [2]int{k, m})
			col = append(col, [2]int{m, k})
			box = append(box, [2]int{k/3*3 + m/3, k%3*3 + m%3})
		}
		if !unitOK(row) || !unitOK(col) || !unitOK(box) {
			return false
		}
	}
	return true
}

func Test_isValidSudoku_matchesUnits(t *testing.T) {
	// a solved board, which is valid, with random cells blanked and a few
	// random digits written over others, which may break it
	solved := []string{
		"534678912", "672195348", "198342567",
		"859761423", "426853791", "713924856",
		"961537284", "287419635", "345286179",
	}
	r := rand.New(rand.NewPCG(36, 0))
	for trial := 0; trial < 300; trial++ {
		board := make([][]byte, 9)
		for i := range board {
			board[i] = []byte(solved[i])
			for j := range board[i] {
				if r.IntN(2) == 0 {
					board[i][j] = '.'
				}
			}
		}
		for range r.IntN(3) {
			board[r.IntN(9)][r.IntN(9)] = byte('1' + r.IntN(9))
		}
		assert.Equal(t, validByUnits(board), isValidSudoku(board), "%q", board)
	}
	full := make([][]byte, 9)
	for i := range full {
		full[i] = []byte(solved[i])
	}
	assert.True(t, isValidSudoku(full), "a solved board")
}
