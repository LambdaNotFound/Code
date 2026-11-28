use std::iter;

pub struct Solution;

impl Solution {
    /**
     * Ranges template: one pass over each pair of neighbours [a, b]
     *     b == a + 1 → consecutive: the current range continues (228 Summary Ranges)
     *     b >  a + 1 → gap: [a + 1, b - 1] is missing (163 Missing Ranges)
     * translated from go/dsa/array/ranges.go
     */
    pub fn linear_scan(nums: &[i32]) -> Vec<Vec<i32>> {
        nums.windows(2)
            .filter(|pair| pair[1] > pair[0] + 1)
            .map(|pair| vec![pair[0] + 1, pair[1] - 1])
            .collect()
    }

    /**
     * 228. Summary Ranges
     *
     * Input: nums = [0,2,3,4,6,8,9]
     * Output: ["0","2->4","6","8->9"]
     *
     * nums spans the whole i32 range, so "is b one more than a" is
     * a.checked_add(1) == Some(b): a + 1 would overflow at i32::MAX.
     * Time: O(n), Space: O(1) beyond the output
     * translated from go/dsa/array/ranges.go
     */
    pub fn summary_ranges_claude(nums: Vec<i32>) -> Vec<String> {
        let mut ranges = Vec::new();
        let mut i = 0;
        while i < nums.len() {
            let start = i;
            // extend the run while the next number is one more
            while i + 1 < nums.len() && nums[i].checked_add(1) == Some(nums[i + 1]) {
                i += 1;
            }
            ranges.push(if start == i {
                nums[i].to_string()
            } else {
                format!("{}->{}", nums[start], nums[i])
            });
            i += 1;
        }
        ranges
    }

    // Single loop alternative: close the run at i when i is the last index or
    // the next number breaks the sequence, then start the next run at i + 1.
    pub fn summary_ranges(nums: Vec<i32>) -> Vec<String> {
        let mut ranges = Vec::new();
        let mut start = 0;
        for i in 0..nums.len() {
            if i + 1 == nums.len() || nums[i].checked_add(1) != Some(nums[i + 1]) {
                ranges.push(if start == i {
                    nums[i].to_string()
                } else {
                    format!("{}->{}", nums[start], nums[i])
                });
                start = i + 1;
            }
        }
        ranges
    }

    /**
     * 163. Missing Ranges
     *
     * Input:  nums=[0,1,3,50,75], lower=0, upper=99
     * Output: [[2,2], [4,49], [51,74], [76,99]]
     *
     * Sentinels lower - 1 and upper + 1 turn the two ends into ordinary gaps;
     * the constraints keep both within i32 (|lower|, |upper| <= 10^9).
     * Time: O(n), Space: O(n)
     * translated from go/dsa/array/ranges.go
     */
    pub fn find_missing_ranges(nums: Vec<i32>, lower: i32, upper: i32) -> Vec<Vec<i32>> {
        let bounds: Vec<i32> = iter::once(lower - 1)
            .chain(nums)
            .chain(iter::once(upper + 1))
            .collect();
        bounds
            .windows(2)
            .filter(|pair| pair[1] - pair[0] >= 2)
            .map(|pair| vec![pair[0] + 1, pair[1] - 1])
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::Solution;

    type Ranges = &'static [&'static [i32]];

    fn owned(ranges: Ranges) -> Vec<Vec<i32>> {
        ranges.iter().map(|r| r.to_vec()).collect()
    }

    #[test]
    fn linear_scan() {
        // same cases as Test_linearScan in go/dsa/array/ranges_test.go
        let cases: &[(&str, &[i32], Ranges)] = &[
            ("no_gaps", &[1, 2, 3, 4], &[]),
            ("single_gap", &[1, 3], &[&[2, 2]]),
            (
                "multiple_gaps",
                &[1, 4, 7, 10],
                &[&[2, 3], &[5, 6], &[8, 9]],
            ),
            (
                "consecutive_and_gap_mixed",
                &[0, 1, 3, 4, 7],
                &[&[2, 2], &[5, 6]],
            ),
            ("single_element", &[5], &[]),
        ];
        for &(name, nums, want) in cases {
            assert_eq!(Solution::linear_scan(nums), owned(want), "case {name}");
        }
    }

    #[test]
    fn summary_ranges() {
        // same cases as Test_summaryRanges in go/dsa/array/ranges_test.go,
        // then the i32 extremes, where a + 1 would overflow
        let cases: &[(&str, &[i32], &[&str])] = &[
            (
                "leetcode_example1",
                &[0, 1, 2, 4, 5, 7],
                &["0->2", "4->5", "7"],
            ),
            (
                "leetcode_example2",
                &[0, 2, 3, 4, 6, 8, 9],
                &["0", "2->4", "6", "8->9"],
            ),
            ("empty", &[], &[]),
            ("single_element", &[42], &["42"]),
            ("all_consecutive", &[1, 2, 3, 4, 5], &["1->5"]),
            ("no_consecutive", &[1, 3, 5, 7], &["1", "3", "5", "7"]),
            (
                "i32_extremes",
                &[i32::MIN, i32::MIN + 1, i32::MAX - 1, i32::MAX],
                &["-2147483648->-2147483647", "2147483646->2147483647"],
            ),
            ("max_alone", &[0, i32::MAX], &["0", "2147483647"]),
        ];
        for &(name, nums, want) in cases {
            assert_eq!(
                Solution::summary_ranges(nums.to_vec()),
                want,
                "summary_ranges case {name}"
            );
            assert_eq!(
                Solution::summary_ranges_claude(nums.to_vec()),
                want,
                "summary_ranges_claude case {name}"
            );
        }
    }

    #[test]
    fn find_missing_ranges() {
        // same cases as Test_findMissingRanges in go/dsa/array/ranges_test.go,
        // then LeetCode example 2
        let cases: &[(&str, &[i32], i32, i32, Ranges)] = &[
            (
                "leetcode_example",
                &[0, 1, 3, 50, 75],
                0,
                99,
                &[&[2, 2], &[4, 49], &[51, 74], &[76, 99]],
            ),
            ("empty_nums_full_range", &[], 1, 5, &[&[1, 5]]),
            ("no_missing_ranges", &[1, 2, 3], 1, 3, &[]),
            ("missing_at_start", &[3, 4, 5], 1, 5, &[&[1, 2]]),
            ("missing_at_end", &[1, 2, 3], 1, 5, &[&[4, 5]]),
            ("single_missing", &[1, 3], 1, 3, &[&[2, 2]]),
            ("leetcode_example2", &[-1], -1, -1, &[]),
        ];
        for &(name, nums, lower, upper, want) in cases {
            assert_eq!(
                Solution::find_missing_ranges(nums.to_vec(), lower, upper),
                owned(want),
                "case {name}"
            );
        }
    }
}
