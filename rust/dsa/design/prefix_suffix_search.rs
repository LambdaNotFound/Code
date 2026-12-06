//! LeetCode design problems: prefix and suffix search

use std::collections::HashMap;

/**
 * 745. Prefix and Suffix Search
 *
 * Design a special dictionary that searches the words in it by a prefix and a suffix.
 *
 * Implement the WordFilter class:
 *
 * WordFilter(string[] words) Initializes the object with the words in the dictionary.
 * f(string pref, string suff) Returns the index of the word in the dictionary,
 * which has the prefix pref and the suffix suff. If there is more than one valid index,
 * return the largest of them. If there is no such word in the dictionary, return -1.
 *
 * Insert every pref + "#" + suff of every word into a trie, keeping the
 * largest index at the key's last node.
 *
 * N words of length at most L give L² keys per word, each up to 2L+1 long.
 * Time: build O(N·L³), f O(L)
 * Space: O(N·L³) trie nodes, each 27 pointers wide
 * translated from go/dsa/design/prefix_suffix_search.go
 */
pub struct WordFilter {
    root: TrieNode,
}

impl WordFilter {
    pub fn new(words: Vec<String>) -> Self {
        let mut wf = WordFilter {
            root: TrieNode::new(),
        };
        for (idx, word) in words.iter().enumerate() {
            let w = word.as_bytes();
            for pref_len in 1..=w.len() {
                for suf_len in 1..=w.len() {
                    let key = [&w[..pref_len], b"#", &w[w.len() - suf_len..]].concat();
                    wf.insert(&key, idx as i32);
                }
            }
        }
        wf
    }

    fn insert(&mut self, key: &[u8], idx: i32) {
        let mut cur = &mut self.root;
        for &c in key {
            cur = cur.children[char_to_index(c)].get_or_insert_with(|| Box::new(TrieNode::new()));
        }
        // only store at terminal node — intermediate nodes must not be poisoned
        cur.max_index = cur.max_index.max(idx);
    }

    pub fn f(&self, pref: String, suff: String) -> i32 {
        let mut cur = &self.root;
        for &c in pref.as_bytes().iter().chain(b"#").chain(suff.as_bytes()) {
            match &cur.children[char_to_index(c)] {
                Some(next) => cur = next,
                None => return -1,
            }
        }
        cur.max_index
    }
}

struct TrieNode {
    children: [Option<Box<TrieNode>>; 27],
    max_index: i32,
}

impl TrieNode {
    fn new() -> Self {
        TrieNode {
            children: Default::default(),
            max_index: -1,
        }
    }
}

fn char_to_index(c: u8) -> usize {
    if c == b'#' { 26 } else { (c - b'a') as usize }
}

// WordFilterMap: the same pref#suff keys in a HashMap. f looks up a whole key
// and never a prefix of one, so the trie's shared paths buy nothing here; Go's
// measurement at LeetCode's limits was about 400 MB for the trie and 32 MB for
// a map.
// Time: build O(N·L³), f O(L)
// Space: O(N·L³) bytes of keys
pub struct WordFilterMap {
    index: HashMap<String, i32>, // pref + "#" + suff → largest index
}

impl WordFilterMap {
    pub fn new(words: Vec<String>) -> Self {
        let mut index = HashMap::new();
        for (idx, word) in words.iter().enumerate() {
            for pref_len in 1..=word.len() {
                for suf_len in 1..=word.len() {
                    let key = format!("{}#{}", &word[..pref_len], &word[word.len() - suf_len..]);
                    index.insert(key, idx as i32); // later words overwrite
                }
            }
        }
        WordFilterMap { index }
    }

    pub fn f(&self, pref: String, suff: String) -> i32 {
        *self.index.get(&format!("{pref}#{suff}")).unwrap_or(&-1)
    }
}

/**
 * Tests: Go's cases from go/dsa/design/prefix_suffix_search_test.go, run on
 * both versions, plus a check against a brute-force scan.
 */
#[cfg(test)]
mod tests {
    use super::*;

    type Filter = Box<dyn Fn(&str, &str) -> i32>;

    fn filters(words: &[&str]) -> [(&'static str, Filter); 2] {
        let words: Vec<String> = words.iter().map(|w| w.to_string()).collect();
        let trie = WordFilter::new(words.clone());
        let map = WordFilterMap::new(words);
        [
            (
                "trie",
                Box::new(move |p: &str, s: &str| trie.f(p.into(), s.into())),
            ),
            (
                "map",
                Box::new(move |p: &str, s: &str| map.f(p.into(), s.into())),
            ),
        ]
    }

    #[test]
    fn f() {
        type Queries = &'static [(&'static str, &'static str, i32)];
        let cases: [(&[&str], Queries); 7] = [
            // same cases as Test_WordFilter in go/dsa/design/prefix_suffix_search_test.go
            (
                &["apple"],
                &[
                    ("a", "e", 0),
                    ("apple", "apple", 0),
                    ("ap", "le", 0),
                    ("b", "e", -1),
                    ("a", "b", -1),
                ],
            ),
            (&["ab", "ab"], &[("a", "b", 1), ("ab", "ab", 1)]), // largest index wins
            (
                &["abc", "xyz"],
                &[("a", "c", 0), ("x", "z", 1), ("a", "z", -1)],
            ),
            (
                &["caab", "ccbca"],
                &[("c", "a", 1), ("c", "b", 0), ("z", "a", -1)],
            ),
            (&["a"], &[("a", "a", 0), ("b", "a", -1), ("a", "b", -1)]),
            (&["ba", "ab", "ab"], &[("a", "b", 2), ("b", "a", 0)]),
            (&["ab"], &[("abc", "b", -1), ("a", "cab", -1)]), // longer than every word
        ];
        for (words, queries) in cases {
            for (name, f) in filters(words) {
                for &(pref, suff, want) in queries {
                    assert_eq!(f(pref, suff), want, "{name} {words:?} f({pref}, {suff})");
                }
            }
        }
    }

    #[test]
    fn matches_brute_force() {
        let mut seed: u64 = 745;
        let mut word = || {
            let mut next = |n: u64| {
                seed = seed
                    .wrapping_mul(6364136223846793005)
                    .wrapping_add(1442695040888963407);
                (seed >> 33) % n
            };
            let len = 1 + next(4);
            (0..len)
                .map(|_| (b'a' + next(3) as u8) as char)
                .collect::<String>()
        };
        let words: Vec<String> = (0..200).map(|_| word()).collect();
        let refs: Vec<&str> = words.iter().map(String::as_str).collect();
        let filters = filters(&refs);
        for _ in 0..500 {
            let (pref, suff) = (word(), word());
            let want = words
                .iter()
                .rposition(|w| w.starts_with(&pref) && w.ends_with(&suff))
                .map_or(-1, |i| i as i32);
            for (name, f) in &filters {
                assert_eq!(f(&pref, &suff), want, "{name} f({pref}, {suff})");
            }
        }
    }

    #[test]
    fn char_index() {
        assert_eq!(char_to_index(b'a'), 0);
        assert_eq!(char_to_index(b'z'), 25);
        assert_eq!(char_to_index(b'#'), 26);
    }
}
