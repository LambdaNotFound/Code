//! LeetCode BST problems
//!
//! A LeetCode node is an `Rc<RefCell<TreeNode>>`: `Rc` shares it and `RefCell`
//! checks borrows at run time. Moving to a child clones its `Rc`, which copies
//! a pointer and not the subtree. Recursive helpers borrow `&Option<Rc<..>>`
//! instead, so they clone nothing on the way down.

use std::cell::RefCell;
use std::cmp::Ordering;
use std::rc::Rc;

use crate::types::TreeNode;

pub struct Solution;

impl Solution {
    /**
     * 98. Validate Binary Search Tree
     *
     * lower < node.val < upper, with the bounds inherited from all ancestors.
     * A bound of None means no limit. Values span all of i32, so i32::MIN and
     * i32::MAX would reject valid nodes.
     *
     * Time: O(n) Space: O(h) call stack
     * translated from go/dsa/bst/bst.go
     */
    pub fn is_valid_bst(root: Option<Rc<RefCell<TreeNode>>>) -> bool {
        fn validate(
            node: &Option<Rc<RefCell<TreeNode>>>,
            lower: Option<i32>,
            upper: Option<i32>,
        ) -> bool {
            let Some(node) = node else { return true };
            let node = node.borrow();
            let val = node.val;
            if lower.is_some_and(|lower| val <= lower) || upper.is_some_and(|upper| val >= upper) {
                return false;
            }
            validate(&node.left, lower, Some(val)) && validate(&node.right, Some(val), upper)
        }

        validate(&root, None, None)
    }

    // Iterative in-order traversal: a BST's values come out strictly increasing.
    // prev is None until the first visit, so that visit needs no sentinel.
    pub fn is_valid_bst_inorder(root: Option<Rc<RefCell<TreeNode>>>) -> bool {
        let (mut stack, mut ptr) = (Vec::new(), root);
        let mut prev: Option<i32> = None;
        loop {
            while let Some(node) = ptr {
                ptr = node.borrow().left.clone();
                stack.push(node);
            }
            let Some(node) = stack.pop() else {
                return true;
            };
            let val = node.borrow().val;
            if prev.is_some_and(|prev| val <= prev) {
                return false;
            }
            prev = Some(val);
            ptr = node.borrow().right.clone();
        }
    }

    /**
     * 108. Convert Sorted Array to Binary Search Tree
     *
     * Subslices borrow from nums, so nothing is copied. split_first returns
     * None for an empty slice, and ? turns that into the empty tree.
     *
     * Time: O(n) Space: O(log n) call stack
     * translated from go/dsa/bst/bst.go
     */
    pub fn sorted_array_to_bst(nums: Vec<i32>) -> Option<Rc<RefCell<TreeNode>>> {
        fn build(nums: &[i32]) -> Option<Rc<RefCell<TreeNode>>> {
            let (left, rest) = nums.split_at(nums.len() / 2);
            let (&val, right) = rest.split_first()?;
            Some(Rc::new(RefCell::new(TreeNode {
                val,
                left: build(left),
                right: build(right),
            })))
        }

        build(&nums)
    }

    /**
     * 230. Kth Smallest Element in a BST
     *
     * Iterative in-order traversal that stops at the kth value.
     *
     * Time: O(h + k) Space: O(h)
     * translated from go/dsa/bst/bst.go
     */
    pub fn kth_smallest(root: Option<Rc<RefCell<TreeNode>>>, mut k: i32) -> i32 {
        let (mut stack, mut ptr) = (Vec::new(), root);
        loop {
            while let Some(node) = ptr {
                ptr = node.borrow().left.clone();
                stack.push(node);
            }
            let Some(node) = stack.pop() else {
                return -1;
            };
            k -= 1;
            if k == 0 {
                return node.borrow().val;
            }
            ptr = node.borrow().right.clone();
        }
    }

    // Collects every value in order, then indexes: O(n) time and space.
    pub fn kth_smallest_alt(root: Option<Rc<RefCell<TreeNode>>>, k: i32) -> i32 {
        fn inorder(node: &Option<Rc<RefCell<TreeNode>>>, values: &mut Vec<i32>) {
            if let Some(node) = node {
                let node = node.borrow();
                inorder(&node.left, values);
                values.push(node.val);
                inorder(&node.right, values);
            }
        }

        let mut values = Vec::new();
        inorder(&root, &mut values);
        values[k as usize - 1]
    }

    /**
     * 235. Lowest Common Ancestor of a Binary Search Tree
     *
     * The first node that does not have both p and q on the same side.
     *
     * Time: O(h) Space: O(h) call stack
     * translated from go/dsa/bst/bst.go (lowestCommonAncestorBST)
     */
    pub fn lowest_common_ancestor(
        root: Option<Rc<RefCell<TreeNode>>>,
        p: Option<Rc<RefCell<TreeNode>>>,
        q: Option<Rc<RefCell<TreeNode>>>,
    ) -> Option<Rc<RefCell<TreeNode>>> {
        fn lca(
            root: &Option<Rc<RefCell<TreeNode>>>,
            p: i32,
            q: i32,
        ) -> Option<Rc<RefCell<TreeNode>>> {
            let node = root.as_ref()?.borrow();
            if p < node.val && q < node.val {
                lca(&node.left, p, q)
            } else if p > node.val && q > node.val {
                lca(&node.right, p, q)
            } else {
                root.clone()
            }
        }

        let (p, q) = (p?.borrow().val, q?.borrow().val);
        lca(&root, p, q)
    }

    // The same walk as a loop, in O(1) space. Ordering the two values first
    // lets one inclusive range test whether the node lies between them.
    pub fn lowest_common_ancestor_iterative(
        root: Option<Rc<RefCell<TreeNode>>>,
        p: Option<Rc<RefCell<TreeNode>>>,
        q: Option<Rc<RefCell<TreeNode>>>,
    ) -> Option<Rc<RefCell<TreeNode>>> {
        let (p, q) = (p?.borrow().val, q?.borrow().val);
        let (lo, hi) = (p.min(q), p.max(q));

        let mut ptr = root;
        while let Some(node) = ptr {
            let val = node.borrow().val;
            if (lo..=hi).contains(&val) {
                return Some(node); // inclusive: node can be p or q itself
            }
            ptr = if hi < val {
                node.borrow().left.clone()
            } else {
                node.borrow().right.clone()
            };
        }
        None
    }

    /**
     * 450. Delete Node in a BST
     *
     * take() moves a subtree out of its parent and leaves None behind, so the
     * recursive call can own it; the subtree it returns is then put back.
     *
     * Time: O(h) Space: O(h) call stack
     * translated from go/dsa/bst/bst.go
     */
    pub fn delete_node(
        root: Option<Rc<RefCell<TreeNode>>>,
        key: i32,
    ) -> Option<Rc<RefCell<TreeNode>>> {
        fn min_val(node: &TreeNode) -> i32 {
            match &node.left {
                Some(left) => min_val(&left.borrow()),
                None => node.val,
            }
        }

        let root = root?;
        {
            let mut node = root.borrow_mut();
            match key.cmp(&node.val) {
                Ordering::Less => node.left = Self::delete_node(node.left.take(), key),
                Ordering::Greater => node.right = Self::delete_node(node.right.take(), key),
                Ordering::Equal => match (node.left.take(), node.right.take()) {
                    (None, child) | (child, None) => return child,
                    (left, Some(right)) => {
                        // copy the in-order successor's value here, then
                        // delete it from the right subtree
                        node.val = min_val(&right.borrow());
                        node.left = left;
                        node.right = Self::delete_node(Some(right), node.val);
                    }
                },
            }
        } // node's borrow ends here, so root can be returned
        Some(root)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::utils::{build_tree, find_node};

    type Tree = Option<Rc<RefCell<TreeNode>>>;
    type Vals = &'static [Option<i32>];

    /// 1 → 2 → … → n, each the right child of the one before.
    fn right_chain(n: i32) -> Tree {
        // level order: each node's missing left child, then its right child
        let vals: Vec<_> = (1..=n).flat_map(|val| [Some(val), None]).collect();
        build_tree(&vals)
    }

    /// Frees a tree one node at a time. Dropping a TreeNode drops its
    /// children inside its own drop, one stack frame per level, which
    /// overflows a test thread's 2 MiB stack on a 10,000-level chain.
    /// Copied from the tests in binary_tree/tree_traversal.rs.
    fn drop_iteratively(tree: Tree) {
        let mut stack: Vec<_> = tree.into_iter().collect();
        while let Some(rc) = stack.pop() {
            let mut node = rc.borrow_mut();
            stack.extend(node.left.take());
            stack.extend(node.right.take());
        }
    }

    #[test]
    fn is_valid_bst() {
        let cases: &[(Vals, bool)] = &[
            // same cases as TestIsValidBST in go/dsa/bst/bst_test.go
            (&[], true),
            (&[Some(1)], true),
            (&[Some(2), Some(1), Some(3)], true),
            // left child greater than root
            (&[Some(5), Some(6), Some(7)], false),
            // 6 < 10, in the right subtree
            (
                &[Some(10), Some(5), Some(15), None, None, Some(6), Some(20)],
                false,
            ),
            (
                &[Some(10), Some(5), Some(15), None, None, Some(12), Some(20)],
                true,
            ),
            // right child equals root, then left child equals root
            (&[Some(1), None, Some(1)], false),
            (&[Some(1), Some(1)], false),
            // 12 > 10, in the left subtree
            (&[Some(10), Some(5), Some(15), None, Some(12)], false),
            (&[Some(i32::MAX)], true),
            (&[Some(i32::MIN)], true),
            // both limits in one tree
            (&[Some(0), Some(i32::MIN), Some(i32::MAX)], true),
            (&[Some(i32::MIN), Some(i32::MIN)], false),
        ];
        for &(vals, want) in cases {
            assert_eq!(Solution::is_valid_bst(build_tree(vals)), want, "{vals:?}");
            assert_eq!(
                Solution::is_valid_bst_inorder(build_tree(vals)),
                want,
                "{vals:?}"
            );
        }
    }

    #[test]
    fn is_valid_bst_deep_tree() {
        // LeetCode's largest tree, as a chain
        let root = right_chain(10_000);
        assert_eq!(Solution::kth_smallest(root.clone(), 10_000), 10_000);
        assert!(Solution::is_valid_bst(root.clone()));
        assert!(Solution::is_valid_bst_inorder(root.clone()));
        // freed here rather than by whichever call happens to hold the last
        // handle: dropped whole, the chain would overflow the stack
        drop_iteratively(root);
    }

    #[test]
    fn sorted_array_to_bst() {
        let cases: &[(&[i32], Vals)] = &[
            // same cases as Test_sortedArrayToBST in go/dsa/bst/bst_test.go, as
            // exact trees; each is height-balanced, with the upper middle
            // value as its root
            (&[0], &[Some(0)]),
            (&[-3, 0, 9], &[Some(0), Some(-3), Some(9)]),
            (
                &[-10, -3, 0, 5, 9],
                &[Some(0), Some(-3), Some(9), Some(-10), None, Some(5)],
            ),
            (
                &[1, 2, 3, 4, 5, 6, 7],
                &[
                    Some(4),
                    Some(2),
                    Some(6),
                    Some(1),
                    Some(3),
                    Some(5),
                    Some(7),
                ],
            ),
            (&[], &[]),
            (&[1, 3], &[Some(3), Some(1)]),
        ];
        for &(nums, want) in cases {
            assert_eq!(
                Solution::sorted_array_to_bst(nums.to_vec()),
                build_tree(want),
                "{nums:?}"
            );
        }
    }

    #[test]
    fn kth_smallest() {
        // not balanced: 1 → 4 → left child 2 → right child 3
        const UNBALANCED: Vals = &[Some(1), None, Some(4), Some(2), None, None, Some(3)];
        let cases: &[(Vals, i32, i32)] = &[
            // same cases as Test_kthSmallest in go/dsa/bst/bst_test.go
            (&[Some(6), Some(5), Some(10), Some(3), None, Some(8)], 1, 3),
            (&[Some(3), Some(2), Some(5), Some(1), None, Some(4)], 3, 3),
            (&[Some(2), Some(1), Some(3)], 3, 3),
            (&[Some(5)], 1, 5),
            (UNBALANCED, 1, 1),
            (UNBALANCED, 3, 3),
        ];
        for &(vals, k, want) in cases {
            assert_eq!(Solution::kth_smallest(build_tree(vals), k), want);
            assert_eq!(Solution::kth_smallest_alt(build_tree(vals), k), want);
        }
    }

    #[test]
    fn lowest_common_ancestor() {
        //        6
        //      /   \
        //     2     8
        //    / \   / \
        //   0   4 7   9
        //      / \
        //     3   5
        let root = build_tree(&[
            Some(6),
            Some(2),
            Some(8),
            Some(0),
            Some(4),
            Some(7),
            Some(9),
            None,
            None,
            Some(3),
            Some(5),
        ]);
        let cases = [
            // same cases as Test_lowestCommonAncestorBST in go/dsa/bst/bst_test.go
            (2, 8, 6),
            (2, 4, 2),
            (3, 5, 4),
            (7, 9, 8),
            (0, 5, 2),
            (8, 2, 6), // p.val > q.val
            // one node is the other's ancestor, on each side and in each order
            (2, 0, 2),
            (0, 2, 2),
            (4, 2, 2),
        ];
        type Lca = fn(Tree, Tree, Tree) -> Tree;
        let versions: [Lca; 2] = [
            Solution::lowest_common_ancestor,
            Solution::lowest_common_ancestor_iterative,
        ];
        for lca in versions {
            for (p, q, want) in cases {
                let got = lca(root.clone(), find_node(&root, p), find_node(&root, q)).unwrap();
                // the node itself, not an equal one
                assert!(
                    Rc::ptr_eq(&got, &find_node(&root, want).unwrap()),
                    "({p}, {q})"
                );
            }
        }
    }

    #[test]
    fn delete_node() {
        const FIVE: Vals = &[Some(5), Some(3), Some(7), Some(2), Some(4)];
        let cases: &[(Vals, i32, Vals)] = &[
            // same cases as Test_deleteNode in go/dsa/bst/bst_test.go, as exact trees
            // leaf, two children, not in the tree, root
            (FIVE, 4, &[Some(5), Some(3), Some(7), Some(2)]),
            (FIVE, 3, &[Some(5), Some(4), Some(7), Some(2)]),
            (FIVE, 6, FIVE),
            (FIVE, 5, &[Some(7), Some(3), None, Some(2), Some(4)]),
            (&[], 5, &[]),
            // one left child, one right child
            (&[Some(5), Some(3), None, Some(2)], 3, &[Some(5), Some(2)]),
            (
                &[Some(5), None, Some(7), None, Some(9)],
                7,
                &[Some(5), None, Some(9)],
            ),
            // successor is further left
            (
                &[Some(5), Some(3), Some(8), None, None, Some(6)],
                5,
                &[Some(6), Some(3), Some(8)],
            ),
            // the only node
            (&[Some(1)], 1, &[]),
            // the successor, 6, has a right child, which must be kept
            (
                &[
                    Some(5),
                    Some(3),
                    Some(8),
                    None,
                    None,
                    Some(6),
                    None,
                    None,
                    Some(7),
                ],
                5,
                &[Some(6), Some(3), Some(8), None, None, Some(7)],
            ),
        ];
        for &(vals, key, want) in cases {
            assert_eq!(
                Solution::delete_node(build_tree(vals), key),
                build_tree(want),
                "delete {key} from {vals:?}"
            );
        }
    }
}
