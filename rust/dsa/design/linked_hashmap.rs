//! LeetCode design problems: first unique number

use std::collections::HashMap;

/**
 * 1429. First Unique Number
 *
 * You have a queue of integers, you need to retrieve the first unique integer in the queue.
 * Implement the FirstUnique class:
 *
 * FirstUnique(nums) — initializes the object with the numbers in the queue
 * showFirstUnique() — returns the value of the first unique integer, or -1 if none exists
 * add(value) — inserts value into the queue
 *
 * HashMap    → O(1) key lookup
 * LinkedList → maintains insertion order
 *
 * The values themselves are unique keys, so the linked list links values to
 * values: links maps each still-unique value to its neighbours, with no node
 * handles to manage. Go guards its list with a sync.RWMutex inside the type;
 * in Rust add already needs &mut self, so sharing a FirstUnique across
 * threads is Arc<RwLock<FirstUnique>> at the call site, and the type needs no
 * lock of its own.
 *
 * Time: constructor O(n); add, show_first_unique O(1) average
 * Space: O(distinct values), since freq remembers every value ever added
 * translated from go/dsa/design/linked_hashmap.go
 */
#[derive(Default)]
pub struct FirstUnique {
    freq: HashMap<i32, u32>,    // num → count
    links: HashMap<i32, Links>, // the unique values in arrival order, linked by value
    head: Option<i32>,
    tail: Option<i32>,
}

struct Links {
    prev: Option<i32>,
    next: Option<i32>,
}

impl FirstUnique {
    pub fn new(nums: Vec<i32>) -> Self {
        let mut fu = Self::default();
        for num in nums {
            fu.add(num);
        }
        fu
    }

    pub fn show_first_unique(&self) -> i32 {
        self.head.unwrap_or(-1)
    }

    pub fn add(&mut self, value: i32) {
        let count = self.freq.entry(value).or_default();
        *count += 1;
        match *count {
            1 => self.append(value), // first occurrence — add to linked list
            2 => self.remove(value), // became duplicate — remove from linked list
            _ => {}                  // already removed, nothing to do
        }
    }

    // append to tail — O(1)
    fn append(&mut self, value: i32) {
        self.links.insert(
            value,
            Links {
                prev: self.tail,
                next: None,
            },
        );
        match self.tail {
            Some(tail) => self.links.get_mut(&tail).expect("tail is linked").next = Some(value),
            None => self.head = Some(value),
        }
        self.tail = Some(value);
    }

    // remove a value from the linked list — O(1)
    fn remove(&mut self, value: i32) {
        let Some(Links { prev, next }) = self.links.remove(&value) else {
            return;
        };
        match prev {
            Some(prev) => self.links.get_mut(&prev).expect("prev is linked").next = next,
            None => self.head = next,
        }
        match next {
            Some(next) => self.links.get_mut(&next).expect("next is linked").prev = prev,
            None => self.tail = prev,
        }
    }
}

/**
 * Tests: Go's cases from go/dsa/design/linked_hashmap_test.go, including its
 * concurrent scenarios through Arc<RwLock<FirstUnique>>.
 */
#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::{Arc, RwLock};
    use std::thread;

    #[derive(Clone, Copy)]
    enum Op {
        Add(i32),
        Show(i32),
    }
    use Op::{Add, Show};

    #[test]
    fn first_unique() {
        let many_adds_of_1: Vec<Op> = std::iter::repeat_n(Add(1), 100).chain([Show(-1)]).collect();
        let some_adds_of_1: Vec<Op> = std::iter::repeat_n(Add(1), 50).chain([Show(2)]).collect();
        let cases: [(&[i32], &[Op]); 15] = [
            // same cases as Test_FirstUnique in go/dsa/design/linked_hashmap_test.go
            (
                &[2, 3, 5],
                &[Show(2), Add(5), Show(2), Add(2), Show(3), Add(3), Show(-1)],
            ), // LeetCode 1
            (&[7; 10], &[Show(-1), Add(7), Show(-1), Add(3), Show(3)]), // LeetCode 2
            (
                &[2, 3, 5],
                &[Show(2), Add(5), Add(2), Add(3), Show(-1), Add(4), Show(4)],
            ),
            (&[], &[Show(-1)]),
            (&[42], &[Show(42)]),
            (&[42], &[Show(42), Add(42), Show(-1)]),
            (&[1, 1, 2, 2, 3, 3], &[Show(-1)]),
            (
                &[1, 2, 3],
                &[Show(1), Add(1), Show(2), Add(2), Show(3), Add(3), Show(-1)],
            ),
            (
                &[5, 3, 8],
                &[
                    Show(5),
                    Add(10),
                    Show(5),
                    Add(5),
                    Show(3),
                    Add(3),
                    Show(8),
                    Add(8),
                    Show(10),
                ],
            ),
            (&[1], &many_adds_of_1),
            (&[1, 2, 3], &some_adds_of_1),
            (&[3, 1, 2], &[Show(3); 10]),
            (&[1, 1], &[Show(-1), Add(5), Show(5)]),
            (
                &[1, 1, 2, 2],
                &[Show(-1), Add(3), Show(3), Add(4), Show(3), Add(3), Show(4)],
            ),
            (
                &[10, 20, 30],
                &[
                    Show(10),
                    Add(30),
                    Show(10),
                    Add(10),
                    Show(20),
                    Add(40),
                    Show(20),
                    Add(20),
                    Show(40),
                    Add(40),
                    Show(-1),
                ],
            ),
        ];
        for (init, ops) in cases {
            let mut fu = FirstUnique::new(init.to_vec());
            for (i, &op) in ops.iter().enumerate() {
                match op {
                    Add(value) => fu.add(value),
                    Show(want) => assert_eq!(fu.show_first_unique(), want, "{init:?} step {i}"),
                }
            }
            // links holds exactly the values that are still unique
            let unique = fu.freq.values().filter(|&&count| count == 1).count();
            assert_eq!(fu.links.len(), unique, "{init:?}");
        }
    }

    // same scenarios as Test_FirstUnique_Concurrent
    const THREADS: i32 = 50;

    #[test]
    fn concurrent_adds_distinct_values() {
        let fu = Arc::new(RwLock::new(FirstUnique::new(vec![])));
        thread::scope(|s| {
            for val in 1..=THREADS {
                let fu = Arc::clone(&fu);
                s.spawn(move || fu.write().unwrap().add(val));
            }
        });
        let fu = fu.read().unwrap();
        assert_ne!(fu.show_first_unique(), -1);
        assert_eq!(fu.links.len(), THREADS as usize);
    }

    #[test]
    fn concurrent_reads_only() {
        let fu = RwLock::new(FirstUnique::new(vec![7, 3, 5]));
        thread::scope(|s| {
            let handles: Vec<_> = (0..THREADS)
                .map(|_| s.spawn(|| fu.read().unwrap().show_first_unique()))
                .collect();
            for handle in handles {
                assert_eq!(handle.join().unwrap(), 7);
            }
        });
    }

    #[test]
    fn concurrent_mixed_reads_and_writes() {
        let fu = RwLock::new(FirstUnique::new(vec![]));
        thread::scope(|s| {
            for val in 1..=THREADS {
                let fu = &fu;
                s.spawn(move || fu.write().unwrap().add(val));
            }
            for _ in 0..THREADS {
                s.spawn(|| {
                    let v = fu.read().unwrap().show_first_unique();
                    assert!(v == -1 || (1..=THREADS).contains(&v), "{v} was never added");
                });
            }
        });
    }

    #[test]
    fn concurrent_same_value_becomes_duplicate() {
        let fu = RwLock::new(FirstUnique::new(vec![1, 2]));
        thread::scope(|s| {
            for _ in 0..THREADS {
                s.spawn(|| fu.write().unwrap().add(1));
            }
        });
        assert_eq!(fu.read().unwrap().show_first_unique(), 2);
    }
}
