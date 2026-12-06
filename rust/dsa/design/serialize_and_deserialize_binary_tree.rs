//! LeetCode design problems: serialize and deserialize a binary tree

use std::cell::RefCell;
use std::collections::VecDeque;
use std::rc::Rc;

use crate::types::TreeNode;

/**
 * 297. Serialize and Deserialize Binary Tree
 *
 * Level order (BFS): serialize writes each dequeued node's value, or a
 * marker for a missing child; deserialize reads the tokens back two at a time
 * as the children of the next node in its own queue.
 *
 * Time: O(n) for both
 * Space: O(n)
 * translated from go/dsa/design/serialize_and_deserialize_binary_tree.go
 */
#[derive(Default)]
pub struct Codec;

impl Codec {
    pub fn new() -> Self {
        Codec
    }

    pub fn serialize(&self, root: Option<Rc<RefCell<TreeNode>>>) -> String {
        if root.is_none() {
            return String::new();
        }
        let mut tokens = Vec::new();
        let mut queue = VecDeque::from([root]);
        while let Some(node) = queue.pop_front() {
            match node {
                None => tokens.push("nil".to_string()), // append the token on dequeue
                Some(node) => {
                    let node = node.borrow();
                    tokens.push(node.val.to_string());
                    queue.push_back(node.left.clone());
                    queue.push_back(node.right.clone());
                }
            }
        }
        tokens.join(",")
    }

    pub fn deserialize(&self, data: String) -> Option<Rc<RefCell<TreeNode>>> {
        let mut tokens = data.split(',').filter(|token| !token.is_empty()).peekable();
        let root = node_or_none(tokens.next()?)?;
        let mut queue = VecDeque::from([Rc::clone(&root)]);
        while tokens.peek().is_some() {
            let Some(node) = queue.pop_front() else { break };
            let mut node = node.borrow_mut();
            if let Some(token) = tokens.next() {
                node.left = node_or_none(token);
                queue.extend(node.left.clone());
            }
            if let Some(token) = tokens.next() {
                node.right = node_or_none(token);
                queue.extend(node.right.clone());
            }
        }
        Some(root)
    }

    // serialize_claude and deserialize_claude: the same level order with
    // LeetCode's "null" marker, read back through a read_next closure.
    pub fn serialize_claude(&self, root: Option<Rc<RefCell<TreeNode>>>) -> String {
        let mut tokens = Vec::new();
        let mut queue = VecDeque::from([root]);
        while let Some(node) = queue.pop_front() {
            match node {
                None => tokens.push("null".to_string()),
                Some(node) => {
                    let node = node.borrow();
                    tokens.push(node.val.to_string());
                    queue.push_back(node.left.clone());
                    queue.push_back(node.right.clone());
                }
            }
        }
        tokens.join(",")
    }

    pub fn deserialize_claude(&self, data: String) -> Option<Rc<RefCell<TreeNode>>> {
        let mut tokens = data.split(',');
        // running out reads as a missing child
        let mut read_next = || match tokens.next() {
            None | Some("null") => None,
            Some(token) => {
                let val = token.parse().expect("an integer token");
                Some(Rc::new(RefCell::new(TreeNode::new(val))))
            }
        };

        let root = read_next();
        let mut queue: VecDeque<_> = root.iter().cloned().collect();
        while let Some(node) = queue.pop_front() {
            let mut node = node.borrow_mut();
            node.left = read_next();
            node.right = read_next();
            queue.extend(node.left.clone());
            queue.extend(node.right.clone());
        }
        root
    }
}

// Go's deserialize treats any token that isn't a number as a missing child,
// so it reads LeetCode's "null" as well as its own "nil"; parse().ok() does
// the same here.
fn node_or_none(token: &str) -> Option<Rc<RefCell<TreeNode>>> {
    token
        .parse()
        .ok()
        .map(|val| Rc::new(RefCell::new(TreeNode::new(val))))
}

/**
 * Tests: Go's trees from go/dsa/design/serialize_deserialize_test.go, in
 * LeetCode's format, plus edge cases and random trees.
 */
#[cfg(test)]
mod tests {
    use super::*;
    use crate::utils::{build_tree, parse_tree};

    type Serialize = fn(&Codec, Option<Rc<RefCell<TreeNode>>>) -> String;
    type Deserialize = fn(&Codec, String) -> Option<Rc<RefCell<TreeNode>>>;
    const PAIRS: [(&str, Serialize, Deserialize); 2] = [
        ("nil marker", Codec::serialize, Codec::deserialize),
        (
            "null marker",
            Codec::serialize_claude,
            Codec::deserialize_claude,
        ),
    ];

    #[test]
    fn round_trip() {
        let trees = [
            // same trees as Test_Codec and Test_CodecClaude
            "[]",
            "[1]",
            "[1,2,3]",
            "[1,2,null,3]",          // left-skewed
            "[1,null,2,null,3]",     // right-skewed
            "[1,2,3,null,null,4,5]", // LeetCode's example
            "[-1,-2,-3]",
            "[0]",
            "[1,null,2,3]",                 // a missing child before a present one
            "[-1000,1000,null,null,-1000]", // LeetCode's value limits
        ];
        let codec = Codec::new();
        for (name, serialize, deserialize) in PAIRS {
            for tree in trees {
                let root = parse_tree(tree);
                assert_eq!(
                    deserialize(&codec, serialize(&codec, root.clone())),
                    root,
                    "{name}: {tree}"
                );
            }
        }
    }

    #[test]
    fn random_trees_round_trip() {
        let mut seed: u64 = 297;
        let mut next = |n: u64| {
            seed = seed
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            (seed >> 33) % n
        };
        let codec = Codec::new();
        for _ in 0..200 {
            let len = 1 + next(30) as usize;
            let mut vals: Vec<Option<i32>> = (0..len)
                .map(|_| (next(10) < 7).then(|| next(10) as i32 - 5))
                .collect();
            vals[0] = Some(0);
            let root = build_tree(&vals);
            for (name, serialize, deserialize) in PAIRS {
                assert_eq!(
                    deserialize(&codec, serialize(&codec, root.clone())),
                    root,
                    "{name}: {vals:?}"
                );
            }
        }
    }

    #[test]
    fn reads_leetcode_format() {
        let codec = Codec::new();
        let want = parse_tree("[1,2,3,null,null,4,5]");
        assert_eq!(codec.deserialize("1,2,3,null,null,4,5".into()), want);
        assert_eq!(codec.deserialize_claude("1,2,3,null,null,4,5".into()), want);
    }

    #[test]
    fn empty_tree_encodings() {
        let codec = Codec::new();
        assert_eq!(codec.serialize(None), "");
        assert_eq!(codec.serialize_claude(None), "null");
    }
}
