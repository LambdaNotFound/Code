//! LeetCode stack problems: evaluate reverse Polish notation, backspace
//! string compare, asteroid collision, remove all adjacent duplicates in
//! string II, decode string

pub struct Solution;

impl Solution {
    /**
     * 150. Evaluate Reverse Polish Notation
     *
     * Evaluate an arithmetic expression in postfix order, where each operator
     * follows its two operands. Division truncates toward zero.
     *
     * Push each number. An operator pops its right operand, then its left,
     * and pushes the result, so the stack holds the values of the
     * subexpressions still waiting for an operator.
     *
     * Time: O(n)
     * Space: O(n)
     * translated from go/dsa/stack/stack.go
     */
    pub fn eval_rpn(tokens: Vec<String>) -> i32 {
        let mut stack: Vec<i32> = Vec::new();
        for token in &tokens {
            if let Ok(val) = token.parse::<i32>() {
                stack.push(val);
                continue;
            }

            // pop two operands — right before left
            let right = stack.pop().unwrap();
            let left = stack.pop().unwrap();
            stack.push(match token.as_str() {
                "+" => left + right,
                "-" => left - right,
                "*" => left * right,
                _ => left / right, // truncates toward zero, like Go's /
            });
        }
        stack[0]
    }

    /**
     * 844. Backspace String Compare
     *
     * Return whether s and t are equal once typed into an editor where '#'
     * is a backspace (a backspace on empty text does nothing).
     *
     * Type each string onto a stack: a letter is pushed, a '#' pops if it
     * can. Compare what is left.
     *
     * Time: O(n + m)
     * Space: O(n + m)
     * translated from go/dsa/stack/stack.go
     */
    pub fn backspace_compare(s: String, t: String) -> bool {
        fn process(text: &str) -> Vec<u8> {
            let mut stack = Vec::with_capacity(text.len());
            for c in text.bytes() {
                if c == b'#' {
                    stack.pop(); // popping an empty stack does nothing
                } else {
                    stack.push(c);
                }
            }
            stack
        }

        process(&s) == process(&t)
    }

    // Follow-up, O(1) space: walk both strings from the end. Each '#' adds one
    // to a skip count and each letter spends one, so the next letter that
    // survives is found without building the text. Compare the survivors in
    // pairs; the strings are equal when both run out together. Indices count
    // one past the letter, so 0 means none is left.
    // Time: O(n + m)
    // Space: O(1)
    pub fn backspace_compare_two_pointers(s: String, t: String) -> bool {
        // one past the last letter before end that no '#' deletes, or 0
        fn next_kept(text: &[u8], mut end: usize) -> usize {
            let mut skip = 0;
            while end > 0 {
                if text[end - 1] == b'#' {
                    skip += 1;
                } else if skip > 0 {
                    skip -= 1;
                } else {
                    break;
                }
                end -= 1;
            }
            end
        }

        let (s, t) = (s.as_bytes(), t.as_bytes());
        let (mut i, mut j) = (s.len(), t.len());
        loop {
            (i, j) = (next_kept(s, i), next_kept(t, j));
            if i == 0 || j == 0 {
                return i == 0 && j == 0;
            }
            if s[i - 1] != t[j - 1] {
                return false;
            }
            i -= 1;
            j -= 1;
        }
    }

    /**
     * 735. Asteroid Collision
     *
     * Asteroids move along a line, positive ones right and negative ones
     * left, all at the same speed. When two meet, the smaller explodes, and
     * equal sizes both explode. Return the asteroids left after every
     * collision.
     *
     * Only a right-mover followed by a left-mover can meet. Keep the
     * survivors so far on a stack. A new left-mover fights the right-movers
     * on top until it dies or none is left; anything else is pushed.
     *
     * Time: O(n), each asteroid is pushed and popped at most once
     * Space: O(n)
     * translated from go/dsa/stack/stack.go
     */
    pub fn asteroid_collision(asteroids: Vec<i32>) -> Vec<i32> {
        let mut st: Vec<i32> = Vec::new();
        for asteroid in asteroids {
            let mut alive = true;
            while alive
                && asteroid < 0
                && let Some(&top) = st.last()
                && top > 0
            {
                if top < -asteroid {
                    // asteroid wins, pop and keep fighting
                    st.pop();
                } else if top == -asteroid {
                    // mutual destruction
                    st.pop();
                    alive = false;
                } else {
                    // top wins, asteroid dies
                    alive = false;
                }
            }
            if alive {
                st.push(asteroid);
            }
        }
        st
    }

    /**
     * 1209. Remove All Adjacent Duplicates in String II
     *
     * Repeatedly remove k adjacent equal letters from s until no such run is
     * left, and return the result.
     *
     * Keep a stack of (letter, run length). A letter equal to the top's
     * lengthens that run; any other letter starts a new one. A run that
     * reaches k is popped, which lets the runs on either side of it meet, as
     * removing it from s would.
     *
     * Time: O(n)
     * Space: O(n)
     * translated from go/dsa/stack/stack.go
     */
    pub fn remove_duplicates(s: String, k: i32) -> String {
        let k = k as usize;
        let mut stk: Vec<(u8, usize)> = Vec::new();
        for c in s.bytes() {
            match stk.last_mut() {
                Some((val, freq)) if *val == c => *freq += 1,
                _ => stk.push((c, 1)),
            }

            // pop immediately when freq reaches k
            if stk.last().unwrap().1 == k {
                stk.pop();
            }
        }

        let mut out = String::with_capacity(s.len());
        for (val, freq) in stk {
            out.extend(std::iter::repeat_n(val as char, freq));
        }
        out
    }

    // remove_duplicates_rescan pushes each letter, then checks whether the
    // last k letters on the stack are equal and drops them if so.
    // Time: O(n·k): on "a"×(k-1) + "b" repeated, each new 'a' rescans the
    // earlier a's in its window
    // Space: O(n)
    pub fn remove_duplicates_rescan(s: String, k: i32) -> String {
        let k = k as usize;
        let mut stack: Vec<u8> = Vec::with_capacity(s.len());
        for c in s.bytes() {
            stack.push(c); // must push first, ("aaaa", 2) => ""
            if stack.len() >= k {
                let mut i = stack.len() - k;
                // check if last k letters on the stack are the same
                while i < stack.len() && stack[i] == c {
                    i += 1;
                }
                if i == stack.len() {
                    stack.truncate(stack.len() - k);
                }
            }
        }
        String::from_utf8(stack).unwrap()
    }

    /**
     * 394. Decode String
     *
     * Expand an encoding where k[text] stands for text repeated k times;
     * groups can nest.
     *
     * Input: s = "3[a]2[bc]"
     * Output: "aaabcbc"
     *
     * Input: s = "3[a2[c]]"
     * Output: "accaccacc"
     *
     * Input: s = "2[abc]3[cd]ef"
     * Output: "abcabccdcdcdef"
     *
     * Push every character but ']' as a one-letter string. A ']' pops back
     * to its '[' to collect the group's text, pops the digits before that
     * for k, and pushes the text repeated k times as one piece, so the group
     * around it treats it like a letter.
     *
     * Time: O(|s|·L), L the output length: over the whole run at most 2|s|
     * pieces are popped, and each costs a copy of at most L characters
     * Space: O(L)
     * translated from go/dsa/stack/stack.go
     */
    pub fn decode_string(s: String) -> String {
        // stack stores either string segments or digits
        let mut stack: Vec<String> = Vec::new();

        for c in s.chars() {
            if c != ']' {
                stack.push(c.to_string());
                continue;
            }

            // pop until '[' to get the substring
            let mut substr = String::new();
            while let Some(top) = stack.pop()
                && top != "["
            {
                substr = top + &substr;
            }

            // pop digits to get the repeat count; a piece is a digit only as
            // a single digit character
            let mut k = String::new();
            while let Some(top) = stack.last()
                && matches!(top.as_bytes(), [b'0'..=b'9'])
            {
                k = stack.pop().unwrap() + &k;
            }
            let num: usize = k.parse().unwrap();

            // push expanded string back onto stack
            stack.push(substr.repeat(num));
        }

        stack.concat()
    }
}

/**
 * Tests: Go's cases from go/dsa/stack/stack_test.go, checks against brute
 * force, and LeetCode's largest inputs. Rng is shared with the folder's
 * other test modules.
 */
#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    fn s(text: &str) -> String {
        text.to_string()
    }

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

        /// a string of lo..=hi bytes drawn from alphabet
        pub(crate) fn string(&mut self, lo: i64, hi: i64, alphabet: &str) -> String {
            let n = self.between(lo, hi);
            let alphabet = alphabet.as_bytes();
            (0..n)
                .map(|_| alphabet[self.below(alphabet.len() as u64) as usize] as char)
                .collect()
        }
    }

    #[test]
    fn eval_rpn() {
        let cases: &[(&[&str], i32)] = &[
            (&["2", "1", "+", "3", "*"], 9),
            (&["4", "13", "5", "/", "+"], 6),
            (
                &[
                    "10", "6", "9", "3", "+", "-11", "*", "/", "*", "17", "+", "5", "+",
                ],
                22,
            ),
            (&["3", "4", "-"], -1),
            (&["-3", "4", "*"], -12),
            (&["4", "3", "/"], 1),
            (&["-7", "3", "/"], -2),
            (&["7", "-3", "/"], -2),
            (&["42"], 42),
        ];
        for &(tokens, want) in cases {
            let tokens = tokens.iter().map(|t| s(t)).collect();
            assert_eq!(Solution::eval_rpn(tokens), want);
        }
    }

    type Compare = fn(String, String) -> bool;
    const BACKSPACE: [(&str, Compare); 2] = [
        ("stack", Solution::backspace_compare),
        ("two_pointers", Solution::backspace_compare_two_pointers),
    ];

    #[test]
    fn backspace_compare() {
        let cases = [
            ("ab#c", "ad#c", true),
            ("ab##", "c#d#", true),
            ("a#c", "b", false),
            ("###", "##", true),
            ("abc", "abc", true),
            ("abc", "def", false),
            ("#a", "a", true),
            ("a##b", "#b", true),
            ("ab", "b", false),
            ("a#", "b", false),
        ];
        for (a, b, want) in cases {
            for (name, f) in BACKSPACE {
                assert_eq!(f(s(a), s(b)), want, "{name} {a:?} {b:?}");
            }
        }
    }

    #[test]
    fn asteroid_collision() {
        let cases: &[(&[i32], &[i32])] = &[
            (&[5, 10, -5], &[5, 10]),
            (&[8, -8], &[]),
            (&[10, 2, -5], &[10]),
            (&[1, 2, 3], &[1, 2, 3]),
            (&[-1, -2, -3], &[-1, -2, -3]),
            (&[-2, -1, 1, 2], &[-2, -1, 1, 2]),
            (&[1, -2, 2, -1], &[-2, 2]),
            (&[-5, 5], &[-5, 5]),
        ];
        for &(asteroids, want) in cases {
            assert_eq!(
                Solution::asteroid_collision(asteroids.to_vec()),
                want,
                "{asteroids:?}"
            );
        }
    }

    type Remove = fn(String, i32) -> String;
    const REMOVE: [(&str, Remove); 2] = [
        ("count_stack", Solution::remove_duplicates),
        ("rescan", Solution::remove_duplicates_rescan),
    ];

    #[test]
    fn remove_duplicates() {
        let cases = [
            ("abcd", 2, "abcd"),
            ("deeedbbcccbdaa", 3, "aa"),
            ("pbbcggttciiippooaais", 2, "ps"),
            ("abc", 3, "abc"),
            ("aaa", 3, ""),
            ("aaabbbccc", 3, ""),
            ("aaaaa", 2, "a"),
            ("abbbaac", 3, "c"),
        ];
        for (text, k, want) in cases {
            for (name, f) in REMOVE {
                assert_eq!(f(s(text), k), want, "{name} {text:?} k={k}");
            }
        }
    }

    #[test]
    fn decode_string() {
        let cases = [
            ("3[a]2[bc]", "aaabcbc"),
            ("3[a2[c]]", "accaccacc"),
            ("2[abc]3[cd]ef", "abcabccdcdcdef"),
            ("1[a]", "a"),
            ("1[abc]", "abc"),
            ("10[a]", "aaaaaaaaaa"),
            ("2[3[a]]", "aaaaaa"),
            ("2[3[2[a]]]", "aaaaaaaaaaaa"),
            ("2[a3[b]]", "abbbabbb"),
            ("2[a]3[b]", "aabbb"),
            ("1[a]2[b]3[c]", "abbccc"),
            ("x2[y]z", "xyyz"),
            ("abc", "abc"),
            ("a2[b]c3[d]e", "abbcddde"),
            ("2[ab]", "abab"),
            ("2[a2[bc]]", "abcbcabcbc"),
        ];
        for (text, want) in cases {
            assert_eq!(Solution::decode_string(s(text)), want, "{text:?}");
        }
    }

    // ---- brute-force oracles ----

    /// A random expression tree, as (value, RPN tokens). The value is None
    /// for a division by zero or a value outside 32 bits, which LeetCode's
    /// inputs never have.
    fn rpn_case(rng: &mut Rng, depth: u32) -> (Option<i64>, Vec<String>) {
        if depth == 0 || rng.below(3) == 0 {
            let v = rng.between(-200, 200);
            return (Some(v), vec![v.to_string()]);
        }
        let op = ["+", "-", "*", "/"][rng.below(4) as usize];
        let (a, mut tokens) = rpn_case(rng, depth - 1);
        let (b, right) = rpn_case(rng, depth - 1);
        tokens.extend(right);
        tokens.push(op.to_string());
        let v = match (a, b, op) {
            (Some(a), Some(b), "+") => Some(a + b),
            (Some(a), Some(b), "-") => Some(a - b),
            (Some(a), Some(b), "*") => Some(a * b),
            (Some(a), Some(b), "/") if b != 0 => {
                let q = a.abs() / b.abs();
                Some(if (a < 0) == (b < 0) { q } else { -q })
            }
            _ => None,
        };
        (v.filter(|v| i32::try_from(*v).is_ok()), tokens)
    }

    /// deletes the first '#' and the letter before it until none is left
    fn typed_brute(text: &str) -> String {
        let mut text = text.to_string();
        while let Some(i) = text.find('#') {
            text.replace_range(i.saturating_sub(1)..=i, "");
        }
        text
    }

    /// resolves the first meeting pair until there is none
    fn asteroid_brute(asteroids: &[i32]) -> Vec<i32> {
        let mut a = asteroids.to_vec();
        while let Some(i) = (0..a.len().saturating_sub(1)).find(|&i| a[i] > 0 && a[i + 1] < 0) {
            match a[i].cmp(&-a[i + 1]) {
                std::cmp::Ordering::Greater => {
                    a.remove(i + 1);
                }
                std::cmp::Ordering::Less => {
                    a.remove(i);
                }
                std::cmp::Ordering::Equal => {
                    a.drain(i..i + 2);
                }
            }
        }
        a
    }

    /// deletes the first run of k equal letters until there is none
    fn remove_duplicates_brute(text: &str, k: usize) -> String {
        let mut b = text.as_bytes().to_vec();
        while let Some(i) =
            (0..(b.len() + 1).saturating_sub(k)).find(|&i| b[i..i + k].iter().all(|&c| c == b[i]))
        {
            b.drain(i..i + k);
        }
        String::from_utf8(b).unwrap()
    }

    /// expands an innermost group, one holding no bracket, until none is left
    fn decode_brute(text: &str) -> String {
        let mut text = text.to_string();
        while let Some(close) = text.find(']') {
            let open = text[..close].rfind('[').unwrap();
            let digits = text[..open].len()
                - text[..open]
                    .bytes()
                    .rev()
                    .take_while(u8::is_ascii_digit)
                    .count();
            let k: usize = text[digits..open].parse().unwrap();
            let expanded = text[open + 1..close].repeat(k);
            text.replace_range(digits..=close, &expanded);
        }
        text
    }

    fn encode(rng: &mut Rng, depth: u32) -> String {
        let mut out = String::new();
        for _ in 0..rng.between(1, 3) {
            if depth > 0 && rng.below(2) == 0 {
                out += &format!("{}[{}]", rng.between(1, 12), encode(rng, depth - 1));
            } else {
                out.push(b"xyz"[rng.below(3) as usize] as char);
            }
        }
        out
    }

    #[test]
    fn stack_matches_brute() {
        let mut rng = Rng(0x9E37_79B9_7F4A_7C15);
        for _ in 0..2000 {
            let (value, tokens) = rpn_case(&mut rng, 4);
            if let Some(v) = value {
                assert_eq!(Solution::eval_rpn(tokens.clone()) as i64, v, "{tokens:?}");
            }

            let (a, b) = (rng.string(1, 10, "ab#"), rng.string(1, 10, "ab#"));
            let want = typed_brute(&a) == typed_brute(&b);
            for (name, f) in BACKSPACE {
                assert_eq!(f(a.clone(), b.clone()), want, "{name} {a:?} {b:?}");
            }

            let n = rng.between(2, 10);
            let asteroids: Vec<i32> = (0..n)
                .map(|_| rng.between(1, 5) as i32 * if rng.below(2) == 0 { 1 } else { -1 })
                .collect();
            assert_eq!(
                Solution::asteroid_collision(asteroids.clone()),
                asteroid_brute(&asteroids),
                "{asteroids:?}"
            );

            let k = rng.between(2, 4) as i32;
            let d = rng.string(1, 15, "abc");
            let want = remove_duplicates_brute(&d, k as usize);
            for (name, f) in REMOVE {
                assert_eq!(f(d.clone(), k), want, "{name} {d:?} k={k}");
            }

            let e = encode(&mut rng, 3);
            if e.len() <= 30 {
                assert_eq!(
                    Solution::decode_string(e.clone()),
                    decode_brute(&e),
                    "{e:?}"
                );
            }
        }
    }

    #[test]
    fn stack_large_inputs() {
        // 150: 10^4 tokens, once as a chain and once with every number
        // pushed first
        let mut chain = vec![s("1")];
        for _ in 0..4999 {
            chain.extend([s("1"), s("+")]);
        }
        assert_eq!(Solution::eval_rpn(chain), 5000);
        let mut deep = vec![s("1"); 5000];
        deep.extend(std::iter::repeat_n(s("+"), 4999));
        assert_eq!(Solution::eval_rpn(deep), 5000);

        // 735: 10^4 asteroids, the last one destroys the rest
        let mut asteroids: Vec<i32> = (0..9999).map(|i| 1 + i % 999).collect();
        asteroids.push(-1000);
        assert_eq!(Solution::asteroid_collision(asteroids), [-1000]);

        // 1209 at n = 10^5, k = 10^4: no run reaches k. The rescan version
        // is O(n·k) on this shape, so it runs it with k = 100
        let no_run = ("a".repeat(9999) + "b").repeat(10);
        assert_eq!(Solution::remove_duplicates(no_run.clone(), 10000), no_run);
        let short_runs = ("a".repeat(99) + "b").repeat(1000);
        assert_eq!(
            Solution::remove_duplicates_rescan(short_runs.clone(), 100),
            short_runs
        );
        let half = "ab".repeat(25000);
        let palindrome = half.clone() + &half.chars().rev().collect::<String>();
        for (name, f) in REMOVE {
            // a palindrome with no adjacent pair cascades to nothing with k = 2
            assert_eq!(f(palindrome.clone(), 2), "", "{name}");
            assert_eq!(f("a".repeat(100000), 10000), "", "{name}");
        }

        // 394: the output limit, 10^5, from 11 characters
        assert_eq!(Solution::decode_string(s("300[300[a]]")), "a".repeat(90000));
        assert_eq!(
            Solution::decode_string(s("2[2[2[2[2[2[2[2[ab]]]]]]]]")),
            "ab".repeat(256)
        );
    }
}
