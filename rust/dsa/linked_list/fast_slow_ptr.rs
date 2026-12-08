//! LeetCode linked list problems on fast and slow pointers: reorder list,
//! palindrome linked list
//!
//! Go finds the middle with fast and slow pointers; a Box list can only be
//! cut through one cursor, so these count the nodes and split there with
//! linked_list.rs's split_off.

use std::iter::successors;

use super::linked_list::{Solution as ListSolution, split_off};
use crate::types::ListNode;

pub struct Solution;

impl Solution {
    /**
     * 143. Reorder List
     *
     * L0 → Ln → L1 → Ln-1 → …: cut the list after its first half (the longer
     * half when the length is odd), reverse the second half with 206's
     * reverse_list, then take nodes from the two halves in turn. Swapping
     * which half is next after each node does the alternating.
     *
     * Time: O(n)
     * Space: O(1)
     * translated from go/dsa/linked_list/fast_slow_ptr.go
     */
    pub fn reorder_list(head: &mut Option<Box<ListNode>>) {
        let count = successors(head.as_deref(), |node| node.next.as_deref()).count();
        let back = ListSolution::reverse_list(split_off(head, count.div_ceil(2)));
        let (mut take_from, mut other) = (head.take(), back);
        let mut tail = head;
        while let Some(mut node) = take_from {
            take_from = other;
            other = node.next.take();
            tail = &mut tail.insert(node).next;
        }
    }

    /**
     * 234. Palindrome Linked List
     *
     * Split off the second half (the middle node with it when the length is
     * odd), reverse it with 206's reverse_list, and compare it with the first
     * half. Rust takes the list by value, so unlike Go there is no caller's
     * list to restore; instead each node is dropped as it is compared, so a
     * long list is never dropped all at once, which recurses once per node.
     *
     * Time: O(n)
     * Space: O(1)
     * translated from go/dsa/linked_list/fast_slow_ptr.go
     */
    pub fn is_palindrome(head: Option<Box<ListNode>>) -> bool {
        let count = successors(head.as_deref(), |node| node.next.as_deref()).count();
        let mut front = head;
        let mut back = ListSolution::reverse_list(split_off(&mut front, count / 2));
        let mut palindrome = true;
        while let (Some(a), Some(b)) = (front, back) {
            palindrome &= a.val == b.val;
            front = a.next;
            back = b.next;
        }
        palindrome
    }
}

/**
 * Tests: Go's cases from go/dsa/linked_list/fast_slow_ptr_test.go, checks
 * against the same change made to a Vec, and LeetCode-size inputs.
 */
#[cfg(test)]
mod tests {
    use super::*;
    use crate::utils::{build_list, list_to_vec};

    fn lcg(seed: u64) -> impl FnMut(u64) -> u64 {
        let mut state = seed;
        move |n| {
            state = state
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            (state >> 33) % n
        }
    }

    fn reordered(vals: &[i32]) -> Vec<i32> {
        let mut head = build_list(vals);
        Solution::reorder_list(&mut head);
        list_to_vec(head)
    }

    #[test]
    fn reorder_list() {
        // same cases as Test_reorderList in go/dsa/linked_list/fast_slow_ptr_test.go
        let cases: [(&[i32], &[i32]); 5] = [
            (&[1, 2, 3, 4, 5], &[1, 5, 2, 4, 3]),
            (&[1, 2, 3, 4], &[1, 4, 2, 3]),
            (&[1, 2], &[1, 2]),
            (&[1], &[1]),
            (&[1, 2, 3], &[1, 3, 2]),
        ];
        for (vals, want) in cases {
            assert_eq!(reordered(vals), want, "{vals:?}");
        }
    }

    #[test]
    fn is_palindrome() {
        // same cases as Test_isPalindrome in go/dsa/linked_list/fast_slow_ptr_test.go
        let cases: [(&[i32], bool); 7] = [
            (&[1, 2, 1], true),
            (&[1, 2, 2, 1], true),
            (&[1, 2, 3], false),
            (&[5], true),
            (&[1, 1], true),
            (&[1, 2], false),
            (&[1, 2, 3, 2, 1], true),
        ];
        for (vals, want) in cases {
            assert_eq!(Solution::is_palindrome(build_list(vals)), want, "{vals:?}");
        }
    }

    #[test]
    fn matches_vec_operations() {
        let mut next = lcg(143);
        for _ in 0..300 {
            let vals: Vec<i32> = (0..1 + next(12)).map(|_| next(2) as i32).collect(); // 0s and 1s: many palindromes
            let n = vals.len();
            let want: Vec<i32> = (0..n)
                .map(|i| {
                    if i % 2 == 0 {
                        vals[i / 2]
                    } else {
                        vals[n - 1 - i / 2]
                    }
                })
                .collect();
            assert_eq!(reordered(&vals), want, "143: {vals:?}");
            let mut mirrored = vals.clone();
            mirrored.reverse();
            assert_eq!(
                Solution::is_palindrome(build_list(&vals)),
                vals == mirrored,
                "234: {vals:?}"
            );
        }
    }

    #[test]
    fn largest_inputs() {
        // LeetCode's 5 × 10⁴ nodes for 143 and 10⁵ for 234, whose answer is
        // decided by the last pair compared
        let vals: Vec<i32> = (0..50_000).collect();
        let got = reordered(&vals);
        assert_eq!((got[0], got[1], got[49_999]), (0, 49_999, 25_000));
        let mut vals: Vec<i32> = (0..100_000).map(|i| i.min(99_999 - i)).collect();
        assert!(Solution::is_palindrome(build_list(&vals)));
        vals[49_999] = -1;
        assert!(!Solution::is_palindrome(build_list(&vals)));
    }
}
