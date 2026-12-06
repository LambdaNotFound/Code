//! LeetCode design problems: LRU cache

use std::collections::HashMap;

/**
 * 146. LRU Cache
 *
 * hashmap + doubly linked list, most recently used first
 *     dummy nodes at head and tail, so prepend() and remove() never check for an end
 *     the least recently used node is always the dummy tail's prev
 *
 * Safe Rust has no doubly linked list with node handles, so the list lives in
 * a Vec and its links are slot numbers. A full cache evicts its least recently
 * used node and reuses that slot, so the Vec never grows past capacity + 2.
 *
 * Time: O(1) average for get and put
 * Space: O(capacity)
 * translated from go/dsa/design/lru_cache.go
 */
pub struct LRUCache {
    nodes: Vec<Node>,           // slots HEAD and TAIL are the dummies
    cache: HashMap<i32, usize>, // key → slot
    capacity: usize,
}

impl LRUCache {
    pub fn new(capacity: i32) -> Self {
        let dummy = Node {
            key: 0,
            val: 0,
            prev: HEAD,
            next: TAIL,
        };
        LRUCache {
            nodes: vec![dummy, dummy],
            cache: HashMap::new(),
            capacity: capacity as usize,
        }
    }

    pub fn get(&mut self, key: i32) -> i32 {
        let Some(&slot) = self.cache.get(&key) else {
            return -1;
        };
        self.remove(slot);
        self.prepend(slot);
        self.nodes[slot].val
    }

    pub fn put(&mut self, key: i32, value: i32) {
        if let Some(&slot) = self.cache.get(&key) {
            self.nodes[slot].val = value;
            self.remove(slot);
            self.prepend(slot);
            return;
        }

        let slot = if self.cache.len() == self.capacity {
            let lru = self.nodes[TAIL].prev; // tail <- dummyTail
            self.remove(lru);
            self.cache.remove(&self.nodes[lru].key);
            lru
        } else {
            self.nodes.push(Node {
                key,
                val: value,
                prev: HEAD,
                next: TAIL,
            });
            self.nodes.len() - 1
        };
        self.nodes[slot].key = key;
        self.nodes[slot].val = value;
        self.cache.insert(key, slot);
        self.prepend(slot);
    }

    fn remove(&mut self, slot: usize) {
        let Node { prev, next, .. } = self.nodes[slot];
        self.nodes[prev].next = next;
        self.nodes[next].prev = prev;
    }

    fn prepend(&mut self, slot: usize) {
        let first = self.nodes[HEAD].next; // dummyHead -> slot -> old first node
        self.nodes[slot].prev = HEAD;
        self.nodes[slot].next = first;
        self.nodes[first].prev = slot;
        self.nodes[HEAD].next = slot;
    }
}

const HEAD: usize = 0;
const TAIL: usize = 1;

#[derive(Clone, Copy)]
struct Node {
    key: i32,
    val: i32,
    prev: usize,
    next: usize,
}

/**
 * Tests: Go's cases from go/dsa/design/lru_cache_test.go, plus edge cases.
 */
#[cfg(test)]
mod tests {
    use super::*;

    enum Op {
        Put(i32, i32),
        Get(i32, i32), // key, want
    }
    use Op::{Get, Put};

    fn run(capacity: i32, ops: &[Op]) {
        let mut cache = LRUCache::new(capacity);
        for (i, op) in ops.iter().enumerate() {
            match *op {
                Put(key, value) => cache.put(key, value),
                Get(key, want) => assert_eq!(cache.get(key), want, "step {i}: get({key})"),
            }
        }
    }

    #[test]
    fn lru_cache() {
        // same cases as Test_LRUCache in go/dsa/design/lru_cache_test.go
        run(2, &[Get(1, -1)]); // miss on empty cache
        run(2, &[Put(1, 10), Get(1, 10)]);
        run(2, &[Put(1, 10), Get(99, -1)]);
        run(
            2,
            &[Put(1, 10), Put(2, 20), Put(1, 100), Get(1, 100), Get(2, 20)],
        );
        run(
            2,
            &[
                Put(1, 1),
                Put(2, 2),
                Put(1, 11),
                Put(3, 3),
                Get(1, 11),
                Get(2, -1),
                Get(3, 3),
            ],
        );
        run(
            3,
            &[
                Put(1, 1),
                Put(2, 2),
                Get(1, 1),
                Put(3, 3),
                Get(2, 2),
                Put(4, 4), // evicts 1
                Get(1, -1),
                Get(2, 2),
                Get(3, 3),
                Get(4, 4),
            ],
        );
        run(1, &[Put(1, 1), Put(2, 2), Get(1, -1), Get(2, 2)]);
        run(
            2,
            &[
                Put(1, 1),
                Put(2, 2),
                Get(1, 1),
                Put(3, 3),
                Get(1, 1),
                Get(2, -1),
                Get(3, 3),
            ],
        );
    }

    #[test]
    fn leetcode_example() {
        run(
            2,
            &[
                Put(1, 1),
                Put(2, 2),
                Get(1, 1),
                Put(3, 3),
                Get(2, -1),
                Put(4, 4),
                Get(1, -1),
                Get(3, 3),
                Get(4, 4),
            ],
        );
    }

    #[test]
    fn update_at_capacity_evicts_nothing() {
        run(
            2,
            &[Put(1, 1), Put(2, 2), Put(2, 20), Get(1, 1), Get(2, 20)],
        );
    }

    #[test]
    fn evicted_slot_is_reused() {
        let mut cache = LRUCache::new(2);
        for key in 0..100 {
            cache.put(key, key * 10);
        }
        assert_eq!(cache.nodes.len(), 4); // two dummies and two slots
        assert_eq!(cache.get(98), 980);
        assert_eq!(cache.get(99), 990);
        assert_eq!(cache.get(97), -1);
    }
}
