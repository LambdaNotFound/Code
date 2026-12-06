//! LeetCode binary tree problems: breadth-first
//!
//! Each level is drained from a `VecDeque` of `Rc`s. Pushing a child clones
//! its `Rc`, a pointer copy; `Option::clone` plus `extend` pushes nothing for
//! a missing child.

use std::cell::RefCell;
use std::collections::{HashMap, HashSet, VecDeque};
use std::rc::Rc;

use crate::types::TreeNode;

pub struct Solution;

impl Solution {
    /**
     * 199. Binary Tree Right Side View
     *
     * The last node of each level is the one seen from the right.
     *
     * Time: O(n) Space: O(w), the widest level
     * translated from go/dsa/binary_tree/tree_bfs.go
     */
    pub fn right_side_view(root: Option<Rc<RefCell<TreeNode>>>) -> Vec<i32> {
        let mut right_side = Vec::new();
        let mut queue: VecDeque<_> = root.into_iter().collect();
        while !queue.is_empty() {
            let level_size = queue.len();
            for i in 0..level_size {
                let Some(node) = queue.pop_front() else { break };
                let node = node.borrow();
                if i == level_size - 1 {
                    right_side.push(node.val); // last node in the level
                }
                queue.extend(node.left.clone());
                queue.extend(node.right.clone());
            }
        }
        right_side
    }

    /**
     * 102. Binary Tree Level Order Traversal
     *
     * Time: O(n) Space: O(w), the widest level
     * translated from go/dsa/binary_tree/tree_bfs.go
     */
    pub fn level_order(root: Option<Rc<RefCell<TreeNode>>>) -> Vec<Vec<i32>> {
        let mut levels = Vec::new();
        let mut queue: VecDeque<_> = root.into_iter().collect();
        while !queue.is_empty() {
            let mut level = Vec::with_capacity(queue.len());
            for _ in 0..queue.len() {
                let Some(node) = queue.pop_front() else { break };
                let node = node.borrow();
                level.push(node.val);
                queue.extend(node.left.clone());
                queue.extend(node.right.clone());
            }
            levels.push(level);
        }
        levels
    }

    /**
     * 103. Binary Tree Zigzag Level Order Traversal
     *
     * Level order, with every second level reversed.
     *
     * Time: O(n) Space: O(w), the widest level
     * translated from go/dsa/binary_tree/tree_bfs.go
     */
    pub fn zigzag_level_order(root: Option<Rc<RefCell<TreeNode>>>) -> Vec<Vec<i32>> {
        let mut levels: Vec<Vec<i32>> = Vec::new();
        let mut queue: VecDeque<_> = root.into_iter().collect();
        while !queue.is_empty() {
            let mut level = Vec::with_capacity(queue.len());
            for _ in 0..queue.len() {
                let Some(node) = queue.pop_front() else { break };
                let node = node.borrow();
                level.push(node.val);
                queue.extend(node.left.clone());
                queue.extend(node.right.clone());
            }
            if levels.len() % 2 == 1 {
                level.reverse();
            }
            levels.push(level);
        }
        levels
    }

    /**
     * 863. All Nodes Distance K in Binary Tree
     *
     * Record each node's parent, then BFS from target as if the tree were an
     * undirected graph. After k levels the queue holds the answer.
     *
     * Go keys its maps by node pointer. LeetCode's values are unique within a
     * tree, so these key by value, which needs no hashing of an Rc. target
     * is the tree's own node, as in Go: the walk reads its children.
     *
     * Time: O(n) Space: O(n)
     * translated from go/dsa/binary_tree/tree_bfs.go
     */
    pub fn distance_k(
        root: Option<Rc<RefCell<TreeNode>>>,
        target: Option<Rc<RefCell<TreeNode>>>,
        k: i32,
    ) -> Vec<i32> {
        fn link(node: &Rc<RefCell<TreeNode>>, parent: &mut HashMap<i32, Rc<RefCell<TreeNode>>>) {
            let borrowed = node.borrow();
            for child in [&borrowed.left, &borrowed.right].into_iter().flatten() {
                parent.insert(child.borrow().val, Rc::clone(node));
                link(child, parent);
            }
        }

        let (Some(root), Some(target)) = (root, target) else {
            return Vec::new();
        };
        let mut parent = HashMap::new();
        link(&root, &mut parent);

        let mut visited = HashSet::from([target.borrow().val]);
        let mut queue = VecDeque::from([target]);
        for _ in 0..k {
            if queue.is_empty() {
                break;
            }
            for _ in 0..queue.len() {
                let Some(node) = queue.pop_front() else { break };
                let node = node.borrow();
                let up = parent.get(&node.val).cloned();
                for neighbor in [node.left.clone(), node.right.clone(), up]
                    .into_iter()
                    .flatten()
                {
                    // insert() returns false if the value was already there
                    if visited.insert(neighbor.borrow().val) {
                        queue.push_back(neighbor);
                    }
                }
            }
        }
        queue.iter().map(|node| node.borrow().val).collect()
    }

    // The same BFS, with one Vec per level instead of a deque, and the parent
    // pass recording the root's parent as None.
    pub fn distance_k_claude(
        root: Option<Rc<RefCell<TreeNode>>>,
        target: Option<Rc<RefCell<TreeNode>>>,
        k: i32,
    ) -> Vec<i32> {
        type Parents = HashMap<i32, Option<Rc<RefCell<TreeNode>>>>;
        fn link(
            node: &Option<Rc<RefCell<TreeNode>>>,
            up: Option<Rc<RefCell<TreeNode>>>,
            parent: &mut Parents,
        ) {
            let Some(rc) = node else { return };
            let borrowed = rc.borrow();
            parent.insert(borrowed.val, up);
            link(&borrowed.left, Some(Rc::clone(rc)), parent);
            link(&borrowed.right, Some(Rc::clone(rc)), parent);
        }

        let Some(target) = target else {
            return Vec::new();
        };
        let mut parent = Parents::new();
        link(&root, None, &mut parent);

        let mut visited = HashSet::from([target.borrow().val]);
        let mut level = vec![target];
        for _ in 0..k {
            let mut next = Vec::new();
            for node in &level {
                let node = node.borrow();
                let up = parent.get(&node.val).cloned().flatten();
                for neighbor in [node.left.clone(), node.right.clone(), up]
                    .into_iter()
                    .flatten()
                {
                    if visited.insert(neighbor.borrow().val) {
                        next.push(neighbor);
                    }
                }
            }
            level = next;
        }
        level.iter().map(|node| node.borrow().val).collect()
    }

    /**
     * 958. Check Completeness of a Binary Tree
     *
     * BFS that enqueues missing children as None. In a complete tree every
     * node comes before the first None.
     *
     * Time: O(n) Space: O(w), the widest level
     * translated from go/dsa/binary_tree/tree_bfs.go
     */
    pub fn is_complete_tree(root: Option<Rc<RefCell<TreeNode>>>) -> bool {
        let mut queue = VecDeque::from([root]);
        let mut found_none = false;
        while let Some(entry) = queue.pop_front() {
            match entry {
                None => found_none = true,
                Some(_) if found_none => return false,
                Some(node) => {
                    let node = node.borrow();
                    queue.push_back(node.left.clone());
                    queue.push_back(node.right.clone());
                }
            }
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::utils::{find_node, parse_tree};

    // Go's tests write trees heap-indexed (buildTreeLevelOrder in
    // go/dsa/binary_tree/tree_bfs_test.go); these are the same trees in
    // LeetCode's format.

    #[test]
    fn right_side_view() {
        let cases: [(&str, &[i32]); 8] = [
            // same cases as Test_rightSideView in go/dsa/binary_tree/tree_bfs_test.go
            ("[1,2,3,null,5,null,4]", &[1, 3, 4]),
            ("[1]", &[1]),
            ("[1,2,null,3,null,4]", &[1, 2, 3, 4]), // left-skewed
            ("[1,null,2,null,3]", &[1, 2, 3]),      // right-skewed
            ("[1,2,3,4,5,6,7]", &[1, 3, 7]),
            ("[]", &[]),
            ("[1,null,3]", &[1, 3]),
            ("[1,2,3,4]", &[1, 3, 4]), // the deepest node is on the left
        ];
        for (tree, want) in cases {
            assert_eq!(Solution::right_side_view(parse_tree(tree)), want, "{tree}");
        }
    }

    #[test]
    fn level_order() {
        let cases: [(&str, &[&[i32]]); 7] = [
            // same cases as Test_levelOrder in go/dsa/binary_tree/tree_bfs_test.go
            ("[3,9,20,null,null,15,7]", &[&[3], &[9, 20], &[15, 7]]),
            ("[1]", &[&[1]]),
            ("[1,2,null,3,null,4]", &[&[1], &[2], &[3], &[4]]),
            ("[1,null,2,null,3]", &[&[1], &[2], &[3]]),
            ("[1,2,3,4,5,6,7]", &[&[1], &[2, 3], &[4, 5, 6, 7]]),
            ("[1,2,3,null,5,null,4]", &[&[1], &[2, 3], &[5, 4]]),
            ("[]", &[]),
        ];
        for (tree, want) in cases {
            assert_eq!(Solution::level_order(parse_tree(tree)), want, "{tree}");
        }
    }

    #[test]
    fn zigzag_level_order() {
        let cases: [(&str, &[&[i32]]); 6] = [
            // same cases as Test_zigzagLevelOrder in go/dsa/binary_tree/tree_bfs_test.go
            ("[3,9,20,null,null,15,7]", &[&[3], &[20, 9], &[15, 7]]),
            ("[1]", &[&[1]]),
            ("[]", &[]),
            ("[1,2,3,4,5,6,7]", &[&[1], &[3, 2], &[4, 5, 6, 7]]),
            ("[1,2,3]", &[&[1], &[3, 2]]),
            (
                "[1,2,3,4,5,6,7,8,9,10,11,12,13,14,15]",
                &[
                    &[1],
                    &[3, 2],
                    &[4, 5, 6, 7],
                    &[15, 14, 13, 12, 11, 10, 9, 8],
                ],
            ),
        ];
        for (tree, want) in cases {
            assert_eq!(
                Solution::zigzag_level_order(parse_tree(tree)),
                want,
                "{tree}"
            );
        }
    }

    #[test]
    fn distance_k() {
        const EXAMPLE: &str = "[3,5,1,6,2,0,8,null,null,7,4]";
        let cases: [(&str, i32, i32, &[i32]); 7] = [
            // same cases as Test_distanceK in go/dsa/binary_tree/tree_bfs_test.go
            (EXAMPLE, 5, 2, &[7, 4, 1]),
            ("[1,2,3]", 1, 0, &[1]),
            ("[1,2]", 1, 5, &[]),
            ("[1,2,3,4]", 2, 1, &[4, 1]), // one below, one through the parent
            ("[1,2,null,3,null,4]", 4, 2, &[2]),
            ("[1]", 1, 3, &[]),    // LeetCode example 2
            (EXAMPLE, 7, 4, &[1]), // up three, down one
        ];
        type DistanceK =
            fn(Option<Rc<RefCell<TreeNode>>>, Option<Rc<RefCell<TreeNode>>>, i32) -> Vec<i32>;
        let methods: [(&str, DistanceK); 2] = [
            ("distance_k", Solution::distance_k),
            ("distance_k_claude", Solution::distance_k_claude),
        ];
        for (name, method) in methods {
            for (tree, target, k, want) in cases {
                let root = parse_tree(tree);
                let target = find_node(&root, target);
                let mut got = method(root, target, k);
                let mut want = want.to_vec();
                got.sort_unstable();
                want.sort_unstable();
                assert_eq!(got, want, "{name} {tree} k={k}");
            }
        }
    }

    #[test]
    fn is_complete_tree() {
        let cases = [
            // same cases as Test_isCompleteTree in go/dsa/binary_tree/tree_bfs_test.go
            ("[1,2,3,4,5,6]", true),
            ("[1,2,3,4,5,null,7]", false),
            ("[1]", true),
            ("[1,2]", true),
            ("[1,null,2]", false),
            ("[1,2,3,4,5,6,7]", true),
            ("[1,2,3,null,5]", false),
            ("[1,2,3,4]", true),
            ("[1,2,3,4,5,6,7,8,null,9]", false), // a gap on the last level
        ];
        for (tree, want) in cases {
            assert_eq!(Solution::is_complete_tree(parse_tree(tree)), want, "{tree}");
        }
    }
}
