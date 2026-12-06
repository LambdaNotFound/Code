//! LeetCode design problems: range sum query

/**
 * 303. Range Sum Query - Immutable
 *
 * Prefix sums: prefix_sum[i] is the sum of nums[..i], so a range sum is one
 * subtraction. LeetCode's limits (10^4 numbers of at most 10^5 each) keep
 * every prefix sum within i32.
 *
 * Time: constructor O(n), sum_range O(1)
 * Space: O(n)
 * translated from go/dsa/design/range_sum_query.go
 */
pub struct NumArray {
    prefix_sum: Vec<i32>,
}

impl NumArray {
    pub fn new(nums: Vec<i32>) -> Self {
        let mut prefix_sum = Vec::with_capacity(nums.len() + 1);
        prefix_sum.push(0);
        for num in nums {
            prefix_sum.push(prefix_sum[prefix_sum.len() - 1] + num);
        }
        NumArray { prefix_sum }
    }

    pub fn sum_range(&self, left: i32, right: i32) -> i32 {
        self.prefix_sum[right as usize + 1] - self.prefix_sum[left as usize]
    }
}

/**
 * Tests: Go's cases from go/dsa/design/range_sum_query_test.go, plus edge cases.
 */
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sum_range() {
        type Queries = &'static [(i32, i32, i32)];
        let limits = vec![100_000; 10_000];
        let cases: [(&[i32], Queries); 5] = [
            // same cases as Test_NumArray in go/dsa/design/range_sum_query_test.go:
            // (left, right, want)
            (&[-2, 0, 3, -5, 2, -1], &[(0, 2, 1), (2, 5, -1), (0, 5, -3)]),
            (&[7], &[(0, 0, 7)]),
            (&[0, 0, 0], &[(0, 2, 0), (1, 1, 0)]),
            (
                &[1, 2, 3, 4, 5],
                &[(0, 4, 15), (0, 0, 1), (4, 4, 5), (1, 3, 9)],
            ),
            (&limits, &[(0, 9_999, 1_000_000_000)]), // LeetCode's limits
        ];
        for (nums, queries) in cases {
            let na = NumArray::new(nums.to_vec());
            for &(left, right, want) in queries {
                assert_eq!(na.sum_range(left, right), want, "({left}, {right})");
            }
        }
    }

    #[test]
    fn matches_sum() {
        let nums: Vec<i32> = (0..200).map(|i| (i * 37 % 201) - 100).collect();
        let na = NumArray::new(nums.clone());
        for left in 0..nums.len() {
            for right in left..nums.len() {
                let want: i32 = nums[left..=right].iter().sum();
                assert_eq!(na.sum_range(left as i32, right as i32), want);
            }
        }
    }
}
