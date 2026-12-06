//! LeetCode binary tree problems: 105, recursing on subslices

use std::cell::RefCell;
use std::rc::Rc;

use crate::types::TreeNode;

pub struct Solution;

impl Solution {
    /**
     * 105. Construct Binary Tree from Preorder and Inorder Traversal
     *
     * preorder[0] is the root. Its position i in inorder splits both slices:
     * the left subtree is the next i values of preorder and the first i of
     * inorder. Subslices borrow, as Go's share their array, so nothing is
     * copied.
     *
     * Time: O(n²) worst case, for a skewed tree: each call scans inorder.
     * O(n log n) for a balanced tree.
     * Space: O(n) call stack worst case
     * translated from go/dsa/binary_tree/build_tree_alt.go (buildTreeAlt)
     */
    pub fn build_tree(preorder: Vec<i32>, inorder: Vec<i32>) -> Option<Rc<RefCell<TreeNode>>> {
        fn build(preorder: &[i32], inorder: &[i32]) -> Option<Rc<RefCell<TreeNode>>> {
            let (&val, rest) = preorder.split_first()?;
            let i = inorder
                .iter()
                .position(|&v| v == val)
                .expect("preorder and inorder hold the same values");
            let (left_pre, right_pre) = rest.split_at(i);
            Some(Rc::new(RefCell::new(TreeNode {
                val,
                left: build(left_pre, &inorder[..i]),
                right: build(right_pre, &inorder[i + 1..]),
            })))
        }

        build(&preorder, &inorder)
    }
}

/// buildTreeCases in go/dsa/binary_tree/build_tree_alt_test.go: preorder,
/// inorder, and the tree in LeetCode's format. tree_traversal.rs runs them
/// against the other 105 solution.
#[cfg(test)]
pub(super) const BUILD_TREE_CASES: &[(&[i32], &[i32], &str)] = &[
    (
        &[3, 9, 20, 15, 7],
        &[9, 3, 15, 20, 7],
        "[3,9,20,null,null,15,7]",
    ),
    (&[1], &[1], "[1]"),
    (&[1, 2, 3], &[3, 2, 1], "[1,2,null,3]"), // left-skewed
    (&[1, 2, 3], &[1, 2, 3], "[1,null,2,null,3]"), // right-skewed
    (
        &[1, 2, 4, 5, 3, 6, 7],
        &[4, 2, 5, 1, 6, 3, 7],
        "[1,2,3,4,5,6,7]",
    ),
    // a left subtree with a right child: each half is sized by the root's
    // position in inorder, not by its value
    (&[1, 2, 3, 4], &[2, 4, 3, 1], "[1,2,null,null,3,4]"),
    (&[-1, -2, -3], &[-2, -1, -3], "[-1,-2,-3]"),
    (&[], &[], "[]"),
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::utils::parse_tree;

    #[test]
    fn build_tree() {
        for &(preorder, inorder, want) in BUILD_TREE_CASES {
            assert_eq!(
                Solution::build_tree(preorder.to_vec(), inorder.to_vec()),
                parse_tree(want),
                "{preorder:?} {inorder:?}"
            );
        }
    }
}
