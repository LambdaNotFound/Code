package backtracking

import "strings"

/**
 * 37. Sudoku Solver
 */
func solveSudoku(board [][]byte) {
	var isValid func(int, int, byte) bool
	isValid = func(row, col int, num byte) bool {
		for idx := range 9 {
			if idx != col && board[row][idx] == num {
				return false
			}
			if idx != row && board[idx][col] == num {
				return false
			}
		}

		startRow, startCol := (row/3)*3, (col/3)*3 // sub 3 x 3 board
		for subRow := startRow; subRow < startRow+3; subRow++ {
			for subCol := startCol; subCol < startCol+3; subCol++ {
				if subRow == row && subCol == col {
					continue
				}
				if board[subRow][subCol] == num {
					return false
				}
			}
		}
		return true
	}

	var backtrack func() bool
	backtrack = func() bool {
		for row := 0; row < 9; row++ {
			for col := 0; col < 9; col++ {
				if board[row][col] == '.' {
					for num := byte('1'); num <= '9'; num++ { // enumerate
						if isValid(row, col, num) {
							board[row][col] = num
							if backtrack() {
								return true
							}
							board[row][col] = '.'
						}
					}
					return false
				}
			}
		}
		return true
	}
	backtrack()
}

// Bitmask alternative: rows[r], cols[c] and boxes[b] are 9-bit masks of the digits already
// placed, so checking a digit is one AND against their union instead of a 27-cell scan.
// The empty cells are listed once up front and backtrack(k) fills empties[k], so no call
// re-scans the board from (0,0) to find the next one.
func solveSudokuBitmask(board [][]byte) {
	var rows, cols, boxes [9]uint16
	var empties [][2]int
	for r := range 9 {
		for c := range 9 {
			if board[r][c] == '.' {
				empties = append(empties, [2]int{r, c})
				continue
			}
			bit := uint16(1) << (board[r][c] - '1')
			rows[r] |= bit
			cols[c] |= bit
			boxes[r/3*3+c/3] |= bit
		}
	}

	var backtrack func(k int) bool
	backtrack = func(k int) bool {
		if k == len(empties) {
			return true
		}
		r, c := empties[k][0], empties[k][1]
		b := r/3*3 + c/3
		used := rows[r] | cols[c] | boxes[b] // every digit this cell can't take

		for d := range 9 {
			bit := uint16(1) << d
			if used&bit != 0 {
				continue
			}
			rows[r] |= bit
			cols[c] |= bit
			boxes[b] |= bit
			board[r][c] = byte('1' + d)

			if backtrack(k + 1) {
				return true
			}

			rows[r] &^= bit // undo: clear the bit
			cols[c] &^= bit
			boxes[b] &^= bit
		}
		board[r][c] = '.'
		return false
	}
	backtrack(0)
}

/**
 * 51. N-Queens
 */
func solveNQueens(n int) [][]string {
	var result [][]string

	board := make([]string, n)
	for i := range board {
		board[i] = strings.Repeat(".", n)
	}

	var isValid func(int, int) bool
	isValid = func(row, col int) bool {
		// check all rows above
		for i := 0; i < row; i++ {
			if board[i][col] == 'Q' {
				return false
			}
		}
		// to upper-left diagonal
		for i, j := row-1, col-1; i >= 0 && j >= 0; i, j = i-1, j-1 {
			if board[i][j] == 'Q' {
				return false
			}
		}
		// to upper-right diagonal
		for i, j := row-1, col+1; i >= 0 && j < n; i, j = i-1, j+1 {
			if board[i][j] == 'Q' {
				return false
			}
		}
		return true
	}

	var backtrack func(int)
	backtrack = func(row int) {
		if row == n {
			temp := make([]string, n)
			copy(temp, board) // deep copy
			result = append(result, temp)
			return
		}

		for col := 0; col < n; col++ {
			if isValid(row, col) {
				newRow := []byte(board[row]) // []byte <> string
				newRow[col] = 'Q'
				board[row] = string(newRow)

				backtrack(row + 1)

				newRow[col] = '.'
				board[row] = string(newRow)
			}
		}
	}

	backtrack(0)
	return result
}

// Lookup alternative: cols[c], diag[row+col] and antiDiag[row-col+n-1] record which column
// and diagonals already hold a queen (every cell on one diagonal shares row+col, and on the
// other row-col), so a placement check is three lookups instead of walking up the board.
// queens[row] holds the queen's column, and strings are built only for a finished board.
func solveNQueensLookup(n int) [][]string {
	var result [][]string
	queens := make([]int, n)
	cols := make([]bool, n)
	diag := make([]bool, 2*n-1)
	antiDiag := make([]bool, 2*n-1)

	var backtrack func(row int)
	backtrack = func(row int) {
		if row == n {
			board := make([]string, n)
			line := make([]byte, n)
			for r, c := range queens {
				for i := range line {
					line[i] = '.'
				}
				line[c] = 'Q'
				board[r] = string(line)
			}
			result = append(result, board)
			return
		}

		for col := range n {
			d, a := row+col, row-col+n-1
			if cols[col] || diag[d] || antiDiag[a] {
				continue
			}
			queens[row] = col
			cols[col], diag[d], antiDiag[a] = true, true, true
			backtrack(row + 1)
			cols[col], diag[d], antiDiag[a] = false, false, false
		}
	}

	backtrack(0)
	return result
}
