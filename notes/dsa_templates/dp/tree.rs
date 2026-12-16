//! Tree DP: each subtree returns a tuple, one answer per state of its root,
//! and the parent combines its children's tuples in post-order. The
//! recursion depth is the tree's height.

use std::cell::RefCell;
use std::rc::Rc;

/// LeetCode's binary tree node.
#[derive(Debug)]
pub struct TreeNode {
    pub val: i32,
    pub left: Option<Rc<RefCell<TreeNode>>>,
    pub right: Option<Rc<RefCell<TreeNode>>>,
}

type Tree = Option<Rc<RefCell<TreeNode>>>;

/// No two linked houses robbed: each node returns (take, skip). 337, 968.
pub fn rob_tree(root: &Tree) -> i32 {
    fn visit(node: &Tree) -> (i32, i32) {
        let Some(node) = node else {
            return (0, 0);
        };
        let node = node.borrow();
        let (lt, ls) = visit(&node.left);
        let (rt, rs) = visit(&node.right);
        (node.val + ls + rs, lt.max(ls) + rt.max(rs)) // SLOT: combine the children's states
    }
    let (take, skip) = visit(root);
    take.max(skip)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn node(val: i32, left: Tree, right: Tree) -> Tree {
        Some(Rc::new(RefCell::new(TreeNode { val, left, right })))
    }

    fn leaf(val: i32) -> Tree {
        node(val, None, None)
    }

    #[test]
    fn houses_on_a_tree() {
        // [3,2,3,null,3,null,1] and [3,4,5,1,3,null,1]
        let a = node(3, node(2, None, leaf(3)), node(3, None, leaf(1)));
        let b = node(3, node(4, leaf(1), leaf(3)), node(5, None, leaf(1)));
        assert_eq!(rob_tree(&a), 7);
        assert_eq!(rob_tree(&b), 9);
        assert_eq!(rob_tree(&None), 0);
    }
}
