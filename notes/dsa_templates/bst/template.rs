//! Binary search tree: validation with bounds, a value-guided walk
//! (successor), insert and delete, and building a balanced tree from sorted
//! values, on LeetCode's `Option<Rc<RefCell<TreeNode>>>`. In-order traversal
//! of a BST is sorted; the iterator is in ../binary_tree/template.rs.
//!
//! To rewrite a child in place, `take()` it out of the node, recurse on the
//! owned subtree, and store the result back: that avoids holding a borrow
//! across the recursive call. Lines marked SLOT change from problem to problem.

use std::cell::RefCell;
use std::cmp::Ordering;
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

fn leaf(val: i32) -> Tree {
    Some(Rc::new(RefCell::new(TreeNode::new(val))))
}

/// Every node strictly inside the bounds its ancestors set; `None` means
/// unbounded, which avoids sentinels that a real value could equal. 98.
pub fn is_valid_bst(root: &Tree) -> bool {
    fn valid(node: &Tree, low: Option<i32>, high: Option<i32>) -> bool {
        let Some(node) = node else { return true };
        let n = node.borrow();
        // SLOT: use < and > here if duplicates are allowed
        if low.is_some_and(|lo| n.val <= lo) || high.is_some_and(|hi| n.val >= hi) {
            return false;
        }
        valid(&n.left, low, Some(n.val)) && valid(&n.right, Some(n.val), high)
    }
    valid(root, None, None)
}

/// Value of the smallest node greater than `target`; `target` need not
/// exist. Going left makes the current node a candidate. 285, 235.
pub fn successor(root: &Tree, target: i32) -> Option<i32> {
    let (mut cur, mut succ) = (root.clone(), None);
    while let Some(node) = cur {
        let n = node.borrow();
        cur = if target < n.val {
            // SLOT: which side holds the answer
            succ = Some(n.val);
            n.left.clone()
        } else {
            n.right.clone()
        };
    }
    succ
}

/// Adds `val` as a new leaf; returns the root. 701.
pub fn insert(root: Tree, val: i32) -> Tree {
    let Some(node) = root else { return leaf(val) };
    {
        let mut n = node.borrow_mut();
        if val < n.val {
            let left = n.left.take();
            n.left = insert(left, val);
        } else {
            let right = n.right.take();
            n.right = insert(right, val);
        }
    }
    Some(node)
}

/// Removes `key` if present; returns the new root. 450.
pub fn delete(root: Tree, key: i32) -> Tree {
    fn min_val(node: &Rc<RefCell<TreeNode>>) -> i32 {
        let n = node.borrow();
        n.left.as_ref().map_or(n.val, min_val)
    }
    let node = root?;
    {
        let mut n = node.borrow_mut();
        match key.cmp(&n.val) {
            Ordering::Less => {
                let left = n.left.take();
                n.left = delete(left, key);
            }
            Ordering::Greater => {
                let right = n.right.take();
                n.right = delete(right, key);
            }
            Ordering::Equal => match (n.left.take(), n.right.take()) {
                (None, child) | (child, None) => return child, // at most one child
                (left, Some(right)) => {
                    let succ = min_val(&right);
                    n.val = succ;
                    n.left = left;
                    n.right = delete(Some(right), succ);
                }
            },
        }
    }
    Some(node)
}

/// Height-balanced BST from sorted values: the middle is the root. 108, 1382.
pub fn sorted_array_to_bst(nums: &[i32]) -> Tree {
    if nums.is_empty() {
        return None;
    }
    let mid = nums.len() / 2;
    let mut node = TreeNode::new(nums[mid]);
    node.left = sorted_array_to_bst(&nums[..mid]);
    node.right = sorted_array_to_bst(&nums[mid + 1..]);
    Some(Rc::new(RefCell::new(node)))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn inorder(node: &Tree, out: &mut Vec<i32>) {
        if let Some(node) = node {
            let n = node.borrow();
            inorder(&n.left, out);
            out.push(n.val);
            inorder(&n.right, out);
        }
    }

    fn values(root: &Tree) -> Vec<i32> {
        let mut out = Vec::new();
        inorder(root, &mut out);
        out
    }

    #[test]
    fn validation_uses_bounds() {
        assert!(is_valid_bst(&sorted_array_to_bst(&[1, 2, 3, 4, 5])));
        let bad = sorted_array_to_bst(&[2, 4]); // 4 with left child 2
        let two = bad.as_ref().unwrap().borrow().left.clone().unwrap();
        two.borrow_mut().right = leaf(5); // 5 sits left of 4
        assert!(!is_valid_bst(&bad));
    }

    #[test]
    fn successor_walk() {
        let root = sorted_array_to_bst(&[10, 20, 30, 40, 50]);
        assert_eq!(successor(&root, 20), Some(30));
        assert_eq!(successor(&root, 25), Some(30));
        assert_eq!(successor(&root, 50), None);
    }

    #[test]
    fn insert_and_delete() {
        let root = insert(sorted_array_to_bst(&[2, 4, 6]), 5);
        assert_eq!(values(&root), [2, 4, 5, 6]);

        let root = sorted_array_to_bst(&[1, 2, 3, 4, 5, 6, 7]);
        let root = delete(delete(delete(root, 4), 1), 9);
        assert_eq!(root.as_ref().map(|n| n.borrow().val), Some(5));
        assert_eq!(values(&root), [2, 3, 5, 6, 7]);
        assert!(is_valid_bst(&root));
    }
}
