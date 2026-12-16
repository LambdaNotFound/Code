//! Data-structure design: pair structures so every operation is fast. A map
//! plus a linked list (LRU cache), a vector plus a map (O(1) random pick),
//! and a map of sorted histories (time-based lookup).
//!
//! Safe Rust can't build a doubly linked list out of owning pointers, so
//! the LRU cache keeps its nodes in a `Vec` and links them by index (an
//! arena). That is the idiomatic shape for any pointer-heavy structure.

use std::collections::HashMap;
use std::hash::{BuildHasher, RandomState};

struct Node {
    key: i32,
    value: i32,
    prev: usize,
    next: usize,
}

/// Evicts the least recently used key once full. `nodes[0]` is a sentinel:
/// its `next` is the most recent node, its `prev` the least recent. 146.
pub struct LruCache {
    capacity: usize,
    index: HashMap<i32, usize>, // key → slot in nodes
    nodes: Vec<Node>,
}

impl LruCache {
    /// An empty cache; `capacity` must be at least 1.
    pub fn new(capacity: usize) -> Self {
        let sentinel = Node {
            key: 0,
            value: 0,
            prev: 0,
            next: 0,
        };
        LruCache {
            capacity,
            index: HashMap::with_capacity(capacity),
            nodes: vec![sentinel],
        }
    }

    fn unlink(&mut self, i: usize) {
        let (p, n) = (self.nodes[i].prev, self.nodes[i].next);
        self.nodes[p].next = n;
        self.nodes[n].prev = p;
    }

    fn push_front(&mut self, i: usize) {
        let first = self.nodes[0].next;
        (self.nodes[i].prev, self.nodes[i].next) = (0, first);
        self.nodes[first].prev = i;
        self.nodes[0].next = i;
    }

    /// The value for `key`, marking it most recently used.
    pub fn get(&mut self, key: i32) -> Option<i32> {
        let &i = self.index.get(&key)?;
        self.unlink(i);
        self.push_front(i);
        Some(self.nodes[i].value)
    }

    /// Sets `key`, evicting the least recently used key when full.
    pub fn put(&mut self, key: i32, value: i32) {
        if let Some(&i) = self.index.get(&key) {
            self.nodes[i].value = value;
            self.unlink(i);
            self.push_front(i);
            return;
        }
        let i = if self.index.len() == self.capacity {
            let lru = self.nodes[0].prev; // reuse the evicted node's slot
            self.unlink(lru);
            self.index.remove(&self.nodes[lru].key);
            (self.nodes[lru].key, self.nodes[lru].value) = (key, value);
            lru
        } else {
            self.nodes.push(Node {
                key,
                value,
                prev: 0,
                next: 0,
            });
            self.nodes.len() - 1
        };
        self.index.insert(key, i);
        self.push_front(i);
    }
}

/// A random index below `n` from std alone. Each `RandomState` has fresh
/// keys, so hashing anything gives an unpredictable value. Where the `rand`
/// crate is available, use its range sampling instead.
fn random_below(n: usize) -> usize {
    (RandomState::new().hash_one(n) % n as u64) as usize
}

/// Insert, remove and random pick in O(1) on average. `remove` moves the
/// last value into the hole so the vector stays dense. 380, 381.
#[derive(Default)]
pub struct RandomizedSet {
    vals: Vec<i32>,
    index: HashMap<i32, usize>, // value → position in vals
}

impl RandomizedSet {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn insert(&mut self, val: i32) -> bool {
        if self.index.contains_key(&val) {
            return false;
        }
        self.index.insert(val, self.vals.len());
        self.vals.push(val);
        true
    }

    pub fn remove(&mut self, val: i32) -> bool {
        let Some(i) = self.index.remove(&val) else {
            return false;
        };
        self.vals.swap_remove(i); // the last value moves into slot i
        if let Some(&moved) = self.vals.get(i) {
            self.index.insert(moved, i);
        }
        true
    }

    /// A uniformly random member; the set must be non-empty.
    pub fn get_random(&self) -> i32 {
        self.vals[random_below(self.vals.len())]
    }
}

/// The value at or before time `t`, per key. Timestamps arrive increasing,
/// so each history is sorted by appending. 981, 1146.
#[derive(Default)]
pub struct TimeMap {
    history: HashMap<String, Vec<(i32, String)>>,
}

impl TimeMap {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn set(&mut self, key: String, value: String, t: i32) {
        self.history.entry(key).or_default().push((t, value));
    }

    pub fn get(&self, key: &str, t: i32) -> Option<&str> {
        let h = self.history.get(key)?;
        let i = h.partition_point(|&(ts, _)| ts <= t); // first entry after t
        i.checked_sub(1).map(|i| h[i].1.as_str())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lru_evicts_least_recent() {
        let mut c = LruCache::new(2);
        c.put(1, 1);
        c.put(2, 2);
        assert_eq!(c.get(1), Some(1));
        c.put(3, 3); // evicts 2
        assert_eq!(c.get(2), None);
        c.put(4, 4); // evicts 1
        assert_eq!((c.get(1), c.get(3), c.get(4)), (None, Some(3), Some(4)));
        c.put(3, 30); // update, no eviction
        assert_eq!((c.get(3), c.get(4)), (Some(30), Some(4)));
    }

    #[test]
    fn randomized_set_swap_remove() {
        let mut s = RandomizedSet::new();
        assert!(s.insert(1) && !s.remove(2) && s.insert(2) && !s.insert(2));
        assert!(s.remove(1));
        assert_eq!(s.get_random(), 2);
        assert!(s.remove(2) && s.insert(3));
        assert_eq!(s.get_random(), 3);
        for v in 0..100 {
            s.insert(v);
        }
        assert!((0..100).contains(&s.get_random()));
    }

    #[test]
    fn time_map_floor_lookup() {
        let mut m = TimeMap::new();
        m.set("foo".into(), "bar".into(), 1);
        m.set("foo".into(), "bar2".into(), 4);
        let got = [0, 3, 4, 9].map(|t| m.get("foo", t));
        assert_eq!(got, [None, Some("bar"), Some("bar2"), Some("bar2")]);
        assert_eq!(m.get("baz", 1), None);
    }
}
