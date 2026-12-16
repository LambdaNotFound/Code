//! Binary tree: bottom-up recursion with a global answer, top-down recursion
//! with state passed down, level order, an in-order `Iterator`, lowest common
//! ancestor, and building a tree from two traversals.
//!
//! Trees use LeetCode's `Option<Rc<RefCell<TreeNode>>>`. Borrow a node with
//! `.borrow()` and clone the `Rc` (a pointer copy) to keep a child.
//! Lines marked SLOT change from problem to problem.

use std::cell::RefCell;
use std::collections::{HashMap, VecDeque};
use std::rc::Rc;

/// LeetCode's binary tree node.
#[derive(Debug, PartialEq, Eq)]
pub struct TreeNode {
    pub val: i32,
    pub left: Option<Rc<RefCell<TreeNode>>>,
    pub right: Option<Rc<RefCell<TreeNode>>>,
}

impl TreeNode {
    pub fn new(val: i32) -> Self {
        TreeNode {
            val,
            left: None,
            right: None,
        }
    }
}

pub type Tree = Option<Rc<RefCell<TreeNode>>>;

/// Largest sum over any path between two nodes. Bottom-up: return what a
/// parent can extend (one branch) and update the best path that bends
/// through the node. 124, 543, 110.
pub fn max_path_sum(root: &Tree) -> i32 {
    fn gain(node: &Tree, best: &mut i32) -> i32 {
        let Some(node) = node else { return 0 };
        let node = node.borrow();
        let left = gain(&node.left, best).max(0); // SLOT: combine children
        let right = gain(&node.right, best).max(0);
        *best = (*best).max(node.val + left + right); // SLOT: an answer that bends here
        node.val + left.max(right) // SLOT: what the parent can extend
    }
    let mut best = i32::MIN;
    gain(root, &mut best);
    best
}

/// Every root-to-leaf path summing to `target`. Top-down: state flows down
/// as arguments; the path is backtracked. 113, 112, 257, 1026.
pub fn path_sum(root: &Tree, target: i32) -> Vec<Vec<i32>> {
    fn dfs(node: &Tree, remain: i32, path: &mut Vec<i32>, res: &mut Vec<Vec<i32>>) {
        let Some(node) = node else { return };
        let node = node.borrow();
        path.push(node.val);
        let remain = remain - node.val;
        if node.left.is_none() && node.right.is_none() && remain == 0 {
            // SLOT: what to check at a leaf
            res.push(path.clone());
        }
        dfs(&node.left, remain, path, res);
        dfs(&node.right, remain, path, res);
        path.pop();
    }
    let mut res = Vec::new();
    dfs(root, target, &mut Vec::new(), &mut res);
    res
}

/// Values level by level. 102, 103, 199, 958.
pub fn level_order(root: &Tree) -> Vec<Vec<i32>> {
    let mut res = Vec::new();
    let mut queue: VecDeque<_> = root.iter().cloned().collect();
    while !queue.is_empty() {
        let mut level = Vec::with_capacity(queue.len());
        for _ in 0..queue.len() {
            // exactly one level
            let Some(node) = queue.pop_front() else { break };
            let node = node.borrow();
            level.push(node.val); // SLOT: per-node work
            queue.extend(node.left.iter().cloned());
            queue.extend(node.right.iter().cloned());
        }
        res.push(level); // SLOT: per-level work
    }
    res
}

/// In-order traversal as an `Iterator` with an explicit stack, so callers
/// can stop early: `.nth(k - 1)` is 230, and the struct itself is 173.
pub struct Inorder {
    stack: Vec<Rc<RefCell<TreeNode>>>,
    cur: Tree,
}

impl Inorder {
    pub fn new(root: Tree) -> Self {
        Inorder {
            stack: Vec::new(),
            cur: root,
        }
    }
}

impl Iterator for Inorder {
    type Item = i32;

    fn next(&mut self) -> Option<i32> {
        while let Some(node) = self.cur.take() {
            self.cur = node.borrow().left.clone(); // push the left spine
            self.stack.push(node);
        }
        let node = self.stack.pop()?;
        let node = node.borrow();
        self.cur = node.right.clone();
        Some(node.val) // SLOT: visit
    }
}

/// Deepest node with both `p` and `q` in its subtree; both must exist.
/// Nodes are compared by identity with `Rc::ptr_eq`. 236, 1644.
pub fn lowest_common_ancestor(root: &Tree, p: &Tree, q: &Tree) -> Tree {
    let node = root.as_ref()?;
    let is = |t: &Tree| t.as_ref().is_some_and(|t| Rc::ptr_eq(t, node));
    if is(p) || is(q) {
        return root.clone();
    }
    let (left, right) = {
        let n = node.borrow();
        (
            lowest_common_ancestor(&n.left, p, q),
            lowest_common_ancestor(&n.right, p, q),
        )
    };
    match (left.is_some(), right.is_some()) {
        (true, true) => root.clone(),
        (true, false) => left,
        _ => right,
    }
}

/// Rebuilds a tree of unique values from preorder and inorder. The next
/// preorder value is the root; its inorder index splits the rest. 105, 106.
pub fn build_tree(preorder: &[i32], inorder: &[i32]) -> Tree {
    fn build(
        pre: &[i32],
        pos: &HashMap<i32, usize>,
        next: &mut usize,
        lo: usize,
        hi: usize,
    ) -> Tree {
        if lo == hi {
            return None;
        }
        let val = pre[*next];
        *next += 1;
        let mid = pos[&val];
        let mut node = TreeNode::new(val);
        node.left = build(pre, pos, next, lo, mid); // left first: preorder lists it first
        node.right = build(pre, pos, next, mid + 1, hi);
        Some(Rc::new(RefCell::new(node)))
    }
    let pos: HashMap<i32, usize> = inorder.iter().enumerate().map(|(i, &v)| (v, i)).collect();
    build(preorder, &pos, &mut 0, 0, inorder.len())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Builds a tree from LeetCode's level-order list.
    fn tree(vals: &[Option<i32>]) -> Tree {
        let mut vals = vals.iter().copied();
        let root = Rc::new(RefCell::new(TreeNode::new(vals.next()??)));
        let mut queue = VecDeque::from([Rc::clone(&root)]);
        while let Some(node) = queue.pop_front() {
            let mut guard = node.borrow_mut();
            let node = &mut *guard; // a plain &mut, so the two field borrows are disjoint
            for child in [&mut node.left, &mut node.right] {
                match vals.next() {
                    Some(Some(v)) => {
                        let c = Rc::new(RefCell::new(TreeNode::new(v)));
                        queue.push_back(Rc::clone(&c));
                        *child = Some(c);
                    }
                    Some(None) => {}
                    None => return Some(root.clone()),
                }
            }
        }
        Some(root)
    }

    fn find(root: &Tree, val: i32) -> Tree {
        let node = root.as_ref()?;
        if node.borrow().val == val {
            return root.clone();
        }
        let n = node.borrow();
        find(&n.left, val).or_else(|| find(&n.right, val))
    }

    #[test]
    fn bottom_up_with_global() {
        let root = tree(&[Some(-10), Some(9), Some(20), None, None, Some(15), Some(7)]);
        assert_eq!(max_path_sum(&root), 42);
        assert_eq!(max_path_sum(&tree(&[Some(-3)])), -3);
    }

    #[test]
    fn top_down_with_path() {
        let v = Some;
        let root = tree(&[
            v(5),
            v(4),
            v(8),
            v(11),
            None,
            v(13),
            v(4),
            v(7),
            v(2),
            None,
            None,
            v(5),
            v(1),
        ]);
        assert_eq!(
            path_sum(&root, 22),
            vec![vec![5, 4, 11, 2], vec![5, 8, 4, 5]]
        );
    }

    #[test]
    fn levels_and_inorder() {
        let root = tree(&[Some(3), Some(9), Some(20), None, None, Some(15), Some(7)]);
        assert_eq!(level_order(&root), vec![vec![3], vec![9, 20], vec![15, 7]]);
        let bst = tree(&[
            Some(5),
            Some(3),
            Some(6),
            Some(2),
            Some(4),
            None,
            None,
            Some(1),
        ]);
        assert_eq!(
            Inorder::new(bst.clone()).collect::<Vec<_>>(),
            [1, 2, 3, 4, 5, 6]
        );
        assert_eq!(Inorder::new(bst).nth(2), Some(3));
    }

    #[test]
    fn lca() {
        let v = Some;
        let root = tree(&[
            v(3),
            v(5),
            v(1),
            v(6),
            v(2),
            v(0),
            v(8),
            None,
            None,
            v(7),
            v(4),
        ]);
        let val = |t: Tree| t.map(|n| n.borrow().val);
        assert_eq!(
            val(lowest_common_ancestor(
                &root,
                &find(&root, 5),
                &find(&root, 1)
            )),
            Some(3)
        );
        assert_eq!(
            val(lowest_common_ancestor(
                &root,
                &find(&root, 5),
                &find(&root, 4)
            )),
            Some(5)
        );
    }

    #[test]
    fn build_from_traversals() {
        let root = build_tree(&[3, 9, 20, 15, 7], &[9, 3, 15, 20, 7]);
        assert_eq!(level_order(&root), vec![vec![3], vec![9, 20], vec![15, 7]]);
    }
}
