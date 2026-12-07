//! QuickSelect; not a LeetCode problem

/**
 * QuickSelect
 *
 * Returns the k-th smallest element (0-indexed) of nums, reordering nums in
 * place. The textbook version: the last element is the pivot, and only the
 * side holding k is searched further. find_kth_largest in
 * find_kth_largest.rs is the hardened version, with a random pivot and a
 * three-way split, and slice::select_nth_unstable is the standard library's.
 *
 * Go recurses into the side holding k. That call is the last thing it does,
 * and Rust does not promise to turn it into a jump, so here it is a loop.
 * The slice is borrowed: the caller keeps it, reordered.
 *
 * Time: O(n) on average, O(n²) worst case, as on sorted input with a
 * last-element pivot
 * Space: O(1)
 * translated from go/dsa/divide_and_conquer/quick_select.go (QuickSelect)
 */
pub fn quick_select(nums: &mut [i32], k: usize) -> i32 {
    let (mut lo, mut hi) = (0, nums.len() - 1);
    while lo < hi {
        // partition: last element as pivot, ending at its final sorted index p
        let pivot = nums[hi];
        let mut p = lo;
        for j in lo..hi {
            if nums[j] <= pivot {
                nums.swap(p, j);
                p += 1;
            }
        }
        nums.swap(p, hi);

        match k.cmp(&p) {
            std::cmp::Ordering::Equal => return nums[p],
            std::cmp::Ordering::Less => hi = p - 1,
            std::cmp::Ordering::Greater => lo = p + 1,
        }
    }
    nums[lo]
}

/**
 * Tests: Go's cases from go/dsa/divide_and_conquer/quick_select_test.go, plus
 * random checks against sorting and sorted input long enough that recursion
 * would nest a call per element.
 */
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quick_select_cases() {
        // same cases as Test_QuickSelect in go/dsa/divide_and_conquer/quick_select_test.go;
        // k is the 0-indexed target in sorted order
        let cases: [(&[i32], usize, i32); 9] = [
            (&[3, 2, 1, 5, 6, 4], 0, 1), // the smallest
            (&[3, 2, 1, 5, 6, 4], 5, 6), // the largest
            (&[3, 2, 1, 5, 6, 4], 2, 3), // middle rank
            (&[1, 2, 3, 4, 5], 1, 2),    // already sorted: the pivot is always the largest
            (&[5, 4, 3, 2, 1], 3, 4),    // reverse sorted: the pivot is always the smallest
            (&[7, 7, 7], 1, 7),
            (&[3, 1, 2, 3, 4, 3], 3, 3),
            (&[-5, 3, -1, 0, -2, 8], 1, -2),
            (&[42], 0, 42),
        ];
        for (nums, k, want) in cases {
            assert_eq!(quick_select(&mut nums.to_vec(), k), want, "{nums:?} k={k}");
        }
    }

    #[test]
    fn quick_select_matches_sorting() {
        let mut state: u64 = 4;
        let mut next = |n: u64| {
            state = state
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            (state >> 33) % n
        };
        for _ in 0..200 {
            let nums: Vec<i32> = (0..1 + next(30)).map(|_| next(11) as i32 - 5).collect();
            let mut ascending = nums.clone();
            ascending.sort_unstable();
            for (k, &want) in ascending.iter().enumerate() {
                assert_eq!(quick_select(&mut nums.clone(), k), want, "{nums:?} k={k}");
            }
        }
    }

    #[test]
    fn quick_select_long_sorted_input() {
        // k = 0 on sorted input narrows the range one element at a time:
        // 5,000 rounds, each of which recursion would nest
        let mut nums: Vec<i32> = (0..5_000).collect();
        assert_eq!(quick_select(&mut nums, 0), 0);
    }
}
