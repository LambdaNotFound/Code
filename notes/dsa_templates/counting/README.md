# Counting

Use it for "the element that appears more than n/k times", for "the k most frequent", and for any answer that depends on how often values occur rather than where they are. Counting with a hash map is the base case and lives in [hash_table](../hash_table/); this folder covers the two shapes that beat a plain map.

| Variant | Go · Python/Rust | Key idea | Repo problems |
|---|---|---|---|
| Majority vote | `MajorityElement` · `majority_element` | cancel each vote with one against | 169 |
| n/k majority | `MajorityElements` · `majority_elements` | k−1 candidates, then confirm | (none in the repo) |
| Bucket by frequency | `TopKFrequent` · `top_k_frequent` | a count is at most n, so index buckets by it | 347 (the repo uses a heap instead) |

**Why voting works:** each cancellation removes one copy of the candidate and one other value. A value that fills more than half can't be cancelled out entirely. Without that guarantee the survivor means nothing, so verify it with a second pass.

**Cost:** voting is O(n) time and O(1) space. Buckets are O(n) time and space, compared with O(n log k) for a heap ([heap](../heap/)) and O(n log n) for a sort.

**Pitfalls**
- 229: the two candidates must start out different. Equal starting values can make both slots track the same value.
- Bucket order among equal counts follows map iteration, which Go randomizes. 692 needs a tie-break, so sort within each bucket.
- Python: `Counter.most_common(k)` is the idiomatic answer in an interview. Mention that the bucket version is O(n).

[template.go](template.go) · [template.py](template.py) · [template.rs](template.rs) · solutions: [go/dsa/counting](../../../go/dsa/counting/)
