//! LeetCode design problems: time-based key-value store

use std::collections::HashMap;

/**
 * 981. Time Based Key-Value Store
 *
 * Implement the TimeMap class:
 *
 * TimeMap() Initializes the object of the data structure.
 * void set(String key, String value, int timestamp) Stores the key
 * key with the value value at the given time timestamp.
 *
 * String get(String key, int timestamp) Returns a value such that
 * set was called previously, with timestamp_prev <= timestamp.
 * If there are multiple such values, it returns the value associated with
 * the largest timestamp_prev. If there are no values, it returns "".
 *
 * set is called with strictly increasing timestamps, so each key's entries are
 * sorted; get binary-searches for the first entry past timestamp (the upper
 * bound) and returns the one before it.
 *
 * Time: set O(1) amortized, get O(log k) for k entries under the key
 * Space: O(total sets)
 * translated from go/dsa/design/time_based_kv_store.go
 */
#[derive(Default)]
pub struct TimeMap {
    store: HashMap<String, Vec<(i32, String)>>, // key → (timestamp, value)
}

impl TimeMap {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn set(&mut self, key: String, value: String, timestamp: i32) {
        self.store.entry(key).or_default().push((timestamp, value));
    }

    pub fn get(&self, key: String, timestamp: i32) -> String {
        let Some(entries) = self.store.get(&key) else {
            return String::new();
        };
        let (mut left, mut right) = (0, entries.len());
        while left < right {
            let mid = left + (right - left) / 2;
            if timestamp < entries[mid].0 {
                right = mid;
            } else {
                left = mid + 1;
            }
        }
        // left is now the insertion point — the answer is at left-1
        match left {
            0 => String::new(), // all timestamps are greater than query
            _ => entries[left - 1].1.clone(),
        }
    }

    // get_by_upper_bound: the same upper bound with partition_point, the
    // counterpart of Go's sort.Search. partition_point returns the first entry
    // where the predicate fails, so t <= timestamp here is Go's t > timestamp.
    pub fn get_by_upper_bound(&self, key: String, timestamp: i32) -> String {
        let Some(entries) = self.store.get(&key) else {
            return String::new();
        };
        match entries.partition_point(|&(t, _)| t <= timestamp) {
            0 => String::new(), // target < all timestamps
            index => entries[index - 1].1.clone(),
        }
    }
}

/**
 * Tests: Go's cases from go/dsa/design/time_based_kv_store_test.go, run on
 * both searches, plus a check against a scan.
 */
#[cfg(test)]
mod tests {
    use super::*;

    type Get = fn(&TimeMap, String, i32) -> String;
    const METHODS: [(&str, Get); 2] = [
        ("get", TimeMap::get),
        ("get_by_upper_bound", TimeMap::get_by_upper_bound),
    ];

    #[test]
    fn get() {
        type Sets = &'static [(&'static str, &'static str, i32)];
        type Queries = &'static [(&'static str, i32, &'static str)];
        let cases: [(Sets, Queries); 6] = [
            // same cases as the Test_TimeMap* and Test_GetByUpperBound tests in
            // go/dsa/design/time_based_kv_store_test.go
            (&[], &[("missing", 1, "")]),
            (
                &[("foo", "bar", 1), ("foo", "bar2", 4)], // LeetCode's example
                &[
                    ("foo", 1, "bar"),
                    ("foo", 3, "bar"),
                    ("foo", 4, "bar2"),
                    ("foo", 5, "bar2"),
                ],
            ),
            (
                &[("love", "high", 10), ("love", "low", 20)],
                &[
                    ("love", 5, ""),
                    ("love", 10, "high"),
                    ("love", 15, "high"),
                    ("love", 20, "low"),
                    ("love", 25, "low"),
                ],
            ),
            (&[("k", "v1", 10), ("k", "v2", 20)], &[("k", 3, "")]),
            (
                &[("a", "x", 1), ("b", "y", 2)],
                &[("a", 2, "x"), ("b", 1, ""), ("c", 5, "")],
            ), // keys stay apart
            (
                &[("k", "v", 10_000_000)],
                &[("k", 10_000_000, "v"), ("k", 9_999_999, "")],
            ),
        ];
        for (sets, queries) in cases {
            let mut tm = TimeMap::new();
            for &(key, value, timestamp) in sets {
                tm.set(key.into(), value.into(), timestamp);
            }
            for (name, get) in METHODS {
                for &(key, timestamp, want) in queries {
                    assert_eq!(
                        get(&tm, key.into(), timestamp),
                        want,
                        "{name}({key}, {timestamp})"
                    );
                }
            }
        }
    }

    #[test]
    fn matches_scan() {
        let mut tm = TimeMap::new();
        let mut timestamps = Vec::new();
        let mut timestamp = 0;
        for i in 0..300 {
            timestamp += 1 + i % 4;
            tm.set("k".into(), timestamp.to_string(), timestamp);
            timestamps.push(timestamp);
        }
        for query in 0..timestamp + 2 {
            let want = timestamps
                .iter()
                .filter(|&&t| t <= query)
                .max()
                .map_or(String::new(), |t| t.to_string());
            for (name, get) in METHODS {
                assert_eq!(get(&tm, "k".into(), query), want, "{name} at {query}");
            }
        }
    }
}
