//! LeetCode binary tree problems: path sums

use std::cell::RefCell;
use std::rc::Rc;

use crate::types::TreeNode;

pub struct Solution;

impl Solution {
    /**
     * 124. Binary Tree Maximum Path Sum
     *
     * Postorder: each node learns the best downward path from each child, and
     * drops one that sums below zero. The best path through the node uses
     * both children; the path it reports to its parent can use only one.
     *
     * The path does not need to pass through the root.
     *
     * Time: O(n) Space: O(h) call stack
     * translated from go/dsa/binary_tree/path_sum.go
     */
    pub fn max_path_sum(root: Option<Rc<RefCell<TreeNode>>>) -> i32 {
        fn dfs(node: &Option<Rc<RefCell<TreeNode>>>, best: &mut i32) -> i32 {
            let Some(node) = node else { return 0 };
            let node = node.borrow();
            let left = dfs(&node.left, best).max(0); // exclude a negative sum
            let right = dfs(&node.right, best).max(0);
            *best = (*best).max(node.val + left + right);
            node.val + left.max(right)
        }

        let mut best = i32::MIN;
        dfs(&root, &mut best);
        best
    }

    /**
     * 113. Path Sum II
     *
     * Every root-to-leaf path whose values sum to target_sum. Backtracking
     * keeps one path, and clones it only when a leaf matches.
     *
     * Time: O(n²) worst case, cloning long paths Space: O(h) besides the output
     * translated from go/dsa/binary_tree/path_sum.go
     */
    pub fn path_sum(root: Option<Rc<RefCell<TreeNode>>>, target_sum: i32) -> Vec<Vec<i32>> {
        fn backtrack(
            node: &Option<Rc<RefCell<TreeNode>>>,
            remaining: i32,
            path: &mut Vec<i32>,
            res: &mut Vec<Vec<i32>>,
        ) {
            let Some(node) = node else { return };
            let node = node.borrow();
            path.push(node.val);
            let remaining = remaining - node.val;
            if node.left.is_none() && node.right.is_none() && remaining == 0 {
                res.push(path.clone());
            } else {
                backtrack(&node.left, remaining, path, res);
                backtrack(&node.right, remaining, path, res);
            }
            path.pop();
        }

        let mut res = Vec::new();
        backtrack(&root, target_sum, &mut Vec::new(), &mut res);
        res
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::utils::parse_tree;

    #[test]
    fn max_path_sum() {
        let cases = [
            // same cases as Test_maxPathSum in go/dsa/binary_tree/path_sum_test.go
            ("[1,2,3]", 6),
            ("[-10,9,20,null,null,15,7]", 42),
            ("[5]", 5),
            ("[-1,-2,-3]", -1), // all negative: one node
            ("[-3,null,1]", 1),
            ("[5,4,8,11,null,13,4,2,7,null,null,null,1]", 48),
            ("[2,-1]", 2), // a negative child is dropped
            ("[-2,1]", 1), // the best path skips the root
            ("[1,-2,3]", 4),
            ("[-1000]", -1000), // LeetCode's value limit
        ];
        for (tree, want) in cases {
            assert_eq!(Solution::max_path_sum(parse_tree(tree)), want, "{tree}");
        }
    }

    #[test]
    fn path_sum() {
        let cases: [(&str, i32, &[&[i32]]); 10] = [
            // same cases as Test_pathSum_rootToLeaf in go/dsa/binary_tree/path_sum_test.go
            ("[]", 5, &[]),
            ("[5]", 5, &[&[5]]),
            ("[1]", 5, &[]),
            (
                "[5,4,8,11,null,13,4,7,2,null,null,5,1]",
                22,
                &[&[5, 4, 11, 2], &[5, 8, 4, 5]],
            ),
            ("[5,null,8,null,4,null,1]", 17, &[]), // 17 is reached above the leaf
            ("[-2,null,-3]", -5, &[&[-2, -3]]),
            ("[3,2,2]", 5, &[&[3, 2], &[3, 2]]),
            ("[1,2,3]", 5, &[]),
            ("[1,2]", 1, &[]), // the root is not a leaf
            ("[0,1,1]", 1, &[&[0, 1], &[0, 1]]),
        ];
        for (tree, target, want) in cases {
            let mut got = Solution::path_sum(parse_tree(tree), target);
            let mut want: Vec<Vec<i32>> = want.iter().map(|path| path.to_vec()).collect();
            got.sort();
            want.sort();
            assert_eq!(got, want, "{tree} {target}");
        }
    }
}
