//! LeetCode counting problems: majority vote

pub struct Solution;

impl Solution {
    /**
     * 169. Majority Element
     *
     * The majority element appears more than ⌊n / 2⌋ times, and LeetCode
     * guarantees there is one.
     *
     * Boyer-Moore Majority Vote Algorithm: each element votes for the current
     * candidate or against it. The majority element has more votes than all
     * the others together, so it is the candidate left standing.
     *
     * Time: O(n) Space: O(1)
     * translated from go/dsa/counting/majority_vote.go
     */
    pub fn majority_element(nums: Vec<i32>) -> i32 {
        let (mut candidate, mut votes) = (nums[0], 1);
        for &num in &nums[1..] {
            if votes == 0 {
                (candidate, votes) = (num, 1);
            } else if num == candidate {
                votes += 1;
            } else {
                votes -= 1;
            }
        }
        candidate
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn majority_element() {
        let cases: [(&[i32], i32); 10] = [
            // same cases as Test_majorityElement in go/dsa/counting/majority_vote_test.go
            (&[3, 2, 3], 3),
            (&[2, 2, 1, 1, 1, 2, 2], 2),
            (&[1], 1),
            (&[7, 7, 7], 7),
            (&[1, 2, 2], 2),
            (&[3, 3, 3, 1, 2], 3),
            (&[1, 2, 4, 4, 4], 4),
            (&[3, 3, 4, 2, 4, 4, 2, 4, 4], 4),
            (&[-1, 5, -1], -1),
            (&[1, 2, 3, 3, 3], 3), // the candidate changes twice
        ];
        for (nums, want) in cases {
            assert_eq!(Solution::majority_element(nums.to_vec()), want, "{nums:?}");
        }
    }
}
