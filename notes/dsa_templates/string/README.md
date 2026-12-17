# String

Use it for the string problems that are not [sliding_window](../sliding_window/), [trie](../trie/) or [dp](../dp/) (edit distance, LCS): palindrome checks, digit-string arithmetic, parsing, in-place rewriting and custom orders.

| Variant | Go · Python/Rust | Key idea | Repo problems |
|---|---|---|---|
| Expand around centre | `LongestPalindrome` · `longest_palindrome` | 2n − 1 centres, grow while ends match | 5, 647 (the repo uses the interval DP in [dp](../../../go/dsa/dp/) instead) |
| Two pointers with a skip | `ValidPalindrome` · `valid_palindrome` | at the first mismatch, try each skip once | 680, 125 |
| Digit arithmetic | `AddStrings` · `add_strings` | last digit first, carry, reverse; any base | 415, 67 |
| Parse and clamp | `MyAtoi` · `my_atoi` | spaces, sign, digits; clamp the moment it overflows | 8 |
| Read/write pointers | `Compress` · `compress` | writer trails reader, never overtakes | 443 |
| Concatenation order | `LargestNumber` · `largest_number` | a before b iff a+b > b+a | 179 |

The repo also has 14 (longest common prefix: compare column by column), 13 (Roman numerals: subtract when a smaller symbol precedes a larger), 1047 (adjacent duplicates: a stack, see [stack](../stack/)), 409 (counting), 49 ([hash_table](../hash_table/)), 1216 (DP) and 68 (text justification: greedy line packing).

**Building strings:** Go `strings.Builder` or a `[]byte`; Python a list and `"".join`; Rust `String::with_capacity` and `push_str`. Repeated `+=` on a Go string copies it every time, O(n²) in total; CPython sometimes avoids the copy, but that is an implementation detail.

**Cost:** expand-around-centre is O(n²) time, O(1) space; Manacher's algorithm is O(n). The rest are O(n).

**Pitfalls**
- Even-length palindromes have a gap as their centre; an odd-only expansion misses "bb".
- atoi: one sign only (`"+-12"` is 0), stop at the first non-digit, clamp before the value can overflow.
- Go and Rust index bytes, not characters. That is fine for ASCII inputs; for Unicode, convert to `[]rune` or `chars()` first.

[template.go](template.go) · [template.py](template.py) · [template.rs](template.rs) · solutions: [go/dsa/string](../../../go/dsa/string/)
