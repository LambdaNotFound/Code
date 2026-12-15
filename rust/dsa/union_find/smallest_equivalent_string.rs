//! LeetCode 1061. Lexicographically Smallest Equivalent String

pub struct Solution;

impl Solution {
    /**
     * 1061. Lexicographically Smallest Equivalent String
     *
     * Input: s1 = "parker", s2 = "morris", baseStr = "parser"
     * Output: "makkek"
     *
     * Union find over the 26 letters: each pair (s1[i], s2[i]) joins two
     * letters' classes, and union makes the smaller root the root, so find
     * returns the smallest letter in a class. Map each letter of baseStr
     * through find.
     *
     * Time: O(n + m), n = len(s1), m = len(baseStr)
     * Space: O(1), 26 letters
     * translated from go/dsa/union_find/smallest_equivalent_string.go
     */
    pub fn smallest_equivalent_string(s1: String, s2: String, base_str: String) -> String {
        // find returns the lexicographically smallest char in ch's class
        fn find(parent: &mut [usize; 26], ch: usize) -> usize {
            if parent[ch] != ch {
                parent[ch] = find(parent, parent[ch]); // path compression
            }
            parent[ch]
        }

        // parent[ch] = representative character of ch's equivalence class
        let mut parent: [usize; 26] = std::array::from_fn(|i| i);

        // union merges two equivalence classes, smaller char becomes root
        for (a, b) in s1.bytes().zip(s2.bytes()) {
            let (root1, root2) = (
                find(&mut parent, (a - b'a') as usize),
                find(&mut parent, (b - b'a') as usize),
            );
            let smaller = root1.min(root2);
            parent[root1] = smaller;
            parent[root2] = smaller;
        }

        // replace each char in base_str with smallest equivalent char
        base_str
            .bytes()
            .map(|ch| (b'a' + find(&mut parent, (ch - b'a') as usize) as u8) as char)
            .collect()
    }
}

/**
 * Tests: the Go cases, a BFS over the letters on random pairs, and
 * LeetCode's largest input.
 */
#[cfg(test)]
mod tests {
    use super::Solution;
    use crate::union_find::union_find::tests::Rng;

    /// Closes the pairs into classes with a BFS over the 26 letters and
    /// maps each letter to the smallest in its class.
    fn smallest_equivalent_brute(s1: &str, s2: &str, base: &str) -> String {
        let mut adj = vec![Vec::new(); 26];
        for (a, b) in s1.bytes().zip(s2.bytes()) {
            adj[(a - b'a') as usize].push((b - b'a') as usize);
            adj[(b - b'a') as usize].push((a - b'a') as usize);
        }
        let smallest: Vec<u8> = (0..26)
            .map(|start| {
                let (mut seen, mut stack, mut low) = (vec![false; 26], vec![start], start);
                seen[start] = true;
                while let Some(c) = stack.pop() {
                    low = low.min(c);
                    for &d in &adj[c] {
                        if !seen[d] {
                            seen[d] = true;
                            stack.push(d);
                        }
                    }
                }
                b'a' + low as u8
            })
            .collect();
        base.bytes()
            .map(|c| smallest[(c - b'a') as usize] as char)
            .collect()
    }

    #[test]
    fn smallest_equivalent_string() {
        // same cases as Test_smallestEquivalentString in go/dsa/union_find/union_find_test.go
        let cases = [
            ("parker", "morris", "parser", "makkek"),
            ("hello", "world", "hold", "hdld"),
            ("a", "b", "b", "a"),
            ("a", "a", "a", "a"),
            ("ab", "bc", "abc", "aaa"),
            ("a", "b", "c", "c"),
            ("abc", "bca", "xyz", "xyz"),
        ];
        for (s1, s2, base, want) in cases {
            let got = Solution::smallest_equivalent_string(s1.into(), s2.into(), base.into());
            assert_eq!(got, want, "{s1} {s2} {base}");
        }
    }

    #[test]
    fn smallest_equivalent_string_matches_brute() {
        let mut rng = Rng(0xBB67_AE85_84CA_A73B);
        for _ in 0..3000 {
            let m = rng.between(1, 6) as usize;
            let (s1, s2) = (rng.letters(m, b"abcdef"), rng.letters(m, b"abcdef"));
            let len = rng.between(1, 6) as usize;
            let base = rng.letters(len, b"abcdefg");
            let want = smallest_equivalent_brute(&s1, &s2, &base);
            let got = Solution::smallest_equivalent_string(s1.clone(), s2.clone(), base.clone());
            assert_eq!(got, want, "{s1} {s2} {base}");
        }
    }

    #[test]
    fn smallest_equivalent_string_large_inputs() {
        // LeetCode's limits: strings of 1000 letters
        let mut rng = Rng(0x3C6E_F372_FE94_F82B);
        let alphabet = b"abcdefghijklmnopqrstuvwxyz";
        let (s1, s2, base) = (
            rng.letters(1000, alphabet),
            rng.letters(1000, alphabet),
            rng.letters(1000, alphabet),
        );
        let want = smallest_equivalent_brute(&s1, &s2, &base);
        assert_eq!(Solution::smallest_equivalent_string(s1, s2, base), want);
    }
}
