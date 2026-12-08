//! LeetCode monotonic queue problems: sliding window maximum, longest
//! subarray within a limit
//!
//! A monotonic queue keeps a window's candidates in sorted order of value.
//! Decreasing from front to back: before pushing x, pop every value smaller
//! than x off the back. None of them can be the max while x is in the window,
//! so the front is the window's max. Increasing mirrors it for the min. Each
//! element is pushed and popped at most once, so a whole pass is O(n).

use std::collections::VecDeque;

pub struct Solution;

impl Solution {
    /**
     * 239. Sliding Window Maximum
     *
     * Keep a decreasing queue of indices: drop the front once it leaves the
     * window, pop smaller values off the back, push i, and once the first
     * window is full the front is its max. It holds indices, not values, so
     * the front can be checked against the window's left edge, written
     * front + k <= i so no usize goes below 0.
     *
     * Time: O(n)
     * Space: O(k) for the queue, besides the output
     * translated from go/dsa/mono_queue/mono_queue.go
     */
    pub fn max_sliding_window(nums: Vec<i32>, k: i32) -> Vec<i32> {
        let k = k as usize;
        let mut window: VecDeque<usize> = VecDeque::with_capacity(k); // values decreasing
        let mut result = Vec::with_capacity(nums.len() - k + 1);
        for (i, &num) in nums.iter().enumerate() {
            if window.front().is_some_and(|&front| front + k <= i) {
                window.pop_front(); // the front left the window; one index leaves per step
            }
            while window.back().is_some_and(|&back| nums[back] < num) {
                window.pop_back();
            }
            window.push_back(i);
            if i + 1 >= k {
                result.push(nums[window[0]]); // the first window is full
            }
        }
        result
    }

    /**
     * 1438. Longest Continuous Subarray With Absolute Diff Less Than or Equal to Limit
     *
     * Slide a window [left, right] with two monotonic queues of its values:
     * max_deque decreasing, so max_deque[0] is the window's max, and min_deque
     * increasing, so min_deque[0] is its min. After adding nums[right], move
     * left up until max - min <= limit. The queues hold values, not indices,
     * so the pops use strict < and >, and equal values all stay: when
     * nums[left] leaves and equals a front, that front is its own entry, the
     * oldest in the window. Values are at most 10⁹, so max - min fits in i32.
     * Two heaps or a sorted multiset of the window also work, in O(n log n).
     *
     * Time: O(n)
     * Space: O(n) for the queues
     * translated from go/dsa/mono_queue/mono_queue.go
     */
    pub fn longest_subarray(nums: Vec<i32>, limit: i32) -> i32 {
        let mut max_deque: VecDeque<i32> = VecDeque::new();
        let mut min_deque: VecDeque<i32> = VecDeque::new();
        let (mut left, mut best) = (0, 0);
        for (right, &num) in nums.iter().enumerate() {
            while max_deque.back().is_some_and(|&back| back < num) {
                max_deque.pop_back();
            }
            max_deque.push_back(num);

            while min_deque.back().is_some_and(|&back| back > num) {
                min_deque.pop_back();
            }
            min_deque.push_back(num);

            while max_deque[0] - min_deque[0] > limit {
                let evicted = nums[left];
                left += 1;
                if evicted == max_deque[0] {
                    max_deque.pop_front();
                }
                if evicted == min_deque[0] {
                    min_deque.pop_front();
                }
            }

            best = best.max(right - left + 1);
        }
        best as i32
    }

    // longest_subarray_naive tries every start and extends the end, tracking
    // the subarray's min and max as it grows.
    // Time: O(n²)
    // Space: O(1)
    pub fn longest_subarray_naive(nums: Vec<i32>, limit: i32) -> i32 {
        let mut best = 1;
        for (i, &first) in nums.iter().enumerate() {
            let (mut low, mut high) = (first, first);
            for (len, &num) in (2..).zip(&nums[i + 1..]) {
                (low, high) = (low.min(num), high.max(num));
                if high - low <= limit {
                    best = best.max(len);
                }
            }
        }
        best
    }
}

/**
 * Tests: Go's cases from go/dsa/mono_queue/mono_queue_test.go, both problems
 * against brute force on random inputs with repeated values, and runs at
 * LeetCode's 10⁵ values.
 */
#[cfg(test)]
mod tests {
    use super::*;

    type Longest = fn(Vec<i32>, i32) -> i32;
    const LONGEST_METHODS: [(&str, Longest); 2] = [
        ("longest_subarray", Solution::longest_subarray),
        ("longest_subarray_naive", Solution::longest_subarray_naive),
    ];

    fn rng(seed: u64) -> impl FnMut(u64) -> u64 {
        let mut state = seed;
        move |n| {
            state = state
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            (state >> 33) % n
        }
    }

    #[test]
    fn max_sliding_window() {
        // same cases as Test_maxSlidingWindow in go/dsa/mono_queue/mono_queue_test.go
        let cases: [(&[i32], i32, &[i32]); 7] = [
            (&[1, 3, -1, -3, 5, 3, 6, 7], 3, &[3, 3, 5, 5, 6, 7]),
            (&[1], 1, &[1]),
            (&[4, 2, 5, 1], 4, &[5]),
            (&[3, 1, 2], 1, &[3, 1, 2]),
            (&[5, 5, 5, 5], 2, &[5, 5, 5]),
            (&[10, 9, 8, 7], 2, &[10, 9, 8]),
            (&[1, 2, 3, 4], 2, &[2, 3, 4]),
        ];
        for (nums, k, want) in cases {
            assert_eq!(
                Solution::max_sliding_window(nums.to_vec(), k),
                want,
                "{nums:?}, k = {k}"
            );
        }
    }

    /// The max of every window of k, taken separately.
    fn window_maxes(nums: &[i32], k: usize) -> Vec<i32> {
        nums.windows(k).map(|w| *w.iter().max().unwrap()).collect()
    }

    #[test]
    fn max_sliding_window_matches_brute_force() {
        let mut next = rng(239);
        for _ in 0..500 {
            // small values, so maxes repeat
            let nums: Vec<i32> = (0..1 + next(30)).map(|_| next(11) as i32 - 5).collect();
            let k = 1 + next(nums.len() as u64) as usize;
            assert_eq!(
                Solution::max_sliding_window(nums.clone(), k as i32),
                window_maxes(&nums, k),
                "{nums:?}, k = {k}"
            );
        }

        // LeetCode's limits: 10⁵ values in [-10⁴, 10⁴]
        let nums: Vec<i32> = (0..100_000).map(|_| next(20_001) as i32 - 10_000).collect();
        for k in [1, 100, 100_000] {
            assert_eq!(
                Solution::max_sliding_window(nums.clone(), k as i32),
                window_maxes(&nums, k),
                "k = {k}"
            );
        }
    }

    #[test]
    fn longest_subarray() {
        // same cases as Test_longestSubarray in go/dsa/mono_queue/mono_queue_test.go
        let cases: [(&[i32], i32, i32); 8] = [
            (&[8, 2, 4, 7], 4, 2),
            (&[10, 1, 2, 4, 7, 2], 5, 4),
            (&[4, 2, 2, 2, 4, 4, 2, 2], 0, 3),
            (&[5], 0, 1),
            (&[3, 3, 3, 3], 0, 4),
            (&[1, 2, 3], 0, 1),
            (&[1, 3, 2, 4], 10, 4),
            (&[1, 100, 1, 100], 99, 4),
        ];
        for (name, longest) in LONGEST_METHODS {
            for (nums, limit, want) in cases {
                assert_eq!(
                    longest(nums.to_vec(), limit),
                    want,
                    "{name}: {nums:?}, limit = {limit}"
                );
            }
        }
    }

    #[test]
    fn longest_subarray_matches_naive() {
        let mut next = rng(1438);
        for _ in 0..500 {
            // values 1..6, so most windows hold repeats of their max and min
            let nums: Vec<i32> = (0..1 + next(30)).map(|_| 1 + next(6) as i32).collect();
            let limit = next(6) as i32;
            assert_eq!(
                Solution::longest_subarray(nums.clone(), limit),
                Solution::longest_subarray_naive(nums.clone(), limit),
                "{nums:?}, limit = {limit}"
            );
        }
        // LeetCode's value range
        let nums: Vec<i32> = (0..2000).map(|_| 1 + next(1_000_000_000) as i32).collect();
        assert_eq!(
            Solution::longest_subarray(nums.clone(), 300_000_000),
            Solution::longest_subarray_naive(nums, 300_000_000)
        );
    }

    #[test]
    fn longest_subarray_largest_inputs() {
        // LeetCode's 10⁵ values
        assert_eq!(
            Solution::longest_subarray(vec![1_000_000_000; 100_000], 0),
            100_000
        );
        let rising: Vec<i32> = (1..=100_000).collect();
        assert_eq!(Solution::longest_subarray(rising, 999), 1000); // any 1000 consecutive values
    }
}
