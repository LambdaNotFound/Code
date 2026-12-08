//! LeetCode linked list problems: sort list

use std::iter::successors;

use super::linked_list::{Solution as ListSolution, split_off};
use crate::types::ListNode;

pub struct Solution;

impl Solution {
    /**
     * 148. Sort List
     *
     * Top-down merge sort: cut the list after its first half (Go finds the
     * middle with slow and fast pointers; here the count does), sort each
     * half, and merge the halves with 21's merge_two_lists, which relinks
     * nodes in a loop: a recursive merge would go one frame per node deep.
     * divide_and_conquer/merge_sort.rs has the same approach.
     *
     * Time: O(n log n)
     * Space: O(log n) for the recursion
     * translated from go/dsa/linked_list/merge_sort.go
     */
    pub fn sort_list(head: Option<Box<ListNode>>) -> Option<Box<ListNode>> {
        let count = successors(head.as_deref(), |node| node.next.as_deref()).count();
        if count < 2 {
            return head;
        }
        let mut first = head;
        let second = split_off(&mut first, count.div_ceil(2));
        ListSolution::merge_two_lists(Self::sort_list(first), Self::sort_list(second))
    }

    // sort_list_bottom_up: LeetCode's follow-up, O(1) space. Merge runs of
    // width 1, 2, 4, … in passes over the list: each step splits two runs
    // off the front of what is left, merges them with 21's merge_two_lists,
    // and appends the result to the part already passed over. A pass whose
    // run covers the whole list is the last.
    // Time: O(n log n)
    // Space: O(1)
    pub fn sort_list_bottom_up(head: Option<Box<ListNode>>) -> Option<Box<ListNode>> {
        let count = successors(head.as_deref(), |node| node.next.as_deref()).count();
        let mut sorted = head;
        let mut width = 1;
        while width < count {
            let mut rest = sorted.take();
            let mut tail = &mut sorted;
            while rest.is_some() {
                let mut left = rest;
                let mut right = split_off(&mut left, width);
                rest = split_off(&mut right, width);
                *tail = ListSolution::merge_two_lists(left, right);
                while let Some(node) = tail {
                    tail = &mut node.next;
                }
            }
            width *= 2;
        }
        sorted
    }
}

/**
 * Tests: Go's cases from go/dsa/linked_list/merge_sort_test.go for both
 * versions, a check against sorting a Vec, and LeetCode's most nodes.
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

    type Sort = fn(Option<Box<ListNode>>) -> Option<Box<ListNode>>;
    const VERSIONS: [(&str, Sort); 2] = [
        ("top_down", Solution::sort_list),
        ("bottom_up", Solution::sort_list_bottom_up),
    ];

    #[test]
    fn sort_list() {
        // same cases as Test_sortList in go/dsa/linked_list/merge_sort_test.go
        let cases: [(&[i32], &[i32]); 9] = [
            (&[4, 2, 1, 3], &[1, 2, 3, 4]),
            (&[5, 4, 3, 2, 1], &[1, 2, 3, 4, 5]),
            (&[1, 2, 3, 4, 5], &[1, 2, 3, 4, 5]),
            (&[3, 1, 2, 1, 3], &[1, 1, 2, 3, 3]),
            (&[1], &[1]),
            (&[1, 2], &[1, 2]),
            (&[2, 1], &[1, 2]),
            (&[2, 2, 2], &[2, 2, 2]),
            (&[], &[]),
        ];
        for (name, sort) in VERSIONS {
            for (vals, want) in cases {
                assert_eq!(
                    list_to_vec(sort(build_list(vals))),
                    want,
                    "{name}: {vals:?}"
                );
            }
        }
    }

    #[test]
    fn sort_list_matches_sorting() {
        let mut next = lcg(148);
        for _ in 0..300 {
            let vals: Vec<i32> = (0..next(21)).map(|_| next(10) as i32).collect();
            let mut want = vals.clone();
            want.sort_unstable();
            for (name, sort) in VERSIONS {
                assert_eq!(
                    list_to_vec(sort(build_list(&vals))),
                    want,
                    "{name}: {vals:?}"
                );
            }
        }
        // LeetCode's 5 × 10⁴ nodes, falling
        let vals: Vec<i32> = (0..50_000).map(|i| 100_000 - 4 * i).collect();
        let mut want = vals.clone();
        want.sort_unstable();
        for (name, sort) in VERSIONS {
            assert_eq!(list_to_vec(sort(build_list(&vals))), want, "{name}");
        }
    }
}
