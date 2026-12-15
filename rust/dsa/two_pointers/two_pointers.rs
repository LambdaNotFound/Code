//! LeetCode two pointers problems: container with most water, 3Sum, 3Sum
//! closest, two sum II, sort colors, squares of a sorted array, move
//! zeroes, remove element, valid word abbreviation

pub struct Solution;

impl Solution {
    /**
     * 11. Container With Most Water
     *
     * Choose two lines that, with the x-axis, hold the most water:
     * min(height[i], height[j]) * (j - i).
     *
     *    Always move the shorter side
     *
     * Start with the widest pair. Moving the taller side shrinks the width
     * and can't raise the shorter line, so it never helps; moving the shorter
     * side is the only move that might.
     *
     * Time: O(n)
     * Space: O(1)
     * translated from go/dsa/two_pointers/two_pointers.go
     */
    pub fn max_area(height: Vec<i32>) -> i32 {
        let mut area = 0;
        let (mut left, mut right) = (0, height.len() - 1);
        while left < right {
            area = area.max(height[left].min(height[right]) * (right - left) as i32);
            if height[left] > height[right] {
                right -= 1;
            } else {
                left += 1;
            }
        }
        area
    }

    /**
     * 15. 3Sum
     *
     * Given an array nums of n integers, are there elements a, b, c in nums
     * such that a + b + c = 0?
     * Find all unique triplets in the array which gives the sum of zero.
     *
     * Sort, then fix each first element and find pairs for the rest with two
     * pointers moving inward. Skipping a value equal to the one before it,
     * for the first element and after each find, keeps the triplets unique.
     *
     * Time: O(n²)
     * Space: O(log n) for the sort, besides the output
     * translated from go/dsa/two_pointers/two_pointers.go
     */
    pub fn three_sum(mut nums: Vec<i32>) -> Vec<Vec<i32>> {
        nums.sort_unstable();
        let mut res = Vec::new();
        for i in 0..nums.len() {
            if i > 0 && nums[i] == nums[i - 1] {
                continue; // skip previously used num
            }
            let (mut left, mut right) = (i + 1, nums.len() - 1);
            while left < right {
                let sum = nums[i] + nums[left] + nums[right];
                if sum == 0 {
                    res.push(vec![nums[i], nums[left], nums[right]]);
                    left += 1;
                    right -= 1;
                    while left < right && nums[left] == nums[left - 1] {
                        left += 1;
                    }
                    while left < right && nums[right] == nums[right + 1] {
                        right -= 1;
                    }
                } else if sum > 0 {
                    right -= 1;
                } else {
                    left += 1;
                }
            }
        }
        res
    }

    /**
     * 16. 3Sum Closest
     *
     * Return the sum of three integers in nums that is closest to target
     * (LeetCode guarantees exactly one closest sum).
     *
     * As in 15: sort, fix the first element, and move two pointers inward
     * toward target, since a sum below target needs a bigger left value and
     * one above it a smaller right value. Keep the sum nearest target; an
     * exact hit ends the search.
     *
     * Time: O(n²)
     * Space: O(log n) for the sort
     * translated from go/dsa/two_pointers/two_pointers.go
     */
    pub fn three_sum_closest(mut nums: Vec<i32>, target: i32) -> i32 {
        nums.sort_unstable();
        let mut best = nums[0] + nums[1] + nums[2];
        for i in 0..nums.len() {
            if i > 0 && nums[i] == nums[i - 1] {
                continue;
            }
            let (mut left, mut right) = (i + 1, nums.len() - 1);
            while left < right {
                let sum = nums[i] + nums[left] + nums[right];
                if sum == target {
                    return target;
                }
                if (target - sum).abs() < (target - best).abs() {
                    best = sum;
                }
                if sum < target {
                    left += 1;
                } else {
                    right -= 1;
                }
            }
        }
        best
    }

    /**
     * 167. Two Sum II - Input Array Is Sorted
     *
     * numbers is sorted ascending; return the 1-based indices of the one
     * pair that sums to target.
     *
     * Pointers at both ends: a sum too small can only grow by moving left
     * up, and a sum too big can only shrink by moving right down, so the
     * search never steps past the pair.
     *
     * Time: O(n)
     * Space: O(1)
     * translated from go/dsa/two_pointers/two_pointers.go
     */
    pub fn two_sum(numbers: Vec<i32>, target: i32) -> Vec<i32> {
        let (mut left, mut right) = (0, numbers.len() - 1);
        while left < right {
            let sum = numbers[left] + numbers[right];
            if sum < target {
                left += 1;
            } else if sum == target {
                return vec![left as i32 + 1, right as i32 + 1];
            } else {
                right -= 1;
            }
        }
        Vec::new() // LeetCode guarantees a pair
    }

    /**
     * 75. Sort Colors
     *
     * Given an array nums with n objects colored red, white, or blue,
     * sort them in-place so that objects of the same color are adjacent,
     * with the colors in the order red, white, and blue.
     *                              0,   1,         2
     *
     * [0, red)    → all 0s  (sorted)
     * [red, i)    → all 1s  (sorted)
     * [i, blue)   → unknown (unprocessed)
     * [blue, n)   → all 2s  (sorted)
     *
     * One pass (the Dutch national flag): a 0 swaps down to red, a 2 swaps
     * up to blue, a 1 stays. After a swap with blue, i doesn't advance: the
     * number swapped in hasn't been looked at yet. blue is exclusive here,
     * unlike Go's, so it never drops below 0 as a usize.
     *
     * Time: O(n)
     * Space: O(1)
     * translated from go/dsa/two_pointers/two_pointers.go
     */
    #[allow(clippy::ptr_arg)] // LeetCode's signature
    pub fn sort_colors(nums: &mut Vec<i32>) {
        let (mut red, mut i, mut blue) = (0, 0, nums.len());
        while i < blue {
            match nums[i] {
                0 => {
                    nums.swap(i, red);
                    red += 1;
                    i += 1; // advance both of the pointers
                }
                2 => {
                    blue -= 1;
                    nums.swap(i, blue);
                }
                _ => i += 1, // white
            }
        }
    }

    /**
     * 977. Squares of a Sorted Array
     *
     * nums is sorted ascending; return the squares of its numbers, sorted
     * ascending.
     *
     * The largest square is at one of the two ends, the most negative number
     * or the most positive. Compare the ends' squares and fill the result
     * from the back. [left, right) is what's left to place.
     *
     * Time: O(n)
     * Space: O(1) besides the output
     * translated from go/dsa/two_pointers/two_pointers.go
     */
    pub fn sorted_squares(nums: Vec<i32>) -> Vec<i32> {
        let mut res = vec![0; nums.len()];
        let (mut left, mut right) = (0, nums.len());
        while left < right {
            let (left_sq, right_sq) = (nums[left] * nums[left], nums[right - 1] * nums[right - 1]);
            if left_sq > right_sq {
                res[right - left - 1] = left_sq;
                left += 1;
            } else {
                res[right - left - 1] = right_sq;
                right -= 1;
            }
        }
        res
    }

    /**
     * 283. Move Zeroes
     *
     * Move every 0 to the end in place, keeping the other numbers' order.
     *
     * right visits every number and swaps each non-zero down to left, the
     * next slot for a non-zero, so [0, left) holds the non-zeros in order and
     * [left, right) only zeros.
     *
     * Time: O(n)
     * Space: O(1)
     * translated from go/dsa/two_pointers/two_pointers.go
     */
    #[allow(clippy::ptr_arg)] // LeetCode's signature
    pub fn move_zeroes(nums: &mut Vec<i32>) {
        let mut left = 0;
        for right in 0..nums.len() {
            if nums[right] != 0 {
                nums.swap(left, right);
                left += 1;
            }
        }
    }

    /**
     * 27. Remove Element
     *
     * Remove every val from nums in place and return k, the number left; the
     * first k elements must be the kept ones, in any order.
     *
     * Copy each element that isn't val down to write_pos, the next free slot.
     *
     * Time: O(n)
     * Space: O(1)
     * translated from go/dsa/two_pointers/two_pointers.go
     */
    #[allow(clippy::ptr_arg)] // LeetCode's signature
    pub fn remove_element(nums: &mut Vec<i32>, val: i32) -> i32 {
        let mut write_pos = 0;
        for i in 0..nums.len() {
            if nums[i] != val {
                nums[write_pos] = nums[i];
                write_pos += 1;
            }
        }
        write_pos as i32
    }

    /**
     * 408. Valid Word Abbreviation
     *
     * For example, "substitution" could be abbreviated as:
     *
     * "s10n" → s + ubstitutio + n
     * "sub4u4" → sub + stit + u + tion
     *
     * Walk abbr: digits build a count of letters to skip (a leading 0 is
     * invalid), and a letter first applies the pending skip, then must match
     * word at that position. Whatever skip is left must end exactly at the
     * end of word.
     *
     * Time O(n) — single pass over abbr
     * Space O(1)
     * translated from go/dsa/two_pointers/two_pointers.go
     */
    pub fn valid_word_abbreviation(word: String, abbr: String) -> bool {
        let word = word.as_bytes();
        let (mut word_ptr, mut num) = (0usize, 0usize);
        for ch in abbr.bytes() {
            if ch.is_ascii_digit() {
                if num == 0 && ch == b'0' {
                    return false; // leading zero
                }
                num = num * 10 + (ch - b'0') as usize;
            } else {
                word_ptr += num;
                num = 0;
                if word_ptr >= word.len() || word[word_ptr] != ch {
                    return false;
                }
                word_ptr += 1;
            }
        }
        word_ptr + num == word.len()
    }
}

/**
 * Tests: the Go cases, brute-force checks on random inputs, and LeetCode's
 * largest inputs. `Rng` is shared with the folder's other test modules.
 */
#[cfg(test)]
pub(crate) mod tests {
    use super::Solution;
    use std::collections::{HashMap, HashSet};

    /// xorshift; the crate has no rand
    pub(crate) struct Rng(pub(crate) u64);

    impl Rng {
        pub(crate) fn below(&mut self, bound: u64) -> u64 {
            self.0 ^= self.0 << 13;
            self.0 ^= self.0 >> 7;
            self.0 ^= self.0 << 17;
            self.0 % bound
        }

        /// a value in lo..=hi
        pub(crate) fn between(&mut self, lo: i64, hi: i64) -> i64 {
            lo + self.below((hi - lo + 1) as u64) as i64
        }

        /// n values in lo..=hi
        pub(crate) fn ints(&mut self, n: usize, lo: i64, hi: i64) -> Vec<i32> {
            (0..n).map(|_| self.between(lo, hi) as i32).collect()
        }
    }

    fn max_area_brute(height: &[i32]) -> i32 {
        let mut best = 0;
        for i in 0..height.len() {
            for j in i + 1..height.len() {
                best = best.max(height[i].min(height[j]) * (j - i) as i32);
            }
        }
        best
    }

    /// Every pair against the set of values after it; distinct sorted
    /// triplets, in sorted order.
    fn three_sum_brute(nums: &[i32]) -> Vec<Vec<i32>> {
        let mut seen = HashSet::new();
        for i in 0..nums.len() {
            let mut later = HashSet::new();
            for j in (i + 1..nums.len()).rev() {
                let need = -nums[i] - nums[j];
                if later.contains(&need) {
                    let mut t = vec![nums[i], nums[j], need];
                    t.sort_unstable();
                    seen.insert(t);
                }
                later.insert(nums[j]);
            }
        }
        let mut out: Vec<Vec<i32>> = seen.into_iter().collect();
        out.sort();
        out
    }

    fn sorted(mut triplets: Vec<Vec<i32>>) -> Vec<Vec<i32>> {
        triplets.sort();
        triplets
    }

    fn closest_distance_brute(nums: &[i32], target: i32) -> i32 {
        let mut best = i32::MAX;
        for i in 0..nums.len() {
            for j in i + 1..nums.len() {
                for k in j + 1..nums.len() {
                    best = best.min((nums[i] + nums[j] + nums[k] - target).abs());
                }
            }
        }
        best
    }

    /// Every valid abbreviation of word: each run of replaced letters
    /// becomes its length, and two runs are never adjacent.
    fn abbreviations(word: &str) -> HashSet<String> {
        fn build(word: &[u8], i: usize, acc: &str, after_number: bool, out: &mut HashSet<String>) {
            if i == word.len() {
                out.insert(acc.to_string());
                return;
            }
            build(
                word,
                i + 1,
                &format!("{acc}{}", word[i] as char),
                false,
                out,
            );
            if !after_number {
                for j in i + 1..=word.len() {
                    build(word, j, &format!("{acc}{}", j - i), true, out);
                }
            }
        }
        let mut out = HashSet::new();
        build(word.as_bytes(), 0, "", false, &mut out);
        out
    }

    fn counts(nums: &[i32]) -> HashMap<i32, usize> {
        let mut c = HashMap::new();
        for &x in nums {
            *c.entry(x).or_insert(0) += 1;
        }
        c
    }

    #[test]
    fn max_area() {
        // same cases as Test_maxArea in go/dsa/two_pointers/two_pointers_test.go
        let cases: &[(&[i32], i32)] = &[
            (&[1, 8, 6, 2, 5, 4, 8, 3, 7], 49),
            (&[1, 1], 1),
            (&[0, 5, 5], 5),
            (&[1, 10, 10, 1], 10),
        ];
        for &(height, want) in cases {
            assert_eq!(Solution::max_area(height.to_vec()), want, "{height:?}");
        }
    }

    #[test]
    fn two_sum() {
        // same cases as Test_twoSum in go/dsa/two_pointers/two_pointers_test.go
        let cases: &[(&[i32], i32, [i32; 2])] = &[
            (&[2, 7, 11, 15], 9, [1, 2]),
            (&[2, 3, 4], 6, [1, 3]),
            (&[-1, 0], -1, [1, 2]),
            (&[1, 2, 3, 4, 9], 10, [1, 5]),
        ];
        for &(numbers, target, want) in cases {
            assert_eq!(
                Solution::two_sum(numbers.to_vec(), target),
                want,
                "{numbers:?}"
            );
        }
    }

    #[test]
    fn three_sum() {
        // same cases as Test_threeSum in go/dsa/two_pointers/two_pointers_test.go
        let cases: &[(&[i32], &[[i32; 3]])] = &[
            (&[-1, 0, 1, 2, -1, -4], &[[-1, -1, 2], [-1, 0, 1]]),
            (&[0, 1, 1], &[]),
            (&[0, 0, 0], &[[0, 0, 0]]),
            (&[-2, 0, 0, 2, 2, -2, 0], &[[-2, 0, 2], [0, 0, 0]]),
        ];
        for &(nums, want) in cases {
            let want: Vec<Vec<i32>> = want.iter().map(|t| t.to_vec()).collect();
            assert_eq!(sorted(Solution::three_sum(nums.to_vec())), want, "{nums:?}");
        }
    }

    #[test]
    fn three_sum_closest() {
        // same cases as Test_threeSumClosest in go/dsa/two_pointers/two_pointers_test.go
        let cases: &[(&[i32], i32, i32)] = &[
            (&[-1, 2, 1, -4], 1, 2),
            (&[0, 0, 0], 1, 0),
            (&[1, 2, 3, 4], 9, 9),
            (&[1, 1, 1, 1], 100, 3),
        ];
        for &(nums, target, want) in cases {
            assert_eq!(
                Solution::three_sum_closest(nums.to_vec(), target),
                want,
                "{nums:?}"
            );
        }
    }

    #[test]
    fn sort_colors_squares_zeroes_remove() {
        // same cases as Test_sortColors, Test_sortedSquares, Test_moveZeroes
        // and Test_removeElement in go/dsa/two_pointers/two_pointers_test.go
        let colors: &[(&[i32], &[i32])] = &[
            (&[2, 0, 2, 1, 1, 0], &[0, 0, 1, 1, 2, 2]),
            (&[2, 0, 1], &[0, 1, 2]),
            (&[1], &[1]),
            (&[2, 2, 2], &[2, 2, 2]),
        ];
        for &(nums, want) in colors {
            let mut nums = nums.to_vec();
            Solution::sort_colors(&mut nums);
            assert_eq!(nums, want);
        }
        let squares: &[(&[i32], &[i32])] = &[
            (&[-4, -1, 0, 3, 10], &[0, 1, 9, 16, 100]),
            (&[-7, -3, 2, 3, 11], &[4, 9, 9, 49, 121]),
            (&[-3, -2, -1], &[1, 4, 9]),
            (&[-5], &[25]),
        ];
        for &(nums, want) in squares {
            assert_eq!(Solution::sorted_squares(nums.to_vec()), want, "{nums:?}");
        }
        let zeroes: &[(&[i32], &[i32])] = &[
            (&[0, 1, 0, 3, 12], &[1, 3, 12, 0, 0]),
            (&[0], &[0]),
            (&[1, 2], &[1, 2]),
            (&[1, 0, 0], &[1, 0, 0]),
        ];
        for &(nums, want) in zeroes {
            let mut nums = nums.to_vec();
            Solution::move_zeroes(&mut nums);
            assert_eq!(nums, want);
        }
        let removes: &[(&[i32], i32, &[i32])] = &[
            (&[3, 2, 2, 3], 3, &[2, 2]),
            (&[0, 1, 2, 2, 3, 0, 4, 2], 2, &[0, 1, 3, 0, 4]),
            (&[], 1, &[]),
            (&[4, 4], 4, &[]),
        ];
        for &(nums, val, want) in removes {
            let mut nums = nums.to_vec();
            let k = Solution::remove_element(&mut nums, val) as usize;
            assert_eq!(counts(&nums[..k]), counts(want), "{nums:?} {val}");
        }
    }

    #[test]
    fn valid_word_abbreviation() {
        // same cases as Test_validWordAbbreviation in go/dsa/two_pointers/two_pointers_test.go
        let cases = [
            ("internationalization", "i12iz4n", true),
            ("apple", "a2e", false),
            ("substitution", "12", true),
            ("substitution", "s010n", false),
            ("a", "0a", false),
            ("hi", "h2", false),
            ("substitution", "sub4u4", true),
            ("word", "word", true),
        ];
        for (word, abbr, want) in cases {
            let got = Solution::valid_word_abbreviation(word.to_string(), abbr.to_string());
            assert_eq!(got, want, "{word} {abbr}");
        }
    }

    #[test]
    fn two_pointers_matches_brute() {
        let mut rng = Rng(0x9E37_79B9_7F4A_7C15);
        for _ in 0..3000 {
            let n = rng.between(2, 10) as usize;
            let height = rng.ints(n, 0, 9);
            assert_eq!(
                Solution::max_area(height.clone()),
                max_area_brute(&height),
                "{height:?}"
            );

            let n = rng.between(3, 10) as usize;
            let nums = rng.ints(n, -4, 4);
            assert_eq!(
                sorted(Solution::three_sum(nums.clone())),
                three_sum_brute(&nums),
                "{nums:?}"
            );

            let n = rng.between(3, 8) as usize;
            let (nums, target) = (rng.ints(n, -10, 10), rng.between(-30, 30) as i32);
            let got = Solution::three_sum_closest(nums.clone(), target);
            assert_eq!(
                (got - target).abs(),
                closest_distance_brute(&nums, target),
                "{nums:?} {target}"
            );

            // 167: a pair is planted, so one exists; any pair found must sum right
            let n = rng.between(2, 10) as usize;
            let mut numbers = rng.ints(n, -10, 10);
            numbers.sort_unstable();
            let i = rng.below(n as u64 - 1) as usize;
            let j = i + 1 + rng.below((n - i - 1) as u64) as usize;
            let target = numbers[i] + numbers[j];
            let pair = Solution::two_sum(numbers.clone(), target);
            assert!(
                pair.len() == 2
                    && pair[0] < pair[1]
                    && numbers[pair[0] as usize - 1] + numbers[pair[1] as usize - 1] == target,
                "{numbers:?} {target} {pair:?}"
            );

            let n = rng.between(1, 12) as usize;
            let mut colors = rng.ints(n, 0, 2);
            let mut want = colors.clone();
            want.sort_unstable();
            Solution::sort_colors(&mut colors);
            assert_eq!(colors, want);

            let n = rng.between(1, 10) as usize;
            let mut nums = rng.ints(n, -10, 10);
            nums.sort_unstable();
            let mut squares: Vec<i32> = nums.iter().map(|x| x * x).collect();
            squares.sort_unstable();
            assert_eq!(Solution::sorted_squares(nums.clone()), squares, "{nums:?}");

            let n = rng.between(1, 10) as usize;
            let mut nums = rng.ints(n, 0, 3);
            let mut want: Vec<i32> = nums.iter().copied().filter(|&x| x != 0).collect();
            want.resize(nums.len(), 0);
            Solution::move_zeroes(&mut nums);
            assert_eq!(nums, want);

            let n = rng.between(0, 10) as usize;
            let (mut nums, val) = (rng.ints(n, 0, 3), rng.between(0, 3) as i32);
            let kept: Vec<i32> = nums.iter().copied().filter(|&x| x != val).collect();
            let k = Solution::remove_element(&mut nums, val) as usize;
            assert_eq!(counts(&nums[..k]), counts(&kept));
        }
    }

    #[test]
    fn valid_word_abbreviation_matches_brute() {
        let mut rng = Rng(0xD1B5_4A32_D192_ED03);
        for _ in 0..1000 {
            let len = rng.between(1, 6) as usize;
            let word: String = (0..len)
                .map(|_| b"ab"[rng.below(2) as usize] as char)
                .collect();
            let valid = abbreviations(&word);
            for abbr in &valid {
                assert!(
                    Solution::valid_word_abbreviation(word.clone(), abbr.clone()),
                    "{word} {abbr}"
                );
            }
            // random strings of letters and small digits: true only if valid
            for _ in 0..10 {
                let len = rng.between(1, 5) as usize;
                let abbr: String = (0..len)
                    .map(|_| b"ab0123"[rng.below(6) as usize] as char)
                    .collect();
                let got = Solution::valid_word_abbreviation(word.clone(), abbr.clone());
                assert_eq!(got, valid.contains(&abbr), "{word} {abbr}");
            }
        }
    }

    #[test]
    fn two_pointers_large_inputs() {
        let mut rng = Rng(0x2545_F491_4F6C_DD1D);

        // 11: 10^5 heights up to 10^4; the two tallest lines at the ends win
        let mut height = rng.ints(100000, 0, 9999);
        height[0] = 10000;
        height[99999] = 10000;
        assert_eq!(Solution::max_area(height), 10000 * 99999);
        let small = rng.ints(3000, 0, 10000);
        assert_eq!(Solution::max_area(small.clone()), max_area_brute(&small));

        // 15: 3000 numbers in [-10^5, 10^5], and 3000 zeros
        let nums = rng.ints(3000, -100000, 100000);
        assert_eq!(
            sorted(Solution::three_sum(nums.clone())),
            three_sum_brute(&nums)
        );
        assert_eq!(Solution::three_sum(vec![0; 3000]), vec![vec![0, 0, 0]]);

        // 16: 500 numbers in [-1000, 1000]
        let nums = rng.ints(500, -1000, 1000);
        let got = Solution::three_sum_closest(nums.clone(), 1234);
        assert_eq!((got - 1234).abs(), closest_distance_brute(&nums, 1234));

        // 167: 3·10^4 numbers in [-1000, 1000]; only 3 + 7 makes 10
        let mut numbers = vec![-1000; 14999];
        numbers.extend([3, 7]);
        numbers.extend(vec![1000; 14999]);
        assert_eq!(Solution::two_sum(numbers, 10), vec![15000, 15001]);

        // 977, 283: 10^4 numbers; 75: 300 colors
        let mut nums = rng.ints(10000, -10000, 10000);
        nums.sort_unstable();
        let mut squares: Vec<i32> = nums.iter().map(|x| x * x).collect();
        squares.sort_unstable();
        assert_eq!(Solution::sorted_squares(nums), squares);
        let mut nums = rng.ints(10000, 0, 2);
        let mut want: Vec<i32> = nums.iter().copied().filter(|&x| x != 0).collect();
        want.resize(nums.len(), 0);
        Solution::move_zeroes(&mut nums);
        assert_eq!(nums, want);
        let mut colors = rng.ints(300, 0, 2);
        let mut want = colors.clone();
        want.sort_unstable();
        Solution::sort_colors(&mut colors);
        assert_eq!(colors, want);

        // 408: a 20-letter word
        let check = |abbr: &str| {
            Solution::valid_word_abbreviation("internationalization".into(), abbr.into())
        };
        assert!(check("20") && check("i18n") && check("i19"));
        assert!(!check("i20")); // 21 letters
    }
}
