//! LeetCode binary tree problems solved by plain recursion

use std::cell::RefCell;
use std::rc::Rc;

use crate::types::TreeNode;

pub struct Solution;

impl Solution {
    /**
     * 100. Same Tree
     *
     * TreeNode derives PartialEq, so p == q gives the same answer; this
     * spells out the recursion that comparison runs.
     *
     * Time: O(n) Space: O(h) call stack
     * translated from go/dsa/binary_tree/recursion.go
     */
    pub fn is_same_tree(
        p: Option<Rc<RefCell<TreeNode>>>,
        q: Option<Rc<RefCell<TreeNode>>>,
    ) -> bool {
        Self::same(&p, &q)
    }

    fn same(p: &Option<Rc<RefCell<TreeNode>>>, q: &Option<Rc<RefCell<TreeNode>>>) -> bool {
        match (p, q) {
            (None, None) => true,
            (Some(p), Some(q)) => {
                let (p, q) = (p.borrow(), q.borrow());
                p.val == q.val && Self::same(&p.left, &q.left) && Self::same(&p.right, &q.right)
            }
            _ => false,
        }
    }

    /**
     * 101. Symmetric Tree
     *
     * Compare the two subtrees as mirror images: outer children with each
     * other, inner children with each other.
     *
     * Time: O(n) Space: O(h) call stack
     * translated from go/dsa/binary_tree/recursion.go
     */
    pub fn is_symmetric(root: Option<Rc<RefCell<TreeNode>>>) -> bool {
        fn mirrored(p: &Option<Rc<RefCell<TreeNode>>>, q: &Option<Rc<RefCell<TreeNode>>>) -> bool {
            match (p, q) {
                (None, None) => true,
                (Some(p), Some(q)) => {
                    let (p, q) = (p.borrow(), q.borrow());
                    p.val == q.val && mirrored(&p.left, &q.right) && mirrored(&p.right, &q.left)
                }
                _ => false,
            }
        }

        // LeetCode guarantees a node; Go reads root.Left without a check
        let Some(root) = root else { return true };
        let root = root.borrow();
        mirrored(&root.left, &root.right)
    }

    /**
     * 110. Balanced Binary Tree
     *
     * height returns a subtree's height, or None once any subtree below is
     * unbalanced, so one pass answers both questions. Go returns -1 for
     * that; here ? stops the walk.
     *
     * Time: O(n) Space: O(h) call stack
     * translated from go/dsa/binary_tree/recursion.go
     */
    pub fn is_balanced(root: Option<Rc<RefCell<TreeNode>>>) -> bool {
        fn height(node: &Option<Rc<RefCell<TreeNode>>>) -> Option<i32> {
            let Some(node) = node else { return Some(0) };
            let node = node.borrow();
            let left = height(&node.left)?; // left subtree already unbalanced: stop early
            let right = height(&node.right)?;
            ((left - right).abs() <= 1).then_some(left.max(right) + 1)
        }

        height(&root).is_some()
    }

    /**
     * 572. Subtree of Another Tree
     *
     * Try the Same Tree comparison at every node of root.
     *
     * Time: O(m·n) Space: O(h)
     * translated from go/dsa/binary_tree/recursion.go
     */
    pub fn is_subtree(
        root: Option<Rc<RefCell<TreeNode>>>,
        sub_root: Option<Rc<RefCell<TreeNode>>>,
    ) -> bool {
        fn walk(
            node: &Option<Rc<RefCell<TreeNode>>>,
            sub_root: &Option<Rc<RefCell<TreeNode>>>,
        ) -> bool {
            let Some(rc) = node else { return false };
            if Solution::same(node, sub_root) {
                return true;
            }
            let node = rc.borrow();
            walk(&node.left, sub_root) || walk(&node.right, sub_root)
        }

        if sub_root.is_none() {
            return true;
        }
        walk(&root, &sub_root)
    }

    /**
     * 1145. Binary Tree Coloring Game
     *
     * Blue's best first move is a neighbor of x: its left child, right child
     * or parent. Each one claims a whole region, since red can never cross
     * into it: x's left subtree, x's right subtree, or everything outside x's
     * subtree. Blue wins if one region holds more than half the nodes.
     *
     * Time: O(n) Space: O(h) call stack
     * translated from go/dsa/binary_tree/recursion.go
     */
    pub fn btree_game_winning_move(root: Option<Rc<RefCell<TreeNode>>>, n: i32, x: i32) -> bool {
        // count returns a subtree's size, and records x's two subtree sizes
        fn count(node: &Option<Rc<RefCell<TreeNode>>>, x: i32, x_sides: &mut (i32, i32)) -> i32 {
            let Some(node) = node else { return 0 };
            let node = node.borrow();
            let (left, right) = (
                count(&node.left, x, x_sides),
                count(&node.right, x, x_sides),
            );
            if node.val == x {
                *x_sides = (left, right);
            }
            left + right + 1
        }

        let mut x_sides = (0, 0);
        count(&root, x, &mut x_sides);
        let (left, right) = x_sides;
        let parent = n - 1 - left - right;
        left.max(right).max(parent) > n / 2
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::utils::parse_tree;

    #[test]
    fn is_same_tree() {
        let cases = [
            // same cases as Test_isSameTree in go/dsa/binary_tree/recursion_test.go
            ("[]", "[]", true),
            ("[1]", "[]", false),
            ("[1]", "[1]", true),
            ("[1]", "[2]", false),
            ("[1,2,3]", "[1,2,3]", true),
            ("[1,2]", "[1,null,2]", false), // same values, different shape
            ("[1,2,3]", "[1,2,4]", false),
            ("[]", "[1]", false),
            ("[1,2,1]", "[1,1,2]", false), // LeetCode example 3
        ];
        for (p, q, want) in cases {
            assert_eq!(
                Solution::is_same_tree(parse_tree(p), parse_tree(q)),
                want,
                "{p} {q}"
            );
            assert_eq!(
                parse_tree(p) == parse_tree(q),
                want,
                "PartialEq agrees: {p} {q}"
            );
        }
    }

    #[test]
    fn is_symmetric() {
        let cases = [
            // same cases as Test_isSymmetric in go/dsa/binary_tree/recursion_test.go
            ("[1,2,2,3,4,4,3]", true),
            ("[1,2,2,null,3,null,3]", false),
            ("[1]", true),
            ("[1,2]", false),
            ("[1,2,2]", true),
            ("[1,2,3]", false),
            ("[1,2,2,3,null,null,3]", true), // outer children mirror
            ("[1,2,2,null,3,3]", true),      // inner children mirror
        ];
        for (tree, want) in cases {
            assert_eq!(Solution::is_symmetric(parse_tree(tree)), want, "{tree}");
        }
    }

    #[test]
    fn is_balanced() {
        let cases = [
            // same cases as Test_isBalanced in go/dsa/binary_tree/recursion_test.go
            ("[]", true),
            ("[1]", true),
            ("[3,9,20,null,null,15,7]", true),
            ("[1,2,null,3]", false),
            ("[1,3,2,null,4,null,null,null,5]", false), // unbalanced left subtree
            ("[1,2,3,null,null,null,4,null,5]", false), // unbalanced right subtree
            ("[1,2,3,4,5,6,7]", true),
            ("[1,2,2,3,null,null,3,4,null,null,4]", false), // balanced at the root only
        ];
        for (tree, want) in cases {
            assert_eq!(Solution::is_balanced(parse_tree(tree)), want, "{tree}");
        }
    }

    #[test]
    fn is_subtree() {
        let cases = [
            // same cases as Test_isSubtree in go/dsa/binary_tree/recursion_test.go
            ("[3,4,5,1,2]", "[4,1,2]", true),
            ("[3,4,5,1,2,null,null,null,null,0]", "[4,1,2]", false),
            ("[1]", "[]", true),
            ("[]", "[1]", false),
            ("[1,2,3]", "[1,2,3]", true),
            ("[1,1]", "[1]", true),         // match below a false start
            ("[1,2,null,3]", "[2]", false), // the 2 has a child
        ];
        for (root, sub_root, want) in cases {
            assert_eq!(
                Solution::is_subtree(parse_tree(root), parse_tree(sub_root)),
                want,
                "{root} {sub_root}"
            );
        }
    }

    #[test]
    fn btree_game_winning_move() {
        const ELEVEN: &str = "[1,2,3,4,5,6,7,8,9,10,11]"; // LeetCode example 1
        let cases = [
            // same cases as Test_btreeGameWinningMove in go/dsa/binary_tree/recursion_test.go
            ("[1,2,3,4,5,6]", 6, 3, true), // the parent side has 4 of 6
            ("[1,2,3,4,5,6]", 6, 1, false),
            ("[1,2,3]", 3, 1, false),
            ("[1,null,2,null,3,null,4]", 4, 1, true),
            (ELEVEN, 11, 3, true),
            (ELEVEN, 11, 2, false),  // 4, 3 and 3 nodes: no majority
            (ELEVEN, 11, 8, true),   // x is a leaf
            ("[1,2,3]", 3, 2, true), // blue takes the root's side
        ];
        for (tree, n, x, want) in cases {
            assert_eq!(
                Solution::btree_game_winning_move(parse_tree(tree), n, x),
                want,
                "{tree} x={x}"
            );
        }
    }
}
