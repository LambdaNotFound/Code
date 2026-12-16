//! Divide and conquer (split / solve / combine): merge sort, where the
//! combine step does the work, and quicksort and quickselect, where the
//! split step does it. `sort` (stable merge) and `select_nth_unstable`
//! (introselect) are the std versions. Lines marked SLOT change from problem
//! to problem.

use std::hash::{BuildHasher, RandomState};

/// A random index below `n` from std alone; see ../design/template.rs.
fn random_below(n: usize) -> usize {
    (RandomState::new().hash_one(n) % n as u64) as usize
}

/// Sorted copy of `nums`; stable. 912, 148, 315, 493.
pub fn merge_sort<T: Ord + Clone>(nums: &[T]) -> Vec<T> {
    if nums.len() <= 1 {
        return nums.to_vec();
    }
    let (left, right) = nums.split_at(nums.len() / 2);
    let (left, right) = (merge_sort(left), merge_sort(right));
    let mut merged = Vec::with_capacity(nums.len());
    let (mut i, mut j) = (0, 0);
    while i < left.len() && j < right.len() {
        if left[i] <= right[j] {
            // <= keeps equal elements in order (stable)
            merged.push(left[i].clone());
            i += 1;
        } else {
            // SLOT: right[j] < left[i..], so count cross pairs here
            merged.push(right[j].clone());
            j += 1;
        }
    }
    merged.extend_from_slice(&left[i..]);
    merged.extend_from_slice(&right[j..]);
    merged
}

/// Rearranges `nums` into `< | == | >` pivot; returns the `==` block `lt..gt`.
fn partition3(nums: &mut [i32], pivot: i32) -> (usize, usize) {
    let (mut lt, mut i, mut gt) = (0, 0, nums.len());
    while i < gt {
        match nums[i].cmp(&pivot) {
            std::cmp::Ordering::Less => {
                nums.swap(lt, i);
                lt += 1;
                i += 1;
            }
            std::cmp::Ordering::Greater => {
                gt -= 1;
                nums.swap(i, gt);
            }
            std::cmp::Ordering::Equal => i += 1,
        }
    }
    (lt, gt)
}

/// Sorts in place: random pivot, three-way partition. 912, 75.
pub fn quick_sort(nums: &mut [i32]) {
    if nums.len() <= 1 {
        return;
    }
    let pivot = nums[random_below(nums.len())];
    let (lt, gt) = partition3(nums, pivot);
    quick_sort(&mut nums[..lt]);
    quick_sort(&mut nums[gt..]);
}

/// The `k`th smallest value (`k` from 0), O(n) expected. 215, 973, 347.
pub fn quick_select(mut nums: &mut [i32], mut k: usize) -> i32 {
    loop {
        let pivot = nums[random_below(nums.len())]; // SLOT: order by a key
        let (lt, gt) = partition3(nums, pivot);
        if k < lt {
            nums = &mut nums[..lt]; // narrow to the side holding k
        } else if k >= gt {
            nums = &mut nums[gt..];
            k -= gt;
        } else {
            return nums[k];
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn merge_sort_is_generic_and_stable() {
        assert_eq!(merge_sort(&[5, 2, 3, 1]), [1, 2, 3, 5]);
        assert_eq!(
            merge_sort(&["pear", "apple", "fig"]),
            ["apple", "fig", "pear"]
        );
    }

    #[test]
    fn quick_sort_with_duplicates() {
        let mut nums = [5, 1, 1, 2, 0, 0, 5, 5];
        quick_sort(&mut nums);
        assert_eq!(nums, [0, 0, 1, 1, 2, 5, 5, 5]);
    }

    #[test]
    fn quick_select_kth() {
        let mut nums = [3, 2, 3, 1, 2, 4, 5, 5, 6];
        let n = nums.len();
        assert_eq!(quick_select(&mut nums, n - 4), 4); // 215: the 4th largest
        let mut same = [7; 1000];
        assert_eq!(quick_select(&mut same, 500), 7);
    }
}
