//! LeetCode DP problems: longest increasing subsequence

pub struct Solution;

impl Solution {
    /**
     * 300. Longest Increasing Subsequence
     *
     * lis[i] length of longest increasing subsequence **ending at index i**:
     * one more than the best lis[j] before it with a smaller value.
     *
     * Time: O(n²)
     * Space: O(n)
     * translated from go/dsa/dp/lis.go
     */
    pub fn length_of_lis(nums: Vec<i32>) -> i32 {
        let mut lis = vec![1; nums.len()]; // the element on its own
        for i in 1..nums.len() {
            for j in 0..i {
                if nums[j] < nums[i] {
                    lis[i] = lis[i].max(lis[j] + 1);
                }
            }
        }
        lis.into_iter().max().unwrap_or(0)
    }

    // length_of_lis_binary_search: patience sorting. tails[k] is the smallest
    // tail of an increasing subsequence of length k + 1, so tails stays sorted
    // and partition_point finds the first tail a number can replace.
    // Time: O(n log n)
    // Space: O(n)
    pub fn length_of_lis_binary_search(nums: Vec<i32>) -> i32 {
        let mut tails: Vec<i32> = Vec::new();
        for num in nums {
            let i = tails.partition_point(|&tail| tail < num);
            if i == tails.len() {
                tails.push(num); // longer than every subsequence so far
            } else {
                tails[i] = num; // a smaller tail for length i + 1
            }
        }
        tails.len() as i32
    }
}

/**
 * Tests: Go's cases from go/dsa/dp/lis_test.go, a check that both versions
 * agree, and LeetCode's longest array.
 */
#[cfg(test)]
mod tests {
    use super::*;

    type Lis = fn(Vec<i32>) -> i32;
    const VERSIONS: [(&str, Lis); 2] = [
        ("quadratic", Solution::length_of_lis),
        ("binary_search", Solution::length_of_lis_binary_search),
    ];

    #[test]
    fn length_of_lis() {
        // same cases as Test_lengthOfLIS in go/dsa/dp/lis_test.go
        let cases: [(&[i32], i32); 9] = [
            (&[10, 9, 2, 5, 3, 7, 101, 18], 4),
            (&[0, 1, 0, 3, 2, 3], 4),
            (&[7, 7, 7, 7, 7], 1),
            (&[5], 1),
            (&[1, 2, 3, 4, 5], 5),
            (&[5, 4, 3, 2, 1], 1),
            (&[1, 2], 2),
            (&[3, 3], 1),
            (&[3, 5, 6, 2, 5, 4, 19, 5, 6, 7, 12], 6),
        ];
        for (name, lis) in VERSIONS {
            for (nums, want) in cases {
                assert_eq!(lis(nums.to_vec()), want, "{name}: {nums:?}");
            }
        }
    }

    #[test]
    fn length_of_lis_versions_agree() {
        let mut state: u64 = 300;
        let mut next = |n: u64| {
            state = state
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            (state >> 33) % n
        };
        for _ in 0..300 {
            let nums: Vec<i32> = (0..1 + next(30)).map(|_| next(21) as i32 - 10).collect();
            assert_eq!(
                Solution::length_of_lis(nums.clone()),
                Solution::length_of_lis_binary_search(nums.clone()),
                "{nums:?}"
            );
        }
    }

    #[test]
    fn length_of_lis_largest_input() {
        // LeetCode's longest array, 2500 values: 0, 2, 1, 3, 2, 4, ... has an
        // increasing run of 0 then every odd-index value, 1251 long
        let nums: Vec<i32> = (0..2500).map(|i| i / 2 + i % 2 * 2).collect();
        for (name, lis) in VERSIONS {
            assert_eq!(lis(nums.clone()), 1251, "{name}");
        }
    }
}
