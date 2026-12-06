//! LeetCode design problems: median of a data stream

use std::cmp::Reverse;
use std::collections::BinaryHeap;

/**
 * 295. Find Median from Data Stream
 *
 * Two heaps: small is a max-heap of the smaller half and large a min-heap of
 * the larger half. Every number passes through one heap into the other, which
 * keeps every number in small <= every number in large. small holds the extra
 * number when the count is odd, so its top is the median then.
 *
 * Time: add_num O(log n), find_median O(1)
 * Space: O(n)
 * translated from go/dsa/design/median_finder.go
 */
#[derive(Default)]
pub struct MedianFinder {
    small: BinaryHeap<i32>,          // max-heap: the smaller half
    large: BinaryHeap<Reverse<i32>>, // min-heap: the larger half
}

impl MedianFinder {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add_num(&mut self, num: i32) {
        if (self.small.len() + self.large.len()).is_multiple_of(2) {
            // small gets the extra number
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
        let low = f64::from(*self.small.peek().expect("at least one number"));
        match self.large.peek() {
            Some(&Reverse(high)) if self.small.len() == self.large.len() => {
                (low + f64::from(high)) / 2.0
            }
            _ => low,
        }
    }
}

/**
 * Tests: Go's cases from go/dsa/design/median_finder_test.go, plus a check
 * against sorting.
 */
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn find_median() {
        let cases: [(&[i32], &[f64]); 8] = [
            // same cases as Test_MedianFinder in go/dsa/design/median_finder_test.go:
            // find_median after each add_num
            (&[1, 2, 3], &[1.0, 1.5, 2.0]),
            (&[7], &[7.0]),
            (&[5, 4, 3, 2, 1], &[5.0, 4.5, 4.0, 3.5, 3.0]),
            (&[-1, -2, -3, -4], &[-1.0, -1.5, -2.0, -2.5]),
            (&[2, 2, 2, 1, 3], &[2.0, 2.0, 2.0, 2.0, 2.0]),
            (&[10, -10, 20, -20, 0], &[10.0, 0.0, 10.0, 0.0, 0.0]),
            (&[1, 4], &[1.0, 2.5]),
            (&[-100_000, 100_000], &[-100_000.0, 0.0]),
        ];
        for (nums, medians) in cases {
            let mut mf = MedianFinder::new();
            for (i, &num) in nums.iter().enumerate() {
                mf.add_num(num);
                assert_eq!(mf.find_median(), medians[i], "after {:?}", &nums[..=i]);
            }
        }
    }

    #[test]
    fn matches_sort() {
        // as Test_MedianFinder_matchesSort: every prefix of a pseudo-random stream
        let mut seed: u64 = 295;
        let mut mf = MedianFinder::new();
        let mut seen = Vec::new();
        for _ in 0..1000 {
            seed = seed
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            let num = ((seed >> 33) % 201) as i32 - 100;
            mf.add_num(num);
            seen.push(num);

            let mut sorted = seen.clone();
            sorted.sort_unstable();
            let n = sorted.len();
            let want = if n % 2 == 1 {
                f64::from(sorted[n / 2])
            } else {
                f64::from(sorted[n / 2 - 1] + sorted[n / 2]) / 2.0
            };
            assert_eq!(mf.find_median(), want, "after {n} numbers");
        }
    }
}
