//! LeetCode parentheses problems: longest valid parentheses, minimum
//! remove to make valid parentheses, minimum add to make parentheses valid,
//! valid parentheses

pub struct Solution;

impl Solution {
    /**
     * 32. Longest Valid Parentheses
     *
     * Return the length of the longest well-formed substring of s, which
     * holds only '(' and ')'.
     *
     * Three ways: a stack of indices (here), then DP and two counter passes
     * below.
     *
     * The stack holds the indices of the '(' not yet matched, above the
     * index of the last place no valid run can cross (-1 at the start). A ')'
     * pops. If that empties the stack, the ')' had no partner and becomes the
     * new boundary; otherwise the run ending here starts just after the top.
     *
     * Time: O(n)
     * Space: O(n)
     * translated from go/dsa/stack/parentheses.go
     */
    pub fn longest_valid_parentheses(s: String) -> i32 {
        let mut stack: Vec<i32> = vec![-1]; // boundary: track the invalid indices
        let mut res = 0;

        for (i, c) in s.bytes().enumerate() {
            let i = i as i32;
            if c == b'(' {
                stack.push(i); // push index of '('
            } else {
                stack.pop(); // pop the matching '(' or the boundary

                match stack.last() {
                    None => stack.push(i),                // new boundary: unmatched ')'
                    Some(&top) => res = res.max(i - top), // valid length
                }
            }
        }
        res
    }

    // DP: dp[i] is the length of the longest valid run ending at i, 0 unless
    // s[i] == ')'.
    //
    // Case 1: s[i-1] == '('   → direct match "()"
    //         dp[i] = dp[i-2] + 2
    //
    // Case 2: s[i-1] == ')'   → previous char closes its own group "))"
    //     need to check if char BEFORE that group matches
    //     j = i - dp[i-1] - 1
    //     if s[j] == '(' :
    //         dp[i] = dp[i-1] + 2 + dp[j-1]
    //
    // Time: O(n)
    // Space: O(n)
    pub fn longest_valid_parentheses_dp(s: String) -> i32 {
        let s = s.as_bytes();
        let mut dp = vec![0usize; s.len()];
        let mut res = 0;

        for i in 1..s.len() {
            if s[i] == b')' {
                if s[i - 1] == b'(' {
                    // case 1: direct "()" match
                    dp[i] = if i >= 2 { dp[i - 2] } else { 0 } + 2;
                } else if s[i - 1] == b')' {
                    // case 2: ends with "))" — look before inner group;
                    // checked_sub stands in for Go's j >= 0
                    if let Some(j) = i.checked_sub(dp[i - 1] + 1)
                        && s[j] == b'('
                    {
                        dp[i] = dp[i - 1] + 2 + if j > 0 { dp[j - 1] } else { 0 };
                    }
                }
                res = res.max(dp[i]);
            }
        }
        res as i32
    }

    // Two pointers: count '(' and ')'; a run is valid when the counts are
    // equal. Left to right resets on an unmatched ')', but never sees the
    // counts equal inside "(()", so a second pass right to left, resetting on
    // an unmatched '(', finds it.
    // Time: O(n)
    // Space: O(1)
    pub fn longest_valid_parentheses_two_pointers(s: String) -> i32 {
        let mut res = 0;

        // pass 1: left → right
        let (mut opens, mut closes) = (0, 0);
        for c in s.bytes() {
            if c == b'(' {
                opens += 1;
            } else {
                closes += 1;
            }
            if opens == closes {
                res = res.max(2 * closes);
            } else if closes > opens {
                (opens, closes) = (0, 0); // unmatched ')' — reset
            }
        }

        // pass 2: right → left
        (opens, closes) = (0, 0);
        for c in s.bytes().rev() {
            if c == b'(' {
                opens += 1;
            } else {
                closes += 1;
            }
            if opens == closes {
                res = res.max(2 * opens);
            } else if opens > closes {
                (opens, closes) = (0, 0); // unmatched '(' — reset
            }
        }

        res
    }

    /**
     * 1249. Minimum Remove to Make Valid Parentheses
     *
     * Remove as few '(' and ')' as possible from s, which also holds
     * letters, so that its parentheses are balanced; return any such result.
     *
     * Match left to right with a stack of the indices of open '('. A ')'
     * with nothing to match is marked for removal at once, and the '(' still
     * on the stack at the end are marked too. Every unmatched parenthesis has
     * to go, and removing only those leaves the rest balanced. s holds no
     * '*', so '*' can mark a removal.
     *
     * Time: O(n)
     * Space: O(n)
     * translated from go/dsa/stack/parentheses.go
     */
    pub fn min_remove_to_make_valid(s: String) -> String {
        let mut stack: Vec<usize> = Vec::new();
        let mut chars = s.into_bytes();

        // first pass: track indices of '(' and mark ')' for removal
        for (i, c) in chars.iter_mut().enumerate() {
            match *c {
                b'(' => stack.push(i),
                b')' if stack.pop().is_none() => *c = b'*', // mark ')' for removal
                _ => {}
            }
        }

        // mark remaining '(' for removal
        for index in stack {
            chars[index] = b'*';
        }

        chars.retain(|&c| c != b'*');
        String::from_utf8(chars).unwrap()
    }

    /**
     * 921. Minimum Add to Make Parentheses Valid
     *
     * Return the fewest '(' or ')' to insert so that s is balanced.
     *
     * "()))((" => 4
     *
     * A stack would only ever hold '(', so a counter stands in for it. A ')'
     * uses up an open '(' if there is one; otherwise it needs a '(' inserted.
     * Each '(' still open at the end needs a ')'.
     *
     * Time: O(n)
     * Space: O(1)
     * translated from go/dsa/stack/parentheses.go
     */
    pub fn min_add_to_make_valid(s: String) -> i32 {
        let mut unmatched_open = 0; // '(' seen with no matching ')' yet
        let mut unmatched_close = 0; // ')' seen with no matching '(' available

        for c in s.bytes() {
            if c == b'(' {
                unmatched_open += 1;
            } else if c == b')' {
                if unmatched_open > 0 {
                    unmatched_open -= 1; // matched with a prior '('
                } else {
                    unmatched_close += 1; // no '(' available to match
                }
            }
        }
        // each unmatched '(' needs a ')' added, each unmatched ')' needs a '(' added
        unmatched_open + unmatched_close
    }

    /**
     * 20. Valid Parentheses
     *
     * Return whether every bracket in s, of three kinds, is closed by its own
     * kind in the right order.
     *
     * Push the closer each opener expects. A closer must equal the top, and
     * the string is valid when the stack ends empty.
     *
     * Time: O(n)
     * Space: O(n)
     * translated from go/dsa/stack/parentheses.go
     */
    pub fn is_valid(s: String) -> bool {
        let mut stack: Vec<u8> = Vec::with_capacity(s.len());
        for c in s.bytes() {
            match c {
                b'(' => stack.push(b')'),
                b'[' => stack.push(b']'),
                b'{' => stack.push(b'}'),
                // closing bracket
                _ => {
                    if stack.pop() != Some(c) {
                        return false;
                    }
                }
            }
        }
        stack.is_empty()
    }
}

/**
 * Tests: Go's cases from go/dsa/stack/parentheses_test.go and a few more,
 * checks against brute force, and LeetCode's largest inputs.
 */
#[cfg(test)]
mod tests {
    use super::Solution;
    use crate::stack::stack::tests::Rng;

    type Method = fn(String) -> i32;
    const LONGEST: [(&str, Method); 3] = [
        ("stack", Solution::longest_valid_parentheses),
        ("dp", Solution::longest_valid_parentheses_dp),
        (
            "two_pointers",
            Solution::longest_valid_parentheses_two_pointers,
        ),
    ];

    #[test]
    fn longest_valid_parentheses() {
        // same cases as Test_longestValidParentheses in
        // go/dsa/stack/parentheses_test.go, then extra edge cases
        let cases: &[(&str, &str, i32)] = &[
            ("leetcode_1", "(()", 2),
            ("leetcode_2", ")()())", 4),
            ("empty", "", 0),
            ("all_open", "(((", 0),
            ("all_close", ")))", 0),
            ("full_match", "()()", 4),
            ("nested", "(())", 4),
            ("complex", "()(())", 6),
            ("trailing_open", "()((", 2),
            ("single_pair", "()", 2),
            ("interleaved", "())()(", 2),
            ("middle_run", "(()))())(", 4),
            ("run_after_reset", ")()())()()(", 4),
            ("split_by_open", "()(()", 2),
            ("unmatched_open_left", "(()(((()", 2),
            ("joined_groups", ")(((((()())()()))()(()))(", 22),
        ];
        for &(name, s, expected) in cases {
            for &(method, f) in &LONGEST {
                assert_eq!(f(s.to_string()), expected, "case {name}, {method}");
            }
        }
    }

    #[test]
    fn min_remove_to_make_valid() {
        // same cases as Test_minRemoveToMakeValid in
        // go/dsa/stack/parentheses_test.go
        let cases = [
            ("a(b)c", "a(b)c"),
            ("a)b(c)d", "ab(c)d"),
            ("a(b(c", "abc"),
            (")a(b))c(", "a(b)c"),
            ("(()", "()"),
            ("))((", ""),
            ("(", ""),
            ("abcde", "abcde"),
            ("a((b)c)d)", "a((b)c)d"),
        ];
        for (s, want) in cases {
            assert_eq!(
                Solution::min_remove_to_make_valid(s.to_string()),
                want,
                "{s:?}"
            );
        }
    }

    #[test]
    fn min_add_to_make_valid() {
        // same cases as Test_minAddToMakeValid in
        // go/dsa/stack/parentheses_test.go
        let cases = [
            ("()", 0),
            ("(())", 0),
            ("(", 1),
            (")", 1),
            ("())((", 3),
            ("())", 1),
            ("(((", 3),
            ("((((", 4),
            ("))))", 4),
            ("))((", 4),
            ("()))((", 4),
        ];
        for (s, want) in cases {
            assert_eq!(
                Solution::min_add_to_make_valid(s.to_string()),
                want,
                "{s:?}"
            );
        }
    }

    #[test]
    fn is_valid() {
        // same cases as Test_isValid in go/dsa/stack/parentheses_test.go,
        // plus two
        let cases: &[(&str, &str, bool)] = &[
            ("single_pair", "()", true),
            ("multiple_types", "()[]{}", true),
            ("wrong_order", "(]", false),
            ("nested", "([{}])", true),
            ("only_open", "(((", false),
            ("only_close", ")))", false),
            ("mismatch", "([)]", false),
            ("single_open", "(", false),
            ("close_before_open", "){", false),
            ("extra_close", "())", false),
            ("extra_open", "(()", false),
        ];
        for &(name, s, expected) in cases {
            assert_eq!(Solution::is_valid(s.to_string()), expected, "case {name}");
        }
    }

    // ---- brute-force oracles ----

    /// whether the '(' and ')' in s match; other bytes are ignored
    fn balanced(s: &[u8]) -> bool {
        let mut depth = 0;
        for &c in s {
            match c {
                b'(' => depth += 1,
                b')' => {
                    depth -= 1;
                    if depth < 0 {
                        return false;
                    }
                }
                _ => {}
            }
        }
        depth == 0
    }

    /// checks every even-length substring
    fn longest_valid_brute(s: &str) -> i32 {
        let s = s.as_bytes();
        let mut best = 0;
        for i in 0..s.len() {
            for j in (i + 2..=s.len()).step_by(2) {
                if j - i > best && balanced(&s[i..j]) {
                    best = j - i;
                }
            }
        }
        best as i32
    }

    /// tries every subset of positions to delete. The fewest deletions that
    /// balance s also equal the fewest insertions: each unmatched
    /// parenthesis needs one or the other.
    fn min_removals_brute(s: &str) -> usize {
        let s = s.as_bytes();
        (0u32..1 << s.len())
            .filter_map(|mask| {
                let kept: Vec<u8> = (0..s.len())
                    .filter(|&i| mask >> i & 1 == 0)
                    .map(|i| s[i])
                    .collect();
                balanced(&kept).then_some(mask.count_ones() as usize)
            })
            .min()
            .unwrap()
    }

    fn is_subsequence(sub: &str, s: &str) -> bool {
        let mut it = s.chars();
        sub.chars().all(|c| it.any(|x| x == c))
    }

    /// deletes adjacent matching pairs until none is left
    fn valid_brute(s: &str) -> bool {
        let mut s = s.to_string();
        loop {
            let next = s.replace("()", "").replace("[]", "").replace("{}", "");
            if next == s {
                return s.is_empty();
            }
            s = next;
        }
    }

    #[test]
    fn parentheses_match_brute() {
        let mut rng = Rng(0x2545_F491_4F6C_DD1D);
        for _ in 0..2000 {
            let p = rng.string(0, 14, "()");
            let want = longest_valid_brute(&p);
            for &(method, f) in &LONGEST {
                assert_eq!(f(p.clone()), want, "{method} {p:?}");
            }

            let p = rng.string(1, 10, "()");
            assert_eq!(
                Solution::min_add_to_make_valid(p.clone()) as usize,
                min_removals_brute(&p),
                "{p:?}"
            );

            // 1249: any answer counts if it is a balanced subsequence with
            // the fewest removals
            let q = rng.string(1, 10, "()a");
            let got = Solution::min_remove_to_make_valid(q.clone());
            assert!(
                balanced(got.as_bytes()) && is_subsequence(&got, &q),
                "{q:?} -> {got:?}"
            );
            assert_eq!(
                q.len() - got.len(),
                min_removals_brute(&q),
                "{q:?} -> {got:?}"
            );

            let v = rng.string(1, 10, "()[]{}");
            assert_eq!(Solution::is_valid(v.clone()), valid_brute(&v), "{v:?}");
        }
    }

    #[test]
    fn parentheses_large_inputs() {
        // 32 at 3·10^4
        let cases = [
            ("()".repeat(15000), 30000),
            ("(".repeat(15000) + &")".repeat(15000), 30000),
            ("(".to_string() + &"()".repeat(14999), 29998),
            ("()".repeat(7499) + ")" + &"()".repeat(7500), 15000),
            (")(".repeat(15000), 29998),
            (")".repeat(15000) + &"(".repeat(15000), 0),
        ];
        for (s, want) in &cases {
            for &(method, f) in &LONGEST {
                assert_eq!(f(s.clone()), *want, "{method} len {}", s.len());
            }
        }

        // 1249 at 10^5
        assert_eq!(
            Solution::min_remove_to_make_valid("(a".repeat(50000)),
            "a".repeat(50000)
        );
        assert_eq!(
            Solution::min_remove_to_make_valid(")".repeat(50000) + &"(".repeat(50000)),
            ""
        );
        let nested = "(".repeat(50000) + &")".repeat(50000);
        assert_eq!(Solution::min_remove_to_make_valid(nested.clone()), nested);

        // 921 at 1000
        assert_eq!(
            Solution::min_add_to_make_valid(")".repeat(500) + &"(".repeat(500)),
            1000
        );

        // 20 at 10^4
        let opens = "([{".repeat(1666);
        let closes: String = opens
            .chars()
            .rev()
            .map(|c| match c {
                '(' => ')',
                '[' => ']',
                _ => '}',
            })
            .collect();
        assert!(Solution::is_valid(opens.clone() + &closes));
        assert!(!Solution::is_valid(opens + &closes[1..] + ")"));
    }
}
