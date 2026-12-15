//! LeetCode trie problems: implement trie (prefix tree), design add and
//! search words data structure

/**
 * 208. Implement Trie (Prefix Tree)
 *
 * Implement a trie with insert(word), search(word), which says whether
 * word was inserted, and startsWith(prefix), which says whether any
 * inserted word starts with prefix.
 *
 * Each node maps a letter to the child for that letter and marks whether
 * a word ends there. All three methods walk down from the root a letter
 * at a time: insert creates missing children, search and startsWith stop
 * at the first missing one. search also needs the end-of-word mark at
 * the last node; startsWith needs only the path.
 *
 * Time: O(L) per call, L = len(word)
 * Space: O(total letters inserted)
 * translated from go/dsa/trie/trie.go
 */
#[derive(Default)]
pub struct Trie {
    children: [Option<Box<Trie>>; 26], // LeetCode's words are lowercase letters
    end_of_word: bool,
}

impl Trie {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn insert(&mut self, word: String) {
        let mut node = self;
        for b in word.bytes() {
            node = node.children[(b - b'a') as usize].get_or_insert_with(Box::default);
        }
        node.end_of_word = true;
    }

    pub fn search(&self, word: String) -> bool {
        self.find(&word).is_some_and(|node| node.end_of_word)
    }

    pub fn starts_with(&self, prefix: String) -> bool {
        self.find(&prefix).is_some()
    }

    /// the node at the end of prefix's path, if the path exists
    fn find(&self, prefix: &str) -> Option<&Trie> {
        let mut node = self;
        for b in prefix.bytes() {
            node = node.children[(b - b'a') as usize].as_deref()?;
        }
        Some(node)
    }
}

/**
 * 211. Design Add and Search Words Data Structure
 *
 * bool search(word) Returns true if there is any string in the data structure that matches word or false otherwise.
 * word may contain dots '.' where dots can be matched with any letter.
 *
 * A trie as in 208. A letter follows its one child; a '.' tries the rest
 * of the pattern from every child, recursively, and matches if any does.
 *
 * Time: add_word O(L); search O(L) without dots, O(26^d · L) with d dots
 * (LeetCode allows at most 2)
 * Space: O(total letters added)
 * translated from go/dsa/trie/trie.go
 */
#[derive(Default)]
pub struct WordDictionary {
    children: [Option<Box<WordDictionary>>; 26],
    end_of_word: bool,
}

impl WordDictionary {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add_word(&mut self, word: String) {
        let mut node = self;
        for b in word.bytes() {
            node = node.children[(b - b'a') as usize].get_or_insert_with(Box::default);
        }
        node.end_of_word = true;
    }

    pub fn search(&self, word: String) -> bool {
        self.matches(word.as_bytes())
    }

    /// one call per letter of the pattern, so at most 25 deep
    fn matches(&self, pattern: &[u8]) -> bool {
        let Some((&c, rest)) = pattern.split_first() else {
            return self.end_of_word;
        };
        if c == b'.' {
            // wildcard — explore ALL children recursively
            self.children
                .iter()
                .flatten()
                .any(|child| child.matches(rest))
        } else {
            // regular character — follow single path
            self.children[(c - b'a') as usize]
                .as_ref()
                .is_some_and(|child| child.matches(rest))
        }
    }
}

/**
 * Tests: the Go cases, a brute-force check on random operations, and
 * LeetCode's largest inputs. `Rng` is shared with shortest_substrings.rs.
 */
#[cfg(test)]
pub(crate) mod tests {
    use super::{Trie, WordDictionary};
    use std::collections::HashSet;

    /// xorshift; the crate has no rand
    pub(crate) struct Rng(pub(crate) u64);

    impl Rng {
        pub(crate) fn below(&mut self, bound: u64) -> u64 {
            self.0 ^= self.0 << 13;
            self.0 ^= self.0 >> 7;
            self.0 ^= self.0 << 17;
            self.0 % bound
        }

        /// lo..=hi letters drawn from alphabet
        pub(crate) fn word(&mut self, alphabet: &[u8], lo: u64, hi: u64) -> String {
            let len = lo + self.below(hi - lo + 1);
            (0..len)
                .map(|_| alphabet[self.below(alphabet.len() as u64) as usize] as char)
                .collect()
        }
    }

    /// Does pattern, where '.' matches any letter, match a word in words?
    fn matches_brute(words: &[String], pattern: &str) -> bool {
        words.iter().any(|w| {
            w.len() == pattern.len()
                && pattern
                    .bytes()
                    .zip(w.bytes())
                    .all(|(p, c)| p == b'.' || p == c)
        })
    }

    /// Replaces up to two letters of word with '.'.
    fn with_dots(rng: &mut Rng, word: &str) -> String {
        let mut b = word.as_bytes().to_vec();
        for _ in 0..rng.below(3) {
            let i = rng.below(b.len() as u64) as usize;
            b[i] = b'.';
        }
        String::from_utf8(b).unwrap()
    }

    fn s(text: &str) -> String {
        text.to_string()
    }

    #[test]
    fn trie() {
        // same cases as Test_Trie in go/dsa/trie/trie_test.go: words to
        // insert, then (method, argument, want) checks
        type Case<'a> = (&'a [&'a str], &'a [(&'a str, &'a str, bool)]);
        let cases: &[Case] = &[
            (
                &[],
                &[("search", "anything", false), ("starts_with", "a", false)],
            ),
            (
                &["a"],
                &[
                    ("search", "a", true),
                    ("search", "ab", false),
                    ("starts_with", "a", true),
                    ("starts_with", "b", false),
                ],
            ),
            (
                &["hello"],
                &[
                    ("search", "hell", false),
                    ("starts_with", "hell", true),
                    ("starts_with", "hello", true),
                    ("starts_with", "hellop", false),
                ],
            ),
            (
                &["car", "card", "care", "careful"],
                &[
                    ("search", "car", true),
                    ("search", "card", true),
                    ("search", "care", true),
                    ("search", "careful", true),
                    ("search", "ca", false),
                    ("search", "cares", false),
                    ("starts_with", "car", true),
                    ("starts_with", "care", true),
                    ("starts_with", "cards", false),
                ],
            ),
            (
                &["abc"],
                &[
                    ("search", "ab", false),
                    ("search", "a", false),
                    ("search", "abcd", false),
                    ("starts_with", "a", true),
                    ("starts_with", "ab", true),
                    ("starts_with", "abc", true),
                    ("starts_with", "abcd", false),
                ],
            ),
            (&["word", "word"], &[("search", "word", true)]),
        ];
        for &(words, checks) in cases {
            let mut trie = Trie::new();
            for w in words {
                trie.insert(s(w));
            }
            for &(method, arg, want) in checks {
                let got = match method {
                    "search" => trie.search(s(arg)),
                    _ => trie.starts_with(s(arg)),
                };
                assert_eq!(got, want, "{words:?} {method}({arg:?})");
            }
        }

        // LeetCode's example
        let mut trie = Trie::new();
        trie.insert(s("apple"));
        assert!(trie.search(s("apple")));
        assert!(!trie.search(s("app")));
        assert!(trie.starts_with(s("app")));
        trie.insert(s("app"));
        assert!(trie.search(s("app")));
    }

    #[test]
    fn word_dictionary() {
        // same cases as Test_WordDictionary in go/dsa/trie/trie_test.go
        type Case<'a> = (&'a [&'a str], &'a [(&'a str, bool)]);
        let cases: &[Case] = &[
            (
                &["bad", "dad", "mad"],
                &[("pad", false), ("bad", true), (".ad", true), ("b..", true)],
            ),
            (
                &["word"],
                &[
                    ("word", true),
                    ("ward", false),
                    ("wor", false),
                    ("words", false),
                ],
            ),
            (
                &["bad", "dad", "mad"],
                &[(".ad", true), ("b..", true), ("p..", false), ("ba", false)],
            ),
            (&["cat"], &[("...", true), ("..", false), ("....", false)]),
            (
                &["abc", "abd"],
                &[("ab.", true), ("ab", false), ("ab..", false)],
            ),
            (&[], &[("a", false), (".", false)]),
            (
                &["hello"],
                &[
                    ("h....", true),
                    (".e...", true),
                    ("....o", true),
                    (".....", true),
                    ("h...", false),
                    ("h.....", false),
                ],
            ),
        ];
        for &(words, checks) in cases {
            let mut wd = WordDictionary::new();
            for w in words {
                wd.add_word(s(w));
            }
            for &(pattern, want) in checks {
                assert_eq!(wd.search(s(pattern)), want, "{words:?} {pattern:?}");
            }
        }
    }

    #[test]
    fn trie_matches_brute() {
        let mut rng = Rng(0x9E37_79B9_7F4A_7C15);
        for _ in 0..2000 {
            let (mut trie, mut inserted) = (Trie::new(), Vec::new());
            for _ in 0..30 {
                let w = rng.word(b"abc", 1, 5);
                match rng.below(3) {
                    0 => {
                        trie.insert(w.clone());
                        inserted.push(w);
                    }
                    1 => {
                        let want = inserted.contains(&w);
                        assert_eq!(trie.search(w.clone()), want, "{w} {inserted:?}");
                    }
                    _ => {
                        let want = inserted.iter().any(|x| x.starts_with(&w));
                        assert_eq!(trie.starts_with(w.clone()), want, "{w} {inserted:?}");
                    }
                }
            }
        }
    }

    #[test]
    fn word_dictionary_matches_brute() {
        let mut rng = Rng(0xD1B5_4A32_D192_ED03);
        for _ in 0..2000 {
            let (mut wd, mut added) = (WordDictionary::new(), Vec::new());
            for _ in 0..30 {
                let w = rng.word(b"abc", 1, 5);
                if rng.below(2) == 0 {
                    wd.add_word(w.clone());
                    added.push(w);
                } else {
                    let pattern = with_dots(&mut rng, &w);
                    let want = matches_brute(&added, &pattern);
                    assert_eq!(wd.search(pattern.clone()), want, "{pattern} {added:?}");
                }
            }
        }
    }

    #[test]
    fn trie_large_inputs() {
        let mut rng = Rng(0x2545_F491_4F6C_DD1D);

        // LeetCode's limits: words and prefixes up to 2000 letters. Dropping
        // this trie recurses once per level, 2000 deep.
        let mut trie = Trie::new();
        let long: Vec<String> = (0..10).map(|_| rng.word(b"ab", 2000, 2000)).collect();
        for w in &long {
            trie.insert(w.clone());
        }
        for w in &long {
            assert!(trie.search(w.clone()));
            assert!(!trie.search(w[..1999].to_string()));
            assert!(trie.starts_with(w[..1999].to_string()));
            let last = if w.ends_with('a') { "b" } else { "a" };
            let flipped = format!("{}{last}", &w[..1999]);
            assert_eq!(trie.search(flipped.clone()), long.contains(&flipped));
        }
        drop(trie);

        // and 3·10⁴ calls: 10⁴ of each, against sets of words and prefixes
        let mut trie = Trie::new();
        let (mut words, mut prefixes) = (HashSet::new(), HashSet::new());
        for _ in 0..10000 {
            let w = rng.word(b"abc", 1, 10);
            trie.insert(w.clone());
            for k in 1..=w.len() {
                prefixes.insert(w[..k].to_string());
            }
            words.insert(w);
        }
        for _ in 0..10000 {
            let w = rng.word(b"abc", 1, 10);
            assert_eq!(trie.search(w.clone()), words.contains(&w), "{w}");
            assert_eq!(trie.starts_with(w.clone()), prefixes.contains(&w), "{w}");
        }
    }

    #[test]
    fn word_dictionary_large_inputs() {
        let mut rng = Rng(0xBF58_476D_1CE4_E5B9);

        // LeetCode's limits: words up to 25 letters, at most 2 dots, 10⁴ calls
        let mut wd = WordDictionary::new();
        let added: Vec<String> = (0..5000).map(|_| rng.word(b"abc", 25, 25)).collect();
        for w in &added {
            wd.add_word(w.clone());
        }
        let added_set: HashSet<&str> = added.iter().map(|w| w.as_str()).collect();

        // oracle: try every letter at each dot and look the word up
        fn expand(pattern: &mut [u8], i: usize, added: &HashSet<&str>) -> bool {
            if i == pattern.len() {
                return added.contains(std::str::from_utf8(pattern).unwrap());
            }
            if pattern[i] != b'.' {
                return expand(pattern, i + 1, added);
            }
            let found = (b'a'..=b'z').any(|c| {
                pattern[i] = c;
                expand(pattern, i + 1, added)
            });
            pattern[i] = b'.';
            found
        }

        let mut found = 0;
        for i in 0..5000 {
            // half the queries come from added words
            let w = if i % 2 == 0 {
                added[rng.below(added.len() as u64) as usize].clone()
            } else {
                rng.word(b"abc", 25, 25)
            };
            let pattern = with_dots(&mut rng, &w);
            let want = expand(&mut pattern.clone().into_bytes(), 0, &added_set);
            found += want as usize;
            assert_eq!(wd.search(pattern.clone()), want, "{pattern}");
        }
        assert!(found > 2000, "{found}");
    }
}
