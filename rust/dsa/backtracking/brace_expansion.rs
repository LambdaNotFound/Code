pub struct Solution;

impl Solution {
    /**
     * 1087. Brace Expansion
     *
     * If s = "a{b,c}", the first position must be 'a',
     *     but the second position can be either 'b' or 'c'. This produces the words ["ab", "ac"]
     * If s = "{a,b}c{d,e}", you can form: ["acd", "ace", "bcd", "bce"]
     *
     * Parse s into one sorted list of options per position, then backtrack
     * over the positions. Every word has the same length and each position's
     * options are sorted, so the words come out in lexicographic order with
     * no final sort. Time: O(P × k) for P words of length k, Space: O(P × k)
     * translated from go/dsa/backtracking/brace_expansion.go
     */
    pub fn expand(s: String) -> Vec<String> {
        let bytes = s.as_bytes();
        let mut candidates: Vec<Vec<u8>> = Vec::new();
        let mut i = 0;
        while i < bytes.len() {
            if bytes[i] == b'{' {
                let close = i + s[i..].find('}').expect("every '{' has a '}'");
                let mut options: Vec<u8> = bytes[i + 1..close]
                    .iter()
                    .copied()
                    .filter(|&b| b != b',')
                    .collect();
                options.sort_unstable(); // sorted options make the DFS emit words in order
                candidates.push(options);
                i = close + 1;
            } else {
                candidates.push(vec![bytes[i]]);
                i += 1;
            }
        }

        fn backtrack(candidates: &[Vec<u8>], word: &mut Vec<u8>, res: &mut Vec<String>) {
            let Some((options, rest)) = candidates.split_first() else {
                // input is ASCII letters, so the bytes are valid UTF-8
                res.push(String::from_utf8(word.clone()).expect("ASCII input"));
                return;
            };
            for &option in options {
                word.push(option);
                backtrack(rest, word, res);
                word.pop();
            }
        }

        let mut res = Vec::new();
        backtrack(
            &candidates,
            &mut Vec::with_capacity(candidates.len()),
            &mut res,
        );
        res
    }
}

#[cfg(test)]
mod tests {
    use super::Solution;

    #[test]
    fn expand() {
        // same cases as Test_expand in go/dsa/backtracking/brace_expansion_test.go;
        // the order is part of the answer, so these compare exactly
        let cases: &[(&str, &[&str])] = &[
            ("{a,b}c{d,e}f", &["acdf", "acef", "bcdf", "bcef"]),
            ("abcd", &["abcd"]),
            ("a", &["a"]),
            ("{a,b,c}", &["a", "b", "c"]),
            ("{c,a,b}", &["a", "b", "c"]),
            ("{a,b}{c,d}", &["ac", "ad", "bc", "bd"]),
            (
                "{a,b,c}{d,e}{f,g}",
                &[
                    "adf", "adg", "aef", "aeg", "bdf", "bdg", "bef", "beg", "cdf", "cdg", "cef",
                    "ceg",
                ],
            ),
            ("{a,b,c}d{e,f}", &["ade", "adf", "bde", "bdf", "cde", "cdf"]),
            ("{b,a}x{d,c}", &["axc", "axd", "bxc", "bxd"]),
            ("xyz", &["xyz"]),
        ];
        for &(s, want) in cases {
            assert_eq!(Solution::expand(s.to_string()), want, "{s:?}");
        }
    }
}
