//! LeetCode prefix sum problems: random pick with weight

use std::cell::Cell;
use std::hash::{BuildHasher, RandomState};

/**
 * 528. Random Pick with Weight
 *
 * prefixSum + binarySearch: lay the weights end to end on [0, total), so
 * index i owns the w[i] integers in [prefix_sum[i], prefix_sum[i+1]). Draw r
 * uniformly from [0, total) and binary-search for the range that holds it.
 * The total is at most 10^4 * 10^5, so i32 holds it.
 *
 * w          [1,  3,        2]
 * prefixSum  [0,  1,        4,     6]
 * r           0 | 1  2  3 | 4  5
 * index       0 |    1    |   2
 *
 * Time: O(n) to build, O(log n) per pick
 * Space: O(n)
 * translated from go/dsa/prefix_sum/random_pick_with_weight.go
 */
pub struct Solution {
    prefix_sum: Vec<i32>, // prefix_sum[i] = w[0] + ... + w[i-1]
    random: Random,
}

impl Solution {
    pub fn new(w: Vec<i32>) -> Self {
        let mut prefix_sum = vec![0; w.len() + 1];
        for (i, &weight) in w.iter().enumerate() {
            prefix_sum[i + 1] = prefix_sum[i] + weight;
        }
        Self {
            prefix_sum,
            random: Random::default(),
        }
    }

    pub fn pick_index(&self) -> i32 {
        let total = self.prefix_sum[self.prefix_sum.len() - 1];
        self.index_for(self.random.below(total as usize) as i32)
    }

    /// The index whose range holds r: the last i with prefix_sum[i] <= r, one
    /// before the first prefix_sum[i] > r. Weights are at least 1, so no
    /// range is empty.
    fn index_for(&self, r: i32) -> i32 {
        (self.prefix_sum.partition_point(|&sum| sum <= r) - 1) as i32
    }
}

// Random: LeetCode's Rust has the rand crate, and this crate keeps to std.
// RandomState holds random SipHash keys, so hashing a counter with it gives
// a fresh random number each call. Copied from rust/dsa/design/randomized_set.rs.
#[derive(Default)]
struct Random {
    state: RandomState,
    draws: Cell<u64>,
}

impl Random {
    /// A random number below n.
    fn below(&self, n: usize) -> usize {
        self.draws.set(self.draws.get() + 1);
        (self.state.hash_one(self.draws.get()) % n as u64) as usize
    }
}

/**
 * Tests: index_for on every draw, so index i must get exactly w[i] of them,
 * its range ends at LeetCode's largest input, and Go's pick_index cases.
 */
#[cfg(test)]
mod tests {
    use super::*;

    /// xorshift64, so the tests need no crate for randomness
    struct Rng(u64);

    impl Rng {
        fn below(&mut self, bound: u64) -> u64 {
            self.0 ^= self.0 << 13;
            self.0 ^= self.0 >> 7;
            self.0 ^= self.0 << 17;
            self.0 % bound
        }
    }

    #[test]
    fn index_for() {
        // w = [1, 3, 2] lays out 0 | 1 2 3 | 4 5
        let s = Solution::new(vec![1, 3, 2]);
        let got: Vec<i32> = (0..6).map(|r| s.index_for(r)).collect();
        assert_eq!(got, [0, 1, 1, 1, 2, 2]);
    }

    #[test]
    fn index_for_every_draw() {
        // index i must get exactly w[i] of the draws in [0, total), which
        // makes pick_index's odds w[i]/total
        let mut rng = Rng(528);
        for _ in 0..300 {
            let n = 1 + rng.below(20) as usize;
            let w: Vec<i32> = (0..n).map(|_| 1 + rng.below(20) as i32).collect();
            let s = Solution::new(w.clone());
            let mut got = vec![0; n];
            for r in 0..w.iter().sum() {
                got[s.index_for(r) as usize] += 1;
            }
            assert_eq!(got, w);
        }
    }

    #[test]
    fn index_for_largest_input() {
        // LeetCode's limits: 10^4 weights of up to 10^5, a total near 10^9
        let mut rng = Rng(1);
        let w: Vec<i32> = (0..10_000).map(|_| 1 + rng.below(100_000) as i32).collect();
        let s = Solution::new(w.clone());
        let mut start = 0;
        for (i, &weight) in (0..).zip(&w) {
            // the first and last r of index i's range
            assert_eq!(s.index_for(start), i);
            assert_eq!(s.index_for(start + weight - 1), i);
            start += weight;
        }
    }

    #[test]
    fn pick_index() {
        let s = Solution::new(vec![10]);
        assert!((0..20).all(|_| s.pick_index() == 0));

        let s = Solution::new(vec![1, 2, 3, 4]);
        assert!((0..100).all(|_| (0..4).contains(&s.pick_index())));

        let s = Solution::new(vec![1, 1]);
        let mut seen = [false; 2];
        for _ in 0..200 {
            seen[s.pick_index() as usize] = true;
        }
        assert_eq!(seen, [true, true]);
    }
}
