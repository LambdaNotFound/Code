//! LeetCode heap problems: find median from data stream

use std::cmp::Reverse;
use std::collections::BinaryHeap;

/**
 * 295. Find Median from Data Stream
 *
 * small, a max-heap, holds the smaller half and large, a min-heap of
 * Reverse, the larger half, with small one larger after an odd count. Each
 * new number passes through one heap into the other, which keeps every value
 * in small at most every value in large.
 *
 * Time: O(log n) for add_num, O(1) for find_median
 * Space: O(n)
 * translated from go/dsa/heap/median_finder.go
 */
#[derive(Default)]
pub struct MedianFinder {
    small: BinaryHeap<i32>,          // the smaller half, largest on top
    large: BinaryHeap<Reverse<i32>>, // the larger half, smallest on top
}

impl MedianFinder {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add_num(&mut self, num: i32) {
        if self.small.len() == self.large.len() {
            self.large.push(Reverse(num));
            if let Some(Reverse(min)) = self.large.pop() {
                self.small.push(min);
            }
        } else {
            self.small.push(num);
            if let Some(max) = self.small.pop() {
                self.large.push(Reverse(max));
            }
        }
    }

    pub fn find_median(&self) -> f64 {
        match (self.small.peek(), self.large.peek()) {
            (Some(&low), Some(&Reverse(high))) if self.small.len() == self.large.len() => {
                (f64::from(low) + f64::from(high)) / 2.0
            }
            (Some(&low), _) => f64::from(low),
            _ => 0.0, // no numbers yet; LeetCode never asks then
        }
    }
}

/**
 * Tests: Go's cases from go/dsa/heap/heap_test.go, a check against sorting,
 * and LeetCode's most calls.
 */
#[cfg(test)]
mod tests {
    use super::*;

    fn lcg(seed: u64) -> impl FnMut(u64) -> u64 {
        let mut state = seed;
        move |n| {
            state = state
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            (state >> 33) % n
        }
    }

    #[test]
    fn median_finder() {
        // same cases as Test_MedianFinder in go/dsa/heap/heap_test.go: the median after each add_num
        let cases: [(&[i32], &[f64]); 6] = [
            (&[1], &[1.0]),
            (&[1, 2], &[1.0, 1.5]),
            (&[1, 2, 3], &[1.0, 1.5, 2.0]),
            (&[1, 2, 3, 4], &[1.0, 1.5, 2.0, 2.5]),
            (&[4, 3, 2, 1], &[4.0, 3.5, 3.0, 2.5]),
            (&[2, 2, 2, 2], &[2.0, 2.0, 2.0, 2.0]),
        ];
        for (nums, want) in cases {
            let mut finder = MedianFinder::new();
            let got: Vec<f64> = nums
                .iter()
                .map(|&num| {
                    finder.add_num(num);
                    finder.find_median()
                })
                .collect();
            assert_eq!(got, want, "{nums:?}");
        }
    }

    #[test]
    fn median_finder_matches_sorting() {
        let mut next = lcg(295);
        for _ in 0..50 {
            let mut finder = MedianFinder::new();
            let mut seen = Vec::new();
            for _ in 0..1 + next(30) {
                let num = next(21) as i32 - 10;
                finder.add_num(num);
                seen.push(num);
                let mut sorted = seen.clone();
                sorted.sort_unstable();
                let n = sorted.len();
                let want = if n % 2 == 1 {
                    f64::from(sorted[n / 2])
                } else {
                    f64::from(sorted[n / 2 - 1] + sorted[n / 2]) / 2.0
                };
                assert_eq!(finder.find_median(), want, "{seen:?}");
            }
        }
    }

    #[test]
    fn median_finder_largest_input() {
        // LeetCode's 5 × 10⁴ calls, in rising order: the median of 0..n-1
        let mut finder = MedianFinder::new();
        for num in 0..50_000 {
            finder.add_num(num);
        }
        assert_eq!(finder.find_median(), 24_999.5);
    }
}
