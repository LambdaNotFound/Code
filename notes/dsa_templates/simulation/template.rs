//! State machines that "simulate the process" problems reduce to: a
//! buffered reader over a chunked source, an in-place cellular automaton,
//! and movement by direction vectors. Lines marked SLOT change from problem
//! to problem.

/// Reads of any size over a source yielding 4-byte chunks, across calls.
/// The API LeetCode supplies becomes the closure `read4`. Leftover bytes
/// stay in `buf[head..size]` for the next call. 157, 158.
pub struct Reader<F: FnMut(&mut [u8; 4]) -> usize> {
    read4: F,
    buf: [u8; 4], // SLOT: chunk size
    head: usize,
    size: usize,
}

impl<F: FnMut(&mut [u8; 4]) -> usize> Reader<F> {
    pub fn new(read4: F) -> Self {
        Self {
            read4,
            buf: [0; 4],
            head: 0,
            size: 0,
        }
    }

    /// Copies up to n bytes into buf; fewer than n means the source ran out.
    pub fn read(&mut self, buf: &mut [u8], n: usize) -> usize {
        let mut total = 0;
        while total < n {
            if self.head == self.size {
                // buffer empty: refill
                self.size = (self.read4)(&mut self.buf);
                self.head = 0;
                if self.size == 0 {
                    break; // end of source
                }
            }
            let k = (n - total).min(self.size - self.head);
            buf[total..total + k].copy_from_slice(&self.buf[self.head..self.head + k]);
            self.head += k;
            total += k;
        }
        total
    }
}

/// One generation in place: bit 0 = now, bit 1 = next, then shift. 289.
pub fn game_of_life(board: &mut [Vec<i32>]) {
    let (rows, cols) = (board.len(), board[0].len());
    for r in 0..rows {
        for c in 0..cols {
            // The 3x3 block clipped to the board, minus the cell itself.
            let block = &board[r.saturating_sub(1)..(r + 2).min(rows)];
            let window = c.saturating_sub(1)..(c + 2).min(cols);
            let live = block
                .iter()
                .flat_map(|row| &row[window.clone()])
                .map(|&v| v & 1)
                .sum::<i32>()
                - (board[r][c] & 1);
            if live == 3 || (live == 2 && board[r][c] & 1 == 1) {
                board[r][c] |= 2; // SLOT: the rule
            }
        }
    }
    for cell in board.iter_mut().flatten() {
        *cell >>= 1;
    }
}

/// Bounded iff back at the origin or not facing north after one pass. 1041, 874.
pub fn is_robot_bounded(instructions: &str) -> bool {
    const DIRS: [(i32, i32); 4] = [(0, 1), (1, 0), (0, -1), (-1, 0)]; // N, E, S, W
    let (mut x, mut y, mut d) = (0, 0, 0);
    for ch in instructions.bytes() {
        match ch {
            // SLOT: the command set
            b'G' => {
                x += DIRS[d].0;
                y += DIRS[d].1;
            }
            b'R' => d = (d + 1) % 4,
            b'L' => d = (d + 3) % 4, // usize can't go below 0
            _ => unreachable!("only G, L and R"),
        }
    }
    (x, y) == (0, 0) || d != 0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn buffered_reads() {
        let data = b"abcdefghij";
        let mut pos = 0;
        let mut r = Reader::new(|buf4: &mut [u8; 4]| {
            let k = (data.len() - pos).min(4);
            buf4[..k].copy_from_slice(&data[pos..pos + k]);
            pos += k;
            k
        });
        let mut buf = [0u8; 16];
        let got: Vec<String> = [1, 2, 10, 1]
            .iter()
            .map(|&n| {
                let k = r.read(&mut buf, n);
                String::from_utf8_lossy(&buf[..k]).into_owned()
            })
            .collect();
        assert_eq!(got, ["a", "bc", "defghij", ""]);
    }

    #[test]
    fn life() {
        let mut b = vec![vec![0, 1, 0], vec![0, 0, 1], vec![1, 1, 1], vec![0, 0, 0]];
        game_of_life(&mut b);
        assert_eq!(b, [[0, 0, 0], [1, 0, 1], [0, 1, 1], [0, 1, 0]]);
    }

    #[test]
    fn robot() {
        assert!(is_robot_bounded("GGLLGG"));
        assert!(!is_robot_bounded("GG"));
        assert!(is_robot_bounded("GL"));
    }
}
