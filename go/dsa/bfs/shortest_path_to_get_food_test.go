package bfs

import (
	"math/rand/v2"
	"strings"
	"testing"

	"github.com/stretchr/testify/assert"
)

func foodGrid(rows ...string) [][]byte {
	grid := make([][]byte, len(rows))
	for i, row := range rows {
		grid[i] = []byte(row)
	}
	return grid
}

// foodByRelaxation relaxes every edge until no distance changes, with no queue.
func foodByRelaxation(rows []string) int {
	const far = 1 << 30
	dist := make([][]int, len(rows))
	for r, row := range rows {
		dist[r] = make([]int, len(row))
		for c := range row {
			dist[r][c] = far
			if row[c] == '*' {
				dist[r][c] = 0
			}
		}
	}
	for changed := true; changed; {
		changed = false
		for r, row := range rows {
			for c := range row {
				for _, d := range [][2]int{{0, 1}, {1, 0}, {-1, 0}, {0, -1}} {
					pr, pc := r+d[0], c+d[1]
					if row[c] == 'X' || pr < 0 || pr >= len(rows) || pc < 0 || pc >= len(row) {
						continue
					}
					if dist[pr][pc]+1 < dist[r][c] {
						dist[r][c], changed = dist[pr][pc]+1, true
					}
				}
			}
		}
	}
	best := far
	for r, row := range rows {
		for c := range row {
			if row[c] == '#' {
				best = min(best, dist[r][c])
			}
		}
	}
	if best == far {
		return -1
	}
	return best
}

func Test_getFood(t *testing.T) {
	tests := []struct {
		name     string
		grid     [][]byte
		expected int
	}{
		{"example 1", foodGrid("XXXXXX", "X*OOOX", "XOO#OX", "XXXXXX"), 3},
		{"example 2: walled in", foodGrid("XXXXX", "X*XOX", "XOX#X", "XXXXX"), -1},
		{"example 3: the closest of two", foodGrid("XXXXXXXX", "X*OXO#OX", "XOOXOOXX", "XOOOO#OX", "XXXXXXXX"), 6},
		{"food next door", foodGrid("*#"), 1},
		{"no food", foodGrid("*OO"), -1},
		{"only the start", foodGrid("*"), -1},
		{"diagonals don't count", foodGrid("*X", "X#"), -1},
		{"largest open grid", foodGrid(append([]string{"*" + strings.Repeat("O", 199)}, append(
			strings.Fields(strings.Repeat(strings.Repeat("O", 200)+" ", 198)), strings.Repeat("O", 199)+"#")...)...), 398},
	}

	for _, tc := range tests {
		t.Run(tc.name, func(t *testing.T) {
			assert.Equal(t, tc.expected, getFood(tc.grid))
		})
	}
}

func Test_getFood_matchesRelaxation(t *testing.T) {
	r := rand.New(rand.NewPCG(1730, 0))
	for range 3000 {
		rows, cols := 1+r.IntN(6), 1+r.IntN(6)
		cells := make([]string, rows)
		startRow, startCol := r.IntN(rows), r.IntN(cols)
		for i := range cells {
			row := make([]byte, cols)
			for j := range row {
				row[j] = "OOOOXXX#"[r.IntN(8)]
			}
			if i == startRow {
				row[startCol] = '*'
			}
			cells[i] = string(row)
		}
		assert.Equal(t, foodByRelaxation(cells), getFood(foodGrid(cells...)), "%q", cells)
	}
}
