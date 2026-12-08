//! LeetCode linked list problems: merge two lists, reverse, swap pairs,
//! reverse in k-groups, remove the nth from the end, middle, rotate, add two
//! numbers, odd-even
//!
//! Go's file also has 138 and 141, which LeetCode offers no Rust template
//! for. A Box list has one owner per node, so Go's fast and slow cursors, or
//! two cursors relinking one list, become a count of the nodes followed by
//! split_off and reattaching the pieces.

use std::iter::successors;

use crate::types::ListNode;

pub struct Solution;

impl Solution {
    /**
     * 21. Merge Two Sorted Lists
     *
     * Link the smaller head onto a dummy node's tail until one list runs out,
     * then attach the rest of the other. heap/merge_k_lists.rs merges k lists.
     *
     * Time: O(m + n)
     * Space: O(1)
     * translated from go/dsa/linked_list/linked_list.go
     */
    pub fn merge_two_lists(
        mut list1: Option<Box<ListNode>>,
        mut list2: Option<Box<ListNode>>,
    ) -> Option<Box<ListNode>> {
        let mut dummy = Box::new(ListNode::new(0));
        let mut tail = &mut dummy;
        while let (Some(a), Some(b)) = (&list1, &list2) {
            let smaller = if a.val < b.val {
                &mut list1
            } else {
                &mut list2
            };
            if let Some(mut node) = smaller.take() {
                *smaller = node.next.take();
                tail = tail.next.insert(node);
            }
        }
        tail.next = list1.or(list2);
        dummy.next
    }

    /**
     * 206. Reverse Linked List
     *
     * Walk the list once, pointing each node back at the one before it.
     *
     * Time: O(n)
     * Space: O(1)
     * translated from go/dsa/linked_list/linked_list.go
     */
    pub fn reverse_list(head: Option<Box<ListNode>>) -> Option<Box<ListNode>> {
        let (mut prev, mut cur) = (None, head);
        while let Some(mut node) = cur {
            cur = node.next.take();
            node.next = prev;
            prev = Some(node);
        }
        prev
    }

    // reverse_list_recursive: Go reverses everything after head, then hangs
    // head after tail, a pointer it kept to the reversed part's last node.
    // Rust can't keep one into a list it handed to the recursive call, so the
    // reversed part travels down instead: each call moves one node onto its
    // front. The same depth, one frame per node.
    // Time: O(n)
    // Space: O(n) for the recursion
    pub fn reverse_list_recursive(head: Option<Box<ListNode>>) -> Option<Box<ListNode>> {
        fn reverse(
            rest: Option<Box<ListNode>>,
            done: Option<Box<ListNode>>,
        ) -> Option<Box<ListNode>> {
            match rest {
                None => done,
                Some(mut node) => {
                    let next = node.next.take();
                    node.next = done;
                    reverse(next, Some(node))
                }
            }
        }
        reverse(head, None)
    }

    /**
     * 24. Swap Nodes in Pairs
     *
     * pre is the node before the pair, a dummy at first. Each swap relinks
     *
     *     pre -> first -> second -> rest
     * into
     *     pre -> second -> first -> rest
     *
     * and pre moves on to first, now the pair's second node. Option::insert
     * hands back a reference to what it stored, which is how pre follows the
     * nodes it just linked.
     *
     * Time: O(n)
     * Space: O(1)
     * translated from go/dsa/linked_list/linked_list.go
     */
    pub fn swap_pairs(head: Option<Box<ListNode>>) -> Option<Box<ListNode>> {
        let mut dummy = Box::new(ListNode { val: 0, next: head });
        let mut pre = &mut dummy;
        while let Some(mut first) = pre.next.take() {
            let Some(mut second) = first.next.take() else {
                pre.next = Some(first); // an odd node out stays last
                break;
            };
            first.next = second.next.take();
            pre = pre.next.insert(second).next.insert(first);
        }
        dummy.next
    }

    /**
     * 25. Reverse Nodes in k-Group
     *
     * Count the nodes, then for each of the count / k full groups: split the
     * group off the front of what is left, reverse it with 206's
     * reverse_list, and append it. A last group shorter than k is appended
     * as it is. Go reverses each group in place with two cursors, prev and
     * curr, into the list, which Box ownership doesn't allow.
     *
     * Time: O(n)
     * Space: O(1)
     * translated from go/dsa/linked_list/linked_list.go
     */
    pub fn reverse_k_group(head: Option<Box<ListNode>>, k: i32) -> Option<Box<ListNode>> {
        let k = k as usize;
        let count = successors(head.as_deref(), |node| node.next.as_deref()).count();
        let mut rest = head;
        let mut result = None;
        let mut tail = &mut result;
        for _ in 0..count / k {
            let after = split_off(&mut rest, k);
            *tail = Self::reverse_list(rest);
            rest = after;
            while let Some(node) = tail {
                tail = &mut node.next;
            }
        }
        *tail = rest;
        result
    }

    /**
     * 19. Remove Nth Node From End of List
     *
     * Go keeps fast n nodes ahead of slow and moves both in one pass. Two
     * cursors into one Box list can't coexist when one must change it, so
     * count the nodes first: the node to remove is at length - n from the
     * front. Walk a cursor there and link past it.
     *
     * Time: O(L), two passes
     * Space: O(1)
     * translated from go/dsa/linked_list/linked_list.go
     */
    pub fn remove_nth_from_end(head: Option<Box<ListNode>>, n: i32) -> Option<Box<ListNode>> {
        let length = successors(head.as_deref(), |node| node.next.as_deref()).count();
        let mut head = head;
        let mut cur = &mut head;
        for _ in 0..length - n as usize {
            cur = &mut cur.as_mut()?.next; // never None: n is at most the length
        }
        if let Some(removed) = cur.take() {
            *cur = removed.next;
        }
        head
    }

    /**
     * 876. Middle of the Linked List
     *
     * Go's fast and slow pointers stop slow at the second middle. slow's node
     * has to be handed back by value, so count the nodes and walk n / 2 steps
     * instead, dropping the first half one node at a time.
     *
     * Time: O(n)
     * Space: O(1)
     * translated from go/dsa/linked_list/linked_list.go
     */
    pub fn middle_node(head: Option<Box<ListNode>>) -> Option<Box<ListNode>> {
        let count = successors(head.as_deref(), |node| node.next.as_deref()).count();
        let mut middle = head;
        for _ in 0..count / 2 {
            middle = middle?.next;
        }
        middle
    }

    /**
     * 61. Rotate List
     *
     * Rotating by k moves the last k % length nodes to the front: split them
     * off after node length - k % length, then hang the old head after their
     * last node.
     *
     * Time: O(n)
     * Space: O(1)
     * translated from go/dsa/linked_list/linked_list.go
     */
    pub fn rotate_right(head: Option<Box<ListNode>>, k: i32) -> Option<Box<ListNode>> {
        let length = successors(head.as_deref(), |node| node.next.as_deref()).count();
        if length == 0 {
            return head;
        }
        let shift = k as usize % length; // the last `shift` nodes move to the front
        if shift == 0 {
            return head;
        }
        let mut head = head;
        let mut new_head = split_off(&mut head, length - shift);
        let mut tail = &mut new_head;
        while let Some(node) = tail {
            tail = &mut node.next;
        }
        *tail = head;
        new_head
    }

    /**
     * 2. Add Two Numbers
     *
     * The lists hold the digits lowest first, so add them as on paper, from
     * the front, carrying into the next node; a carry left at the end adds a
     * node.
     *
     * Time: O(max(m, n))
     * Space: O(1) beyond the answer
     * translated from go/dsa/linked_list/linked_list.go
     */
    pub fn add_two_numbers(
        l1: Option<Box<ListNode>>,
        l2: Option<Box<ListNode>>,
    ) -> Option<Box<ListNode>> {
        let (mut l1, mut l2) = (l1, l2);
        let mut dummy = Box::new(ListNode::new(0));
        let mut tail = &mut dummy;
        let mut carry = 0;
        while l1.is_some() || l2.is_some() || carry != 0 {
            let mut sum = carry;
            if let Some(node) = l1 {
                sum += node.val;
                l1 = node.next;
            }
            if let Some(node) = l2 {
                sum += node.val;
                l2 = node.next;
            }
            carry = sum / 10;
            tail = tail.next.insert(Box::new(ListNode::new(sum % 10)));
        }
        dummy.next
    }

    /**
     * 328. Odd Even Linked List
     *
     * Unlink the nodes into an odd-position list and an even-position list,
     * each behind a dummy, then hang the even list after the odd list's last
     * node. Go's oddEvenListClaude walks two cursors through one list, which
     * Box ownership doesn't allow, so it has no Rust version.
     *
     * Time: O(n)
     * Space: O(1)
     * translated from go/dsa/linked_list/linked_list.go
     */
    pub fn odd_even_list(head: Option<Box<ListNode>>) -> Option<Box<ListNode>> {
        let mut odd_dummy = Box::new(ListNode::new(0));
        let mut even_dummy = Box::new(ListNode::new(0));
        let (mut odd_tail, mut even_tail) = (&mut odd_dummy, &mut even_dummy);
        let (mut rest, mut odd) = (head, true);
        while let Some(mut node) = rest {
            rest = node.next.take();
            if odd {
                odd_tail = odd_tail.next.insert(node);
            } else {
                even_tail = even_tail.next.insert(node);
            }
            odd = !odd;
        }
        odd_tail.next = even_dummy.next;
        odd_dummy.next
    }
}

/// Detach list after its first `at` nodes and return the rest, or None when
/// the list has no more than `at` nodes. Shared by this folder's files.
pub fn split_off(list: &mut Option<Box<ListNode>>, at: usize) -> Option<Box<ListNode>> {
    let mut cur = list;
    for _ in 0..at {
        cur = &mut cur.as_mut()?.next;
    }
    cur.take()
}

/**
 * Tests: Go's cases from go/dsa/linked_list/linked_list_test.go, checks of
 * every function against the same change made to a Vec, and LeetCode-size
 * inputs. Lists are read back with list_to_vec, which frees them a node at a
 * time.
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

    type Unary = fn(Option<Box<ListNode>>) -> Option<Box<ListNode>>;
    type WithK = fn(Option<Box<ListNode>>, i32) -> Option<Box<ListNode>>;

    fn run(f: Unary, vals: &[i32]) -> Vec<i32> {
        list_to_vec(f(build_list(vals)))
    }

    fn run_k(f: WithK, vals: &[i32], k: i32) -> Vec<i32> {
        list_to_vec(f(build_list(vals), k))
    }

    #[test]
    fn merge_two_lists() {
        // same cases as Test_mergeTwoLists in go/dsa/linked_list/linked_list_test.go
        let cases: [(&[i32], &[i32], &[i32]); 6] = [
            (&[1, 3, 5, 7], &[2, 4, 6, 8], &[1, 2, 3, 4, 5, 6, 7, 8]),
            (&[], &[1, 2, 3], &[1, 2, 3]),
            (&[1, 2, 3], &[], &[1, 2, 3]),
            (&[], &[], &[]),
            (&[1, 2], &[3, 4, 5, 6], &[1, 2, 3, 4, 5, 6]),
            (&[1, 1, 2], &[1, 2, 3], &[1, 1, 1, 2, 2, 3]),
        ];
        for (a, b, want) in cases {
            assert_eq!(
                list_to_vec(Solution::merge_two_lists(build_list(a), build_list(b))),
                want,
                "{a:?} {b:?}"
            );
        }
    }

    #[test]
    fn unary_cases() {
        // same cases as Test_reverseList, Test_swapPairs, Test_middleNode and
        // Test_oddEvenList in go/dsa/linked_list/linked_list_test.go
        type Case = (&'static str, Unary, &'static [i32], &'static [i32]);
        let cases: [Case; 22] = [
            (
                "206",
                Solution::reverse_list,
                &[1, 2, 3, 4, 5],
                &[5, 4, 3, 2, 1],
            ),
            ("206", Solution::reverse_list, &[1], &[1]),
            ("206", Solution::reverse_list, &[1, 2], &[2, 1]),
            ("206", Solution::reverse_list, &[], &[]),
            (
                "206 recursive",
                Solution::reverse_list_recursive,
                &[1, 2, 3, 4, 5],
                &[5, 4, 3, 2, 1],
            ),
            (
                "206 recursive",
                Solution::reverse_list_recursive,
                &[1],
                &[1],
            ),
            (
                "206 recursive",
                Solution::reverse_list_recursive,
                &[1, 2],
                &[2, 1],
            ),
            ("206 recursive", Solution::reverse_list_recursive, &[], &[]),
            ("24", Solution::swap_pairs, &[1, 2, 3, 4], &[2, 1, 4, 3]),
            ("24", Solution::swap_pairs, &[1, 2, 3], &[2, 1, 3]),
            ("24", Solution::swap_pairs, &[1], &[1]),
            ("24", Solution::swap_pairs, &[], &[]),
            ("24", Solution::swap_pairs, &[1, 2], &[2, 1]),
            ("876", Solution::middle_node, &[1, 2, 3, 4, 5], &[3, 4, 5]),
            (
                "876",
                Solution::middle_node,
                &[1, 2, 3, 4, 5, 6],
                &[4, 5, 6],
            ),
            ("876", Solution::middle_node, &[1], &[1]),
            ("876", Solution::middle_node, &[1, 2], &[2]),
            (
                "328",
                Solution::odd_even_list,
                &[1, 2, 3, 4, 5],
                &[1, 3, 5, 2, 4],
            ),
            ("328", Solution::odd_even_list, &[2, 1, 3, 5], &[2, 3, 1, 5]),
            ("328", Solution::odd_even_list, &[1], &[1]),
            ("328", Solution::odd_even_list, &[1, 2], &[1, 2]),
            ("328", Solution::odd_even_list, &[1, 2, 3], &[1, 3, 2]),
        ];
        for (name, f, vals, want) in cases {
            assert_eq!(run(f, vals), want, "{name}: {vals:?}");
        }
    }

    #[test]
    fn cases_with_k() {
        // same cases as Test_reverseKGroup, Test_removeNthFromEnd and
        // Test_rotateRight in go/dsa/linked_list/linked_list_test.go
        type Case = (&'static str, WithK, &'static [i32], i32, &'static [i32]);
        let cases: [Case; 18] = [
            (
                "25",
                Solution::reverse_k_group,
                &[1, 2, 3, 4, 5],
                2,
                &[2, 1, 4, 3, 5],
            ),
            (
                "25",
                Solution::reverse_k_group,
                &[1, 2, 3, 4, 5],
                3,
                &[3, 2, 1, 4, 5],
            ),
            ("25", Solution::reverse_k_group, &[1, 2, 3], 1, &[1, 2, 3]),
            (
                "25",
                Solution::reverse_k_group,
                &[1, 2, 3, 4],
                4,
                &[4, 3, 2, 1],
            ),
            ("25", Solution::reverse_k_group, &[1], 1, &[1]),
            (
                "19",
                Solution::remove_nth_from_end,
                &[1, 2, 3, 4, 5],
                1,
                &[1, 2, 3, 4],
            ),
            (
                "19",
                Solution::remove_nth_from_end,
                &[1, 2, 3, 4, 5],
                5,
                &[2, 3, 4, 5],
            ),
            (
                "19",
                Solution::remove_nth_from_end,
                &[1, 2, 3, 4, 5],
                3,
                &[1, 2, 4, 5],
            ),
            ("19", Solution::remove_nth_from_end, &[1], 1, &[]),
            ("19", Solution::remove_nth_from_end, &[1, 2], 2, &[2]),
            ("19", Solution::remove_nth_from_end, &[1, 2], 1, &[1]),
            (
                "61",
                Solution::rotate_right,
                &[1, 2, 3, 4, 5],
                2,
                &[4, 5, 1, 2, 3],
            ),
            ("61", Solution::rotate_right, &[1, 2, 3], 0, &[1, 2, 3]),
            ("61", Solution::rotate_right, &[1, 2, 3], 3, &[1, 2, 3]),
            ("61", Solution::rotate_right, &[1, 2, 3], 5, &[2, 3, 1]),
            ("61", Solution::rotate_right, &[1], 10, &[1]),
            ("61", Solution::rotate_right, &[], 3, &[]),
            ("61", Solution::rotate_right, &[1, 2], 1, &[2, 1]),
        ];
        for (name, f, vals, k, want) in cases {
            assert_eq!(run_k(f, vals, k), want, "{name}: {vals:?} k={k}");
        }
    }

    #[test]
    fn add_two_numbers() {
        // same cases as Test_addTwoNumbers in go/dsa/linked_list/linked_list_test.go
        let cases: [(&[i32], &[i32], &[i32]); 6] = [
            (&[1, 2, 3], &[4, 5, 6], &[5, 7, 9]),
            (&[9, 9, 9], &[1], &[0, 0, 0, 1]),
            (&[5], &[5], &[0, 1]),
            (&[2, 4, 3], &[5, 6, 4], &[7, 0, 8]),
            (&[0], &[0], &[0]),
            (&[1], &[9, 9], &[0, 0, 1]),
        ];
        for (a, b, want) in cases {
            assert_eq!(
                list_to_vec(Solution::add_two_numbers(build_list(a), build_list(b))),
                want,
                "{a:?} + {b:?}"
            );
        }
    }

    #[test]
    fn matches_vec_operations() {
        let mut next = lcg(206);
        for _ in 0..300 {
            let vals: Vec<i32> = (0..next(13)).map(|_| next(10) as i32).collect();
            let n = vals.len();
            let mut reversed = vals.clone();
            reversed.reverse();
            assert_eq!(run(Solution::reverse_list, &vals), reversed);
            assert_eq!(run(Solution::reverse_list_recursive, &vals), reversed);

            let mut swapped = vals.clone();
            for [a, b] in swapped.as_chunks_mut::<2>().0 {
                std::mem::swap(a, b);
            }
            assert_eq!(run(Solution::swap_pairs, &vals), swapped, "24: {vals:?}");

            let odd_even: Vec<i32> = vals
                .iter()
                .step_by(2)
                .chain(vals.iter().skip(1).step_by(2))
                .copied()
                .collect();
            assert_eq!(
                run(Solution::odd_even_list, &vals),
                odd_even,
                "328: {vals:?}"
            );

            let k = 1 + next(30) as usize;
            let mut rotated = vals.clone();
            if n > 0 {
                rotated.rotate_right(k % n);
            }
            assert_eq!(
                run_k(Solution::rotate_right, &vals, k as i32),
                rotated,
                "61: {vals:?} k={k}"
            );

            if n == 0 {
                continue; // 25, 19 and 876 promise at least one node
            }
            let k = 1 + next(n as u64) as usize;
            let mut grouped = vals.clone();
            for group in grouped.chunks_exact_mut(k) {
                group.reverse();
            }
            assert_eq!(
                run_k(Solution::reverse_k_group, &vals, k as i32),
                grouped,
                "25: {vals:?} k={k}"
            );

            let from_end = 1 + next(n as u64) as usize;
            let mut removed = vals.clone();
            removed.remove(n - from_end);
            assert_eq!(
                run_k(Solution::remove_nth_from_end, &vals, from_end as i32),
                removed,
                "19: {vals:?} n={from_end}"
            );

            assert_eq!(
                run(Solution::middle_node, &vals),
                vals[n / 2..],
                "876: {vals:?}"
            );
        }
    }

    #[test]
    fn merge_two_lists_matches_sorting() {
        let mut next = lcg(21);
        for _ in 0..300 {
            let mut a: Vec<i32> = (0..next(9)).map(|_| next(10) as i32).collect();
            let mut b: Vec<i32> = (0..next(9)).map(|_| next(10) as i32).collect();
            a.sort_unstable();
            b.sort_unstable();
            let mut want = [a.clone(), b.clone()].concat();
            want.sort_unstable();
            assert_eq!(
                list_to_vec(Solution::merge_two_lists(build_list(&a), build_list(&b))),
                want,
                "{a:?} {b:?}"
            );
        }
    }

    #[test]
    fn add_two_numbers_matches_u128() {
        // digits of numbers below 2^64, whose sums fit a u128
        let digits = |mut number: u128| {
            let mut out = vec![(number % 10) as i32];
            while number >= 10 {
                number /= 10;
                out.push((number % 10) as i32);
            }
            out
        };
        let mut next = lcg(2);
        for _ in 0..300 {
            let a = u128::from(next(u64::MAX) >> next(64));
            let b = u128::from(next(u64::MAX) >> next(64));
            let got = list_to_vec(Solution::add_two_numbers(
                build_list(&digits(a)),
                build_list(&digits(b)),
            ));
            assert_eq!(got, digits(a + b), "{a} + {b}");
        }
        // LeetCode's longest numbers, 100 digits: 10¹⁰⁰ - 1 plus 1
        let mut want = vec![0; 100];
        want.push(1);
        assert_eq!(
            list_to_vec(Solution::add_two_numbers(
                build_list(&[9; 100]),
                build_list(&[1])
            )),
            want
        );
    }

    #[test]
    fn largest_inputs() {
        // 206: LeetCode's 5000 nodes, 5000 frames deep for the recursive version
        let vals: Vec<i32> = (0..5000).collect();
        let reversed: Vec<i32> = vals.iter().rev().copied().collect();
        assert_eq!(run(Solution::reverse_list, &vals), reversed);
        assert_eq!(run(Solution::reverse_list_recursive, &vals), reversed);
        // 25: 5000 nodes in groups of 7, the last 2 left as they are
        let mut grouped = vals.clone();
        grouped
            .as_chunks_mut::<7>()
            .0
            .iter_mut()
            .for_each(|group| group.reverse());
        assert_eq!(run_k(Solution::reverse_k_group, &vals, 7), grouped);
        // 61: 500 nodes and k near 2 × 10⁹, which rotates by 499
        let vals: Vec<i32> = (0..500).collect();
        let mut rotated = vals.clone();
        rotated.rotate_right(1_999_999_999 % 500);
        assert_eq!(run_k(Solution::rotate_right, &vals, 1_999_999_999), rotated);
        // 328: 10⁴ nodes
        let vals: Vec<i32> = (0..10_000).collect();
        let odd_even: Vec<i32> = (0..10_000)
            .step_by(2)
            .chain((1..10_000).step_by(2))
            .collect();
        assert_eq!(run(Solution::odd_even_list, &vals), odd_even);
    }
}
