//! Backtracking (Recursive approach, DFS to try all possibilities)
//!
//! ```text
//! for choice in choices {
//!     if notAllowed(choice) // Pruning => mark visited & skip if visited
//!         continue
//!
//!     makeChoice(choice)
//!     backtrack(path + choice, updatedChoices)
//!     undoChoice(choice) // backtrack
//! }
//! ```
//!
//! Rust closures cannot call themselves, so each Go closure here becomes a
//! nested `fn` that takes the shared state as `&mut` parameters.

use std::collections::HashSet;

pub struct Solution;

impl Solution {
    /**
     * 22. Generate Parentheses
     *
     * Given n pairs of parentheses, write a function to generate
     * all combinations of well-formed parentheses.
     *
     * Place '(' while some are left; place ')' only while it would not
     * close more than were opened (right < left).
     * translated from go/dsa/backtracking/backtracking.go
     */
    pub fn generate_parenthesis(n: i32) -> Vec<String> {
        fn dfs(n: usize, left: usize, right: usize, path: &mut String, result: &mut Vec<String>) {
            // base case: all n pairs placed
            if left + right == n * 2 {
                result.push(path.clone());
                return;
            }
            // place '(' if we still have opening parens left
            if left < n {
                path.push('(');
                dfs(n, left + 1, right, path, result);
                path.pop();
            }
            // place ')' only if it won't exceed open count
            if right < left {
                path.push(')');
                dfs(n, left, right + 1, path, result);
                path.pop();
            }
        }

        let n = n as usize;
        let mut result = Vec::new();
        dfs(n, 0, 0, &mut String::with_capacity(n * 2), &mut result);
        result
    }

    /**
     * 46. Permutations (ordered)
     *
     * Input: nums = [1,2,3]
     * Output: [[1,2,3],[1,3,2],[2,1,3],[2,3,1],[3,1,2],[3,2,1]]
     * translated from go/dsa/backtracking/backtracking.go
     */
    pub fn permute(nums: Vec<i32>) -> Vec<Vec<i32>> {
        fn backtrack(
            nums: &[i32],
            visited: &mut [bool],
            path: &mut Vec<i32>,
            res: &mut Vec<Vec<i32>>,
        ) {
            if path.len() == nums.len() {
                res.push(path.clone());
                return;
            }
            for i in 0..nums.len() {
                if visited[i] {
                    continue;
                }
                path.push(nums[i]);
                visited[i] = true;
                backtrack(nums, visited, path, res);
                visited[i] = false;
                path.pop();
            }
        }

        let mut res = Vec::new();
        let mut visited = vec![false; nums.len()]; // index-based
        backtrack(
            &nums,
            &mut visited,
            &mut Vec::with_capacity(nums.len()),
            &mut res,
        );
        res
    }

    // Fixed-slot alternative: write the choice for position index into a
    // preallocated Vec instead of pushing and popping.
    pub fn permute_claude(nums: Vec<i32>) -> Vec<Vec<i32>> {
        fn backtrack(
            nums: &[i32],
            index: usize,
            visited: &mut [bool],
            permutation: &mut [i32],
            res: &mut Vec<Vec<i32>>,
        ) {
            if index == nums.len() {
                res.push(permutation.to_vec());
                return;
            }
            for i in 0..nums.len() {
                if !visited[i] {
                    visited[i] = true;
                    permutation[index] = nums[i];
                    backtrack(nums, index + 1, visited, permutation, res);
                    visited[i] = false;
                }
            }
        }

        let mut res = Vec::new();
        let mut permutation = vec![0; nums.len()];
        let mut visited = vec![false; nums.len()];
        backtrack(&nums, 0, &mut visited, &mut permutation, &mut res);
        res
    }

    // Copying alternative: pass the remaining candidates down as a new Vec, so
    // there is no visited array and nothing to undo. Each call allocates, so
    // it costs more than the two versions above.
    pub fn permute_with_slice_spread(nums: Vec<i32>) -> Vec<Vec<i32>> {
        fn backtrack(candidates: &[i32], selected: Vec<i32>, result: &mut Vec<Vec<i32>>) {
            if candidates.is_empty() {
                result.push(selected);
                return;
            }
            for (i, &val) in candidates.iter().enumerate() {
                let new_candidates = [&candidates[..i], &candidates[i + 1..]].concat();
                let mut selected = selected.clone();
                selected.push(val);
                backtrack(&new_candidates, selected, result);
            }
        }

        let mut result = Vec::new();
        backtrack(&nums, Vec::new(), &mut result);
        result
    }

    /**
     * 47. Permutations II
     *
     *   !visited[i-1] means: "my identical left sibling is NOT currently in the path"
     *   → that sibling was already used at this position in a previous branch
     *   → skipping me prevents duplicate permutations
     *
     *   visited[i-1] means: "my identical left sibling IS currently in the path"
     *   → sibling is at a DIFFERENT position than me
     *   → picking me here creates a genuinely different permutation
     * translated from go/dsa/backtracking/backtracking.go
     */
    pub fn permute_unique(mut nums: Vec<i32>) -> Vec<Vec<i32>> {
        fn backtrack(
            nums: &[i32],
            visited: &mut [bool],
            path: &mut Vec<i32>,
            res: &mut Vec<Vec<i32>>,
        ) {
            if path.len() == nums.len() {
                res.push(path.clone());
                return;
            }
            for i in 0..nums.len() {
                if visited[i] || (i > 0 && nums[i] == nums[i - 1] && !visited[i - 1]) {
                    continue;
                }
                path.push(nums[i]);
                visited[i] = true;
                backtrack(nums, visited, path, res);
                visited[i] = false;
                path.pop();
            }
        }

        nums.sort_unstable(); // duplicates must be adjacent
        let mut res = Vec::new();
        let mut visited = vec![false; nums.len()];
        backtrack(
            &nums,
            &mut visited,
            &mut Vec::with_capacity(nums.len()),
            &mut res,
        );
        res
    }

    /**
     * 77. Combinations (not ordered)
     *
     * Each level picks a number larger than the last, so every combination
     * comes out once, in increasing order.
     * translated from go/dsa/backtracking/backtracking.go
     */
    pub fn combine(n: i32, k: i32) -> Vec<Vec<i32>> {
        fn backtrack(
            n: i32,
            index: usize,
            num: i32,
            combination: &mut [i32],
            res: &mut Vec<Vec<i32>>,
        ) {
            if index == combination.len() {
                res.push(combination.to_vec());
                return;
            }
            for i in num..=n {
                combination[index] = i;
                backtrack(n, index + 1, i + 1, combination, res);
            }
        }

        let mut res = Vec::new();
        let mut combination = vec![0; k as usize];
        backtrack(n, 0, 1, &mut combination, &mut res);
        res
    }

    // Pruned alternative: stop each loop where too few numbers remain to fill
    // the path to size k. Needing k - len(path) more, the last valid start is
    // n - (k - len(path)) + 1.
    pub fn combine_claude(n: i32, k: i32) -> Vec<Vec<i32>> {
        fn backtrack(n: i32, k: usize, start: i32, path: &mut Vec<i32>, res: &mut Vec<Vec<i32>>) {
            if path.len() == k {
                res.push(path.clone());
                return;
            }
            let last = n - (k - path.len()) as i32 + 1;
            for i in start..=last {
                path.push(i);
                backtrack(n, k, i + 1, path, res);
                path.pop();
            }
        }

        let mut res = Vec::new();
        backtrack(
            n,
            k as usize,
            1,
            &mut Vec::with_capacity(k as usize),
            &mut res,
        );
        res
    }

    /**
     * 39. Combination Sum
     *
     * Given an array of distinct integers candidates and a target integer target,
     * return a list of all unique combinations of candidates where the chosen numbers sum to target.
     *
     * Recursing with i (not i + 1) lets a candidate repeat; starting at i keeps
     * each combination in one order, so none is produced twice.
     * translated from go/dsa/backtracking/backtracking.go
     */
    pub fn combination_sum(candidates: Vec<i32>, target: i32) -> Vec<Vec<i32>> {
        fn backtrack(
            candidates: &[i32],
            start: usize,
            remaining: i32,
            selected: &mut Vec<i32>,
            result: &mut Vec<Vec<i32>>,
        ) {
            if remaining == 0 {
                result.push(selected.clone());
                return;
            }
            for i in start..candidates.len() {
                let val = candidates[i];
                if val > remaining {
                    continue;
                }
                // mutate and undo — no Vec copies needed
                selected.push(val);
                backtrack(candidates, i, remaining - val, selected, result);
                selected.pop();
            }
        }

        let mut result = Vec::new();
        backtrack(&candidates, 0, target, &mut Vec::new(), &mut result);
        result
    }

    /**
     * 78. Subsets
     *
     * Record the path at every node of the search, not only at the leaves.
     * translated from go/dsa/backtracking/backtracking.go
     */
    pub fn subsets(nums: Vec<i32>) -> Vec<Vec<i32>> {
        fn backtrack(nums: &[i32], start: usize, path: &mut Vec<i32>, res: &mut Vec<Vec<i32>>) {
            res.push(path.clone()); // record at every node — not just base case
            for i in start..nums.len() {
                path.push(nums[i]); // make choice
                backtrack(nums, i + 1, path, res);
                path.pop(); // undo choice
            }
        }

        let mut res = Vec::with_capacity(1 << nums.len());
        backtrack(&nums, 0, &mut Vec::new(), &mut res);
        res
    }

    /**
     * 90. Subsets II
     *
     * Sort so duplicates are adjacent, then skip a value equal to the one just
     * tried at the same recursion level.
     * translated from go/dsa/backtracking/backtracking.go
     */
    pub fn subsets_with_dup(mut nums: Vec<i32>) -> Vec<Vec<i32>> {
        fn backtrack(nums: &[i32], start: usize, current: &mut Vec<i32>, res: &mut Vec<Vec<i32>>) {
            res.push(current.clone());
            for i in start..nums.len() {
                // skip duplicate at the same recursion level
                if i > start && nums[i] == nums[i - 1] {
                    continue;
                }
                current.push(nums[i]);
                backtrack(nums, i + 1, current, res);
                current.pop();
            }
        }

        nums.sort_unstable(); // must sort first so duplicates are adjacent
        let mut res = Vec::new();
        backtrack(&nums, 0, &mut Vec::new(), &mut res);
        res
    }

    /**
     * 17. Letter Combinations of a Phone Number
     *
     * translated from go/dsa/backtracking/backtracking.go
     */
    pub fn letter_combinations(digits: String) -> Vec<String> {
        const KEYS: [&str; 10] = [
            "", "", "abc", "def", "ghi", "jkl", "mno", "pqrs", "tuv", "wxyz",
        ];

        fn backtrack(digits: &[u8], pos: usize, current: &mut String, res: &mut Vec<String>) {
            if pos == digits.len() {
                res.push(current.clone());
                return;
            }
            for letter in KEYS[(digits[pos] - b'0') as usize].chars() {
                current.push(letter);
                backtrack(digits, pos + 1, current, res);
                current.pop();
            }
        }

        if digits.is_empty() {
            return Vec::new();
        }
        let mut res = Vec::new();
        backtrack(
            digits.as_bytes(),
            0,
            &mut String::with_capacity(digits.len()),
            &mut res,
        );
        res
    }

    // Owned-string alternative: recurse on the rest of digits and hand each
    // call its own copy of the word built so far, so there is nothing to undo.
    // Go's version threads a *[]string; here the output is a &mut Vec.
    pub fn letter_combinations_backtrack(digits: String) -> Vec<String> {
        const KEYS: [&str; 10] = [
            "", "", "abc", "def", "ghi", "jkl", "mno", "pqrs", "tuv", "wxyz",
        ];

        fn helper(rest: &[u8], out: String, res: &mut Vec<String>) {
            let Some((&digit, next)) = rest.split_first() else {
                res.push(out);
                return;
            };
            for letter in KEYS[(digit - b'0') as usize].chars() {
                let mut word = out.clone();
                word.push(letter);
                helper(next, word, res);
            }
        }

        if digits.is_empty() {
            return Vec::new();
        }
        let mut res = Vec::new();
        helper(digits.as_bytes(), String::new(), &mut res);
        res
    }

    /**
     * 1593. Split a String Into the Max Number of Unique Substrings
     *
     * Given a string s, return the maximum number of unique substrings that the given string can be split into.
     *
     * Try every prefix that is not already used, then recurse on the rest.
     * The set borrows slices of s, so no piece is copied.
     * translated from go/dsa/backtracking/backtracking.go
     */
    pub fn max_unique_split(s: String) -> i32 {
        fn backtrack<'a>(rest: &'a str, used: &mut HashSet<&'a str>, best: &mut usize) {
            if rest.is_empty() {
                *best = (*best).max(used.len());
                return;
            }
            // pruning: each remaining char adds at most one more piece, so if
            // even that can't beat best, nothing under this branch can
            if used.len() + rest.len() <= *best {
                return;
            }
            for i in 1..=rest.len() {
                let piece = &rest[..i];
                if used.insert(piece) {
                    backtrack(&rest[i..], used, best);
                    used.remove(piece);
                }
            }
        }

        let mut best = 0;
        backtrack(&s, &mut HashSet::new(), &mut best);
        best as i32
    }
}

#[cfg(test)]
mod tests {
    use super::Solution;

    /// Results come in any order; Go's tests use assert.ElementsMatch.
    fn sorted(mut lists: Vec<Vec<i32>>) -> Vec<Vec<i32>> {
        lists.sort();
        lists
    }

    fn owned(lists: &[&[i32]]) -> Vec<Vec<i32>> {
        sorted(lists.iter().map(|l| l.to_vec()).collect())
    }

    type Lists = &'static [&'static [i32]];

    #[test]
    fn generate_parenthesis() {
        // same cases as Test_generateParenthesis in go/dsa/backtracking/backtracking_test.go
        let mut got = Solution::generate_parenthesis(3);
        got.sort();
        assert_eq!(got, ["((()))", "(()())", "(())()", "()(())", "()()()"]);
        assert_eq!(Solution::generate_parenthesis(1), ["()"]);
        // Catalan number C(4)
        assert_eq!(Solution::generate_parenthesis(4).len(), 14);
    }

    #[test]
    fn permute() {
        // same cases as Test_permute and Test_permuteClaude in go/dsa/backtracking/
        let cases: &[(&[i32], Lists)] = &[
            (
                &[1, 2, 3],
                &[
                    &[1, 2, 3],
                    &[1, 3, 2],
                    &[2, 1, 3],
                    &[2, 3, 1],
                    &[3, 1, 2],
                    &[3, 2, 1],
                ],
            ),
            (&[0, 1], &[&[0, 1], &[1, 0]]),
            (&[1], &[&[1]]),
        ];
        type Permute = fn(Vec<i32>) -> Vec<Vec<i32>>;
        let solutions: [(&str, Permute); 3] = [
            ("permute", Solution::permute),
            ("permute_claude", Solution::permute_claude),
            (
                "permute_with_slice_spread",
                Solution::permute_with_slice_spread,
            ),
        ];
        for &(nums, want) in cases {
            for (name, solve) in solutions {
                assert_eq!(sorted(solve(nums.to_vec())), owned(want), "{name} {nums:?}");
            }
        }
    }

    #[test]
    fn permute_unique() {
        // same cases as Test_permuteUnique in go/dsa/backtracking/permutations_test.go,
        // then duplicates that are adjacent only after sorting
        let cases: &[(&[i32], Lists)] = &[
            (&[1, 1, 2], &[&[1, 1, 2], &[1, 2, 1], &[2, 1, 1]]),
            (&[1, 1, 1], &[&[1, 1, 1]]),
            (
                &[1, 2, 3],
                &[
                    &[1, 2, 3],
                    &[1, 3, 2],
                    &[2, 1, 3],
                    &[2, 3, 1],
                    &[3, 1, 2],
                    &[3, 2, 1],
                ],
            ),
            (&[1], &[&[1]]),
            (&[2, 1, 2], &[&[1, 2, 2], &[2, 1, 2], &[2, 2, 1]]),
        ];
        for &(nums, want) in cases {
            assert_eq!(
                sorted(Solution::permute_unique(nums.to_vec())),
                owned(want),
                "{nums:?}"
            );
        }
    }

    #[test]
    fn combine() {
        // same cases as Test_combine and Test_combineClaude in go/dsa/backtracking/
        let cases: &[(i32, i32, Lists)] = &[
            (
                4,
                2,
                &[&[1, 2], &[1, 3], &[1, 4], &[2, 3], &[2, 4], &[3, 4]],
            ),
            (1, 1, &[&[1]]),
            (3, 3, &[&[1, 2, 3]]),
            (
                5,
                3,
                &[
                    &[1, 2, 3],
                    &[1, 2, 4],
                    &[1, 2, 5],
                    &[1, 3, 4],
                    &[1, 3, 5],
                    &[1, 4, 5],
                    &[2, 3, 4],
                    &[2, 3, 5],
                    &[2, 4, 5],
                    &[3, 4, 5],
                ],
            ),
        ];
        for &(n, k, want) in cases {
            assert_eq!(
                sorted(Solution::combine(n, k)),
                owned(want),
                "combine n={n} k={k}"
            );
            assert_eq!(
                sorted(Solution::combine_claude(n, k)),
                owned(want),
                "combine_claude n={n} k={k}"
            );
        }
    }

    #[test]
    fn combination_sum() {
        // same cases as Test_combinationSum in go/dsa/backtracking/backtracking_test.go,
        // then LeetCode example 2
        let cases: &[(&[i32], i32, Lists)] = &[
            (&[2, 3, 6, 7], 7, &[&[2, 2, 3], &[7]]),
            (&[2, 3, 5], 7, &[&[2, 2, 3], &[2, 5]]),
            (&[2], 1, &[]),
            (&[2, 3, 5], 8, &[&[2, 2, 2, 2], &[2, 3, 3], &[3, 5]]),
        ];
        for &(candidates, target, want) in cases {
            assert_eq!(
                sorted(Solution::combination_sum(candidates.to_vec(), target)),
                owned(want),
                "{candidates:?} target={target}"
            );
        }
    }

    #[test]
    fn subsets() {
        // same cases as Test_subsets in go/dsa/backtracking/backtracking_test.go
        let cases: &[(&[i32], Lists)] = &[
            (
                &[1, 2, 3],
                &[&[1, 2, 3], &[1, 2], &[1, 3], &[1], &[2, 3], &[2], &[3], &[]],
            ),
            (&[0], &[&[0], &[]]),
        ];
        for &(nums, want) in cases {
            assert_eq!(
                sorted(Solution::subsets(nums.to_vec())),
                owned(want),
                "{nums:?}"
            );
        }
    }

    #[test]
    fn subsets_with_dup() {
        // same cases as Test_subsetsWithDup in go/dsa/backtracking/backtracking_test.go,
        // then duplicates out of order
        let cases: &[(&[i32], Lists)] = &[
            (&[1, 2, 2], &[&[], &[1], &[1, 2], &[1, 2, 2], &[2], &[2, 2]]),
            (
                &[1, 2, 3],
                &[&[], &[1], &[1, 2], &[1, 2, 3], &[1, 3], &[2], &[2, 3], &[3]],
            ),
            (&[2, 2, 2], &[&[], &[2], &[2, 2], &[2, 2, 2]]),
            (&[5], &[&[], &[5]]),
            (&[3, 3], &[&[], &[3], &[3, 3]]),
            (&[2, 1, 2], &[&[], &[1], &[1, 2], &[1, 2, 2], &[2], &[2, 2]]),
        ];
        for &(nums, want) in cases {
            assert_eq!(
                sorted(Solution::subsets_with_dup(nums.to_vec())),
                owned(want),
                "{nums:?}"
            );
        }
    }

    #[test]
    fn letter_combinations() {
        // same cases as Test_letterCombinations in go/dsa/backtracking/backtracking_test.go;
        // the order is fixed, so these compare exactly
        let cases: &[(&str, &[&str])] = &[
            (
                "23",
                &["ad", "ae", "af", "bd", "be", "bf", "cd", "ce", "cf"],
            ),
            ("2", &["a", "b", "c"]),
            ("", &[]),
            ("7", &["p", "q", "r", "s"]),
        ];
        for &(digits, want) in cases {
            assert_eq!(
                Solution::letter_combinations(digits.to_string()),
                want,
                "{digits:?}"
            );
            assert_eq!(
                Solution::letter_combinations_backtrack(digits.to_string()),
                want,
                "backtrack {digits:?}"
            );
        }
        // two four-letter keys
        let want: Vec<String> = "pqrs"
            .chars()
            .flat_map(|a| "wxyz".chars().map(move |b| format!("{a}{b}")))
            .collect();
        assert_eq!(Solution::letter_combinations("79".to_string()), want);
        assert_eq!(
            Solution::letter_combinations_backtrack("79".to_string()),
            want
        );
    }

    #[test]
    fn max_unique_split() {
        // same cases as Test_maxUniqueSplit in go/dsa/backtracking/backtracking_test.go
        let cases: &[(&str, i32)] = &[
            ("ababccc", 5),
            ("aba", 2),
            ("aa", 1),
            ("a", 1),
            ("abcd", 4),
            ("wwwzfvedwfvhsww", 11),
            ("abcabcabc", 6),
            ("aaaaaaaaaaaaaaaa", 5), // lengths 1+2+3+4+6 = 16
        ];
        for &(s, want) in cases {
            assert_eq!(Solution::max_unique_split(s.to_string()), want, "{s:?}");
        }
    }
}
