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
     * and stop at the first index nothing reaches. greedy/greedy.rs has the
     * O(n) greedy version.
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
 * Tests: Go's cases from go/dsa/dp/jump_game_test.go, a check of both
 * problems against BFS over indices, and LeetCode's longest arrays.
 */
#[cfg(test)]
mod tests {
    use super::*;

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
        for (nums, want) in cases {
            assert_eq!(Solution::can_jump(nums.to_vec()), want, "{nums:?}");
        }
    }

    /// The fewest jumps from index 0 to each index, by BFS, or None where none reaches.
    fn jumps_bfs(nums: &[i32]) -> Vec<Option<i32>> {
        let mut dist = vec![None; nums.len()];
        dist[0] = Some(0);
        let mut queue = std::collections::VecDeque::from([0]);
        while let Some(i) = queue.pop_front() {
            for j in i + 1..=(i + nums[i] as usize).min(nums.len() - 1) {
                if dist[j].is_none() {
                    dist[j] = dist[i].map(|d| d + 1);
                    queue.push_back(j);
                }
            }
        }
        dist
    }

    #[test]
    fn jump_game_matches_bfs() {
        let mut state: u64 = 55;
        let mut next = |n: u64| {
            state = state
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            (state >> 33) % n
        };
        for _ in 0..300 {
            let nums: Vec<i32> = (0..1 + next(15)).map(|_| next(4) as i32).collect();
            let last = jumps_bfs(&nums)[nums.len() - 1];
            assert_eq!(
                Solution::can_jump(nums.clone()),
                last.is_some(),
                "55: {nums:?}"
            );
            if let Some(jumps) = last {
                assert_eq!(Solution::jump(nums.clone()), jumps, "45: {nums:?}");
            }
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
        assert!(Solution::can_jump(vec![1; 10_000]));
        assert!(!Solution::can_jump(vec![0; 10_000]));
        assert_eq!(Solution::jump(vec![1; 10_000]), 9_999);
        assert_eq!(Solution::jump(vec![1000; 10_000]), 10); // ceil(9999 / 1000)
    }
}
