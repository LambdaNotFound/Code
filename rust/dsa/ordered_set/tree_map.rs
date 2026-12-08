//! LeetCode ordered set problems: an ordered map, and longest subarray within
//! a limit on a sorted window

use std::collections::BTreeMap;

/// Go's TreeMap keeps a map plus a sorted key slice because Go has no ordered
/// map; Rust's BTreeMap is one, so this wraps it. floor and ceil are range
/// queries and return None where Go returns (0, false). Every method is
/// O(log n), where Go's put is O(n) for a new key.
#[derive(Default)]
pub struct TreeMap {
    map: BTreeMap<i32, i32>,
}

impl TreeMap {
    pub fn put(&mut self, key: i32, value: i32) {
        self.map.insert(key, value);
    }

    pub fn get(&self, key: i32) -> Option<i32> {
        self.map.get(&key).copied()
    }

    /// The largest key <= key.
    pub fn floor(&self, key: i32) -> Option<i32> {
        self.map.range(..=key).next_back().map(|(&k, _)| k)
    }

    /// The smallest key >= key.
    pub fn ceil(&self, key: i32) -> Option<i32> {
        self.map.range(key..).next().map(|(&k, _)| k)
    }
}

pub struct Solution;

impl Solution {
    /**
     * 1438. Longest Continuous Subarray With Absolute Diff Less Than or Equal to Limit
     *
     * window = sorted map { value: frequency }
     *
     * for each right pointer:
     *    add nums[right] to window
     *
     *    while window.max - window.min > limit:
     *        remove nums[left] from window
     *        left++
     *
     *     ans = max(ans, right - left + 1)
     *
     * The sorted map is a BTreeMap from value to count, so the window's min
     * and max are its first and last keys. Go and Python keep a sorted list
     * instead, which costs O(d) per new or vanished value; a B-tree makes every
     * step O(log d). mono_queue/mono_queue.rs solves this in O(n) with two
     * monotonic queues.
     *
     * Time: O(n log d), d the distinct values in the window
     * Space: O(d)
     * translated from go/dsa/ordered_set/tree_map.go
     */
    pub fn longest_subarray(nums: Vec<i32>, limit: i32) -> i32 {
        let mut window: BTreeMap<i32, i32> = BTreeMap::new(); // value -> count
        let (mut left, mut best) = (0, 0);
        for (right, &num) in nums.iter().enumerate() {
            *window.entry(num).or_default() += 1;

            while let (Some((&low, _)), Some((&high, _))) =
                (window.first_key_value(), window.last_key_value())
                && high - low > limit
            {
                let out = nums[left];
                let count = window.get_mut(&out).expect("nums[left] is in the window");
                *count -= 1;
                if *count == 0 {
                    window.remove(&out);
                }
                left += 1;
            }

            best = best.max(right - left + 1);
        }
        best as i32
    }
}

/**
 * Tests: Go's cases from go/dsa/ordered_set/tree_map_test.go, floor and ceil
 * against a scan, 1438 against a brute force, and LeetCode-size runs.
 */
#[cfg(test)]
mod tests {
    use super::*;

    fn rng(seed: u64) -> impl FnMut(u64) -> u64 {
        let mut state = seed;
        move |n| {
            state = state
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            (state >> 33) % n
        }
    }

    fn tree_map_with(keys: &[i32]) -> TreeMap {
        let mut tm = TreeMap::default();
        for &k in keys {
            tm.put(k, 0);
        }
        tm
    }

    #[test]
    fn tree_map_put() {
        // same cases as Test_TreeMap_Put in go/dsa/ordered_set/tree_map_test.go
        type Case = (&'static [(i32, i32)], &'static [i32]);
        let cases: [Case; 5] = [
            (&[(5, 10)], &[5]),
            (&[(1, 1), (3, 3), (5, 5)], &[1, 3, 5]),
            (&[(5, 5), (1, 1), (3, 3)], &[1, 3, 5]),
            (&[(2, 10), (4, 20), (2, 99)], &[2, 4]),
            (&[(3, 0), (-1, 0), (0, 0)], &[-1, 0, 3]),
        ];
        for (puts, want_keys) in cases {
            let mut tm = TreeMap::default();
            for &(k, v) in puts {
                tm.put(k, v);
            }
            assert_eq!(
                tm.map.keys().copied().collect::<Vec<_>>(),
                want_keys,
                "{puts:?}"
            );
        }

        let mut tm = TreeMap::default();
        tm.put(5, 10);
        tm.put(5, 99);
        assert_eq!(tm.get(5), Some(99));
        assert_eq!(tm.map.len(), 1);
    }

    #[test]
    fn tree_map_floor_and_ceil() {
        // same cases as Test_TreeMap_Floor and Test_TreeMap_Ceil in
        // go/dsa/ordered_set/tree_map_test.go
        let floors: [(&[i32], i32, Option<i32>); 6] = [
            (&[1, 3, 5], 3, Some(3)),
            (&[1, 3, 5], 4, Some(3)),
            (&[1, 3, 5], 10, Some(5)),
            (&[1, 3, 5], 0, None),
            (&[], 5, None),
            (&[2, 4, 6], 2, Some(2)),
        ];
        for (keys, query, want) in floors {
            assert_eq!(
                tree_map_with(keys).floor(query),
                want,
                "floor({query}) of {keys:?}"
            );
        }
        let ceils: [(&[i32], i32, Option<i32>); 6] = [
            (&[1, 3, 5], 3, Some(3)),
            (&[1, 3, 5], 4, Some(5)),
            (&[1, 3, 5], 0, Some(1)),
            (&[1, 3, 5], 6, None),
            (&[], 5, None),
            (&[2, 4, 6], 6, Some(6)),
        ];
        for (keys, query, want) in ceils {
            assert_eq!(
                tree_map_with(keys).ceil(query),
                want,
                "ceil({query}) of {keys:?}"
            );
        }
    }

    #[test]
    fn tree_map_matches_scan() {
        let mut next = rng(1438);
        for _ in 0..200 {
            let keys: Vec<i32> = (0..next(15)).map(|_| next(21) as i32 - 10).collect();
            let tm = tree_map_with(&keys);
            for q in -12..=12 {
                let floor = keys.iter().copied().filter(|&k| k <= q).max();
                let ceil = keys.iter().copied().filter(|&k| k >= q).min();
                assert_eq!(tm.floor(q), floor, "floor({q}) of {keys:?}");
                assert_eq!(tm.ceil(q), ceil, "ceil({q}) of {keys:?}");
            }
        }
    }

    #[test]
    fn longest_subarray() {
        // same cases as Test_longestSubarray in go/dsa/ordered_set/tree_map_test.go
        let cases: [(&[i32], i32, i32); 8] = [
            (&[8, 2, 4, 7], 4, 2),
            (&[10, 1, 2, 4, 7, 2], 5, 4),
            (&[4, 2, 2, 2, 4, 4, 2, 2], 0, 3),
            (&[5], 0, 1),
            (&[3, 3, 3, 3], 0, 4),
            (&[1, 2, 3, 4, 5], 4, 5),
            (&[1, 2, 1], 0, 1),
            (&[1, 100, 50, 75], 99, 4),
        ];
        for (nums, limit, want) in cases {
            assert_eq!(
                Solution::longest_subarray(nums.to_vec(), limit),
                want,
                "{nums:?}, limit = {limit}"
            );
        }
    }

    /// Every start, extended while the subarray's max - min stays within the
    /// limit.
    fn longest_by_starts(nums: &[i32], limit: i32) -> i32 {
        let mut best = 0;
        for i in 0..nums.len() {
            let (mut low, mut high) = (nums[i], nums[i]);
            for (len, &num) in (1..).zip(&nums[i..]) {
                (low, high) = (low.min(num), high.max(num));
                if high - low > limit {
                    break;
                }
                best = best.max(len);
            }
        }
        best
    }

    #[test]
    fn longest_subarray_matches_starts() {
        let mut next = rng(14380);
        for _ in 0..500 {
            // values repeat, so counts matter
            let nums: Vec<i32> = (0..1 + next(30)).map(|_| 1 + next(6) as i32).collect();
            let limit = next(6) as i32;
            assert_eq!(
                Solution::longest_subarray(nums.clone(), limit),
                longest_by_starts(&nums, limit),
                "{nums:?}, limit = {limit}"
            );
        }
    }

    #[test]
    fn longest_subarray_largest_inputs() {
        // LeetCode's 10⁵ values; the falling run is Go's worst case, every
        // value new, which a B-tree takes in O(log d)
        assert_eq!(
            Solution::longest_subarray(vec![1_000_000_000; 100_000], 0),
            100_000
        );
        let falling: Vec<i32> = (1..=100_000).rev().collect();
        assert_eq!(Solution::longest_subarray(falling, 1_000_000_000), 100_000);
    }
}
