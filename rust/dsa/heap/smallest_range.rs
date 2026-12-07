//! LeetCode heap problems: smallest range covering elements from k lists

use std::cmp::Reverse;
use std::collections::BinaryHeap;

pub struct Solution;

impl Solution {
    /**
     * 632. Smallest Range Covering Elements from K Lists
     *
     * The heap holds one number from each list; the range from its minimum to
     * the largest of them covers every list. Advancing the list that holds the
     * minimum is the only move that can shrink the range, so try each such
     * range until a list runs out. Strictly smaller widths replace the best,
     * so on a tie the earlier range, with the smaller start, stays.
     *
     * Time: O(N log k), N numbers in all
     * Space: O(k)
     * translated from go/dsa/heap/smallest_range.go
     */
    pub fn smallest_range(nums: Vec<Vec<i32>>) -> Vec<i32> {
        // Reverse((value, list, index)): the smallest value on top
        let mut heap: BinaryHeap<Reverse<(i32, usize, usize)>> = nums
            .iter()
            .enumerate()
            .map(|(i, list)| Reverse((list[0], i, 0)))
            .collect();
        let mut high = nums.iter().map(|list| list[0]).max().unwrap_or(0);
        let mut best = (heap.peek().map_or(0, |Reverse((low, _, _))| *low), high);
        while let Some(Reverse((low, i, j))) = heap.pop() {
            if high - low < best.1 - best.0 {
                best = (low, high);
            }
            let Some(&following) = nums[i].get(j + 1) else {
                break; // this list is used up
            };
            heap.push(Reverse((following, i, j + 1)));
            high = high.max(following);
        }
        vec![best.0, best.1]
    }
}

/**
 * Tests: Go's cases from go/dsa/heap/smallest_range_test.go, and a check
 * against trying every range.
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
    fn smallest_range() {
        // same cases as Test_smallestRange in go/dsa/heap/smallest_range_test.go
        let cases: [(&[&[i32]], [i32; 2]); 6] = [
            (
                &[&[4, 10, 15, 24, 26], &[0, 9, 12, 20], &[5, 18, 22, 30]],
                [20, 24],
            ),
            (&[&[1, 2, 3]], [1, 1]),
            (&[&[2], &[4]], [2, 4]),
            (&[&[1], &[1]], [1, 1]),
            (&[&[1, 5], &[3, 7]], [1, 3]),
            (&[&[1, 2, 3], &[1, 4, 5], &[1, 6, 7]], [1, 1]),
        ];
        for (nums, want) in cases {
            let nums: Vec<Vec<i32>> = nums.iter().map(|list| list.to_vec()).collect();
            assert_eq!(Solution::smallest_range(nums.clone()), want, "{nums:?}");
        }
    }

    /// Every [a, b] from the lists' values that touches every list: the
    /// narrowest, then the smallest a.
    fn smallest_range_brute_force(nums: &[Vec<i32>]) -> Vec<i32> {
        let values: Vec<i32> = nums.concat();
        let covers = |a: i32, b: i32| {
            nums.iter().all(|list| {
                let i = list.partition_point(|&v| v < a);
                i < list.len() && list[i] <= b
            })
        };
        let mut best: Option<(i32, i32)> = None;
        for &a in &values {
            for &b in &values {
                if a <= b && covers(a, b) && best.is_none_or(|(x, y)| (b - a, a) < (y - x, x)) {
                    best = Some((a, b));
                }
            }
        }
        best.map_or(vec![], |(a, b)| vec![a, b])
    }

    #[test]
    fn smallest_range_matches_brute_force() {
        let mut next = lcg(632);
        for _ in 0..300 {
            let nums: Vec<Vec<i32>> = (0..1 + next(4))
                .map(|_| {
                    let mut list: Vec<i32> =
                        (0..1 + next(5)).map(|_| next(21) as i32 - 10).collect();
                    list.sort_unstable();
                    list
                })
                .collect();
            assert_eq!(
                Solution::smallest_range(nums.clone()),
                smallest_range_brute_force(&nums),
                "{nums:?}"
            );
        }
    }
}
