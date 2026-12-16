//! Ordered containers from `BTreeMap`: a multiset as value → count, with
//! floor and ceiling from `range`. Every operation is O(log n).
//!
//! `range(..=x).next_back()` is the floor and `range(x..).next()` the
//! ceiling; `first_key_value` and `last_key_value` are the min and max.
//! Lines marked SLOT change from problem to problem.

use std::collections::BTreeMap;

/// A sorted multiset: each distinct value maps to its count.
pub struct Multiset<T> {
    counts: BTreeMap<T, usize>,
    len: usize,
}

impl<T: Ord> Default for Multiset<T> {
    fn default() -> Self {
        Self {
            counts: BTreeMap::new(),
            len: 0,
        }
    }
}

impl<T: Ord + Copy> Multiset<T> {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn insert(&mut self, x: T) {
        *self.counts.entry(x).or_insert(0) += 1;
        self.len += 1;
    }

    /// Removes one copy of x; false if there was none.
    pub fn remove(&mut self, x: T) -> bool {
        let Some(count) = self.counts.get_mut(&x) else {
            return false;
        };
        *count -= 1;
        if *count == 0 {
            self.counts.remove(&x);
        }
        self.len -= 1;
        true
    }

    pub fn len(&self) -> usize {
        self.len
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    pub fn min(&self) -> Option<T> {
        self.counts.first_key_value().map(|(&k, _)| k)
    }

    pub fn max(&self) -> Option<T> {
        self.counts.last_key_value().map(|(&k, _)| k)
    }

    /// Smallest element >= x.
    pub fn ceiling(&self, x: T) -> Option<T> {
        self.counts.range(x..).next().map(|(&k, _)| k)
    }

    /// Largest element <= x.
    pub fn floor(&self, x: T) -> Option<T> {
        self.counts.range(..=x).next_back().map(|(&k, _)| k)
    }
}

/// Two indices <= index_diff apart with values <= value_diff apart. 220.
pub fn contains_nearby_almost_duplicate(nums: &[i32], index_diff: usize, value_diff: i32) -> bool {
    let mut window = Multiset::new();
    let d = i64::from(value_diff);
    for (i, &x) in nums.iter().enumerate() {
        let x = i64::from(x); // x ± d leaves i32 at the constraint limits
        if window.ceiling(x - d).is_some_and(|y| y <= x + d) {
            return true; // SLOT: query
        }
        window.insert(x);
        if i >= index_diff {
            window.remove(i64::from(nums[i - index_diff]));
        }
    }
    false
}

/// Longest subarray with max - min <= limit, extremes from a multiset. 1438.
pub fn longest_subarray(nums: &[i32], limit: i32) -> usize {
    let mut window = Multiset::new();
    let (mut best, mut left) = (0, 0);
    for (right, &x) in nums.iter().enumerate() {
        window.insert(x);
        // The window always holds x, so min and max exist.
        while window.max().unwrap() - window.min().unwrap() > limit {
            window.remove(nums[left]);
            left += 1;
        }
        best = best.max(right + 1 - left);
    }
    best
}

/// Non-overlapping half-open bookings, start → end; check the two
/// neighbours. 729, 731, 715.
#[derive(Default)]
pub struct MyCalendar {
    booked: BTreeMap<i32, i32>,
}

impl MyCalendar {
    pub fn book(&mut self, start: i32, end: i32) -> bool {
        let clash_before = self
            .booked
            .range(..=start)
            .next_back()
            .is_some_and(|(_, &e)| e > start);
        let clash_after = self
            .booked
            .range(start..)
            .next()
            .is_some_and(|(&s, _)| s < end);
        if clash_before || clash_after {
            return false;
        }
        self.booked.insert(start, end);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn multiset() {
        let mut m = Multiset::new();
        for x in [5, 1, 3, 3, 9] {
            m.insert(x);
        }
        assert_eq!((m.min(), m.max(), m.len()), (Some(1), Some(9), 5));
        assert_eq!(
            (m.floor(4), m.ceiling(4), m.floor(0)),
            (Some(3), Some(5), None)
        );
        assert!(m.remove(3) && !m.remove(4));
        assert_eq!((m.len(), m.floor(3)), (4, Some(3))); // one 3 is left
    }

    #[test]
    fn applications() {
        assert!(contains_nearby_almost_duplicate(&[1, 2, 3, 1], 3, 0));
        assert!(!contains_nearby_almost_duplicate(&[1, 5, 9, 1, 5, 9], 2, 3));
        assert_eq!(longest_subarray(&[8, 2, 4, 7], 4), 2);
        assert_eq!(longest_subarray(&[10, 1, 2, 4, 7, 2], 5), 4);
        let mut c = MyCalendar::default();
        let got: Vec<bool> = [(10, 20), (15, 25), (20, 30), (5, 10), (5, 11)]
            .iter()
            .map(|&(s, e)| c.book(s, e))
            .collect();
        assert_eq!(got, [true, false, true, true, false]);
    }
}
