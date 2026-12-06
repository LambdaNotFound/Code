//! LeetCode design problems: hash set and hash map

/**
 * 705. Design HashSet
 *
 * Separate chaining: 1009 buckets (a prime), each a Vec of keys. Keys are
 * 0 to 10^6, so key as usize is safe.
 *
 * Time: O(1 + n/1009) average for each operation
 * Space: O(1009 + n)
 * translated from go/dsa/design/design_hashmap.go
 */
pub struct MyHashSet {
    buckets: Vec<Vec<i32>>,
}

impl MyHashSet {
    const NUM_BUCKETS: usize = 1009; // a prime

    pub fn new() -> Self {
        MyHashSet {
            buckets: vec![Vec::new(); Self::NUM_BUCKETS],
        }
    }

    pub fn add(&mut self, key: i32) {
        let bucket = &mut self.buckets[key as usize % Self::NUM_BUCKETS];
        if !bucket.contains(&key) {
            bucket.push(key); // no duplicates in a set
        }
    }

    pub fn remove(&mut self, key: i32) {
        let bucket = &mut self.buckets[key as usize % Self::NUM_BUCKETS];
        if let Some(i) = bucket.iter().position(|&k| k == key) {
            bucket.swap_remove(i);
        }
    }

    pub fn contains(&self, key: i32) -> bool {
        self.buckets[key as usize % Self::NUM_BUCKETS].contains(&key)
    }
}

impl Default for MyHashSet {
    fn default() -> Self {
        Self::new()
    }
}

/**
 * 706. Design HashMap
 *
 * Separate chaining as in 705, with (key, value) entries in each bucket.
 *
 * Time: O(1 + n/1009) average for each operation
 * Space: O(1009 + n)
 * translated from go/dsa/design/design_hashmap.go
 */
pub struct MyHashMap {
    buckets: Vec<Vec<(i32, i32)>>,
}

impl MyHashMap {
    const NUM_BUCKETS: usize = 1009; // a prime

    pub fn new() -> Self {
        MyHashMap {
            buckets: vec![Vec::new(); Self::NUM_BUCKETS],
        }
    }

    pub fn put(&mut self, key: i32, value: i32) {
        let bucket = &mut self.buckets[key as usize % Self::NUM_BUCKETS];
        match bucket.iter_mut().find(|(k, _)| *k == key) {
            Some(entry) => entry.1 = value, // key exists: update in place, don't append a duplicate
            None => bucket.push((key, value)),
        }
    }

    pub fn get(&self, key: i32) -> i32 {
        self.buckets[key as usize % Self::NUM_BUCKETS]
            .iter()
            .find(|(k, _)| *k == key)
            .map_or(-1, |&(_, v)| v)
    }

    pub fn remove(&mut self, key: i32) {
        let bucket = &mut self.buckets[key as usize % Self::NUM_BUCKETS];
        if let Some(i) = bucket.iter().position(|&(k, _)| k == key) {
            bucket.swap_remove(i);
        }
    }
}

impl Default for MyHashMap {
    fn default() -> Self {
        Self::new()
    }
}

/**
 * Tests: Go's cases from go/dsa/design/design_hashmap_test.go, plus LeetCode's
 * examples and checks against std's HashSet and HashMap.
 */
#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::{HashMap, HashSet};

    #[test]
    fn my_hash_set() {
        // same cases as Test_MyHashSet in go/dsa/design/design_hashmap_test.go
        let mut s = MyHashSet::new();
        assert!(!s.contains(1));
        s.add(42);
        assert!(s.contains(42));
        s.add(7);
        s.remove(7);
        assert!(!s.contains(7));
        s.remove(99); // removing a missing key is a no-op
        assert!(!s.contains(99));

        s.add(5);
        s.add(5); // a duplicate add is idempotent
        s.remove(5);
        assert!(!s.contains(5));

        s.add(0);
        s.add(1009); // same bucket as 0
        assert!(s.contains(0) && s.contains(1009));
        s.remove(0);
        assert!(!s.contains(0) && s.contains(1009));
    }

    #[test]
    fn my_hash_set_leetcode_example() {
        let mut s = MyHashSet::new();
        s.add(1);
        s.add(2);
        assert!(s.contains(1));
        assert!(!s.contains(3));
        s.add(2);
        assert!(s.contains(2));
        s.remove(2);
        assert!(!s.contains(2));
    }

    #[test]
    fn my_hash_map() {
        // same cases as Test_MyHashMap in go/dsa/design/design_hashmap_test.go
        let mut m = MyHashMap::new();
        assert_eq!(m.get(1), -1);
        m.put(1, 100);
        assert_eq!(m.get(1), 100);
        m.put(1, 20);
        assert_eq!(m.get(1), 20);
        m.remove(1);
        assert_eq!(m.get(1), -1);
        m.remove(99);
        assert_eq!(m.get(99), -1);

        m.put(0, 1);
        m.put(1009, 2); // same bucket as 0
        assert_eq!((m.get(0), m.get(1009)), (1, 2));
        m.remove(0);
        assert_eq!((m.get(0), m.get(1009)), (-1, 2));
    }

    #[test]
    fn my_hash_map_leetcode_example() {
        let mut m = MyHashMap::new();
        m.put(1, 1);
        m.put(2, 2);
        assert_eq!(m.get(1), 1);
        assert_eq!(m.get(3), -1);
        m.put(2, 1);
        assert_eq!(m.get(2), 1);
        m.remove(2);
        assert_eq!(m.get(2), -1);
    }

    #[test]
    fn match_std_collections() {
        let mut seed: u64 = 705;
        let mut next = |n: u64| {
            seed = seed
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            (seed >> 33) % n
        };
        let (mut s, mut set) = (MyHashSet::new(), HashSet::new());
        let (mut m, mut map) = (MyHashMap::new(), HashMap::new());
        for _ in 0..3000 {
            let key = match next(3) {
                0 => next(20) as i32,
                1 => next(20) as i32 * 1009, // all in bucket 0
                _ => 1_000_000,
            };
            if next(2) == 0 {
                let value = next(1_000_001) as i32;
                s.add(key);
                set.insert(key);
                m.put(key, value);
                map.insert(key, value);
            } else {
                s.remove(key);
                set.remove(&key);
                m.remove(key);
                map.remove(&key);
            }
            assert_eq!(s.contains(key), set.contains(&key));
            assert_eq!(m.get(key), *map.get(&key).unwrap_or(&-1));
        }
    }
}
