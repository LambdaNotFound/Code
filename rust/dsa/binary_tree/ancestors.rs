//! LeetCode binary tree problems: ancestors
//!
//! Go compares node pointers. LeetCode's node values are unique within a
//! tree, so these compare values, as 235 in `bst/bst.rs` does.

use std::cell::RefCell;
use std::rc::Rc;

use crate::types::TreeNode;

pub struct Solution;

impl Solution {
    /**
     * 236. Lowest Common Ancestor of a Binary Tree
     *
     * Each subtree returns p or q if it holds one of them, and None if it
     * holds neither. The first node that hears back from both sides is the
     * answer. When only one side answers, that answer passes up, which also
     * covers p being an ancestor of q.
     *
     * Time: O(n) Space: O(h) call stack
     * translated from go/dsa/binary_tree/ancestors.go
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
            let rc = root.as_ref()?;
            let node = rc.borrow();
            if node.val == p || node.val == q {
                return Some(Rc::clone(rc));
            }
            match (lca(&node.left, p, q), lca(&node.right, p, q)) {
                (Some(_), Some(_)) => Some(Rc::clone(rc)), // p and q on different sides
                (left, right) => left.or(right),
            }
        }

        let (p, q) = (p?.borrow().val, q?.borrow().val);
        lca(&root, p, q)
    }

    /**
     * 1026. Maximum Difference Between Node and Ancestor
     *
     * Carry the smallest and largest values on the path down from the root.
     * A node's largest difference with any ancestor is against one of the two.
     *
     * Time: O(n) Space: O(h) call stack
     * translated from go/dsa/binary_tree/ancestors.go
     */
    pub fn max_ancestor_diff(root: Option<Rc<RefCell<TreeNode>>>) -> i32 {
        fn dfs(node: &Option<Rc<RefCell<TreeNode>>>, lo: i32, hi: i32, res: &mut i32) {
            let Some(node) = node else { return };
            let node = node.borrow();
            *res = (*res).max(node.val - lo).max(hi - node.val);
            let (lo, hi) = (lo.min(node.val), hi.max(node.val));
            dfs(&node.left, lo, hi, res);
            dfs(&node.right, lo, hi, res);
        }

        let Some(val) = root.as_ref().map(|node| node.borrow().val) else {
            return 0;
        };
        let mut res = 0;
        dfs(&root, val, val, &mut res);
        res
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::utils::{find_node, parse_tree};

    const BST: &str = "[6,2,8,0,4,7,9,null,null,3,5]";
    const PLAIN: &str = "[3,5,1,6,2,0,8,null,null,7,4]"; // LeetCode's example: not a BST

    #[test]
    fn lowest_common_ancestor() {
        let cases = [
            // same cases as Test_lowestCommonAncestor in go/dsa/binary_tree/ancestors_test.go
            (BST, 2, 8, 6),
            (BST, 2, 4, 2),
            (BST, 3, 5, 4),
            (BST, 0, 5, 2),
            (BST, 7, 9, 8),
            (PLAIN, 5, 1, 3),
            (PLAIN, 5, 4, 5), // p is an ancestor of q
            (PLAIN, 7, 8, 3),
            (PLAIN, 6, 4, 5),
            (PLAIN, 0, 1, 1),
            (PLAIN, 4, 5, 5), // q is an ancestor of p
            ("[1,2]", 2, 1, 1),
        ];
        for (tree, p, q, want) in cases {
            let root = parse_tree(tree);
            let got = Solution::lowest_common_ancestor(
                root.clone(),
                find_node(&root, p),
                find_node(&root, q),
            );
            // the tree's own node, not a copy of it
            assert!(
                Rc::ptr_eq(&got.unwrap(), &find_node(&root, want).unwrap()),
                "{tree} {p} {q}"
            );
        }
    }

    #[test]
    fn max_ancestor_diff() {
        let cases = [
            // same cases as Test_maxAncestorDiff in go/dsa/binary_tree/ancestors_test.go
            ("[]", 0),
            ("[5]", 0),
            ("[8,3,null,1]", 7),
            ("[8,3,10,1,6,null,14,null,null,4,7,13]", 7),
            ("[1,null,2,null,3]", 2),
            ("[1,null,2,null,0,3]", 3), // the minimum sits above the maximum
            ("[0,100000,null,0]", 100000), // LeetCode's value limit
        ];
        for (tree, want) in cases {
            assert_eq!(
                Solution::max_ancestor_diff(parse_tree(tree)),
                want,
                "{tree}"
            );
        }
    }
}
