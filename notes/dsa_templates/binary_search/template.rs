//! Binary search: lower bound on a sorted slice, first true over a monotone
//! predicate (search on the answer), and search and minimum in a rotated
//! slice. Every loop here is half-open `[lo, hi)`, so a `usize` never drops
//! below zero. The standard library has `slice::partition_point` and
//! `binary_search`. Lines marked SLOT change from problem to problem.

/// First index `i` with `nums[i] >= target`, or `nums.len()`.
/// For the upper bound, change `>=` to `>`. 34, 35, 704.
/// Same as `nums.partition_point(|&x| x < target)`.
pub fn lower_bound(nums: &[i32], target: i32) -> usize {
    let (mut lo, mut hi) = (0, nums.len());
    while lo < hi {
        let mid = lo + (hi - lo) / 2;
        if nums[mid] >= target {
            // SLOT: the predicate, false…false true…true
            hi = mid;
        } else {
            lo = mid + 1;
        }
    }
    lo
}

/// Smallest `x` in `[lo, hi]` with `pred(x)`, or `hi + 1` when none.
/// `pred` must be monotone. Binary search on the answer. 875, 1011, 410, 475.
pub fn first_true(mut lo: i64, hi: i64, pred: impl Fn(i64) -> bool) -> i64 {
    let mut hi = hi + 1; // half-open [lo, hi)
    while lo < hi {
        let mid = lo + (hi - lo) / 2;
        if pred(mid) {
            hi = mid;
        } else {
            lo = mid + 1;
        }
    }
    lo
}

/// Index of `target` in a rotated sorted slice of distinct values. 33, 81.
pub fn search_rotated(nums: &[i32], target: i32) -> Option<usize> {
    let (mut lo, mut hi) = (0, nums.len());
    while lo < hi {
        let mid = lo + (hi - lo) / 2;
        if nums[mid] == target {
            return Some(mid);
        }
        if nums[lo] <= nums[mid] {
            // left half [lo, mid] is sorted
            if nums[lo] <= target && target < nums[mid] {
                hi = mid;
            } else {
                lo = mid + 1;
            }
        } else if nums[mid] < target && target <= nums[hi - 1] {
            // right half (mid, hi) is sorted
            lo = mid + 1;
        } else {
            hi = mid;
        }
    }
    None
}

/// Minimum of a rotated sorted slice of distinct values. 153, 154.
pub fn find_min_rotated(nums: &[i32]) -> i32 {
    let (mut lo, mut hi) = (0, nums.len() - 1);
    while lo < hi {
        let mid = lo + (hi - lo) / 2;
        if nums[mid] > nums[hi] {
            lo = mid + 1; // the drop is right of mid
        } else {
            hi = mid;
        }
    }
    nums[lo]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lower_bound_matches_partition_point() {
        let nums = [1, 3, 3, 5];
        for target in 0..7 {
            assert_eq!(
                lower_bound(&nums, target),
                nums.partition_point(|&x| x < target)
            );
        }
    }

    #[test]
    fn first_true_koko() {
        let (piles, h) = ([3i64, 6, 7, 11], 8);
        let can_finish = |k: i64| piles.iter().map(|p| (p + k - 1) / k).sum::<i64>() <= h;
        assert_eq!(first_true(1, 11, can_finish), 4);
    }

    #[test]
    fn rotated() {
        let nums = [4, 5, 6, 7, 0, 1, 2];
        assert_eq!(search_rotated(&nums, 0), Some(4));
        assert_eq!(search_rotated(&nums, 3), None);
        assert_eq!(search_rotated(&nums, 2), Some(6));
        assert_eq!(find_min_rotated(&[3, 4, 5, 1, 2]), 1);
        assert_eq!(find_min_rotated(&[11, 13, 15, 17]), 11);
    }
}
