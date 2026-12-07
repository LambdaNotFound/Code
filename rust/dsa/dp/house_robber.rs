//! LeetCode DP problems: house robber I and II

pub struct Solution;

impl Solution {
    /**
     * 198. House Robber
     *
     * Adjacent houses can't both be robbed. Return the most money you can rob.
     *
     * dp[i] is the most from houses 0..i: skip house i and keep dp[i-1], or rob
     * it and add dp[i-2]. Each step reads only the last two entries, so a fold
     * carries them as a pair in place of Go's dp slice.
     *
     * Time: O(n)
     * Space: O(1)
     * translated from go/dsa/dp/house_robber.go
     */
    pub fn rob(nums: Vec<i32>) -> i32 {
        Self::rob_line(&nums)
    }

    /// 198 on a borrowed run of houses, so 213 can pass sub-slices.
    fn rob_line(nums: &[i32]) -> i32 {
        let (_, best) = nums
            .iter()
            .fold((0, 0), |(prev, best), &num| (best, best.max(prev + num))); // (dp[i-2], dp[i-1])
        best
    }

    /**
     * 213. House Robber II
     *
     * All houses at this place are arranged in a circle.
     *
     * The first and last houses are now adjacent, so at most one of them is
     * robbed: the answer is the better of 198 on the houses without the last and
     * 198 on the houses without the first. Both are slices of nums, so nothing
     * is copied. LeetCode names this method rob too; it takes Go's name, rob_ii,
     * to share an impl with 198.
     *
     * Time: O(n)
     * Space: O(1)
     * translated from go/dsa/dp/house_robber.go
     */
    pub fn rob_ii(nums: Vec<i32>) -> i32 {
        if nums.len() == 1 {
            return nums[0];
        }
        Self::rob_line(&nums[..nums.len() - 1]).max(Self::rob_line(&nums[1..]))
    }
}

/**
 * Tests: Go's cases from go/dsa/dp/house_robber_test.go, plus a check against
 * trying every set of houses.
 */
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rob() {
        // same cases as Test_rob in go/dsa/dp/house_robber_test.go
        let cases: [(&[i32], i32); 8] = [
            (&[1, 2, 3, 1], 4),
            (&[2, 7, 9, 3, 1], 12),
            (&[5], 5),
            (&[1, 9], 9),
            (&[9, 1], 9),
            (&[3, 3, 3, 3], 6),
            (&[5, 1, 5, 1, 5], 15),
            (&[1, 2, 3, 4, 5], 9),
        ];
        for (nums, want) in cases {
            assert_eq!(Solution::rob(nums.to_vec()), want, "{nums:?}");
        }
    }

    #[test]
    fn rob_ii() {
        // same cases as Test_robII in go/dsa/dp/house_robber_test.go
        let cases: [(&[i32], i32); 8] = [
            (&[2, 3, 2], 3),
            (&[1, 2, 3, 1], 4),
            (&[1, 2, 3], 3),
            (&[5, 5], 5),
            (&[3, 8], 8),
            (&[4, 4, 4, 4], 8),
            (&[1, 3, 1, 3, 100], 103),
            (&[7], 7),
        ];
        for (nums, want) in cases {
            assert_eq!(Solution::rob_ii(nums.to_vec()), want, "{nums:?}");
        }
    }

    #[test]
    fn rob_matches_brute_force() {
        // every set of houses with no two adjacent; in a circle, also not first and last
        let mut state: u64 = 198;
        let mut next = |n: u64| {
            state = state
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            (state >> 33) % n
        };
        for _ in 0..200 {
            let nums: Vec<i32> = (0..1 + next(10)).map(|_| next(21) as i32).collect();
            let n = nums.len();
            let (mut line, mut circle) = (0, 0);
            for picks in 0u32..1 << n {
                if picks & (picks >> 1) != 0 {
                    continue; // two neighbours
                }
                let total: i32 = (0..n)
                    .filter(|&i| picks >> i & 1 == 1)
                    .map(|i| nums[i])
                    .sum();
                line = line.max(total);
                if n == 1 || picks & 1 == 0 || picks >> (n - 1) & 1 == 0 {
                    circle = circle.max(total);
                }
            }
            assert_eq!(Solution::rob(nums.clone()), line, "{nums:?}");
            assert_eq!(Solution::rob_ii(nums.clone()), circle, "{nums:?}");
        }
    }
}
