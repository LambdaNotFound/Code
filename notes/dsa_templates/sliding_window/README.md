# Sliding window

Use it for the longest or shortest contiguous subarray or substring meeting a condition, or for every window of a fixed size, when the condition is monotonic: if a window is valid, so is every window inside it (for "longest") or around it (for "shortest").

| Variant | Go · Python/Rust | Key idea | Repo problems |
|---|---|---|---|
| Longest valid window | `LongestKDistinct` · `longest_k_distinct` | shrink while invalid, then record | 340, 3, 424, 1004, 395 |
| Shortest valid window | `MinSubArrayLen` · `min_sub_array_len` | record and shrink while valid | 209 |
| Cover a multiset | `MinWindow` · `min_window` | `need` counts plus a `missing` total | 76, 30 |
| Fixed size | `FindAnagrams` · `find_anagrams` | add the entering element, drop the one k back | 438, 219 |

**The skeleton**
```
for right in range(n):
    add(nums[right])
    while <invalid>:          # longest   | while <valid>: record; remove(nums[left]); left += 1
        remove(nums[left]); left += 1
    record(right - left + 1)  # longest only
```

**Exactly k:** windows with exactly k of something = at most k − at most (k − 1) (992, 930, 1248). The "at most" count adds `right − left + 1` per step.

**424's trick:** the window is valid while `len − maxFreq ≤ k`. `maxFreq` never needs to decrease, because only a larger `maxFreq` can produce a longer answer.

**Cost:** O(n) time; O(alphabet) or O(distinct) space.

**Pitfalls**
- Negative numbers break "shrinking lowers the sum": use [prefix_sum](../prefix_sum/) (count) or [mono_queue](../mono_queue/) (862, shortest).
- Longest records after the `while`, once the window is valid again; shortest records inside it, while it is still valid.
- Python: delete a `Counter` key when it hits 0 if you use `len(count)` as the distinct count.

[template.go](template.go) · [template.py](template.py) · [template.rs](template.rs) · solutions: [go/dsa/sliding_window](../../../go/dsa/sliding_window/)
