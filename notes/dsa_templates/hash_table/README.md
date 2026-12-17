# Hash table

Use it whenever you would otherwise search: "have I seen the value that completes this one?", "which items are equivalent?", "how many of each?". A map turns an O(n) scan into an O(1) lookup, so most O(n²) brute-force pair searches become O(n).

| Variant | Go · Python/Rust | Key idea | Repo problems |
|---|---|---|---|
| Complement lookup | `TwoSum` · `two_sum` | look up the partner, then store yourself | 1, 217, 219 |
| Canonical key | `GroupAnagrams` · `group_anagrams` | map each item to a form its class shares | 49, 1152 |
| Run starts | `LongestConsecutive` · `longest_consecutive` | count only from values whose predecessor is missing | 128 |
| Fixed-alphabet count | `CanConstruct` · `can_construct` | `[26]int` instead of a map | 383, 242, 36 |

Valid Sudoku (36) is three fixed-size sets per value: `row[r]`, `col[c]` and `box[r/3*3 + c/3]`. Palindrome Pairs (336) looks up the reverse of each word's prefix or suffix in a map. Subarray-sum counting pairs a map with prefix sums; see [prefix_sum](../prefix_sum/).

**Choosing a key:** sorted letters (O(k log k)) or a letter count (O(k)) for anagrams, a normalized tuple for shapes, and `(r, c)` pairs for grids. Go: arrays and structs are comparable map keys but slices aren't. Python: tuples and frozensets, not lists. Rust: anything `Hash + Eq`, arrays included.

**Cost:** O(1) average per operation, O(n) space.

**Pitfalls**
- Two Sum: look up the complement **before** inserting the current value, or `nums[i] + nums[i]` counts as a pair.
- Go map iteration order is random. Collect into a slice, as `GroupAnagrams` does, when output order matters.
- Python: `Counter` subtraction drops zero and negative counts, which is exactly what 383 needs. `defaultdict` creates an entry on every read, so use `.get` to probe.

[template.go](template.go) · [template.py](template.py) · [template.rs](template.rs) · solutions: [go/dsa/hash_table](../../../go/dsa/hash_table/)
