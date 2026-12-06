//! LeetCode binary tree problems: depth-first

use std::cell::RefCell;
use std::rc::Rc;

use crate::types::TreeNode;

pub struct Solution;

impl Solution {
    /**
     * 543. Diameter of Binary Tree
     *
     * depth(node) counts the nodes on the longest path down from node. The
     * longest path through a node joins the longest paths down from its two
     * children, so it has depth(left) + depth(right) edges.
     *
     * Time: O(n) Space: O(h) call stack
     * translated from go/dsa/binary_tree/tree_dfs.go
     */
    pub fn diameter_of_binary_tree(root: Option<Rc<RefCell<TreeNode>>>) -> i32 {
        fn depth(node: &Option<Rc<RefCell<TreeNode>>>, res: &mut i32) -> i32 {
            let Some(node) = node else { return 0 };
            let node = node.borrow();
            let (left, right) = (depth(&node.left, res), depth(&node.right, res));
            *res = (*res).max(left + right); // edges through node
            1 + left.max(right) // nodes on the longest path down
        }

        let mut res = 0;
        depth(&root, &mut res);
        res
    }

    /**
     * 104. Maximum Depth of Binary Tree
     *
     * Time: O(n) Space: O(h) call stack
     * translated from go/dsa/binary_tree/tree_dfs.go
     */
    pub fn max_depth(root: Option<Rc<RefCell<TreeNode>>>) -> i32 {
        root.map_or(0, |node| {
            let node = node.borrow();
            1 + Self::max_depth(node.left.clone()).max(Self::max_depth(node.right.clone()))
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::utils::parse_tree;

    #[test]
    fn diameter_of_binary_tree() {
        let cases = [
            // same cases as Test_diameterOfBinaryTree in go/dsa/binary_tree/tree_dfs_test.go
            ("[]", 0),
            ("[1]", 0),
            ("[1,2,3,4,5]", 3), // 4 → 2 → 1 → 3
            ("[1,null,2,null,3,null,4]", 3),
            ("[1,2,null,3,4,5,null,null,6]", 4), // 5 → 3 → 2 → 4 → 6, below the root
            ("[1,2]", 1),
        ];
        for (tree, want) in cases {
            assert_eq!(
                Solution::diameter_of_binary_tree(parse_tree(tree)),
                want,
                "{tree}"
            );
        }
    }

    #[test]
    fn max_depth() {
        let cases = [
            // same cases as Test_maxDepth in go/dsa/binary_tree/tree_dfs_test.go
            ("[]", 0),
            ("[1]", 1),
            ("[1,2,3,4,5]", 3),
            ("[1,null,2,null,3,null,4]", 4),
            ("[3,9,20,null,null,15,7]", 3),
        ];
        for (tree, want) in cases {
            assert_eq!(Solution::max_depth(parse_tree(tree)), want, "{tree}");
        }
    }
}
