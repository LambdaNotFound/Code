//! LeetCode 838. Push Dominoes, by gaps between pushed dominoes and by
//! forces

pub struct Solution;

impl Solution {
    /**
     * 838. Push Dominoes
     *
     * You are given a string dominoes representing the initial state where:
     *
     * dominoes[i] = 'L', if the ith domino has been pushed to the left,
     * dominoes[i] = 'R', if the ith domino has been pushed to the right, and
     * dominoes[i] = '.', if the ith domino has not been pushed.
     * Return a string representing the final state.
     *
     * Between two pushed dominoes, the standing ones in the gap depend only
     * on that pair. Padding with "L" in front and "R" behind gives every gap
     * a pair, and the padding pushes nothing. 4 cases:
     * L...L → all L
     * R...R → all R
     * L...R → all . (forces push outward, nothing moves)
     * R...L → RRR...LLL (forces push inward, meet in middle; an odd gap
     * leaves the middle one standing)
     *
     * Time: O(n)
     * Space: O(n) for the result
     * translated from go/dsa/two_pointers/push_dominoes.go
     */
    pub fn push_dominoes(dominoes: String) -> String {
        let s = format!("L{dominoes}R").into_bytes();
        let mut res: Vec<u8> = Vec::with_capacity(dominoes.len());
        let mut prev = 0;
        for curr in 1..s.len() {
            if s[curr] == b'.' {
                continue;
            }
            let span = curr - prev - 1;
            if prev > 0 {
                res.push(s[prev]);
            }
            match (s[prev], s[curr]) {
                (a, b) if a == b => res.extend(std::iter::repeat_n(a, span)),
                (b'L', b'R') => res.extend(std::iter::repeat_n(b'.', span)),
                _ => {
                    // R...L
                    res.extend(std::iter::repeat_n(b'R', span / 2));
                    res.extend(std::iter::repeat_n(b'.', span % 2));
                    res.extend(std::iter::repeat_n(b'L', span / 2));
                }
            }
            prev = curr;
        }
        String::from_utf8(res).unwrap()
    }

    // push_dominoes_forces: a pass from the left gives each domino the force
    // of the nearest R on its left (n at the R, one less per step, cut off by
    // an L), and a pass from the right does the same for L. The stronger
    // force wins, and a tie stays standing.
    // Time: O(n)
    // Space: O(n)
    pub fn push_dominoes_forces(dominoes: String) -> String {
        let d = dominoes.as_bytes();
        let n = d.len();
        let (mut rforce, mut lforce) = (vec![0; n], vec![0; n]);

        let mut force: usize = 0;
        for i in 0..n {
            force = match d[i] {
                b'.' => force.saturating_sub(1),
                b'R' => n,
                _ => 0,
            };
            rforce[i] = force;
        }

        force = 0;
        for i in (0..n).rev() {
            force = match d[i] {
                b'.' => force.saturating_sub(1),
                b'L' => n,
                _ => 0,
            };
            lforce[i] = force;
        }

        d.iter()
            .enumerate()
            .map(|(i, &ch)| match ch {
                b'.' if rforce[i] > lforce[i] => 'R',
                b'.' if rforce[i] < lforce[i] => 'L',
                _ => ch as char,
            })
            .collect()
    }
}

/**
 * Tests: the Go cases for both versions, a one-second-at-a-time simulation
 * on random rows, and LeetCode's largest input.
 */
#[cfg(test)]
mod tests {
    use super::Solution;
    use crate::two_pointers::two_pointers::tests::Rng;

    type Solve = fn(String) -> String;
    const METHODS: [(&str, Solve); 2] = [
        ("push_dominoes", Solution::push_dominoes),
        ("push_dominoes_forces", Solution::push_dominoes_forces),
    ];

    /// Plays the dominoes one second at a time until nothing changes: a
    /// standing domino falls toward a single neighbour leaning on it.
    fn push_dominoes_brute(dominoes: &str) -> String {
        let mut cur = dominoes.as_bytes().to_vec();
        loop {
            let mut next = cur.clone();
            for i in 0..cur.len() {
                if cur[i] != b'.' {
                    continue;
                }
                let from_left = i > 0 && cur[i - 1] == b'R';
                let from_right = i + 1 < cur.len() && cur[i + 1] == b'L';
                if from_left && !from_right {
                    next[i] = b'R';
                } else if from_right && !from_left {
                    next[i] = b'L';
                }
            }
            if next == cur {
                return String::from_utf8(cur).unwrap();
            }
            cur = next;
        }
    }

    fn random_dominoes(rng: &mut Rng, n: usize, standing: u64) -> String {
        (0..n)
            .map(|_| {
                if rng.below(standing + 2) < standing {
                    '.'
                } else {
                    b"LR"[rng.below(2) as usize] as char
                }
            })
            .collect()
    }

    #[test]
    fn push_dominoes() {
        // same cases as Test_pushDominoes in go/dsa/two_pointers/push_dominoes_test.go
        let cases = [
            ("RR.L", "RR.L"),
            (".L.R...LR..L..", "LL.RR.LLRRLL.."),
            ("R.R.L", "RRR.L"),
            ("L.R", "L.R"),
            ("R.L", "R.L"),
            ("R..L", "RRLL"),
            ("R...L", "RR.LL"),
            (".....", "....."),
            ("LLLLL", "LLLLL"),
            ("RRRRR", "RRRRR"),
            ("R", "R"),
            ("L", "L"),
            (".", "."),
            ("LR", "LR"),
            ("RL", "RL"),
            ("R....L", "RRRLLL"),
            ("..R..", "..RRR"),
            ("..L..", "LLL.."),
        ];
        for (name, solve) in METHODS {
            for (dominoes, want) in cases {
                assert_eq!(solve(dominoes.to_string()), want, "{name}({dominoes:?})");
            }
        }
    }

    #[test]
    fn push_dominoes_matches_brute() {
        let mut rng = Rng(0x94D0_49BB_1331_11EB);
        for _ in 0..3000 {
            let n = 1 + rng.below(12) as usize;
            let standing = 1 + rng.below(4);
            let dominoes = random_dominoes(&mut rng, n, standing);
            let want = push_dominoes_brute(&dominoes);
            for (name, solve) in METHODS {
                assert_eq!(solve(dominoes.clone()), want, "{name}({dominoes:?})");
            }
        }
    }

    #[test]
    fn push_dominoes_large_inputs() {
        // LeetCode's limit: 10^5 dominoes
        let n = 100000;
        let mut rng = Rng(0x2127_599B_F432_5C37);
        let even = format!("R{}L", ".".repeat(n - 2)); // even gap: they meet
        let odd = format!("R{}L", ".".repeat(n - 3)); // odd gap: the middle one stands
        let small = random_dominoes(&mut rng, 2000, 8);
        let big = random_dominoes(&mut rng, n, 8);
        for (name, solve) in METHODS {
            assert_eq!(
                solve(even.clone()),
                "R".repeat(n / 2) + &"L".repeat(n / 2),
                "{name}"
            );
            let want = "R".repeat(n / 2 - 1) + "." + &"L".repeat(n / 2 - 1);
            assert_eq!(solve(odd.clone()), want, "{name}");
            assert_eq!(solve(small.clone()), push_dominoes_brute(&small), "{name}");
        }
        assert_eq!(
            Solution::push_dominoes(big.clone()),
            Solution::push_dominoes_forces(big)
        );
    }
}
