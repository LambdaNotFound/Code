//! LeetCode design problems: max stack

use std::collections::{BTreeMap, BinaryHeap, HashSet};

/**
 * 716. Max Stack
 *
 * Design a max stack that supports push, pop, top, peekMax and popMax. If
 * there is more than one maximum element, popMax removes only the top-most one.
 *
 * Doubly linked list in push order, plus a map from each value to its list
 * nodes in push order, so the last one is the top-most copy. Go has no tree
 * map and scans its map's keys for the max; BTreeMap keeps them sorted, so
 * this is the O(log n) version Go's comment describes. The list lives in a
 * Vec with slot links, as in 146, and freed slots are reused.
 *
 * Time: push, pop, peek_max, pop_max O(log n); top O(1)
 * Space: O(n)
 * translated from go/dsa/design/max_stack.go
 */
pub struct MaxStack {
    nodes: Vec<Node>,                    // slots HEAD and TAIL are the dummies
    free: Vec<usize>,                    // slots freed by pop and pop_max
    by_value: BTreeMap<i32, Vec<usize>>, // value → its slots in push order
}

impl MaxStack {
    pub fn new() -> Self {
        let dummy = Node {
            val: 0,
            prev: HEAD,
            next: TAIL,
        };
        MaxStack {
            nodes: vec![dummy, dummy],
            free: Vec::new(),
            by_value: BTreeMap::new(),
        }
    }

    pub fn push(&mut self, x: i32) {
        let last = self.nodes[TAIL].prev;
        let node = Node {
            val: x,
            prev: last,
            next: TAIL,
        };
        let slot = match self.free.pop() {
            Some(slot) => {
                self.nodes[slot] = node;
                slot
            }
            None => {
                self.nodes.push(node);
                self.nodes.len() - 1
            }
        };
        self.nodes[last].next = slot;
        self.nodes[TAIL].prev = slot;
        self.by_value.entry(x).or_default().push(slot);
    }

    pub fn pop(&mut self) -> i32 {
        self.remove(self.nodes[TAIL].prev)
    }

    pub fn top(&self) -> i32 {
        self.nodes[self.nodes[TAIL].prev].val
    }

    pub fn peek_max(&self) -> i32 {
        let (&max, _) = self.by_value.last_key_value().expect("a non-empty stack");
        max
    }

    pub fn pop_max(&mut self) -> i32 {
        let (_, slots) = self.by_value.last_key_value().expect("a non-empty stack");
        self.remove(slots[slots.len() - 1]) // the most recently pushed copy
    }

    /// Unlinks slot, which is the last entry of its value's slots, and returns its value.
    fn remove(&mut self, slot: usize) -> i32 {
        let Node { val, prev, next } = self.nodes[slot];
        self.nodes[prev].next = next;
        self.nodes[next].prev = prev;
        self.free.push(slot);

        let slots = self
            .by_value
            .get_mut(&val)
            .expect("every value in the list is indexed");
        slots.pop();
        if slots.is_empty() {
            self.by_value.remove(&val);
        }
        val
    }
}

impl Default for MaxStack {
    fn default() -> Self {
        Self::new()
    }
}

const HEAD: usize = 0;
const TAIL: usize = 1;

#[derive(Clone, Copy)]
struct Node {
    val: i32,
    prev: usize,
    next: usize,
}

// MaxStackHeap: a stack and a max-heap over the same entries, with lazy
// deletion. Each push gets an id, and the heap breaks ties by the larger id,
// so pop_max takes the top-most copy. pop removes an entry from the stack only
// and pop_max from the heap only, marking its id removed; the other structure
// drops it when it next reaches its top, which is why top and peek_max take
// &mut self. This is LeetCode's follow-up.
// Time: push O(log n); pop, top O(1) amortized; peek_max, pop_max O(log n) amortized
// Space: O(n)
#[derive(Default)]
pub struct MaxStackHeap {
    stack: Vec<(i32, usize)>,       // (val, id)
    heap: BinaryHeap<(i32, usize)>, // max by val, then by id
    removed: HashSet<usize>,        // ids gone from one structure, still in the other
    next_id: usize,
}

impl MaxStackHeap {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn push(&mut self, x: i32) {
        self.stack.push((x, self.next_id));
        self.heap.push((x, self.next_id));
        self.next_id += 1;
    }

    pub fn pop(&mut self) -> i32 {
        self.trim_stack();
        let (val, id) = self.stack.pop().expect("a non-empty stack");
        self.removed.insert(id); // still in the heap
        val
    }

    pub fn top(&mut self) -> i32 {
        self.trim_stack();
        self.stack.last().expect("a non-empty stack").0
    }

    pub fn peek_max(&mut self) -> i32 {
        self.trim_heap();
        self.heap.peek().expect("a non-empty stack").0
    }

    pub fn pop_max(&mut self) -> i32 {
        self.trim_heap();
        let (val, id) = self.heap.pop().expect("a non-empty stack");
        self.removed.insert(id); // still in the stack
        val
    }

    // Each id leaves both structures once, so its mark can go too.
    fn trim_stack(&mut self) {
        while let Some(&(_, id)) = self.stack.last() {
            if !self.removed.remove(&id) {
                break;
            }
            self.stack.pop();
        }
    }

    fn trim_heap(&mut self) {
        while let Some(&(_, id)) = self.heap.peek() {
            if !self.removed.remove(&id) {
                break;
            }
            self.heap.pop();
        }
    }
}

/**
 * Tests: Go's cases from go/dsa/design/max_stack_test.go, run on both
 * versions, plus a check against a plain Vec.
 */
#[cfg(test)]
mod tests {
    use super::*;

    trait MaxStacker {
        fn push(&mut self, x: i32);
        fn pop(&mut self) -> i32;
        fn top(&mut self) -> i32;
        fn peek_max(&mut self) -> i32;
        fn pop_max(&mut self) -> i32;
    }

    macro_rules! max_stacker {
        ($t:ty) => {
            impl MaxStacker for $t {
                fn push(&mut self, x: i32) {
                    <$t>::push(self, x)
                }
                fn pop(&mut self) -> i32 {
                    <$t>::pop(self)
                }
                fn top(&mut self) -> i32 {
                    <$t>::top(self)
                }
                fn peek_max(&mut self) -> i32 {
                    <$t>::peek_max(self)
                }
                fn pop_max(&mut self) -> i32 {
                    <$t>::pop_max(self)
                }
            }
        };
    }
    max_stacker!(MaxStack);
    max_stacker!(MaxStackHeap);

    fn stacks() -> [(&'static str, Box<dyn MaxStacker>); 2] {
        [
            ("list_tree_map", Box::new(MaxStack::new())),
            ("heap", Box::new(MaxStackHeap::new())),
        ]
    }

    #[derive(Clone, Copy)]
    enum Op {
        Push(i32),
        Pop(i32),
        Top(i32),
        PeekMax(i32),
        PopMax(i32),
    }
    use Op::*;

    #[test]
    fn max_stack() {
        let cases: [&[Op]; 9] = [
            // same cases as Test_MaxStack in go/dsa/design/max_stack_test.go
            &[Push(1), Push(2), Push(3), Pop(3), Pop(2), Pop(1)],
            &[Push(5), Top(5), Top(5), Pop(5)],
            &[Push(3), Push(1), Push(5), Push(2), PeekMax(5)],
            &[Push(1), Push(5), Push(3), PopMax(5), Top(3), PeekMax(3)],
            &[
                Push(5),
                Push(1),
                Push(5),
                PopMax(5),
                Top(1),
                PeekMax(5),
                PopMax(5),
                Top(1),
            ],
            &[
                Push(5),
                Push(1),
                Push(5),
                Top(5),
                PopMax(5),
                Top(1),
                PeekMax(5),
                Pop(1),
                Top(5),
            ], // LeetCode's
            &[Push(2), Push(4), Push(1), PopMax(4), Pop(1), Top(2)],
            &[Push(1), Push(9), Pop(9), PeekMax(1), Top(1)],
            &[
                Push(-10_000_000),
                Push(10_000_000),
                Push(-1),
                PopMax(10_000_000),
                PeekMax(-1),
                Pop(-1),
                PeekMax(-10_000_000),
            ],
        ];
        for ops in cases {
            for (name, mut s) in stacks() {
                for (i, &op) in ops.iter().enumerate() {
                    match op {
                        Push(x) => s.push(x),
                        Pop(want) => assert_eq!(s.pop(), want, "{name} step {i}"),
                        Top(want) => assert_eq!(s.top(), want, "{name} step {i}"),
                        PeekMax(want) => assert_eq!(s.peek_max(), want, "{name} step {i}"),
                        PopMax(want) => assert_eq!(s.pop_max(), want, "{name} step {i}"),
                    }
                }
            }
        }
    }

    #[test]
    fn matches_model() {
        // as Test_MaxStack_matchesModel: a plain Vec, where peek_max scans for
        // the max and pop_max deletes its last occurrence
        for (name, mut s) in stacks() {
            let mut seed: u64 = 716;
            let mut next = |n: u64| {
                seed = seed
                    .wrapping_mul(6364136223846793005)
                    .wrapping_add(1442695040888963407);
                (seed >> 33) % n
            };
            let mut model: Vec<i32> = Vec::new();
            for step in 0..5000 {
                let op = next(5);
                if model.is_empty() || op == 0 {
                    let val = next(20) as i32 - 10; // small range, so duplicates are common
                    s.push(val);
                    model.push(val);
                    continue;
                }
                let last_max = (0..model.len()).max_by_key(|&i| (model[i], i)).unwrap_or(0);
                match op {
                    1 => assert_eq!(Some(s.pop()), model.pop(), "{name} step {step}"),
                    2 => assert_eq!(s.top(), model[model.len() - 1], "{name} step {step}"),
                    3 => assert_eq!(s.peek_max(), model[last_max], "{name} step {step}"),
                    _ => assert_eq!(s.pop_max(), model.remove(last_max), "{name} step {step}"),
                }
            }
        }
    }

    #[test]
    fn freed_slots_are_reused() {
        let mut s = MaxStack::new();
        for round in 0..100 {
            s.push(round);
            s.push(-round);
            s.pop_max();
            s.pop();
        }
        assert_eq!(s.nodes.len(), 4); // two dummies and two slots
    }
}
