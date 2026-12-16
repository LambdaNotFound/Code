//! Monotonic deque: a queue kept sorted by popping from the back whatever a
//! new element makes useless, so the front is always the extreme of the
//! current window. Each index enters and leaves once, so a pass is O(n).
//!
//! `VecDeque` is the deque. Lines marked SLOT change from problem to
//! problem.

use std::collections::VecDeque;

/// Maximum of every window of size k. 239, 1696.
pub fn max_sliding_window(nums: &[i32], k: usize) -> Vec<i32> {
    let mut q: VecDeque<usize> = VecDeque::new(); // values strictly decrease
    let mut out = Vec::with_capacity(nums.len() + 1 - k);
    for (i, &x) in nums.iter().enumerate() {
        while q.back().is_some_and(|&b| nums[b] <= x) {
            // SLOT: >= keeps the minimum
            q.pop_back();
        }
        q.push_back(i);
        if q[0] + k <= i {
            q.pop_front(); // front left the window
        }
        if i + 1 >= k {
            out.push(nums[q[0]]);
        }
    }
    out
}

/// Longest subarray with max - min <= limit; two deques of values. 1438.
pub fn longest_subarray(nums: &[i32], limit: i32) -> usize {
    let (mut max_q, mut min_q) = (VecDeque::new(), VecDeque::new());
    let (mut best, mut left) = (0, 0);
    for (right, &x) in nums.iter().enumerate() {
        while max_q.back().is_some_and(|&b| b < x) {
            max_q.pop_back();
        }
        max_q.push_back(x);
        while min_q.back().is_some_and(|&b| b > x) {
            min_q.pop_back();
        }
        min_q.push_back(x);
        while max_q[0] - min_q[0] > limit {
            // SLOT: window validity
            if max_q[0] == nums[left] {
                max_q.pop_front();
            }
            if min_q[0] == nums[left] {
                min_q.pop_front();
            }
            left += 1;
        }
        best = best.max(right + 1 - left);
    }
    best
}

/// Shortest subarray with sum >= k, negatives allowed; deque over prefix
/// sums, kept as i64 because 10^5 values of 10^5 overflow i32. 862.
pub fn shortest_subarray(nums: &[i32], k: i32) -> Option<usize> {
    let mut prefix = Vec::with_capacity(nums.len() + 1);
    prefix.push(0i64);
    for &x in nums {
        prefix.push(prefix[prefix.len() - 1] + i64::from(x));
    }
    let mut best: Option<usize> = None;
    let mut q: VecDeque<usize> = VecDeque::new(); // prefix values increase
    for (j, &p) in prefix.iter().enumerate() {
        while let Some(&front) = q.front() {
            if p - prefix[front] < i64::from(k) {
                break;
            }
            best = Some(best.map_or(j - front, |b| b.min(j - front)));
            q.pop_front();
        }
        while q.back().is_some_and(|&b| prefix[b] >= p) {
            q.pop_back();
        }
        q.push_back(j);
    }
    best
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn window_max() {
        assert_eq!(
            max_sliding_window(&[1, 3, -1, -3, 5, 3, 6, 7], 3),
            [3, 3, 5, 5, 6, 7]
        );
        assert_eq!(max_sliding_window(&[1], 1), [1]);
    }

    #[test]
    fn limit_window() {
        assert_eq!(longest_subarray(&[8, 2, 4, 7], 4), 2);
        assert_eq!(longest_subarray(&[10, 1, 2, 4, 7, 2], 5), 4);
        assert_eq!(longest_subarray(&[4, 2, 2, 2, 4, 4, 2, 2], 0), 3);
    }

    #[test]
    fn prefix_deque() {
        assert_eq!(shortest_subarray(&[1], 1), Some(1));
        assert_eq!(shortest_subarray(&[1, 2], 4), None);
        assert_eq!(shortest_subarray(&[2, -1, 2], 3), Some(3));
        assert_eq!(shortest_subarray(&[1, 1, 1, 1, 1, 10], 11), Some(2));
    }
}
