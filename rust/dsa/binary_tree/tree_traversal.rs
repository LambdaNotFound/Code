//! LeetCode binary tree problems: traversals and tree building
//!
//! The three traversals walk with an explicit stack, as Go's do: `ptr` is
//! the node being descended into, and the stack holds the nodes still to
//! come back to.

use std::cell::RefCell;
use std::collections::VecDeque;
use std::rc::Rc;

use crate::types::TreeNode;

pub struct Solution;

impl Solution {
    /**
     * 105. Construct Binary Tree from Preorder and Inorder Traversal
     *
     * preorder[0] is the root. Its position in inorder is the size of the
     * left subtree, which splits both slices.
     *
     * Time: O(n²) worst case, for a skewed tree: each call scans inorder for
     * its root. O(n log n) for a balanced tree.
     * Space: O(n) call stack worst case
     * translated from go/dsa/binary_tree/tree_traversal.go
     */
    pub fn build_tree(preorder: Vec<i32>, inorder: Vec<i32>) -> Option<Rc<RefCell<TreeNode>>> {
        fn build(preorder: &[i32], inorder: &[i32]) -> Option<Rc<RefCell<TreeNode>>> {
            let &root_val = preorder.first()?; // the root of the current subtree
            let left_size = inorder.iter().take_while(|&&val| val != root_val).count();
            Some(Rc::new(RefCell::new(TreeNode {
                val: root_val,
                left: build(&preorder[1..=left_size], &inorder[..left_size]),
                right: build(&preorder[1 + left_size..], &inorder[left_size + 1..]),
            })))
        }

        build(&preorder, &inorder)
    }

    /**
     * 145. Binary Tree Postorder Traversal
     *
     * Visit root, right, left (a mirrored preorder), then reverse the result
     * into left, right, root.
     *
     * Time: O(n) Space: O(h) stack
     * translated from go/dsa/binary_tree/tree_traversal.go
     */
    pub fn postorder_traversal(root: Option<Rc<RefCell<TreeNode>>>) -> Vec<i32> {
        let (mut res, mut stack) = (Vec::new(), Vec::new());
        let mut ptr = root;
        loop {
            while let Some(node) = ptr {
                res.push(node.borrow().val); // root, right, left
                ptr = node.borrow().right.clone();
                stack.push(node);
            }
            let Some(node) = stack.pop() else { break };
            ptr = node.borrow().left.clone();
        }
        res.reverse(); // left, right, root
        res
    }

    /**
     * 144. Binary Tree Preorder Traversal
     *
     * Time: O(n) Space: O(h) stack
     * translated from go/dsa/binary_tree/tree_traversal.go
     */
    pub fn preorder_traversal(root: Option<Rc<RefCell<TreeNode>>>) -> Vec<i32> {
        let (mut res, mut stack) = (Vec::new(), Vec::new());
        let mut ptr = root;
        loop {
            while let Some(node) = ptr {
                res.push(node.borrow().val); // visit root, then walk left
                ptr = node.borrow().left.clone();
                stack.push(node);
            }
            let Some(node) = stack.pop() else { break };
            ptr = node.borrow().right.clone(); // left subtree done: go right
        }
        res
    }

    /**
     * 94. Binary Tree Inorder Traversal
     *
     * Time: O(n) Space: O(h) stack
     * translated from go/dsa/binary_tree/tree_traversal.go
     */
    pub fn inorder_traversal(root: Option<Rc<RefCell<TreeNode>>>) -> Vec<i32> {
        let (mut res, mut stack) = (Vec::new(), Vec::new());
        let mut ptr = root;
        loop {
            while let Some(node) = ptr {
                ptr = node.borrow().left.clone(); // walk left first
                stack.push(node);
            }
            let Some(node) = stack.pop() else { break };
            let node = node.borrow();
            res.push(node.val); // left subtree done: visit, then go right
            ptr = node.right.clone();
        }
        res
    }

    /**
     * 226. Invert Binary Tree
     *
     * Both versions swap every node's children.
     *
     * Time: O(n) Space: O(h), the call stack or the explicit one
     * translated from go/dsa/binary_tree/tree_traversal.go
     */
    pub fn invert_tree(root: Option<Rc<RefCell<TreeNode>>>) -> Option<Rc<RefCell<TreeNode>>> {
        if let Some(node) = &root {
            let mut node = node.borrow_mut();
            let (left, right) = (node.left.take(), node.right.take());
            node.left = Self::invert_tree(right);
            node.right = Self::invert_tree(left);
        }
        root
    }

    pub fn invert_tree_iterative(
        root: Option<Rc<RefCell<TreeNode>>>,
    ) -> Option<Rc<RefCell<TreeNode>>> {
        let mut stack: Vec<_> = root.iter().cloned().collect(); // a stack, so DFS order; any order works
        while let Some(rc) = stack.pop() {
            let mut guard = rc.borrow_mut();
            let node = &mut *guard; // through a plain &mut, the two fields borrow separately
            std::mem::swap(&mut node.left, &mut node.right);
            stack.extend(node.left.clone());
            stack.extend(node.right.clone());
        }
        root
    }

    /**
     * 662. Maximum Width of Binary Tree
     *
     * Heap indices: a node at idx has children 2*idx+1 and 2*idx+2, and a
     * level's width is its last index minus its first, plus one. On a tree
     * deeper than 63 levels the indices overflow. Go's int arithmetic wraps
     * silently, and the difference wraps back to the true width, which fits
     * in 32 bits. Rust panics on overflow in a debug build, so the wrapping
     * is spelled out.
     *
     * Time: O(n) Space: O(w), the widest level
     * translated from go/dsa/binary_tree/tree_traversal.go
     */
    pub fn width_of_binary_tree(root: Option<Rc<RefCell<TreeNode>>>) -> i32 {
        let mut queue: VecDeque<(Rc<RefCell<TreeNode>>, u64)> =
            root.into_iter().map(|node| (node, 0)).collect();
        let mut res = 0;
        while let (Some((_, first)), Some((_, last))) = (queue.front(), queue.back()) {
            res = res.max(last.wrapping_sub(*first) + 1);
            for _ in 0..queue.len() {
                let Some((node, idx)) = queue.pop_front() else {
                    break;
                };
                let node = node.borrow();
                let child_idx = idx.wrapping_mul(2);
                if let Some(left) = &node.left {
                    queue.push_back((Rc::clone(left), child_idx.wrapping_add(1)));
                }
                if let Some(right) = &node.right {
                    queue.push_back((Rc::clone(right), child_idx.wrapping_add(2)));
                }
            }
        }
        res as i32
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::binary_tree::build_tree_alt::BUILD_TREE_CASES;
    use crate::utils::parse_tree;

    type Tree = Option<Rc<RefCell<TreeNode>>>;

    /// n nodes valued 1..=n, each the right child of the one before, with
    /// bottom as the last one's right child.
    fn right_chain(n: i32, bottom: Tree) -> Tree {
        (1..=n).rev().fold(bottom, |below, val| {
            Some(Rc::new(RefCell::new(TreeNode {
                val,
                left: None,
                right: below,
            })))
        })
    }

    #[test]
    fn build_tree() {
        // the cases of build_tree_alt.rs, which carries Go's buildTreeCases
        for &(preorder, inorder, want) in BUILD_TREE_CASES {
            assert_eq!(
                Solution::build_tree(preorder.to_vec(), inorder.to_vec()),
                parse_tree(want),
                "{preorder:?} {inorder:?}"
            );
        }
    }

    #[test]
    fn postorder_traversal() {
        let cases: [(&str, &[i32]); 5] = [
            // same cases as TestPostorderTraversal in go/dsa/binary_tree/tree_traversal_test.go
            ("[]", &[]),
            ("[1]", &[1]),
            ("[1,null,2,3]", &[3, 2, 1]),
            ("[1,2,3,4,5,6,7]", &[4, 5, 2, 6, 7, 3, 1]),
            ("[1,2,null,3]", &[3, 2, 1]), // left-skewed
        ];
        for (tree, want) in cases {
            assert_eq!(
                Solution::postorder_traversal(parse_tree(tree)),
                want,
                "{tree}"
            );
        }
    }

    #[test]
    fn preorder_traversal() {
        let cases: [(&str, &[i32]); 6] = [
            // same cases as Test_preorderTraversal in go/dsa/binary_tree/tree_traversal_test.go
            ("[]", &[]),
            ("[1]", &[1]),
            ("[1,2,3]", &[1, 2, 3]),
            ("[1,2,3,4,5,6,7]", &[1, 2, 4, 5, 3, 6, 7]),
            ("[1,null,2,null,3]", &[1, 2, 3]),
            ("[1,null,2,3]", &[1, 2, 3]), // LeetCode example 1
        ];
        for (tree, want) in cases {
            assert_eq!(
                Solution::preorder_traversal(parse_tree(tree)),
                want,
                "{tree}"
            );
        }
    }

    #[test]
    fn inorder_traversal() {
        let cases: [(&str, &[i32]); 5] = [
            // same cases as Test_inorderTraversal in go/dsa/binary_tree/tree_traversal_test.go
            ("[]", &[]),
            ("[1]", &[1]),
            ("[2,1,3]", &[1, 2, 3]),
            ("[4,2,6,1,3,5,7]", &[1, 2, 3, 4, 5, 6, 7]),
            ("[1,null,2,3]", &[1, 3, 2]), // LeetCode example 1
        ];
        for (tree, want) in cases {
            assert_eq!(
                Solution::inorder_traversal(parse_tree(tree)),
                want,
                "{tree}"
            );
        }
    }

    /// Frees a tree one node at a time. Dropping a TreeNode drops its
    /// children inside its own drop, one stack frame per level, which
    /// overflows a test thread's 2 MiB stack on a 10,000-level chain.
    fn drop_iteratively(tree: Tree) {
        let mut stack: Vec<_> = tree.into_iter().collect();
        while let Some(rc) = stack.pop() {
            let mut node = rc.borrow_mut();
            stack.extend(node.left.take());
            stack.extend(node.right.take());
        }
    }

    #[test]
    fn traversals_deep_tree() {
        // LeetCode's largest tree for 94, 144 and 145 is 100 nodes; a chain of
        // 10,000 shows the stack versions need no recursion
        let root = right_chain(10_000, None);
        let want: Vec<i32> = (1..=10_000).collect();
        assert_eq!(Solution::preorder_traversal(root.clone()), want);
        assert_eq!(Solution::inorder_traversal(root.clone()), want);
        let mut postorder = Solution::postorder_traversal(root.clone());
        postorder.reverse();
        assert_eq!(postorder, want);
        drop_iteratively(root);
    }

    #[test]
    fn invert_tree() {
        let cases = [
            // same cases as Test_invertTree in go/dsa/binary_tree/tree_traversal_test.go
            ("[]", "[]"),
            ("[1]", "[1]"),
            ("[2,1,3]", "[2,3,1]"),
            ("[4,2,7,1,3,6,9]", "[4,7,2,9,6,3,1]"),
            ("[1,2,null,null,3]", "[1,null,2,3]"), // lopsided
        ];
        for (tree, want) in cases {
            // each version inverts in place, so each gets its own tree
            assert_eq!(
                Solution::invert_tree(parse_tree(tree)),
                parse_tree(want),
                "{tree}"
            );
            assert_eq!(
                Solution::invert_tree_iterative(parse_tree(tree)),
                parse_tree(want),
                "{tree}"
            );
        }
    }

    #[test]
    fn width_of_binary_tree() {
        let cases = [
            // same cases as Test_widthOfBinaryTree in go/dsa/binary_tree/tree_traversal_test.go
            ("[1,3,2,5,3,null,9]", parse_tree("[1,3,2,5,3,null,9]"), 4),
            ("[1,3,2,5]", parse_tree("[1,3,2,5]"), 2),
            ("[1]", parse_tree("[1]"), 1),
            ("[]", parse_tree("[]"), 0),
            ("[1,2,3]", parse_tree("[1,2,3]"), 2),
            // nulls inside a level count toward its width
            (
                "[1,3,2,5,null,null,9,6,null,7]",
                parse_tree("[1,3,2,5,null,null,9,6,null,7]"),
                7,
            ),
            // the indices pass u64::MAX: without wrapping, a debug build panics
            (
                "100-level chain, then [0,1,2]",
                right_chain(100, parse_tree("[0,1,2]")),
                2,
            ),
            ("3,000-level chain", right_chain(3_000, None), 1),
        ];
        for (name, root, want) in cases {
            assert_eq!(Solution::width_of_binary_tree(root), want, "{name}");
        }
    }
}
