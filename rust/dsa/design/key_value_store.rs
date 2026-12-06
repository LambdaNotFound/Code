//! Transactional key-value store (not a LeetCode problem)

use std::collections::HashMap;

/**
 * Transactional key-value store
 *
 * BEGIN        → push a new layer onto the stack
 * COMMIT       → merge the top layer into the one below, or into base when it is the last
 * ROLLBACK     → discard the top layer
 * GET          → search layers top to bottom and return the first hit; a delete mark is a miss
 * SET/DELETE   → write to the top layer, or straight to base with no transaction open
 *
 * A delete inside a transaction can't just remove the key from the top layer,
 * because a lower layer or base may still hold it. So the layer records a
 * delete mark (None), get stops at it, and the last commit turns it into a
 * real delete from base.
 *
 * Time: set, delete, begin, rollback O(1); get O(d) with d open transactions;
 * commit O(k) for the k keys written in the top layer
 * Space: O(keys in base + keys written across open layers)
 * translated from go/dsa/design/key_value_store.go
 */
#[derive(Default)]
pub struct KvStore {
    base: HashMap<String, String>,
    layers: Vec<HashMap<String, Option<String>>>, // transaction stack; None marks a delete
}

impl KvStore {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn begin(&mut self) {
        self.layers.push(HashMap::new());
    }

    pub fn rollback(&mut self) {
        self.layers.pop().expect("no active transaction");
    }

    pub fn commit(&mut self) {
        let top = self.layers.pop().expect("no active transaction");
        match self.layers.last_mut() {
            Some(below) => below.extend(top), // delete marks carry down too
            None => {
                for (key, val) in top {
                    match val {
                        Some(val) => self.base.insert(key, val),
                        None => self.base.remove(&key),
                    };
                }
            }
        }
    }

    pub fn set(&mut self, key: &str, val: &str) {
        match self.layers.last_mut() {
            Some(layer) => layer.insert(key.to_string(), Some(val.to_string())),
            None => self.base.insert(key.to_string(), val.to_string()).map(Some),
        };
    }

    /// The key's value, or None when it is missing or deleted.
    pub fn get(&self, key: &str) -> Option<&str> {
        // the first layer that mentions the key decides
        for layer in self.layers.iter().rev() {
            if let Some(val) = layer.get(key) {
                return val.as_deref();
            }
        }
        self.base.get(key).map(String::as_str)
    }

    pub fn delete(&mut self, key: &str) {
        match self.layers.last_mut() {
            Some(layer) => {
                layer.insert(key.to_string(), None);
            }
            None => {
                self.base.remove(key);
            }
        }
    }
}

/**
 * Tests: Go's cases from go/dsa/design/key_value_store_test.go; Go's
 * (value, ok) pair is an Option here.
 */
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn basic() {
        let mut kv = KvStore::new();
        assert_eq!(kv.get("x"), None);
        kv.set("x", "hello");
        assert_eq!(kv.get("x"), Some("hello"));
        kv.set("x", "second");
        assert_eq!(kv.get("x"), Some("second"));
        kv.delete("x");
        assert_eq!(kv.get("x"), None);
        assert!(!kv.base.contains_key("x"));
        kv.delete("missing"); // deleting a missing key is a no-op
        assert_eq!(kv.get("missing"), None);
        kv.set("empty", ""); // an empty string is a value, not a delete
        assert_eq!(kv.get("empty"), Some(""));
    }

    #[test]
    fn rollback() {
        let mut kv = KvStore::new();
        kv.set("x", "base");
        kv.set("y", "base");
        kv.begin();
        kv.set("x", "txn");
        kv.delete("y");
        assert_eq!((kv.get("x"), kv.get("y")), (Some("txn"), None));
        kv.rollback();
        assert_eq!((kv.get("x"), kv.get("y")), (Some("base"), Some("base")));
    }

    #[test]
    #[should_panic(expected = "no active transaction")]
    fn rollback_without_transaction_panics() {
        KvStore::new().rollback();
    }

    #[test]
    #[should_panic(expected = "no active transaction")]
    fn commit_without_transaction_panics() {
        KvStore::new().commit();
    }

    #[test]
    fn commit() {
        let mut kv = KvStore::new();
        kv.set("x", "base");
        kv.set("y", "base");
        kv.begin();
        kv.set("x", "txn");
        kv.delete("y");
        kv.set("z", "new");
        kv.commit();
        assert_eq!(
            (kv.get("x"), kv.get("y"), kv.get("z")),
            (Some("txn"), None, Some("new"))
        );
        assert!(!kv.base.contains_key("y"));
        assert!(kv.layers.is_empty());

        let mut kv = KvStore::new(); // set after delete in one transaction keeps the value
        kv.set("x", "base");
        kv.begin();
        kv.delete("x");
        kv.set("x", "again");
        kv.commit();
        assert_eq!(kv.get("x"), Some("again"));

        let mut kv = KvStore::new(); // the layer shadows base during the transaction
        kv.set("a", "1");
        kv.begin();
        kv.set("b", "2");
        assert_eq!((kv.get("a"), kv.get("b")), (Some("1"), Some("2")));
    }

    #[test]
    fn nested() {
        let mut kv = KvStore::new();
        kv.set("a", "1");
        kv.begin();
        kv.set("a", "2");
        kv.begin();
        kv.set("a", "3");
        kv.commit(); // inner → outer layer
        assert_eq!((kv.get("a"), kv.layers.len()), (Some("3"), 1));
        kv.commit(); // outer → base
        assert_eq!((kv.get("a"), kv.layers.len()), (Some("3"), 0));

        let mut kv = KvStore::new(); // rollback inner keeps outer
        kv.begin();
        kv.set("x", "outer");
        kv.begin();
        kv.set("x", "inner");
        kv.rollback();
        assert_eq!((kv.get("x"), kv.layers.len()), (Some("outer"), 1));

        let mut kv = KvStore::new(); // a delete committed into the outer layer
        kv.set("x", "base");
        kv.begin();
        kv.begin();
        kv.delete("x");
        kv.commit();
        assert_eq!(kv.get("x"), None);
        kv.rollback(); // drops the outer layer, mark and all
        assert_eq!(kv.get("x"), Some("base"));
    }
}
