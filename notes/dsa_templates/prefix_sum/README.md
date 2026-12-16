# Prefix sum

Use it for repeated range sums, for counting or measuring subarrays whose sum (or balance, or remainder) meets a condition, especially with negative numbers where a sliding window fails, and, inverted as a difference array, for many range updates followed by one read.

| Variant | Go · Python/Rust | Key idea | Repo problems |
|---|---|---|---|
| 1-D range sum | `NumArray` | `prefix[r+1] − prefix[l]` | — |
| 2-D range sum | `NumMatrix` | inclusion-exclusion over a padded table | — |
| Count by partner prefix | `SubarraySum` · `subarray_sum` | count earlier prefixes equal to `sum − k` | 560, 930, 437 |
| Longest by first index | `FindMaxLength` · `find_max_length` | widest gap between equal prefix values | 525, 523 |
| Prefix × suffix | `ProductExceptSelf` · `product_except_self` | left products, then right products in place | 238 |
| Difference array | `RangeAdd` · `range_add` | +inc at start, −inc after end, one prefix pass | — |

**The hash-map recipe:** pick the prefix key (sum, sum mod k, count of 1s minus 0s, a bitmask of parities), seed the map with the empty prefix, then for each position look up the partner key **before** inserting the current one. Count matches (store counts) or measure the longest (store the first index only).

Weighted random pick (528, in the repo) is prefix sums plus a binary search for the first prefix above a random number; see [binary_search](../binary_search/).

**Cost:** O(n) build, O(1) per query; the hash-map variants are O(n) time and space.

**Pitfalls**
- Seed the map: `{0: 1}` for counting, `{0: -1}` (index) or `{0: 0}` (length) for longest. Forgetting it misses subarrays that start at index 0.
- Look up before you insert, or a zero-length subarray matches itself when k = 0.
- Mod keys with negative sums: Go's and Rust's `%` keep the sign, so use `((s % k) + k) % k` (or `rem_euclid`); Python's `%` is already non-negative.
- Overflow: 10^5 elements of 10^4 fit in i32, but check the constraints before trusting it.

[template.go](template.go) · [template.py](template.py) · [template.rs](template.rs) · solutions: [go/dsa/prefix_sum](../../../go/dsa/prefix_sum/)
