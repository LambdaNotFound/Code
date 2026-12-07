//! LeetCode divide and conquer problems: merge sort, sort list, and sorted
//! list to BST

use std::cell::RefCell;
use std::rc::Rc;

use crate::types::{ListNode, TreeNode};

/**
 * Merge sort on a slice; not a LeetCode problem
 *
 * Sort each half, then merge the two sorted halves. The merge takes from the
 * left half on ties, which keeps equal values in their input order: the sort
 * is stable. It borrows the slice and returns a new Vec, so arr is left as it
 * was.
 *
 * Time: O(n log n)
 * Space: O(n) for the merged Vecs, plus O(log n) for the recursion
 * translated from go/dsa/divide_and_conquer/merge_sort.go (MergeSort)
 */
pub fn merge_sort(arr: &[i32]) -> Vec<i32> {
    if arr.len() <= 1 {
        return arr.to_vec();
    }
    let (left, right) = arr.split_at(arr.len() / 2);
    merge_slices(&merge_sort(left), &merge_sort(right))
}

/// Combines two sorted slices into a new Vec, taking from left on ties.
fn merge_slices(left: &[i32], right: &[i32]) -> Vec<i32> {
    let mut result = Vec::with_capacity(left.len() + right.len());
    let (mut i, mut j) = (0, 0);
    while i < left.len() && j < right.len() {
        if left[i] <= right[j] {
            result.push(left[i]);
            i += 1;
        } else {
            result.push(right[j]);
            j += 1;
        }
    }
    result.extend_from_slice(&left[i..]); // leftovers: at most one is non-empty
    result.extend_from_slice(&right[j..]);
    result
}

pub struct Solution;

impl Solution {
    /**
     * 148. Sort List
     *
     * Given the head of a linked list, return the list after sorting it in
     * ascending order.
     *
     * Top-down merge sort: cut the list at its middle, sort each half, and
     * merge the halves by relinking their nodes. Go finds the middle with slow
     * and fast pointers. A Box list hands out one mutable path at a time, so
     * here the length is counted once and each half's length passed down; the
     * cut walks to the last node of the first half. It cuts where Go does.
     *
     * Time: O(n log n)
     * Space: O(log n) for the recursion. LeetCode's follow-up asks for O(1)
     * space, which takes a bottom-up merge sort.
     * translated from go/dsa/divide_and_conquer/merge_sort.go
     */
    pub fn sort_list(head: Option<Box<ListNode>>) -> Option<Box<ListNode>> {
        let mut len = 0;
        let mut cur = &head;
        while let Some(node) = cur {
            len += 1;
            cur = &node.next;
        }
        Self::sort_counted(head, len)
    }

    /// Sorts a list of exactly len nodes.
    fn sort_counted(mut head: Option<Box<ListNode>>, len: usize) -> Option<Box<ListNode>> {
        if len <= 1 {
            return head;
        }
        let half = len / 2;
        let mut cur = head.as_mut().expect("the list has len nodes");
        for _ in 1..half {
            cur = cur.next.as_mut().expect("the list has len nodes");
        }
        let second = cur.next.take(); // cut the list after its first half
        Self::merge(
            Self::sort_counted(head, half),
            Self::sort_counted(second, len - half),
        )
    }

    /// Relinks two sorted lists into one, taking from first on ties.
    fn merge(
        mut first: Option<Box<ListNode>>,
        mut second: Option<Box<ListNode>>,
    ) -> Option<Box<ListNode>> {
        let mut dummy = Box::new(ListNode::new(0));
        let mut tail = &mut dummy;
        while let (Some(a), Some(b)) = (&first, &second) {
            let source = if a.val <= b.val {
                &mut first
            } else {
                &mut second
            };
            let mut node = source.take().expect("matched Some above");
            *source = node.next.take();
            tail = tail.next.insert(node);
        }
        tail.next = first.or(second);
        dummy.next
    }

    /**
     * 109. Convert Sorted List to Binary Search Tree
     *
     * Given the head of a singly linked list whose elements are sorted in
     * ascending order, convert it to a height-balanced binary search tree.
     *
     * The middle node is the root; the nodes before it build the left subtree
     * and the nodes after it the right one. As in 148, the length is counted
     * once and each call walks to the node before the middle and cuts there.
     * The middle is node len / 2, counting from 0, which is where Go's slow and
     * fast pointers stop. The list is taken apart, so the input does not
     * survive.
     *
     * Time: O(n log n), since finding the middle walks half of every sublist on
     * each of the log n levels
     * Space: O(log n) for the recursion
     * translated from go/dsa/divide_and_conquer/merge_sort.go
     */
    pub fn sorted_list_to_bst(head: Option<Box<ListNode>>) -> Option<Rc<RefCell<TreeNode>>> {
        fn build(mut head: Option<Box<ListNode>>, len: usize) -> Option<Rc<RefCell<TreeNode>>> {
            if len == 0 {
                return None;
            }
            let left_len = len / 2;
            let rest = if left_len == 0 {
                head.take()
            } else {
                let mut cur = head.as_mut().expect("the list has len nodes");
                for _ in 1..left_len {
                    cur = cur.next.as_mut().expect("the list has len nodes");
                }
                cur.next.take() // cut the list before the middle
            };
            let mut mid = rest.expect("the list has len nodes");
            let right = mid.next.take();
            Some(Rc::new(RefCell::new(TreeNode {
                val: mid.val,
                left: build(head, left_len),
                right: build(right, len - left_len - 1),
            })))
        }

        let mut len = 0;
        let mut cur = &head;
        while let Some(node) = cur {
            len += 1;
            cur = &node.next;
        }
        build(head, len)
    }
}

/**
 * Tests: Go's cases from go/dsa/divide_and_conquer/merge_sort_test.go. 148's
 * table runs all three versions, merge sort here and both quick sorts in
 * quick_sort.rs, as Go's Test_sortListAllImpl does. Long lists are read back
 * with list_to_vec, which frees them a node at a time.
 */
#[cfg(test)]
mod tests {
    use super::*;
    use crate::divide_and_conquer::quick_sort::Solution as QuickSort;
    use crate::utils::{build_list, list_to_vec, parse_tree};

    type SortList = fn(Option<Box<ListNode>>) -> Option<Box<ListNode>>;
    type Tree = Option<Rc<RefCell<TreeNode>>>;

    const SORT_LISTS: [(&str, SortList); 3] = [
        ("merge_sort", Solution::sort_list),
        ("quick_sort", QuickSort::sort_list_quick_sort),
        ("swap_values_sort", QuickSort::sort_list_swap_values),
    ];

    /// A deterministic stream of numbers below n, so failures reproduce.
    fn lcg(seed: u64) -> impl FnMut(u64) -> u64 {
        let mut state = seed;
        move |n| {
            state = state
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            (state >> 33) % n
        }
    }

    #[test]
    fn sort_list() {
        // same cases as Test_sortListAllImpl in go/dsa/divide_and_conquer/merge_sort_test.go
        let cases: [(&[i32], &[i32]); 11] = [
            (&[4, 2, 1, 3], &[1, 2, 3, 4]),         // LeetCode example 1
            (&[-1, 5, 3, 4, 0], &[-1, 0, 3, 4, 5]), // LeetCode example 2
            (&[], &[]),                             // LeetCode example 3
            (&[7], &[7]),
            (&[2, 1], &[1, 2]),
            (&[1, 2, 3, 4, 5], &[1, 2, 3, 4, 5]),
            (&[5, 4, 3, 2, 1], &[1, 2, 3, 4, 5]),
            (&[3, 1, 2, 1, 3], &[1, 1, 2, 3, 3]),
            (&[2, 4, 2, 1, 3], &[1, 2, 2, 3, 4]), // duplicates of the pivot
            (&[4, 4, 4, 4], &[4, 4, 4, 4]),
            (&[10, -3, 7, -1, 2], &[-3, -1, 2, 7, 10]),
        ];
        for (name, sort) in SORT_LISTS {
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
        for _ in 0..200 {
            let vals: Vec<i32> = (0..next(41)).map(|_| next(11) as i32 - 5).collect();
            let mut want = vals.clone();
            want.sort_unstable();
            for (name, sort) in SORT_LISTS {
                assert_eq!(
                    list_to_vec(sort(build_list(&vals))),
                    want,
                    "{name}: {vals:?}"
                );
            }
        }
    }

    #[test]
    fn sort_list_largest_lists() {
        // LeetCode's largest list: 5 × 10⁴ nodes with values in [-10⁵, 10⁵]
        let mut next = lcg(5);
        let random: Vec<i32> = (0..50_000)
            .map(|_| next(200_001) as i32 - 100_000)
            .collect();
        let mut sorted_random = random.clone();
        sorted_random.sort_unstable();
        for (name, sort) in SORT_LISTS {
            assert_eq!(
                list_to_vec(sort(build_list(&random))),
                sorted_random,
                "{name}: random"
            );
        }

        // a sorted list is the quick sorts' O(n²) case and a run of equal values
        // is swap_values_sort's, so only the others take those at this size
        let ascending: Vec<i32> = (-25_000..25_000).collect();
        let descending: Vec<i32> = ascending.iter().rev().copied().collect();
        let equal = vec![3; 50_000];
        let merge = Solution::sort_list;
        assert_eq!(list_to_vec(merge(build_list(&ascending))), ascending);
        assert_eq!(list_to_vec(merge(build_list(&descending))), ascending);
        assert_eq!(list_to_vec(merge(build_list(&equal))), equal);
        let quick = QuickSort::sort_list_quick_sort;
        assert_eq!(list_to_vec(quick(build_list(&equal))), equal);
    }

    #[test]
    fn sort_list_long_sorted_lists() {
        // sorted input splits off one node per pass; Go's quick sorts recurse
        // once per pass, and these keep their own stack or recurse only into
        // the smaller side
        let ascending: Vec<i32> = (0..5_000).collect();
        let descending: Vec<i32> = ascending.iter().rev().copied().collect();
        for (name, sort) in SORT_LISTS {
            assert_eq!(
                list_to_vec(sort(build_list(&ascending))),
                ascending,
                "{name}"
            );
            assert_eq!(
                list_to_vec(sort(build_list(&descending))),
                ascending,
                "{name}"
            );
        }
    }

    #[test]
    fn merge_sort_cases() {
        // same cases as Test_MergeSort in go/dsa/divide_and_conquer/merge_sort_test.go
        let cases: [(&[i32], &[i32]); 8] = [
            (&[], &[]),
            (&[42], &[42]),
            (&[1, 2, 3, 4, 5], &[1, 2, 3, 4, 5]),
            (&[5, 4, 3, 2, 1], &[1, 2, 3, 4, 5]),
            (&[4, 2, 4, 1, 3, 2], &[1, 2, 2, 3, 4, 4]),
            (&[7, 7, 7, 7], &[7, 7, 7, 7]),
            (&[-3, -1, -7, 2, 0], &[-7, -3, -1, 0, 2]),
            (
                &[10, 1, 5, 8, 3, 2, 9, 4, 7, 6],
                &[1, 2, 3, 4, 5, 6, 7, 8, 9, 10],
            ),
        ];
        for (arr, want) in cases {
            assert_eq!(merge_sort(arr), want, "{arr:?}");
        }
    }

    #[test]
    fn merge_sort_matches_sorting() {
        let mut next = lcg(10);
        for _ in 0..200 {
            let arr: Vec<i32> = (0..next(41)).map(|_| next(11) as i32 - 5).collect();
            let mut want = arr.clone();
            want.sort_unstable();
            assert_eq!(merge_sort(&arr), want, "{arr:?}");
        }
    }

    #[test]
    fn merge_is_stable() {
        // equal ints look alike in a slice, but nodes have addresses: on a tie,
        // the first list's node must come first
        let (first, second) = (Box::new(ListNode::new(2)), Box::new(ListNode::new(2)));
        let (a, b): (*const ListNode, *const ListNode) = (&*first, &*second);
        let head = Solution::merge(Some(first), Some(second)).expect("two nodes");
        assert!(std::ptr::eq(&*head, a));
        assert!(std::ptr::eq(&**head.next.as_ref().expect("two nodes"), b));
    }

    #[test]
    fn sorted_list_to_bst_shapes() {
        // same cases as Test_sortedListToBST in go/dsa/divide_and_conquer/merge_sort_test.go,
        // as trees in LeetCode's text
        let cases = [
            (&[][..], "[]"),
            (&[5], "[5]"),
            (&[1, 2, 3], "[2,1,3]"),
            (&[1, 2], "[2,1]"), // the upper middle is the root
            (&[-10, -3, 0, 5, 9], "[0,-3,9,-10,null,5]"), // LeetCode example 1
        ];
        for (vals, want) in cases {
            assert_eq!(
                Solution::sorted_list_to_bst(build_list(vals)),
                parse_tree(want),
                "{vals:?}"
            );
        }
    }

    fn inorder(root: &Tree, out: &mut Vec<i32>) {
        if let Some(node) = root {
            let node = node.borrow();
            inorder(&node.left, out);
            out.push(node.val);
            inorder(&node.right, out);
        }
    }

    /// The tree's height, or None if some node's subtrees differ by more than one.
    fn balanced_height(root: &Tree) -> Option<usize> {
        let Some(node) = root else { return Some(0) };
        let node = node.borrow();
        let (left, right) = (balanced_height(&node.left)?, balanced_height(&node.right)?);
        (left.abs_diff(right) <= 1).then_some(1 + left.max(right))
    }

    #[test]
    fn sorted_list_to_bst_balanced_for_every_length() {
        for n in 0..=64 {
            let vals: Vec<i32> = (0..n).map(|i| 2 * i - n).collect(); // sorted, with negatives
            let root = Solution::sorted_list_to_bst(build_list(&vals));
            let mut got = Vec::new();
            inorder(&root, &mut got);
            assert_eq!(got, vals, "n={n}: inorder gives the list back");
            assert!(balanced_height(&root).is_some(), "n={n}: height-balanced");
        }
    }
}
