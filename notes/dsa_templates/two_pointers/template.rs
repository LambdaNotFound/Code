//! Two pointers: opposite ends, fix one then pair, read/write compaction,
//! three-way partition, and a walk over two sequences.
//! Lines marked SLOT change from problem to problem.

use std::cmp::Ordering;

/// Indices `i < j` of a sorted slice with `nums[i] + nums[j] == target`.
/// Opposite ends: each step drops one index that can't be in any answer.
/// 11, 167, 977.
pub fn pair_with_sum(nums: &[i32], target: i32) -> Option<(usize, usize)> {
    // checked_sub: an empty slice has no last index.
    let (mut left, mut right) = (0, nums.len().checked_sub(1)?);
    while left < right {
        // SLOT: compare the pair against what you are looking for
        match (nums[left] + nums[right]).cmp(&target) {
            Ordering::Equal => return Some((left, right)),
            Ordering::Less => left += 1,
            Ordering::Greater => right -= 1, // right > left >= 0, no underflow
        }
    }
    None
}

/// Every unique triplet summing to zero. Takes the Vec by value because it
/// sorts it. Fix the first element, run opposite ends on the rest, skip
/// equal neighbors. 15, 16; add one more fixed loop for 18.
pub fn three_sum(mut nums: Vec<i32>) -> Vec<[i32; 3]> {
    nums.sort_unstable();
    let mut res = Vec::new();
    for i in 0..nums.len().saturating_sub(2) {
        if i > 0 && nums[i] == nums[i - 1] {
            continue; // same first element, same triplets
        }
        if nums[i] > 0 {
            break; // SLOT: prune once no triplet can reach the target
        }
        let (mut left, mut right) = (i + 1, nums.len() - 1);
        while left < right {
            match (nums[i] + nums[left] + nums[right]).cmp(&0) {
                Ordering::Less => left += 1,
                Ordering::Greater => right -= 1,
                Ordering::Equal => {
                    res.push([nums[i], nums[left], nums[right]]);
                    while left < right && nums[left] == nums[left + 1] {
                        left += 1;
                    }
                    while left < right && nums[right] == nums[right - 1] {
                        right -= 1;
                    }
                    left += 1;
                    right -= 1;
                }
            }
        }
    }
    res
}

/// Compacts a sorted slice in place so each value appears at most `k` times
/// and returns the new length; `nums[..write]` is the kept prefix.
/// 26 (k=1), 80 (k=2); 27 and 283 only change the keep test.
pub fn remove_duplicates(nums: &mut [i32], k: usize) -> usize {
    let mut write = 0;
    for read in 0..nums.len() {
        if write < k || nums[read] != nums[write - k] {
            // SLOT: keep nums[read]?
            nums[write] = nums[read];
            write += 1;
        }
    }
    write
}

/// Sorts 0s, 1s and 2s in one pass (Dutch national flag). 75.
/// `high` is exclusive so it never underflows: [0,low) 0s, [low,mid) 1s,
/// [mid,high) unseen, [high,len) 2s.
pub fn sort_colors(nums: &mut [i32]) {
    let (mut low, mut mid, mut high) = (0, 0, nums.len());
    while mid < high {
        match nums[mid] {
            // SLOT: classify as less, equal or greater
            0 => {
                nums.swap(low, mid);
                low += 1;
                mid += 1;
            }
            1 => mid += 1,
            _ => {
                high -= 1;
                nums.swap(mid, high); // mid stays: the value swapped in is unseen
            }
        }
    }
}

/// Whether `s` is a subsequence of `t`. 392, 408, 1570.
pub fn is_subsequence(s: &str, t: &str) -> bool {
    let s = s.as_bytes();
    let mut i = 0;
    for &c in t.as_bytes() {
        if i < s.len() && s[i] == c {
            // SLOT: when the first pointer advances
            i += 1;
        }
    }
    i == s.len()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pair_with_sum_finds_or_reports_none() {
        assert_eq!(pair_with_sum(&[2, 7, 11, 15], 9), Some((0, 1)));
        assert_eq!(pair_with_sum(&[1, 2], 7), None);
        assert_eq!(pair_with_sum(&[], 0), None);
    }

    #[test]
    fn three_sum_skips_duplicates() {
        assert_eq!(
            three_sum(vec![-1, 0, 1, 2, -1, -4]),
            vec![[-1, -1, 2], [-1, 0, 1]]
        );
        assert!(three_sum(vec![0, 0]).is_empty());
    }

    #[test]
    fn remove_duplicates_keeps_at_most_k() {
        let mut nums = [1, 1, 1, 2, 2, 3];
        let n = remove_duplicates(&mut nums, 2);
        assert_eq!(&nums[..n], &[1, 1, 2, 2, 3]);
    }

    #[test]
    fn sort_colors_partitions() {
        let mut nums = [2, 0, 2, 1, 1, 0];
        sort_colors(&mut nums);
        assert_eq!(nums, [0, 0, 1, 1, 2, 2]);
    }

    #[test]
    fn is_subsequence_walks_both() {
        assert!(is_subsequence("abc", "ahbgdc"));
        assert!(!is_subsequence("axc", "ahbgdc"));
    }
}
