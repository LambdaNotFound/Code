//! Disjoint-set union: a forest where each set is a tree named by its root.
//!
//! Path halving plus union by size make each operation O(α(n)), effectively
//! constant. `find` takes `&mut self` because it rewrites parents. For
//! non-integer keys, map each key to an index once and reuse `Dsu`. Lines
//! marked SLOT change from problem to problem.

use std::collections::HashMap;
use std::hash::Hash;

/// Union-find over 0..n-1. 323, 547, 200.
pub struct Dsu {
    parent: Vec<usize>,
    size: Vec<usize>,
    count: usize, // number of sets
}

impl Dsu {
    pub fn new(n: usize) -> Self {
        Self {
            parent: (0..n).collect(),
            size: vec![1; n],
            count: n,
        }
    }

    pub fn find(&mut self, mut x: usize) -> usize {
        while self.parent[x] != x {
            self.parent[x] = self.parent[self.parent[x]]; // path halving
            x = self.parent[x];
        }
        x
    }

    /// Merges the sets of a and b; false if they were already one set.
    pub fn union(&mut self, a: usize, b: usize) -> bool {
        let (mut ra, mut rb) = (self.find(a), self.find(b));
        if ra == rb {
            return false;
        }
        if self.size[ra] < self.size[rb] {
            // SLOT: or pick the root by a rule (1061)
            std::mem::swap(&mut ra, &mut rb);
        }
        self.parent[rb] = ra;
        self.size[ra] += self.size[rb];
        self.count -= 1;
        true
    }

    pub fn size_of(&mut self, x: usize) -> usize {
        let root = self.find(x);
        self.size[root]
    }

    pub fn count(&self) -> usize {
        self.count
    }
}

/// Union-find over hashable keys: each new key gets the next index in an
/// inner `Dsu`, which grows as keys arrive. 721, 839, 947, 128.
pub struct KeyedDsu<K> {
    index: HashMap<K, usize>,
    dsu: Dsu,
}

impl<K: Hash + Eq> Default for KeyedDsu<K> {
    fn default() -> Self {
        Self {
            index: HashMap::new(),
            dsu: Dsu::new(0),
        }
    }
}

impl<K: Hash + Eq> KeyedDsu<K> {
    fn id(&mut self, key: K) -> usize {
        let next = self.index.len();
        let id = *self.index.entry(key).or_insert(next);
        if id == next {
            self.dsu.parent.push(id);
            self.dsu.size.push(1);
            self.dsu.count += 1;
        }
        id
    }

    pub fn union(&mut self, a: K, b: K) -> bool {
        let (ia, ib) = (self.id(a), self.id(b));
        self.dsu.union(ia, ib)
    }

    pub fn connected(&mut self, a: K, b: K) -> bool {
        let (ia, ib) = (self.id(a), self.id(b));
        self.dsu.find(ia) == self.dsu.find(ib)
    }

    pub fn count(&self) -> usize {
        self.dsu.count()
    }
}

/// Exactly n-1 edges and none closes a cycle. 261.
pub fn valid_tree(n: usize, edges: &[[usize; 2]]) -> bool {
    let mut d = Dsu::new(n);
    edges.len() + 1 == n && edges.iter().all(|&[u, v]| d.union(u, v))
}

/// First edge whose ends are already connected; nodes 1..n. 684, 1319.
pub fn find_redundant_connection(edges: &[[usize; 2]]) -> Option<[usize; 2]> {
    let mut d = Dsu::new(edges.len() + 1);
    edges.iter().copied().find(|&[u, v]| !d.union(u, v))
}

/// a/b queries from known ratios: weighted DSU, `ratio[x] = x / parent[x]`. 399, 990.
pub fn calc_equation(equations: &[[&str; 2]], values: &[f64], queries: &[[&str; 2]]) -> Vec<f64> {
    /// Root of x and x / root, compressing the path.
    fn find(x: usize, parent: &mut [usize], ratio: &mut [f64]) -> (usize, f64) {
        let p = parent[x];
        if p == x {
            return (x, 1.0);
        }
        let (root, to_root) = find(p, parent, ratio); // p / root
        parent[x] = root;
        ratio[x] *= to_root;
        (root, ratio[x])
    }
    let mut ids: HashMap<&str, usize> = HashMap::new();
    let (mut parent, mut ratio) = (Vec::new(), Vec::new());
    for (&[a, b], &v) in equations.iter().zip(values) {
        for x in [a, b] {
            if !ids.contains_key(x) {
                ids.insert(x, parent.len());
                parent.push(parent.len());
                ratio.push(1.0);
            }
        }
        let (ra, wa) = find(ids[a], &mut parent, &mut ratio); // a = wa·ra
        let (rb, wb) = find(ids[b], &mut parent, &mut ratio); // b = wb·rb
        if ra != rb {
            parent[ra] = rb;
            ratio[ra] = v * wb / wa; // a/b = v gives ra/rb = v·wb/wa
        }
    }
    queries
        .iter()
        .map(|&[a, b]| match (ids.get(a), ids.get(b)) {
            (Some(&ia), Some(&ib)) => {
                let (ra, wa) = find(ia, &mut parent, &mut ratio);
                let (rb, wb) = find(ib, &mut parent, &mut ratio);
                if ra == rb { wa / wb } else { -1.0 }
            }
            _ => -1.0,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dsu() {
        let mut d = Dsu::new(5);
        assert_eq!(
            [d.union(0, 1), d.union(1, 2), d.union(0, 2), d.union(3, 4)],
            [true, true, false, true]
        );
        assert_eq!((d.count(), d.size_of(2), d.size_of(4)), (2, 3, 2));
        assert!(d.find(0) == d.find(2) && d.find(0) != d.find(3));
    }

    #[test]
    fn keyed() {
        let mut d = KeyedDsu::default();
        assert!(d.union("alice@x", "alice@y") && d.union("bob@x", "bob@y"));
        assert!(!d.union("alice@y", "alice@x"));
        assert_eq!(d.count(), 2);
        assert!(!d.connected("carol", "alice@x"));
        assert_eq!(d.count(), 3);
    }

    #[test]
    fn applications() {
        assert!(valid_tree(5, &[[0, 1], [0, 2], [0, 3], [1, 4]]));
        assert!(!valid_tree(5, &[[0, 1], [1, 2], [2, 3], [1, 3], [1, 4]]));
        assert!(!valid_tree(4, &[[0, 1], [2, 3]]));
        assert_eq!(
            find_redundant_connection(&[[1, 2], [1, 3], [2, 3]]),
            Some([2, 3])
        );
        assert_eq!(
            find_redundant_connection(&[[1, 2], [2, 3], [3, 4], [1, 4], [1, 5]]),
            Some([1, 4])
        );
    }

    #[test]
    fn weighted() {
        let got = calc_equation(
            &[["a", "b"], ["b", "c"]],
            &[2.0, 3.0],
            &[["a", "c"], ["b", "a"], ["a", "e"], ["a", "a"], ["x", "x"]],
        );
        assert_eq!(got, [6.0, 0.5, -1.0, 1.0, -1.0]);
    }
}
