//! LeetCode DP problems: jump game I and II

pub struct Solution;

impl Solution {
    /**
     * 55. Jump Game
     *
     * You are given an integer array nums. You are initially positioned at the
     * array's first index, and each element represents your maximum jump length
     * at that position. Return true if you can reach the last index.
     *
     * table[i] is whether index i can be reached. Walk forward from each
     * reachable index, marking every index its jump covers with one slice fill,
     * and stop at the first index nothing reaches.
     *
     * Time: O(n × max jump), O(n²) at worst
     * Space: O(n)
     * translated from go/dsa/dp/jump_game.go
     */
    pub fn can_jump(nums: Vec<i32>) -> bool {
        let n = nums.len();
        let mut table = vec![false; n];
        table[0] = true;
        for i in 0..n {
            if !table[i] {
                break;
            }
            let end = (i + nums[i] as usize).min(n - 1);
            table[i + 1..=end].fill(true); // empty when the jump is 0
        }
        table[n - 1]
    }

    // can_jump_greedy: the reachable indices always form a prefix, so the
    // table collapses to its end, max_reach. Index i is reachable while
    // i <= max_reach, and it stretches max_reach to i + nums[i].
    // Time: O(n)
    // Space: O(1)
    pub fn can_jump_greedy(nums: Vec<i32>) -> bool {
        let mut max_reach = 0;
        for (i, &num) in nums.iter().enumerate() {
            if i > max_reach {
                return false;
            }
            max_reach = max_reach.max(i + num as usize);
        }
        true
    }

    /**
     * 45. Jump Game II
     *
     * Return the minimum number of jumps to reach the last index; the test cases
     * guarantee that it can be reached.
     *
     * dp[i] is the fewest jumps that reach index i. Each index relaxes every
     * index its jump covers. No path needs n jumps, so n stands in for "not
     * reached yet", and dp[i] + 1 can't overflow.
     *
     * Time: O(n × max jump), O(n²) at worst
     * Space: O(n)
     * translated from go/dsa/dp/jump_game.go
     */
    pub fn jump(nums: Vec<i32>) -> i32 {
        let n = nums.len();
        let mut dp = vec![n; n];
        dp[0] = 0;
        for i in 0..n {
            for j in i + 1..=(i + nums[i] as usize).min(n - 1) {
                dp[j] = dp[j].min(dp[i] + 1);
            }
        }
        dp[n - 1] as i32
    }
}

/**
 * Tests: Go's cases from go/dsa/dp/jump_game_test.go, a check that 55's two
 * versions agree, and LeetCode's longest arrays.
 */
#[cfg(test)]
mod tests {
    use super::*;

    type CanJump = fn(Vec<i32>) -> bool;
    const CAN_JUMP: [(&str, CanJump); 2] = [
        ("table", Solution::can_jump),
        ("greedy", Solution::can_jump_greedy),
    ];

    #[test]
    fn can_jump() {
        // same cases as Test_canJump in go/dsa/dp/jump_game_test.go
        let cases: [(&[i32], bool); 9] = [
            (&[2, 3, 1, 1, 4], true),
            (&[3, 2, 1, 0, 4], false),
            (&[0], true),
            (&[1, 0], true),
            (&[0, 1], false),
            (&[5, 0, 0, 0, 0], true),
            (&[1, 1, 1, 1, 1], true),
            (&[1, 0, 1, 0], false),
            (&[2, 0, 0], true),
        ];
        for (name, can_jump) in CAN_JUMP {
            for (nums, want) in cases {
                assert_eq!(can_jump(nums.to_vec()), want, "{name}: {nums:?}");
            }
        }
    }

    #[test]
    fn can_jump_versions_agree() {
        let mut state: u64 = 55;
        let mut next = |n: u64| {
            state = state
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            (state >> 33) % n
        };
        for _ in 0..300 {
            let nums: Vec<i32> = (0..1 + next(15)).map(|_| next(4) as i32).collect();
            assert_eq!(
                Solution::can_jump(nums.clone()),
                Solution::can_jump_greedy(nums.clone()),
                "{nums:?}"
            );
        }
    }

    #[test]
    fn jump() {
        // same cases as Test_jump in go/dsa/dp/jump_game_test.go
        let cases: [(&[i32], i32); 6] = [
            (&[2, 3, 1, 1, 4], 2),
            (&[2, 3, 0, 1, 4], 2),
            (&[0], 0),
            (&[1, 0], 1),
            (&[5, 0, 0, 0, 0], 1),
            (&[1, 1, 1, 1, 1], 4),
        ];
        for (nums, want) in cases {
            assert_eq!(Solution::jump(nums.to_vec()), want, "{nums:?}");
        }
    }

    #[test]
    fn jump_game_largest_inputs() {
        // LeetCode's longest arrays, 10⁴ elements; with jumps of 1000, 45's
        // table does about 10⁷ relaxations
        for (name, can_jump) in CAN_JUMP {
            assert!(can_jump(vec![1; 10_000]), "{name}");
            assert!(!can_jump(vec![0; 10_000]), "{name}");
        }
        assert_eq!(Solution::jump(vec![1; 10_000]), 9_999);
        assert_eq!(Solution::jump(vec![1000; 10_000]), 10); // ceil(9999 / 1000)
    }
}
