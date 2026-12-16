//! Priority queues with `BinaryHeap`: top k with a size-k heap, k-way merge,
//! and two heaps for a running median.
//!
//! `BinaryHeap` is a max-heap. Wrap items in `std::cmp::Reverse` for a
//! min-heap. Tuples compare field by field, so `Reverse((key, index))` orders
//! by key with index as the tie-breaker. Lines marked SLOT change from
//! problem to problem.

use std::cmp::Reverse;
use std::collections::BinaryHeap;

/// kth largest value with a size-k min-heap, O(n log k). 215, 703, 347, 973.
pub fn kth_largest(nums: &[i32], k: usize) -> i32 {
    let mut heap = BinaryHeap::with_capacity(k + 1);
    for &v in nums {
        heap.push(Reverse(v)); // SLOT: the ordering key
        if heap.len() > k {
            heap.pop(); // the smallest can't be in the top k
        }
    }
    heap.peek().map_or(i32::MIN, |&Reverse(v)| v)
}

/// Merges k sorted lists with one cursor per list, O(n log k). 23, 373, 378, 632.
pub fn merge_k_sorted(lists: &[Vec<i32>]) -> Vec<i32> {
    let mut heap: BinaryHeap<Reverse<(i32, usize, usize)>> = lists
        .iter()
        .enumerate()
        .filter_map(|(i, l)| l.first().map(|&v| Reverse((v, i, 0)))) // (value, list, index)
        .collect();
    let mut out = Vec::new();
    while let Some(Reverse((val, i, j))) = heap.pop() {
        out.push(val); // SLOT: what to do with the current minimum
        if let Some(&next) = lists[i].get(j + 1) {
            heap.push(Reverse((next, i, j + 1)));
        }
    }
    out
}

/// Running median: `low` is a max-heap of the smaller half, `high` a
/// min-heap of the larger half; `low` has the same size or one more. 295, 480.
#[derive(Default)]
pub struct MedianFinder {
    low: BinaryHeap<i32>,
    high: BinaryHeap<Reverse<i32>>,
}

impl MedianFinder {
    pub fn new() -> Self {
        Self::default()
    }

    /// O(log n). Routing `x` through `low` moves low's largest up, so every
    /// value in `low` stays <= every value in `high`.
    pub fn add_num(&mut self, x: i32) {
        self.low.push(x);
        let top = self.low.pop().expect("low holds x");
        self.high.push(Reverse(top));
        if self.high.len() > self.low.len() {
            let Reverse(top) = self.high.pop().expect("high is the larger side");
            self.low.push(top);
        }
    }

    /// O(1); `None` before the first number.
    pub fn find_median(&self) -> Option<f64> {
        let lo = f64::from(*self.low.peek()?);
        if self.low.len() > self.high.len() {
            return Some(lo);
        }
        let Reverse(hi) = self.high.peek()?;
        Some((lo + f64::from(*hi)) / 2.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn top_k() {
        assert_eq!(kth_largest(&[3, 2, 1, 5, 6, 4], 2), 5);
        assert_eq!(kth_largest(&[3, 2, 3, 1, 2, 4, 5, 5, 6], 4), 4);
    }

    #[test]
    fn k_way_merge() {
        let lists = [vec![1, 4, 5], vec![1, 3, 4], vec![2, 6], vec![]];
        assert_eq!(merge_k_sorted(&lists), [1, 1, 2, 3, 4, 4, 5, 6]);
    }

    #[test]
    fn running_median() {
        let mut m = MedianFinder::new();
        assert_eq!(m.find_median(), None);
        m.add_num(1);
        m.add_num(2);
        assert_eq!(m.find_median(), Some(1.5));
        m.add_num(3);
        assert_eq!(m.find_median(), Some(2.0));
    }
}
