//! LeetCode heap problems: merge k sorted lists

use std::cmp::Ordering;
use std::collections::BinaryHeap;

use crate::types::ListNode;

pub struct Solution;

impl Solution {
    /**
     * 23. Merge k Sorted Lists
     *
     * A min-heap holds each list's current head; pop the smallest, link it, and
     * push its successor. BinaryHeap needs an order on its items, so Head
     * wraps a node and orders by value, reversed to put the smallest on top.
     *
     * Time: O(N log k), N nodes in all
     * Space: O(k)
     * translated from go/dsa/heap/merge_k_lists.go
     */
    pub fn merge_k_lists(lists: Vec<Option<Box<ListNode>>>) -> Option<Box<ListNode>> {
        struct Head(Box<ListNode>);
        impl PartialEq for Head {
            fn eq(&self, other: &Self) -> bool {
                self.0.val == other.0.val
            }
        }
        impl Eq for Head {}
        impl PartialOrd for Head {
            fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
                Some(self.cmp(other))
            }
        }
        impl Ord for Head {
            fn cmp(&self, other: &Self) -> Ordering {
                other.0.val.cmp(&self.0.val) // reversed: the smallest value on top
            }
        }

        let mut heads: BinaryHeap<Head> = lists.into_iter().flatten().map(Head).collect();
        let mut dummy = Box::new(ListNode::new(0));
        let mut tail = &mut dummy;
        while let Some(Head(mut node)) = heads.pop() {
            if let Some(rest) = node.next.take() {
                heads.push(Head(rest)); // push the next item in its sorted list
            }
            tail = tail.next.insert(node);
        }
        dummy.next
    }
}

/**
 * Tests: LeetCode's examples, a check against sorting, and LeetCode's most
 * nodes. Long lists are read back with list_to_vec, which frees them a node
 * at a time.
 */
#[cfg(test)]
mod tests {
    use super::*;

    fn lcg(seed: u64) -> impl FnMut(u64) -> u64 {
        let mut state = seed;
        move |n| {
            state = state
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            (state >> 33) % n
        }
    }
    use crate::utils::{build_list, list_to_vec};

    #[test]
    fn merge_k_lists() {
        let cases: [(&[&[i32]], &[i32]); 4] = [
            (
                &[&[1, 4, 5], &[1, 3, 4], &[2, 6]],
                &[1, 1, 2, 3, 4, 4, 5, 6],
            ), // LeetCode example 1
            (&[], &[]),    // LeetCode example 2
            (&[&[]], &[]), // LeetCode example 3
            (&[&[], &[-1, 0], &[]], &[-1, 0]),
        ];
        for (lists, want) in cases {
            let lists = lists.iter().map(|vals| build_list(vals)).collect();
            assert_eq!(list_to_vec(Solution::merge_k_lists(lists)), want);
        }
    }

    #[test]
    fn merge_k_lists_matches_sorting() {
        let mut next = lcg(23);
        for _ in 0..200 {
            let lists: Vec<Vec<i32>> = (0..next(6))
                .map(|_| {
                    let mut vals: Vec<i32> = (0..next(6)).map(|_| next(21) as i32 - 10).collect();
                    vals.sort_unstable();
                    vals
                })
                .collect();
            let mut want: Vec<i32> = lists.concat();
            want.sort_unstable();
            let heads = lists.iter().map(|vals| build_list(vals)).collect();
            assert_eq!(
                list_to_vec(Solution::merge_k_lists(heads)),
                want,
                "{lists:?}"
            );
        }
    }

    #[test]
    fn merge_k_lists_largest_input() {
        // LeetCode's limits: 10⁴ lists, 10⁴ nodes in all
        let lists: Vec<Vec<i32>> = (0..10_000).map(|i| vec![i % 100]).collect();
        let mut want: Vec<i32> = lists.concat();
        want.sort_unstable();
        let heads = lists.iter().map(|vals| build_list(vals)).collect();
        assert_eq!(list_to_vec(Solution::merge_k_lists(heads)), want);
    }
}
