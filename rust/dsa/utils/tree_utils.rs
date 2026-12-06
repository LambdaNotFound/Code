use std::cell::RefCell;
use std::collections::VecDeque;
use std::rc::Rc;

use crate::types::TreeNode;

/// Builds a binary tree from LeetCode's level-order format; `None` means no
/// node. `TreeNode` derives `PartialEq`, so `assert_eq!` on two trees compares
/// their shapes as well as their values.
pub fn build_tree(vals: &[Option<i32>]) -> Option<Rc<RefCell<TreeNode>>> {
    let new_node = |val| Rc::new(RefCell::new(TreeNode::new(val)));

    let mut vals = vals.iter().copied();
    let root = new_node(vals.next()??);
    let mut queue = VecDeque::from([Rc::clone(&root)]);
    while let Some(node) = queue.pop_front() {
        let left = vals.next().flatten().map(new_node);
        let right = vals.next().flatten().map(new_node);
        queue.extend(left.iter().chain(&right).cloned());

        let mut node = node.borrow_mut();
        node.left = left;
        node.right = right;
    }
    Some(root)
}

/// Builds a tree from LeetCode's text for one, such as
/// `"[3,9,20,null,null,15,7]"`, so a test case reads as LeetCode prints it.
pub fn parse_tree(text: &str) -> Option<Rc<RefCell<TreeNode>>> {
    let inner = text.trim().trim_start_matches('[').trim_end_matches(']');
    let vals: Vec<Option<i32>> = inner
        .split(',')
        .map(str::trim)
        .filter(|val| !val.is_empty())
        .map(|val| (val != "null").then(|| val.parse().expect("a number or null")))
        .collect();
    build_tree(&vals)
}

/// The node holding `val`, in any binary tree.
pub fn find_node(root: &Option<Rc<RefCell<TreeNode>>>, val: i32) -> Option<Rc<RefCell<TreeNode>>> {
    let rc = root.as_ref()?;
    let node = rc.borrow();
    if node.val == val {
        return Some(Rc::clone(rc));
    }
    find_node(&node.left, val).or_else(|| find_node(&node.right, val))
}
