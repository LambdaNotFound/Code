use std::cell::RefCell;
use std::rc::Rc;

use crate::types::TreeNode;

pub struct Solution;

impl Solution {
    /**
     * 285. Inorder Successor in BST
     *
     * The smallest value greater than p's: a node greater than p is a
     * candidate, and only its left subtree can hold a smaller one.
     *
     * Time: O(h) Space: O(1)
     * translated from go/dsa/bst/inorder_successor_in_bst.go
     */
    pub fn inorder_successor(
        root: Option<Rc<RefCell<TreeNode>>>,
        p: Option<Rc<RefCell<TreeNode>>>,
    ) -> Option<Rc<RefCell<TreeNode>>> {
        let target = p?.borrow().val;
        let (mut ptr, mut successor) = (root, None);
        while let Some(node) = ptr {
            if target < node.borrow().val {
                ptr = node.borrow().left.clone();
                successor = Some(node);
            } else {
                ptr = node.borrow().right.clone();
            }
        }
        successor
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::utils::{build_tree, find_node};

    #[test]
    fn inorder_successor() {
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
        // same cases as Test_inorderSuccessor in go/dsa/bst/bst_test.go
        let cases = [
            (0, 2), // leftmost node
            (2, 3), // deep in the right subtree
            (5, 6), // a distant ancestor
            (6, 7), // root
            (8, 9), // right child
        ];
        for (p, want) in cases {
            let got = Solution::inorder_successor(root.clone(), find_node(&root, p)).unwrap();
            // the node itself, not an equal one
            assert!(Rc::ptr_eq(&got, &find_node(&root, want).unwrap()), "{p}");
        }

        // the largest node has none, and neither does a single node
        assert_eq!(
            Solution::inorder_successor(root.clone(), find_node(&root, 9)),
            None
        );
        let single = build_tree(&[Some(1)]);
        assert_eq!(Solution::inorder_successor(single.clone(), single), None);
    }
}
