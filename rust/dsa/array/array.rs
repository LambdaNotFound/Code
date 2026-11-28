use std::cmp::Ordering;

pub struct Solution;

impl Solution {
    /**
     * 41. First Missing Positive
     *
     * in O(n) time and uses O(1) auxiliary space.
     *
     * Input: nums = [1,2,0]
     * Output: 3
     *
     * Input: nums = [3,4,-1,1]
     * Output: 2
     *
     * goal: nums[i] == i+1, nums[i]-1 = i
     * move all nums[i] to nums[nums[i]-1]
     * translated from go/dsa/array/array.go
     */
    pub fn first_missing_positive(mut nums: Vec<i32>) -> i32 {
        let n = nums.len();
        for i in 0..n {
            // each swap puts one value in its final slot, so there are at most n swaps in all;
            // the second check stops on a duplicate, [1, 1] => infinite loop otherwise
            while (1..=n as i32).contains(&nums[i]) && nums[i] != nums[nums[i] as usize - 1] {
                let target = nums[i] as usize - 1;
                nums.swap(i, target);
            }
        }

        // the first slot not holding its own value names the answer; all in place => n + 1
        let first_gap = (0..n).find(|&i| nums[i] != i as i32 + 1).unwrap_or(n);
        first_gap as i32 + 1
    }

    /**
     * 80. Remove Duplicates from Sorted Array II
     *
     * each unique element appears at most twice
     * Input: nums = [1,1,1,2,2,3]
     * Output: 5, nums = [1,1,2,2,3,_]
     *
     * nums[..k] is the kept prefix. It is sorted, so nums[k - 2] == num means
     * nums[k - 1] == num too, and num would be a third copy. Change 2 to any k
     * for "at most k". Time: O(n), Space: O(1)
     * translated from go/dsa/array/array.go
     */
    #[allow(clippy::ptr_arg)] // LeetCode's signature
    pub fn remove_duplicates(nums: &mut Vec<i32>) -> i32 {
        let mut k = 0;
        for i in 0..nums.len() {
            // index loop, not an iterator: the body writes into nums while reading it
            if k < 2 || nums[k - 2] != nums[i] {
                nums[k] = nums[i];
                k += 1;
            }
        }
        k as i32
    }

    /**
     * Team Arrangement
     *
     * You are given two arrays of integers, heights1 and heights2, representing the heights of players from two different teams. Your task is to determine if it's possible to arrange the teams for a photograph according to the following rules:
     * One team must stand entirely in front of the other.
     * Every player in the front row must be strictly shorter than the player standing directly behind them.
     * Players can be rearranged within their own team's row.
     * The team with fewer players must stand in the front row. If the teams are of equal size, either team can be the front row.
     * Your function should return True if such an arrangement is possible, and False otherwise.
     *
     * BBBBBBBB
     * FF FFF     ok
     *   FFFF FF  !ok
     * translated from go/dsa/array/array.go
     */
    pub fn can_arrange(mut team1: Vec<i32>, mut team2: Vec<i32>) -> bool {
        team1.sort_unstable();
        team2.sort_unstable();

        // Can every front player stand before a distinct, strictly taller back
        // player? Greedy over both sorted rows: each back player takes the
        // shortest front player still unmatched, if they are taller.
        fn fits(front: &[i32], back: &[i32]) -> bool {
            let mut matched = 0;
            for &height in back {
                if matched < front.len() && front[matched] < height {
                    matched += 1;
                }
            }
            matched == front.len()
        }

        match team1.len().cmp(&team2.len()) {
            Ordering::Less => fits(&team1, &team2),
            Ordering::Greater => fits(&team2, &team1),
            // equal size: either team may lead, so try both
            Ordering::Equal => fits(&team1, &team2) || fits(&team2, &team1),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Solution;

    #[test]
    fn first_missing_positive() {
        // same cases as Test_firstMissingPositive in go/dsa/array/array_test.go,
        // then extra edge cases
        let cases: &[(&str, &[i32], i32)] = &[
            ("leetcode_1", &[1, 2, 0], 3),
            ("leetcode_2", &[3, 4, -1, 1], 2),
            ("leetcode_3", &[7, 8, 9, 11, 12], 1),
            ("single_one", &[1], 2),
            ("single_two", &[2], 1),
            ("consecutive", &[1, 2, 3, 4, 5], 6),
            ("all_negative", &[-1, -2, -3], 1),
            ("with_duplicates", &[1, 1, 2, 2], 3),
            ("i32_extremes", &[i32::MAX, i32::MIN, 1], 2),
            ("reversed", &[5, 4, 3, 2, 1], 6),
        ];
        for &(name, nums, want) in cases {
            assert_eq!(
                Solution::first_missing_positive(nums.to_vec()),
                want,
                "case {name}"
            );
        }
    }

    #[test]
    fn remove_duplicates() {
        // same cases as Test_removeDuplicatesFromSortedArray in go/dsa/array/array_test.go,
        // then LeetCode example 2
        let cases: &[(&str, &[i32], &[i32])] = &[
            ("no_duplicates", &[1, 2, 3, 4], &[1, 2, 3, 4]),
            ("all_same", &[2, 2, 2, 2], &[2, 2]),
            (
                "each_appears_twice",
                &[1, 1, 2, 2, 3, 3],
                &[1, 1, 2, 2, 3, 3],
            ),
            (
                "three_duplicates_trimmed",
                &[1, 1, 1, 2, 2, 3],
                &[1, 1, 2, 2, 3],
            ),
            ("single_element", &[7], &[7]),
            ("two_same", &[5, 5], &[5, 5]),
            ("three_same_trimmed_to_two", &[5, 5, 5], &[5, 5]),
            (
                "leetcode_example2",
                &[0, 0, 1, 1, 1, 1, 2, 3, 3],
                &[0, 0, 1, 1, 2, 3, 3],
            ),
        ];
        for &(name, nums, want) in cases {
            let mut nums = nums.to_vec();
            let k = Solution::remove_duplicates(&mut nums) as usize;
            assert_eq!(&nums[..k], want, "case {name}");
        }
    }

    #[test]
    fn can_arrange() {
        // same cases as Test_canArrange in go/dsa/array/array_test.go
        let cases: &[(&str, &[i32], &[i32], bool)] = &[
            ("shorter_team1_matchable", &[1, 3], &[2, 4, 5], true),
            ("shorter_team1_no_match", &[5, 6], &[1, 2, 3], false),
            ("single_front_covered", &[3], &[1, 4, 2], true),
            ("shorter_team2_matchable", &[2, 4, 5], &[1, 3], true),
            ("shorter_team2_no_match", &[1, 2, 3], &[5, 6], false),
            ("equal_size_team1_leads", &[1, 2], &[3, 4], true),
            ("equal_size_team2_leads", &[3, 4], &[1, 2], true),
            ("equal_size_partial_block", &[1, 3], &[2, 3], false),
            ("equal_heights_strict_fail", &[1, 2], &[1, 2], false),
            ("single_team2_leads", &[2], &[1], true),
            ("single_team1_leads", &[1], &[2], true),
            ("duplicates_front_covered", &[1, 1], &[2, 3, 4], true),
            ("duplicates_insufficient_back", &[3, 3], &[1, 2, 4], false),
        ];
        for &(name, team1, team2, want) in cases {
            assert_eq!(
                Solution::can_arrange(team1.to_vec(), team2.to_vec()),
                want,
                "case {name}"
            );
        }
    }
}
