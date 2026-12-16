//! Singly linked lists on LeetCode's `Option<Box<ListNode>>`: in-place
//! reversal, fast/slow pointers, removal at a distance from the end, and
//! merging behind a dummy head.
//!
//! A `Box` has one owner, so two `&mut` cursors into one list can't coexist,
//! and a cycle can't be built at all (141 has no Rust template on
//! LeetCode). The moves that work: `take()` a link to own it,
//! `as_deref()` to walk with shared references, and `Option::insert` to
//! append and get a cursor back. Lines marked SLOT change from problem to
//! problem.

/// LeetCode's singly linked list node.
#[derive(PartialEq, Eq, Clone, Debug)]
pub struct ListNode {
    pub val: i32,
    pub next: Option<Box<ListNode>>,
}

impl ListNode {
    pub fn new(val: i32) -> Self {
        ListNode { next: None, val }
    }
}

pub type List = Option<Box<ListNode>>;

/// Reverses in place: `take()` each node off the front and push it onto
/// `prev`. 206, 92, 25, 234, 143.
pub fn reverse(mut head: List) -> List {
    let mut prev = None;
    while let Some(mut node) = head {
        head = node.next.take();
        node.next = prev;
        prev = Some(node);
    }
    prev
}

/// The middle node (the second of two) with shared-reference fast/slow
/// pointers. LeetCode's 876 wants an owned list: count the length, then
/// advance `head = head?.next` that many times. 876, 234, 143.
pub fn middle(head: &List) -> Option<&ListNode> {
    let (mut slow, mut fast) = (head.as_deref(), head.as_deref());
    while let Some(next) = fast.and_then(|f| f.next.as_deref()) {
        slow = slow.and_then(|s| s.next.as_deref());
        fast = next.next.as_deref();
    }
    slow
}

/// Removes the nth node from the end. With one `&mut` cursor at a time,
/// count the length first, then walk to the node before the target. 19, 61.
pub fn remove_nth_from_end(head: List, n: usize) -> List {
    let mut dummy = Box::new(ListNode { val: 0, next: head });
    let len = std::iter::successors(dummy.next.as_deref(), |node| node.next.as_deref()).count();
    let mut cur = &mut dummy;
    for _ in 0..len - n {
        // SLOT: how far to walk
        cur = cur.next.as_mut().expect("n <= len");
    }
    let removed = cur.next.take();
    cur.next = removed.and_then(|node| node.next);
    dummy.next
}

/// Merges two sorted lists behind a dummy head. 21, 23, 2, 328, 86.
pub fn merge_two(mut a: List, mut b: List) -> List {
    let mut dummy = Box::new(ListNode::new(0));
    let mut tail = &mut dummy;
    while let (Some(x), Some(y)) = (&a, &b) {
        let src = if x.val <= y.val { &mut a } else { &mut b }; // SLOT: which node goes next
        if let Some(mut node) = src.take() {
            *src = node.next.take();
            tail = tail.next.insert(node);
        }
    }
    tail.next = a.or(b);
    dummy.next
}

#[cfg(test)]
mod tests {
    use super::*;

    fn from_vec(vals: &[i32]) -> List {
        vals.iter()
            .rev()
            .fold(None, |next, &val| Some(Box::new(ListNode { val, next })))
    }

    fn to_vec(mut head: List) -> Vec<i32> {
        let mut out = Vec::new();
        while let Some(node) = head {
            out.push(node.val);
            head = node.next; // frees one node at a time: no deep recursive drop
        }
        out
    }

    #[test]
    fn reversal() {
        assert_eq!(to_vec(reverse(from_vec(&[1, 2, 3, 4, 5]))), [5, 4, 3, 2, 1]);
        assert_eq!(reverse(None), None);
    }

    #[test]
    fn fast_slow() {
        assert_eq!(middle(&from_vec(&[1, 2, 3, 4, 5])).map(|n| n.val), Some(3));
        assert_eq!(
            middle(&from_vec(&[1, 2, 3, 4, 5, 6])).map(|n| n.val),
            Some(4)
        );
        assert_eq!(middle(&None).map(|n| n.val), None);
    }

    #[test]
    fn removal_and_merge() {
        assert_eq!(
            to_vec(remove_nth_from_end(from_vec(&[1, 2, 3, 4, 5]), 2)),
            [1, 2, 3, 5]
        );
        assert_eq!(remove_nth_from_end(from_vec(&[1]), 1), None);
        assert_eq!(
            to_vec(merge_two(from_vec(&[1, 2, 4]), from_vec(&[1, 3, 4]))),
            [1, 1, 2, 3, 4, 4]
        );
    }

    #[test]
    fn long_list_does_not_overflow() {
        let long: Vec<i32> = (0..100_000).collect();
        assert_eq!(to_vec(reverse(from_vec(&long))).len(), 100_000);
    }
}
