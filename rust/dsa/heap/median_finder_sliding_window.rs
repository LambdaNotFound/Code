//! LeetCode heap problems: sliding window median

use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap};
use std::hash::Hash;

pub struct Solution;

impl Solution {
    /**
     * 480. Sliding Window Median
     *
     * Two Heaps + Lazy Deletion for Sliding Window Median
     *
     * low, a max-heap, holds the lower half of the window and high, a min-heap
     * of Reverse, the upper half, with low one larger when k is odd, so the
     * median sits on the tops. The value leaving the window is only counted as
     * gone in the half that owns it, and dropped once it reaches that half's
     * top; each half counts its live values, which is what the balance needs.
     * Two middle values near i32::MAX overflow an i32 sum, so the median is
     * taken in f64.
     *
     * Time: O(n log n)
     * Space: O(n), since gone values linger until they surface
     * translated from go/dsa/heap/median_finder_sliding_window.go
     */
    pub fn median_sliding_window(nums: Vec<i32>, k: i32) -> Vec<f64> {
        /// A BinaryHeap that removes lazily: a removed value is counted in
        /// gone and popped only when it reaches the top.
        struct LazyHeap<T> {
            heap: BinaryHeap<T>,
            gone: HashMap<T, usize>,
            live: usize,
        }

        impl<T: Ord + Hash + Copy> LazyHeap<T> {
            fn new() -> Self {
                LazyHeap {
                    heap: BinaryHeap::new(),
                    gone: HashMap::new(),
                    live: 0,
                }
            }

            fn push(&mut self, value: T) {
                self.heap.push(value);
                self.live += 1;
            }

            fn remove(&mut self, value: T) {
                *self.gone.entry(value).or_default() += 1;
                self.live -= 1;
            }

            /// Drop gone values from the top, so the top is live.
            fn purge(&mut self) {
                while let Some(&top) = self.heap.peek()
                    && let Some(count) = self.gone.get_mut(&top)
                {
                    *count -= 1;
                    if *count == 0 {
                        self.gone.remove(&top);
                    }
                    self.heap.pop();
                }
            }

            fn peek(&mut self) -> Option<T> {
                self.purge();
                self.heap.peek().copied()
            }

            fn pop(&mut self) -> Option<T> {
                self.purge();
                self.live -= 1;
                self.heap.pop()
            }
        }

        struct Halves {
            low: LazyHeap<i32>,           // the lower half, largest on top
            high: LazyHeap<Reverse<i32>>, // the upper half, smallest on top
        }

        impl Halves {
            fn add(&mut self, value: i32) {
                if self.low.peek().is_none_or(|top| value <= top) {
                    self.low.push(value);
                } else {
                    self.high.push(Reverse(value));
                }
                self.rebalance();
            }

            fn remove(&mut self, value: i32) {
                if self.low.peek().is_some_and(|top| value <= top) {
                    self.low.remove(value); // the lower half owns it
                } else {
                    self.high.remove(Reverse(value));
                }
                self.rebalance();
            }

            fn rebalance(&mut self) {
                if self.low.live > self.high.live + 1 {
                    if let Some(value) = self.low.pop() {
                        self.high.push(Reverse(value));
                    }
                } else if self.high.live > self.low.live
                    && let Some(Reverse(value)) = self.high.pop()
                {
                    self.low.push(value);
                }
            }

            fn median(&mut self, k: usize) -> f64 {
                let lower = self.low.peek().map_or(0.0, f64::from);
                if k % 2 == 1 {
                    return lower;
                }
                let upper = self
                    .high
                    .peek()
                    .map_or(0.0, |Reverse(value)| f64::from(value));
                (lower + upper) / 2.0
            }
        }

        let k = k as usize;
        let mut halves = Halves {
            low: LazyHeap::new(),
            high: LazyHeap::new(),
        };
        for &value in &nums[..k] {
            halves.add(value);
        }
        let mut result = Vec::with_capacity(nums.len() - k + 1);
        result.push(halves.median(k));
        for i in k..nums.len() {
            halves.add(nums[i]);
            halves.remove(nums[i - k]);
            result.push(halves.median(k));
        }
        result
    }

    // median_sliding_window_insertion: naive. Keep the window sorted, insert
    // each new value and remove the old one by binary search plus a shift.
    // Time: O(n × k)
    // Space: O(k)
    pub fn median_sliding_window_insertion(nums: Vec<i32>, k: i32) -> Vec<f64> {
        let k = k as usize;
        let mut window = nums[..k].to_vec();
        window.sort_unstable();
        let median = |window: &[i32]| {
            if k % 2 == 1 {
                f64::from(window[k / 2])
            } else {
                (f64::from(window[k / 2 - 1]) + f64::from(window[k / 2])) / 2.0
            }
        };
        let mut result = vec![median(&window)];
        for i in k..nums.len() {
            let at = window.partition_point(|&v| v < nums[i]);
            window.insert(at, nums[i]);
            let old = window.partition_point(|&v| v < nums[i - k]);
            window.remove(old);
            result.push(median(&window));
        }
        result
    }
}

/**
 * Tests: Go's cases from go/dsa/heap/heap_test.go, a check against the naive
 * version, and LeetCode's largest input near i32::MAX.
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
    fn median_sliding_window() {
        // same cases as Test_medianSlidingWindow in go/dsa/heap/heap_test.go
        let cases: [(&[i32], i32, &[f64]); 8] = [
            (
                &[1, 3, -1, -3, 5, 3, 6, 7],
                3,
                &[1.0, -1.0, -1.0, 3.0, 5.0, 6.0],
            ),
            (&[5, 3, 1, 2, 4], 1, &[5.0, 3.0, 1.0, 2.0, 4.0]),
            (&[1, 2, 3, 4], 2, &[1.5, 2.5, 3.5]),
            (&[3, 1, 2, 4], 4, &[2.5]),
            (&[5, 5, 5, 5], 2, &[5.0, 5.0, 5.0]),
            (&[2, 1], 2, &[1.5]),
            (&[-7, -1, -5, -2], 3, &[-5.0, -2.0]),
            (&[1, 1, 1, 1, 1], 3, &[1.0, 1.0, 1.0]),
        ];
        for (nums, k, want) in cases {
            assert_eq!(
                Solution::median_sliding_window(nums.to_vec(), k),
                want,
                "heaps: {nums:?} k={k}"
            );
            assert_eq!(
                Solution::median_sliding_window_insertion(nums.to_vec(), k),
                want,
                "naive: {nums:?} k={k}"
            );
        }
    }

    #[test]
    fn median_sliding_window_matches_naive() {
        // many duplicates, so removals often match the other half's top
        let mut next = lcg(480);
        for _ in 0..300 {
            let nums: Vec<i32> = (0..1 + next(15)).map(|_| next(5) as i32).collect();
            let k = 1 + next(nums.len() as u64) as i32;
            assert_eq!(
                Solution::median_sliding_window(nums.clone(), k),
                Solution::median_sliding_window_insertion(nums.clone(), k),
                "{nums:?} k={k}"
            );
        }
    }

    #[test]
    fn median_sliding_window_largest_input() {
        // LeetCode's 10⁵ numbers at the top of the i32 range, window 5 × 10⁴:
        // each window holds consecutive values, so its median is known, and
        // the two middle values would overflow an i32 sum
        let (n, k) = (100_000, 50_000);
        let nums: Vec<i32> = (0..n).map(|i| i32::MAX - n + i).collect();
        let got = Solution::median_sliding_window(nums.clone(), k);
        let want: Vec<f64> = (0..(n - k + 1) as usize)
            .map(|i| f64::from(nums[i]) + f64::from(k - 1) / 2.0)
            .collect();
        assert_eq!(got, want);
    }
}
