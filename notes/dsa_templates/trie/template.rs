//! Prefix trees: one node per prefix, children indexed by the next letter,
//! so every operation costs the key's length, not the number of keys. A
//! binary trie over bits answers XOR queries the same way.
//!
//! Children are `Option<Box<Trie>>`; walking down with `as_deref` (shared)
//! or `get_or_insert_with` (mutable) needs no `unsafe` and no `Rc`. Lines
//! marked SLOT change from problem to problem.

/// A trie of lowercase words.
#[derive(Default)]
pub struct Trie {
    children: [Option<Box<Trie>>; 26], // SLOT: a HashMap for a large alphabet
    end: bool,                         // a word ends at this node
    pass: usize,                       // words inserted through this node
}

impl Trie {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn insert(&mut self, word: &str) {
        let mut node = self;
        node.pass += 1;
        for c in word.bytes() {
            node = node.children[(c - b'a') as usize]
                .get_or_insert_with(Box::default)
                .as_mut();
            node.pass += 1;
        }
        node.end = true;
    }

    fn find(&self, prefix: &str) -> Option<&Trie> {
        prefix.bytes().try_fold(self, |node, c| {
            node.children[(c - b'a') as usize].as_deref()
        })
    }

    /// Whether word was inserted. 208.
    pub fn search(&self, word: &str) -> bool {
        self.find(word).is_some_and(|n| n.end)
    }

    /// Whether any inserted word starts with prefix. 208.
    pub fn starts_with(&self, prefix: &str) -> bool {
        self.find(prefix).is_some()
    }

    /// How many inserted words start with prefix. 1804, 2416.
    pub fn count_prefix(&self, prefix: &str) -> usize {
        self.find(prefix).map_or(0, |n| n.pass)
    }

    /// Whether some word matches pattern, '.' matching any one letter. 211.
    pub fn matches(&self, pattern: &str) -> bool {
        fn go(node: &Trie, p: &[u8]) -> bool {
            match p.split_first() {
                None => node.end,
                // SLOT: what a wildcard may match
                Some((b'.', rest)) => node.children.iter().flatten().any(|child| go(child, rest)),
                Some((&c, rest)) => node.children[(c - b'a') as usize]
                    .as_deref()
                    .is_some_and(|child| go(child, rest)),
            }
        }
        go(self, pattern.as_bytes())
    }
}

#[derive(Default)]
struct WordNode {
    next: [Option<Box<WordNode>>; 26],
    word: Option<String>, // set on the node where a word ends
}

/// Words traceable on the board; one trie, one DFS per cell. A found word
/// is taken out of its node so it is reported once. 212.
pub fn find_words(board: &mut [Vec<char>], words: &[&str]) -> Vec<String> {
    fn dfs(
        board: &mut [Vec<char>],
        r: usize,
        c: usize,
        parent: &mut WordNode,
        found: &mut Vec<String>,
    ) {
        let ch = board[r][c];
        let Some(node) = parent.next[(ch as u8 - b'a') as usize].as_deref_mut() else {
            return; // no word continues this way
        };
        if let Some(w) = node.word.take() {
            found.push(w);
        }
        board[r][c] = '#'; // in use on this path
        let (rows, cols) = (board.len(), board[0].len());
        for (nr, nc) in [
            (r, c + 1),
            (r + 1, c),
            (r, c.wrapping_sub(1)),
            (r.wrapping_sub(1), c),
        ] {
            if nr < rows && nc < cols && board[nr][nc] != '#' {
                dfs(board, nr, nc, node, found);
            }
        }
        board[r][c] = ch;
    }
    let mut root = WordNode::default();
    for &w in words {
        let mut node = &mut root;
        for c in w.bytes() {
            node = node.next[(c - b'a') as usize]
                .get_or_insert_with(Box::default)
                .as_mut();
        }
        node.word = Some(w.to_string());
    }
    let mut found = Vec::new();
    for r in 0..board.len() {
        for c in 0..board[0].len() {
            dfs(board, r, c, &mut root, &mut found);
        }
    }
    found
}

/// Largest a ^ b over pairs, all values below 2^31. The binary trie lives in
/// an arena: `next[n][bit]` is a child's index, and 0, the root's index,
/// doubles as "no child" since no edge points back to the root. 421, 1707.
pub fn find_maximum_xor(nums: &[i32]) -> i32 {
    let mut next: Vec<[usize; 2]> = vec![[0, 0]];
    let mut best = 0;
    for &x in nums {
        let mut n = 0;
        for b in (0..31).rev() {
            // SLOT: the bit range
            let bit = ((x >> b) & 1) as usize;
            if next[n][bit] == 0 {
                next.push([0, 0]);
                next[n][bit] = next.len() - 1;
            }
            n = next[n][bit];
        }
        let (mut n, mut cur) = (0, 0);
        for b in (0..31).rev() {
            let bit = ((x >> b) & 1) as usize;
            if next[n][bit ^ 1] != 0 {
                cur |= 1 << b;
                n = next[n][bit ^ 1];
            } else {
                n = next[n][bit];
            }
        }
        best = best.max(cur);
    }
    best
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prefix_queries() {
        let mut t = Trie::new();
        for w in ["apple", "app", "apply", "bat"] {
            t.insert(w);
        }
        assert!(t.search("app") && !t.search("ap"));
        assert!(t.starts_with("ap") && !t.starts_with("c"));
        assert_eq!(
            [
                t.count_prefix("app"),
                t.count_prefix("b"),
                t.count_prefix(""),
                t.count_prefix("x")
            ],
            [3, 1, 4, 0]
        );
    }

    #[test]
    fn wildcard() {
        let mut t = Trie::new();
        for w in ["bad", "dad", "mad"] {
            t.insert(w);
        }
        assert!(!t.matches("pad") && t.matches("bad") && t.matches(".ad") && t.matches("b.."));
        assert!(!t.matches("b."));
    }

    #[test]
    fn word_search() {
        let mut board: Vec<Vec<char>> = ["oaan", "etae", "ihkr", "iflv"]
            .iter()
            .map(|r| r.chars().collect())
            .collect();
        let mut found = find_words(&mut board, &["oath", "pea", "eat", "rain"]);
        found.sort();
        assert_eq!(found, ["eat", "oath"]);
        let mut small = vec![vec!['a', 'b'], vec!['c', 'd']];
        assert!(find_words(&mut small, &["abcb"]).is_empty());
    }

    #[test]
    fn max_xor() {
        assert_eq!(find_maximum_xor(&[3, 10, 5, 25, 2, 8]), 28);
        assert_eq!(
            find_maximum_xor(&[14, 70, 53, 83, 49, 91, 36, 80, 92, 51, 66, 70]),
            127
        );
    }
}
