# Trie

Use it when many queries share prefixes: dictionary lookup with prefix or wildcard queries, autocomplete, searching for many words at once (212), and bitwise XOR maximisation over a set of numbers.

| Variant | Go · Python/Rust | Key idea | Repo problems |
|---|---|---|---|
| Prefix tree | `Trie` (`Insert`, `Search`, `StartsWith`, `CountPrefix`) | end mark for words, pass count for prefixes | 208 |
| Wildcard search | `Match` · `match` / `matches` | `.` branches into every child | 211 |
| Trie + grid DFS | `FindWords` · `find_words` | DFS stops once the path is no word's prefix | — |
| Binary trie | `FindMaximumXOR` · `find_maximum_xor` | from the top bit, prefer the opposite child | — |

3076 in the repo inserts every substring of every string and counts how many strings reach each node.

**Node layout**

| | Children | Note |
|---|---|---|
| Go | `[26]*Trie` | fast and simple; 208 bytes of pointers per node |
| Python | `dict` in a `__slots__` class, or plain nested dicts | sparse-friendly |
| Rust | `[Option<Box<Trie>>; 26]`, or an index arena `Vec<[usize; 2]>` | the arena avoids boxing and borrow fights |

**Cost:** insert and search O(L) for a key of length L; space O(total characters × alphabet) with arrays. A wildcard can visit 26^(number of dots) paths.

**Pitfalls**
- Search needs the end mark; StartsWith doesn't. "app" can be a prefix without being a word.
- 212: clear a found word (or prune the leaf) so it is reported once, and mark cells in use on the current path, then restore them.
- XOR trie: insert x before querying it, or the first query walks into a missing child.

[template.go](template.go) · [template.py](template.py) · [template.rs](template.rs) · solutions: [go/dsa/trie](../../../go/dsa/trie/)
