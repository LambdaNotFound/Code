//! LeetCode design problems: insert, delete and get random in O(1)

use std::cell::Cell;
use std::collections::{HashMap, HashSet};
use std::hash::{BuildHasher, RandomState};

/**
 * 380. Insert Delete GetRandom O(1)
 *
 * hashmap + array: the array makes getRandom one random index, and the map
 * finds a value's index, so remove can move the last element into its slot
 * and shrink the array by one. Vec::swap_remove is exactly that move.
 *
 * Time: O(1) average for each operation
 * Space: O(n)
 * translated from go/dsa/design/randomized_set.go
 */
#[derive(Default)]
pub struct RandomizedSet {
    array: Vec<i32>,
    indices: HashMap<i32, usize>, // val → index in array
    random: Random,
}

impl RandomizedSet {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn insert(&mut self, val: i32) -> bool {
        if self.indices.contains_key(&val) {
            return false;
        }
        self.indices.insert(val, self.array.len());
        self.array.push(val);
        true
    }

    pub fn remove(&mut self, val: i32) -> bool {
        let Some(idx) = self.indices.remove(&val) else {
            return false;
        };
        self.array.swap_remove(idx); // the last element moves into idx
        if let Some(&moved) = self.array.get(idx) {
            self.indices.insert(moved, idx);
        }
        true
    }

    pub fn get_random(&self) -> i32 {
        self.array[self.random.below(self.array.len())]
    }
}

// Random: LeetCode's Rust has the rand crate, and this crate keeps to std.
// RandomState holds random SipHash keys, so hashing a counter with it gives
// a fresh random number each call.
#[derive(Default)]
struct Random {
    state: RandomState,
    draws: Cell<u64>,
}

impl Random {
    /// A random index below n.
    fn below(&self, n: usize) -> usize {
        self.draws.set(self.draws.get() + 1);
        (self.state.hash_one(self.draws.get()) % n as u64) as usize
    }
}

/**
 * 381. Insert Delete GetRandom O(1) - Duplicates allowed
 *
 * hashmap -> hashset + array: as in 380, but each value maps to the set of
 * indices holding it. When the last element is itself a copy of the value
 * being removed, remove that copy: moving it into another copy's slot and
 * then deleting that slot's index would lose a copy the array still holds.
 *
 * Time: O(1) average for each operation
 * Space: O(n)
 * translated from go/dsa/design/randomized_set.go
 */
#[derive(Default)]
pub struct RandomizedCollection {
    array: Vec<i32>,
    indices: HashMap<i32, HashSet<usize>>,
    random: Random,
}

impl RandomizedCollection {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn insert(&mut self, val: i32) -> bool {
        let idxs = self.indices.entry(val).or_default();
        idxs.insert(self.array.len());
        self.array.push(val);
        idxs.len() == 1
    }

    pub fn remove(&mut self, val: i32) -> bool {
        let Some(idxs) = self.indices.get_mut(&val) else {
            return false;
        };
        let last_pos = self.array.len() - 1;
        // if the last element is a copy of val, remove that copy
        let idx = if self.array[last_pos] == val {
            last_pos
        } else {
            *idxs.iter().next().expect("indices holds no empty set")
        };
        idxs.remove(&idx);
        if idxs.is_empty() {
            self.indices.remove(&val);
        }

        self.array.swap_remove(idx);
        if let Some(&moved) = self.array.get(idx) {
            // the last element moved from last_pos to idx
            let moved_idxs = self
                .indices
                .get_mut(&moved)
                .expect("moved value is indexed");
            moved_idxs.remove(&last_pos);
            moved_idxs.insert(idx);
        }
        true
    }

    pub fn get_random(&self) -> i32 {
        self.array[self.random.below(self.array.len())]
    }
}

/**
 * Tests: Go's cases from go/dsa/design/randomized_set_test.go, plus checks of
 * the array and index map against a model after random operations.
 */
#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;

    fn lcg(seed: u64) -> impl FnMut(u64) -> u64 {
        let mut seed = seed;
        move |n| {
            seed = seed
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            (seed >> 33) % n
        }
    }

    #[test]
    fn randomized_set() {
        // same cases as Test_RandomizedSet in go/dsa/design/randomized_set_test.go
        let mut rs = RandomizedSet::new();
        assert!(rs.insert(1));
        assert!(!rs.insert(1));
        assert!(rs.remove(1));
        assert!(!rs.remove(99));
        assert!(rs.insert(1)); // insert after remove

        let mut rs = RandomizedSet::new();
        rs.insert(42);
        assert!((0..10).all(|_| rs.get_random() == 42));
        rs.insert(1);
        rs.insert(2);
        assert!((0..20).all(|_| [1, 2, 42].contains(&rs.get_random())));

        let mut rs = RandomizedSet::new();
        rs.insert(1);
        rs.insert(2);
        rs.remove(2); // the last element
        assert!(rs.insert(2));
    }

    #[test]
    fn randomized_set_leetcode_example() {
        let mut rs = RandomizedSet::new();
        assert!(rs.insert(1));
        assert!(!rs.remove(2));
        assert!(rs.insert(2));
        assert!([1, 2].contains(&rs.get_random()));
        assert!(rs.remove(1));
        assert!(!rs.insert(2));
        assert_eq!(rs.get_random(), 2);
    }

    #[test]
    fn get_random_reaches_every_value() {
        let mut rs = RandomizedSet::new();
        for val in 0..4 {
            rs.insert(val);
        }
        let seen: HashSet<i32> = (0..200).map(|_| rs.get_random()).collect();
        assert_eq!(seen.len(), 4);
    }

    #[test]
    fn randomized_set_matches_model() {
        // as Test_RandomizedSet_matchesModel
        let mut next = lcg(380);
        let mut rs = RandomizedSet::new();
        let mut model = HashSet::new();
        for step in 0..3000 {
            let val = next(30) as i32;
            if next(2) == 0 {
                assert_eq!(rs.insert(val), model.insert(val), "step {step}");
            } else {
                assert_eq!(rs.remove(val), model.remove(&val), "step {step}");
            }
            assert_eq!(rs.array.len(), model.len(), "step {step}");
            assert_eq!(rs.indices.len(), model.len(), "step {step}");
            for (i, val) in rs.array.iter().enumerate() {
                assert_eq!(rs.indices[val], i, "step {step}");
            }
        }
    }

    #[test]
    fn randomized_collection() {
        // same cases as Test_RandomizedCollection in go/dsa/design/randomized_set_test.go
        let mut rc = RandomizedCollection::new();
        assert!(rc.insert(1));
        assert!(!rc.insert(1));
        assert!(!rc.remove(99));

        let mut rc = RandomizedCollection::new();
        rc.insert(1);
        assert!(rc.remove(1));
        assert!(!rc.remove(1));

        let mut rc = RandomizedCollection::new();
        for val in [1, 2, 3] {
            rc.insert(val);
        }
        assert!(rc.remove(1)); // 3 moves into index 0
        assert_eq!(rc.array, [3, 2]);

        let mut rc = RandomizedCollection::new();
        for val in [1, 2, 1] {
            rc.insert(val);
        }
        assert!(rc.remove(1)); // the last element is a copy of 1
        assert_eq!(rc.array, [1, 2]);
        assert_eq!(rc.indices[&1], HashSet::from([0]));
        assert_eq!(rc.indices[&2], HashSet::from([1]));
    }

    #[test]
    fn randomized_collection_leetcode_example() {
        let mut rc = RandomizedCollection::new();
        assert!(rc.insert(1));
        assert!(!rc.insert(1));
        assert!(rc.insert(2));
        assert!([1, 2].contains(&rc.get_random()));
        assert!(rc.remove(1));
        assert!([1, 2].contains(&rc.get_random()));
        let mut array = rc.array.clone();
        array.sort_unstable();
        assert_eq!(array, [1, 2]);
    }

    #[test]
    fn randomized_collection_matches_model() {
        // as Test_RandomizedCollection_matchesModel
        let mut next = lcg(381);
        let mut rc = RandomizedCollection::new();
        let mut counts: BTreeMap<i32, usize> = BTreeMap::new();
        for step in 0..3000 {
            let val = next(8) as i32; // few values, so the last element is often a copy
            if next(2) == 0 {
                assert_eq!(rc.insert(val), !counts.contains_key(&val), "step {step}");
                *counts.entry(val).or_default() += 1;
            } else {
                assert_eq!(rc.remove(val), counts.contains_key(&val), "step {step}");
                if let Some(count) = counts.get_mut(&val) {
                    *count -= 1;
                    if *count == 0 {
                        counts.remove(&val);
                    }
                }
            }
            assert_eq!(
                rc.array.len(),
                counts.values().sum::<usize>(),
                "step {step}"
            );
            assert_eq!(rc.indices.len(), counts.len(), "step {step}");
            for (val, idxs) in &rc.indices {
                assert_eq!(idxs.len(), counts[val], "step {step}");
                assert!(idxs.iter().all(|&i| rc.array[i] == *val), "step {step}");
            }
        }
    }
}
