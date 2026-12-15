//! LeetCode 31. Next Permutation

pub struct Solution;

impl Solution {
    /**
     * 31. Next Permutation
     *
     * Rearrange nums in place into the next lexicographically greater
     * permutation, or into the smallest one (sorted ascending) when nums is
     * the largest.
     *
     * Narayana's algorithm:
     * 1. Search max j: nums[j] > nums[j-1]
     * 2. Search max l: l >= j && nums[l] > nums[j-1]
     * 3. Swap nums[j-1], nums[l]
     * 4. Reverse nums[j:]
     *
     * For example:
     * 123654 -> 124653 -> 124356
     *
     * nums[j:] is the longest non-increasing suffix, already the last
     * arrangement of its numbers. Swapping nums[j-1] with the smallest number
     * in the suffix that is larger raises the prefix by the least step, and
     * reversing the suffix, still non-increasing, makes it the first
     * arrangement. With no such j, nums is the last permutation, and the
     * reverse alone wraps it to the first.
     *
     * Time: O(n)
     * Space: O(1)
     * translated from go/dsa/two_pointers/next_permutation.go
     */
    #[allow(clippy::ptr_arg)] // LeetCode's signature
    pub fn next_permutation(nums: &mut Vec<i32>) {
        let mut j = nums.len() - 1;
        while j > 0 && nums[j - 1] >= nums[j] {
            j -= 1;
        }
        if j != 0 {
            let mut l = nums.len() - 1;
            while nums[j - 1] >= nums[l] {
                l -= 1; // stops at l >= j, since nums[j] > nums[j-1]
            }
            nums.swap(j - 1, l);
        }
        nums[j..].reverse();
    }
}

/**
 * Tests: the Go cases, a walk through every permutation, and LeetCode's
 * largest input.
 */
#[cfg(test)]
mod tests {
    use super::Solution;

    #[test]
    fn next_permutation() {
        // same cases as Test_nextPermutation in go/dsa/two_pointers/next_permutation_test.go
        let cases: &[(&[i32], &[i32])] = &[
            (&[1, 2, 3], &[1, 3, 2]),
            (&[3, 2, 1], &[1, 2, 3]), // last permutation wraps to first
            (&[1, 1, 5], &[1, 5, 1]),
            (&[1], &[1]),
            (&[1, 2], &[2, 1]),
            (&[2, 1], &[1, 2]),
            (&[1, 3, 2], &[2, 1, 3]),
            (&[1, 2, 3, 6, 5, 4], &[1, 2, 4, 3, 5, 6]),
            (&[2, 2, 2], &[2, 2, 2]),
            (&[1, 5, 1], &[5, 1, 1]),
        ];
        for &(nums, want) in cases {
            let mut got = nums.to_vec();
            Solution::next_permutation(&mut got);
            assert_eq!(got, want, "{nums:?}");
        }
    }

    /// Stepping from the sorted order visits every distinct permutation in
    /// increasing order and returns to the start after exactly that many
    /// steps: 5!/(2!·2!) = 30 for [1,1,2,2,3], 8! = 40,320 for 1..8.
    #[test]
    fn next_permutation_cycle() {
        let cases: &[(&[i32], usize)] = &[
            (&[1, 1, 2, 2, 3], 30),
            (&[1, 2, 3, 4, 5, 6, 7, 8], 40320),
            (&[0, 0, 0, 1], 4),
        ];
        for &(start, count) in cases {
            let (mut nums, mut prev, mut steps) = (start.to_vec(), start.to_vec(), 0);
            loop {
                Solution::next_permutation(&mut nums);
                steps += 1;
                if nums == start {
                    break;
                }
                assert!(nums > prev && steps < count, "{nums:?} after {prev:?}");
                prev.clone_from(&nums);
            }
            assert_eq!(steps, count, "{start:?}");
        }
    }

    #[test]
    fn next_permutation_large_inputs() {
        // LeetCode's limit: 100 numbers
        let ascending: Vec<i32> = (0..100).collect();
        let mut nums: Vec<i32> = (0..100).rev().collect();
        Solution::next_permutation(&mut nums);
        assert_eq!(nums, ascending); // the last permutation wraps to the first

        let mut nums = ascending.clone();
        Solution::next_permutation(&mut nums);
        let mut want = ascending;
        want.swap(98, 99);
        assert_eq!(nums, want);
    }
}
