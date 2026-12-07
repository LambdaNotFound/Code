//! Build and read LeetCode's linked lists without recursion. Dropping,
//! cloning, comparing or printing an `Option<Box<ListNode>>` recurses once per
//! node, so on a list of LeetCode's largest sizes those can overflow a test
//! thread's 2 MiB stack; these helpers walk the list instead.

use crate::types::ListNode;

/// The list holding `vals` in order, built back to front.
pub fn build_list(vals: &[i32]) -> Option<Box<ListNode>> {
    vals.iter()
        .rev()
        .fold(None, |next, &val| Some(Box::new(ListNode { val, next })))
}

/// The list's values in order. It takes the list and frees it one node at a time.
pub fn list_to_vec(mut head: Option<Box<ListNode>>) -> Vec<i32> {
    let mut vals = Vec::new();
    while let Some(mut node) = head {
        head = node.next.take();
        vals.push(node.val);
    }
    vals
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip() {
        for vals in [&[][..], &[7], &[3, 1, 2], &[-1, -1, 0]] {
            assert_eq!(list_to_vec(build_list(vals)), vals);
        }
    }

    #[test]
    fn long_list_never_recurses() {
        // a million nodes: a recursive drop would need far more than 2 MiB
        let vals: Vec<i32> = (0..1_000_000).collect();
        assert_eq!(list_to_vec(build_list(&vals)), vals);
    }
}
