//! LeetCode binary tree problems: vertical order

use std::cell::RefCell;
use std::collections::{BTreeMap, VecDeque};
use std::rc::Rc;

use crate::types::TreeNode;

pub struct Solution;

/// column → (row, value) for every node in it. A BTreeMap keeps the columns
/// in order, which Go gets by sorting its map's keys.
type Columns = BTreeMap<i32, Vec<(i32, i32)>>;

/// Each column's values, sorted by row and then by value.
fn sorted_values(columns: Columns) -> Vec<Vec<i32>> {
    columns
        .into_values()
        .map(|mut entries| {
            entries.sort_unstable();
            entries.into_iter().map(|(_, val)| val).collect()
        })
        .collect()
}

impl Solution {
    /**
     * 987. Vertical Order Traversal of a Binary Tree
     *
     * Record (row, value) for every node under its column, then sort each
     * column by row and then by value.
     *
     * Time: O(n log n) Space: O(n); the DFS version also uses O(h) call stack
     * translated from go/dsa/binary_tree/vertical_traversal.go (verticalTraversalDFS)
     */
    pub fn vertical_traversal(root: Option<Rc<RefCell<TreeNode>>>) -> Vec<Vec<i32>> {
        fn dfs(node: &Option<Rc<RefCell<TreeNode>>>, row: i32, col: i32, columns: &mut Columns) {
            let Some(node) = node else { return };
            let node = node.borrow();
            columns.entry(col).or_default().push((row, node.val));
            dfs(&node.left, row + 1, col - 1, columns);
            dfs(&node.right, row + 1, col + 1, columns);
        }

        let mut columns = Columns::new();
        dfs(&root, 0, 0, &mut columns);
        sorted_values(columns)
    }

    // The same, gathering the nodes breadth-first.
    pub fn vertical_traversal_bfs(root: Option<Rc<RefCell<TreeNode>>>) -> Vec<Vec<i32>> {
        let mut columns = Columns::new();
        let mut queue: VecDeque<_> = root.into_iter().map(|node| (node, 0, 0)).collect();
        while let Some((node, row, col)) = queue.pop_front() {
            let node = node.borrow();
            columns.entry(col).or_default().push((row, node.val));
            if let Some(left) = &node.left {
                queue.push_back((Rc::clone(left), row + 1, col - 1));
            }
            if let Some(right) = &node.right {
                queue.push_back((Rc::clone(right), row + 1, col + 1));
            }
        }
        sorted_values(columns)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::utils::parse_tree;

    #[test]
    fn vertical_traversal() {
        let cases: [(&str, &[&[i32]]); 7] = [
            // same cases as TestVerticalTraversal in go/dsa/binary_tree/vertical_traversal_test.go
            ("[]", &[]),
            ("[1]", &[&[1]]),
            ("[3,9,20,null,null,15,7]", &[&[9], &[3, 15], &[20], &[7]]),
            // 5 and 6 share a row and a column: by value
            ("[1,2,3,4,5,6,7]", &[&[4], &[2], &[1, 5, 6], &[3], &[7]]),
            ("[1,2,null,null,3]", &[&[2], &[1, 3]]),
            ("[1,2,3,4,6,5,7]", &[&[4], &[2], &[1, 5, 6], &[3], &[7]]), // LeetCode example 3
            ("[1,2,3,null,4,5]", &[&[2], &[1, 4, 5], &[3]]),            // rows before values
        ];
        for (tree, want) in cases {
            assert_eq!(
                Solution::vertical_traversal(parse_tree(tree)),
                want,
                "{tree}"
            );
            assert_eq!(
                Solution::vertical_traversal_bfs(parse_tree(tree)),
                want,
                "{tree}"
            );
        }
    }
}
