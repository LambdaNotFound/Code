//! LeetCode linked list problems: LRU cache

use std::collections::{BTreeMap, HashMap};

/**
 * 146. LRU Cache
 *
 * Go's container/list hands out element handles that move in O(1); Rust's
 * standard library has no linked list with node handles. The closest it
 * offers is an ordered map: every use stamps the key with the next tick of
 * a clock, and a BTreeMap from stamp to key keeps the keys in order of use,
 * so its first entry is the least recently used. That makes each operation
 * O(log n) instead of O(1). design/lru_cache.rs has the O(1) version, a
 * doubly linked list kept in a Vec.
 *
 * Time: O(log capacity) for get and put
 * Space: O(capacity)
 * translated from go/dsa/linked_list/lru_cache.go
 */
pub struct LRUCache {
    capacity: usize,
    entries: HashMap<i32, (i32, u64)>, // key → (value, stamp of its last use)
    by_use: BTreeMap<u64, i32>,        // stamp → key, least recently used first
    clock: u64,
}

impl LRUCache {
    pub fn new(capacity: i32) -> Self {
        LRUCache {
            capacity: capacity as usize,
            entries: HashMap::new(),
            by_use: BTreeMap::new(),
            clock: 0,
        }
    }

    pub fn get(&mut self, key: i32) -> i32 {
        let Some(&(value, _)) = self.entries.get(&key) else {
            return -1;
        };
        self.touch(key, value);
        value
    }

    pub fn put(&mut self, key: i32, value: i32) {
        self.touch(key, value);
        if self.entries.len() > self.capacity
            && let Some((_, oldest)) = self.by_use.pop_first()
        {
            self.entries.remove(&oldest);
        }
    }

    /// Store key's value and make it the most recently used.
    fn touch(&mut self, key: i32, value: i32) {
        self.clock += 1;
        if let Some((_, stamp)) = self.entries.insert(key, (value, self.clock)) {
            self.by_use.remove(&stamp);
        }
        self.by_use.insert(self.clock, key);
    }
}

/**
 * Tests: Go's calls from go/dsa/linked_list/lru_cache_test.go, random calls
 * against a recency-ordered Vec, and LeetCode's most calls.
 */
#[cfg(test)]
mod tests {
    use super::*;

    fn lcg(seed: u64) -> impl FnMut(u64) -> u64 {
        let mut state = seed;
        move |n| {
            state = state
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            (state >> 33) % n
        }
    }

    /// ("put", key, value) returns None; ("get", key, _) the value or -1.
    fn play(capacity: i32, ops: &[(&str, i32, i32)]) -> Vec<Option<i32>> {
        let mut cache = LRUCache::new(capacity);
        ops.iter()
            .map(|&(op, key, value)| {
                if op == "put" {
                    cache.put(key, value);
                    None
                } else {
                    Some(cache.get(key))
                }
            })
            .collect()
    }

    #[test]
    fn lru_cache() {
        // same calls as Test_LRUCache in go/dsa/linked_list/lru_cache_test.go
        assert_eq!(play(2, &[("get", 1, 0)]), [Some(-1)]);
        assert_eq!(play(2, &[("put", 1, 10), ("get", 1, 0)]), [None, Some(10)]);
        assert_eq!(
            play(
                2,
                &[
                    ("put", 1, 1),
                    ("put", 2, 2),
                    ("put", 3, 3),
                    ("get", 1, 0),
                    ("get", 2, 0),
                    ("get", 3, 0)
                ]
            ),
            [None, None, None, Some(-1), Some(2), Some(3)]
        );
        assert_eq!(
            play(
                2,
                &[
                    ("put", 1, 1),
                    ("put", 2, 2),
                    ("get", 1, 0),
                    ("put", 3, 3),
                    ("get", 1, 0),
                    ("get", 2, 0),
                    ("get", 3, 0)
                ]
            ),
            [None, None, Some(1), None, Some(1), Some(-1), Some(3)]
        );
        assert_eq!(
            play(2, &[("put", 1, 1), ("put", 1, 100), ("get", 1, 0)]),
            [None, None, Some(100)]
        );
        assert_eq!(
            play(
                1,
                &[("put", 1, 1), ("put", 2, 2), ("get", 1, 0), ("get", 2, 0)]
            ),
            [None, None, Some(-1), Some(2)]
        );
        assert_eq!(
            play(
                2,
                &[
                    ("put", 1, 1),
                    ("put", 2, 2),
                    ("get", 1, 0),
                    ("put", 3, 3),
                    ("get", 2, 0),
                    ("put", 4, 4),
                    ("get", 1, 0),
                    ("get", 3, 0),
                    ("get", 4, 0)
                ]
            ),
            [
                None,
                None,
                Some(1),
                None,
                Some(-1),
                None,
                Some(-1),
                Some(3),
                Some(4)
            ]
        );
    }

    #[test]
    fn lru_cache_matches_model() {
        // the model keeps (key, value) pairs in a Vec, least recently used first
        let mut next = lcg(146);
        for _ in 0..200 {
            let capacity = 1 + next(4) as usize;
            let mut cache = LRUCache::new(capacity as i32);
            let mut model: Vec<(i32, i32)> = Vec::new();
            for _ in 0..100 {
                let key = next(6) as i32;
                let found = model.iter().position(|&(k, _)| k == key);
                if next(2) == 0 {
                    let want = found.map_or(-1, |i| {
                        let pair = model.remove(i);
                        model.push(pair);
                        pair.1
                    });
                    assert_eq!(cache.get(key), want, "get {key}");
                } else {
                    let value = next(100) as i32;
                    cache.put(key, value);
                    if let Some(i) = found {
                        model.remove(i);
                    }
                    model.push((key, value));
                    if model.len() > capacity {
                        model.remove(0);
                    }
                }
            }
        }
    }

    #[test]
    fn lru_cache_largest_input() {
        // LeetCode's limits: capacity 3000, keys up to 10⁴, 2 × 10⁵ calls.
        // 10⁵ puts of key i % 10001 leave the last 3000 puts, i from 97000:
        // keys 6991 to 9990, each holding 90009 + key
        let mut cache = LRUCache::new(3000);
        for i in 0..100_000 {
            cache.put(i % 10_001, i);
        }
        for i in 0..100_000 {
            let key = i % 10_001;
            let want = if (6_991..=9_990).contains(&key) {
                90_009 + key
            } else {
                -1
            };
            assert_eq!(cache.get(key), want, "get {key}");
        }
    }
}
