// Package simulation holds the state machines that "simulate the process"
// problems reduce to: a buffered reader over a chunked source, an in-place
// cellular automaton, and movement by direction vectors. Lines marked SLOT
// change from problem to problem.
package simulation

// Reader turns a source that yields fixed chunks into reads of any size,
// across calls. Bytes left over from a chunk stay in buf[head:size] for the
// next call; dropping them is the bug in 158. 157 (one call), 158.
type Reader struct {
	read4      func(buf4 []byte) int // the API LeetCode supplies
	buf        [4]byte               // SLOT: chunk size
	head, size int
}

// NewReader wraps read4, which fills up to 4 bytes and returns how many.
func NewReader(read4 func(buf4 []byte) int) *Reader {
	return &Reader{read4: read4}
}

// Read copies up to n bytes into buf and returns how many it copied; fewer
// than n means the source ran out.
func (r *Reader) Read(buf []byte, n int) int {
	total := 0
	for total < n {
		if r.head == r.size { // buffer empty: refill
			r.size, r.head = r.read4(r.buf[:]), 0
			if r.size == 0 {
				break // end of source
			}
		}
		k := copy(buf[total:n], r.buf[r.head:r.size])
		r.head += k
		total += k
	}
	return total
}

// GameOfLife advances the board one generation in place. Bit 0 holds the
// current state and bit 1 the next, so neighbours still read the old state
// (cell & 1) while new states are written; a final shift promotes bit 1.
// 289; the same spare-bit trick works for any update that reads old values.
func GameOfLife(board [][]int) {
	rows, cols := len(board), len(board[0])
	for r := range rows {
		for c := range cols {
			live := 0
			for dr := -1; dr <= 1; dr++ {
				for dc := -1; dc <= 1; dc++ {
					nr, nc := r+dr, c+dc
					if (dr != 0 || dc != 0) && nr >= 0 && nr < rows && nc >= 0 && nc < cols {
						live += board[nr][nc] & 1
					}
				}
			}
			if live == 3 || live == 2 && board[r][c]&1 == 1 { // SLOT: the rule
				board[r][c] |= 2
			}
		}
	}
	for _, row := range board {
		for c := range row {
			row[c] >>= 1
		}
	}
}

// IsRobotBounded reports whether repeating the instructions forever keeps
// the robot in a bounded circle. The heading is an index into clockwise
// direction vectors, so turning is ±1 mod 4. After one pass, the robot is
// bounded if it is back at the origin or no longer faces north: within four
// passes the turns cancel and it returns. 1041, 874, 2069.
func IsRobotBounded(instructions string) bool {
	dirs := [4][2]int{{0, 1}, {1, 0}, {0, -1}, {-1, 0}} // N, E, S, W
	x, y, d := 0, 0, 0
	for _, ch := range instructions {
		switch ch { // SLOT: the command set
		case 'G':
			x, y = x+dirs[d][0], y+dirs[d][1]
		case 'R':
			d = (d + 1) % 4
		case 'L':
			d = (d + 3) % 4 // +3, not -1: Go's % keeps the sign
		}
	}
	return x == 0 && y == 0 || d != 0
}
