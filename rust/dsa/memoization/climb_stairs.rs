//! LeetCode memoization problems: climbing stairs

pub struct Solution;

impl Solution {
    /**
     * 70. Climbing Stairs
     *
     * You climb n steps, 1 or 2 at a time. The last move starts from step n-1
     * or from step n-2, so ways(n) = ways(n-1) + ways(n-2), with
     * ways(0) = ways(1) = 1: the Fibonacci numbers. Recursing on that directly
     * solves the same subproblems exponentially often; the memo solves each
     * ways(k) once. memo[k] == 0 means not solved yet, since every answer is
     * at least 1. A closure can't call itself, so the recursion is an inner fn
     * that takes the memo as &mut. ways(45) = 1,836,311,903 fits in i32.
     *
     * Time: O(n)
     * Space: O(n) for the memo and the call stack
     * translated from go/dsa/memoization/climb_stairs.go
     */
    pub fn climb_stairs(n: i32) -> i32 {
        fn ways(steps: usize, memo: &mut [i32]) -> i32 {
            if steps <= 1 {
                return 1;
            }
            if memo[steps] == 0 {
                memo[steps] = ways(steps - 1, memo) + ways(steps - 2, memo);
            }
            memo[steps]
        }

        let n = n as usize;
        ways(n, &mut vec![0; n + 1])
    }

    // climb_stairs_naive recurses on the recurrence with no memo, so every
    // branch that reaches ways(k) solves it again: 2·ways(n) - 1 calls in all,
    // about 3.7 × 10⁹ at n = 45.
    // Time: O(φⁿ), φ ≈ 1.618
    // Space: O(n) for the call stack
    pub fn climb_stairs_naive(n: i32) -> i32 {
        if n <= 1 {
            1
        } else {
            Self::climb_stairs_naive(n - 1) + Self::climb_stairs_naive(n - 2)
        }
    }

    // climb_stairs_bottom_up fills the table from the base cases up, the order
    // the memo version's calls finish in, with no recursion.
    // Time: O(n)
    // Space: O(n)
    pub fn climb_stairs_bottom_up(n: i32) -> i32 {
        let n = n as usize;
        let mut ways = vec![1; n + 1]; // ways[0] and ways[1] are 1; the rest are overwritten
        for i in 2..=n {
            ways[i] = ways[i - 1] + ways[i - 2];
        }
        ways[n]
    }

    // climb_stairs_two_vars keeps only the last two table entries, all that
    // each step reads. It stops at ways(n): one more step would overflow i32
    // at n = 45.
    // Time: O(n)
    // Space: O(1)
    pub fn climb_stairs_two_vars(n: i32) -> i32 {
        let (mut prev, mut cur) = (1, 1); // ways(0), ways(1)
        for _ in 1..n {
            (prev, cur) = (cur, prev + cur);
        }
        cur
    }
}

/**
 * Tests: Go's cases from go/dsa/memoization/memoization_test.go for every
 * version, and a check of every n up to 45 against a Fibonacci table, the
 * naive version up to 30.
 */
#[cfg(test)]
mod tests {
    use super::*;

    type Climb = fn(i32) -> i32;
    const METHODS: [(&str, Climb); 4] = [
        ("climb_stairs", Solution::climb_stairs),
        ("climb_stairs_naive", Solution::climb_stairs_naive),
        ("climb_stairs_bottom_up", Solution::climb_stairs_bottom_up),
        ("climb_stairs_two_vars", Solution::climb_stairs_two_vars),
    ];

    /// Keeps the exponential version quick: 2·ways(30) - 1 is about 2.7 × 10⁶
    /// calls.
    const NAIVE_LIMIT: i32 = 30;

    fn largest_n(name: &str) -> i32 {
        if name == "climb_stairs_naive" {
            NAIVE_LIMIT
        } else {
            45
        }
    }

    #[test]
    fn climb_stairs() {
        // same cases as Test_climbStairs in go/dsa/memoization/memoization_test.go
        let cases = [
            (1, 1),
            (2, 2),
            (3, 3),
            (4, 5),
            (5, 8),
            (6, 13),
            (10, 89),
            (20, 10946),
            (45, 1_836_311_903), // LeetCode's largest
        ];
        for (name, climb) in METHODS {
            for (n, want) in cases {
                if n <= largest_n(name) {
                    assert_eq!(climb(n), want, "{name}({n})");
                }
            }
        }
    }

    #[test]
    fn climb_stairs_matches_fibonacci() {
        // ways(n) is the Fibonacci number F(n+1): 1, 1, 2, 3, 5, …
        let mut fib = vec![1, 1];
        while fib.len() <= 45 {
            fib.push(fib[fib.len() - 1] + fib[fib.len() - 2]);
        }
        for (name, climb) in METHODS {
            for n in 1..=largest_n(name) {
                // LeetCode's 1 <= n <= 45
                assert_eq!(climb(n), fib[n as usize], "{name}({n})");
            }
        }
    }
}
