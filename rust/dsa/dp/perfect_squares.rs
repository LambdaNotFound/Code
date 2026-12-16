//! LeetCode DP problem: perfect squares

pub struct Solution;

impl Solution {
    /**
     * 279. Perfect Squares
     *
     * Return the least number of perfect square numbers that sum to n.
     *
     * DynamicProgramming, coin change whose coins are the squares 1, 4, 9, ...
     *     dp[i] stores the fewest squares that sum to i:
     *
     *     dp[i] = min(dp[i - k*k] + 1) over k with k*k <= i
     *         base case: dp[0] = 0
     *
     * Time: O(n√n)
     * Space: O(n)
     * translated from go/dsa/dp/perfect_squares.go
     */
    pub fn num_squares(n: i32) -> i32 {
        let n = n as usize;
        let mut dp = vec![0; n + 1];
        for i in 1..=n {
            dp[i] = i; // i ones always work, so it bounds the answer
            let mut k = 1;
            while k * k <= i {
                dp[i] = dp[i].min(dp[i - k * k] + 1);
                k += 1;
            }
        }
        dp[n] as i32
    }

    // num_squares_with_list returns the squares themselves, not just how many.
    // last[i] records the square that ends the best sum for i, so the list is
    // rebuilt by walking i, i - last[i], ... down to 0.
    // Time: O(n√n)
    // Space: O(n)
    pub fn num_squares_with_list(n: i32) -> Vec<i32> {
        let n = n as usize;
        let mut dp = vec![0; n + 1];
        let mut last = vec![0; n + 1];
        for i in 1..=n {
            dp[i] = usize::MAX;
            let mut k = 1;
            while k * k <= i {
                if dp[i - k * k] + 1 < dp[i] {
                    dp[i] = dp[i - k * k] + 1;
                    last[i] = k * k;
                }
                k += 1;
            }
        }

        let mut squares = Vec::new();
        let mut i = n;
        while i > 0 {
            squares.push(last[i] as i32);
            i -= last[i];
        }
        squares
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn is_square(x: i32) -> bool {
        let r = (x as f64).sqrt() as i32;
        r * r == x || (r + 1) * (r + 1) == x
    }

    /// 279 by number theory instead of DP. Lagrange: every n is a sum of four
    /// squares. Legendre: n needs all four exactly when n = 4^a(8b+7).
    /// Otherwise n needs one if it is a square, two if n - a² is a square for
    /// some a, and three if neither.
    fn squares_by_theorem(n: i32) -> i32 {
        if is_square(n) {
            return 1;
        }
        if (1..)
            .take_while(|a| a * a <= n)
            .any(|a| is_square(n - a * a))
        {
            return 2;
        }
        let mut m = n;
        while m % 4 == 0 {
            m /= 4;
        }
        if m % 8 == 7 { 4 } else { 3 }
    }

    fn assert_squares_sum_to(squares: &[i32], n: i32, count: i32) {
        assert_eq!(squares.len(), count as usize, "n={n}: {squares:?}");
        assert!(squares.iter().all(|&s| is_square(s)), "n={n}: {squares:?}");
        assert_eq!(squares.iter().sum::<i32>(), n, "n={n}: {squares:?}");
    }

    #[test]
    fn num_squares() {
        let cases = [
            ("example 1: 4+4+4, where greedy 9+1+1+1 takes four", 12, 3),
            ("example 2: 4+9", 13, 2),
            ("smallest n", 1, 1),
            ("a square", 16, 1),
            ("largest n is 100²", 10000, 1),
            ("1+1", 2, 2),
            ("1+9", 10, 2),
            ("1+1+1", 3, 3),
            ("1+1+9", 11, 3),
            ("8b+7 needs four", 7, 4),
            ("4·7 needs four", 28, 4),
            ("9999 = 8·1249 + 7 needs four", 9999, 4),
        ];
        for (name, n, expected) in cases {
            assert_eq!(Solution::num_squares(n), expected, "{name}");
            assert_squares_sum_to(&Solution::num_squares_with_list(n), n, expected);
        }
    }

    #[test]
    fn num_squares_matches_theorem() {
        let mut state: u64 = 279;
        let random = (0..20).map(|_| {
            state = state
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            1 + ((state >> 33) % 10000) as i32
        });
        for n in (1..=400).chain(random) {
            let want = squares_by_theorem(n);
            assert_eq!(Solution::num_squares(n), want, "n={n}");
            assert_squares_sum_to(&Solution::num_squares_with_list(n), n, want);
        }
    }
}
