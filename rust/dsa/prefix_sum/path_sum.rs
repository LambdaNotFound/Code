//! LeetCode prefix sum problems: path sum III

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use crate::types::TreeNode;

pub struct Solution;

impl Solution {
    /**
     * 437. Path Sum III
     *
     * Given the root of a binary tree and an integer targetSum, return the
     * number of paths whose values sum to targetSum. A path need not start at
     * the root or end at a leaf, but it must go downwards, from parent nodes
     * to child nodes.
     *
     * Walking down, count each root-to-node prefix sum on the current path. A
     * path ending at node sums to targetSum when some ancestor's prefix sum
     * is curr_sum - target_sum. Undo the node's count on the way back up, so
     * a sibling subtree never pairs with it. Values reach ±10^9 on paths of
     * up to 1000 nodes, so the sums are i64.
     *
     * Time: O(n)
     * Space: O(n) for the prefix map and the recursion
     * translated from go/dsa/prefix_sum/path_sum.go
     */
    pub fn path_sum(root: Option<Rc<RefCell<TreeNode>>>, target_sum: i32) -> i32 {
        fn dfs(
            node: &Option<Rc<RefCell<TreeNode>>>,
            curr_sum: i64,
            target: i64,
            prefix_count: &mut HashMap<i64, i32>,
        ) -> i32 {
            let Some(node) = node else { return 0 };
            let node = node.borrow();
            let curr_sum = curr_sum + i64::from(node.val);

            // how many paths ending here sum to target: each ancestor whose
            // prefix sum is curr_sum - target starts one
            let mut count = *prefix_count.get(&(curr_sum - target)).unwrap_or(&0);

            *prefix_count.entry(curr_sum).or_insert(0) += 1;
            count += dfs(&node.left, curr_sum, target, prefix_count);
            count += dfs(&node.right, curr_sum, target, prefix_count);
            // undo: remove this node's prefix sum when backtracking
            *prefix_count.get_mut(&curr_sum).expect("counted above") -= 1;
            count
        }

        let mut prefix_count = HashMap::from([(0, 1)]); // base case: empty path
        dfs(&root, 0, i64::from(target_sum), &mut prefix_count)
    }
}

/**
 * Tests: Go's cases from go/dsa/prefix_sum/path_sum_test.go, a check against
 * walking every downward path, and LeetCode's largest trees.
 */
#[cfg(test)]
mod tests {
    use super::*;
    use crate::utils::parse_tree;

    type Tree = Option<Rc<RefCell<TreeNode>>>;

    /// Starts a walk at every node and follows every downward path from it.
    fn path_sum_naive(root: &Tree, target: i64) -> i32 {
        fn from(node: &Tree, sum: i64, target: i64) -> i32 {
            let Some(node) = node else { return 0 };
            let node = node.borrow();
            let sum = sum + i64::from(node.val);
            i32::from(sum == target)
                + from(&node.left, sum, target)
                + from(&node.right, sum, target)
        }
        let Some(node) = root else { return 0 };
        let node = node.borrow();
        from(root, 0, target)
            + path_sum_naive(&node.left, target)
            + path_sum_naive(&node.right, target)
    }

    /// xorshift64, so the tests need no crate for randomness
    struct Rng(u64);

    impl Rng {
        fn below(&mut self, bound: u64) -> u64 {
            self.0 ^= self.0 << 13;
            self.0 ^= self.0 >> 7;
            self.0 ^= self.0 << 17;
            self.0 % bound
        }

        fn between(&mut self, lo: i32, hi: i32) -> i32 {
            lo + self.below((hi - lo + 1) as u64) as i32
        }

        /// Hangs each new node on a free child slot of a random node.
        fn tree(&mut self, n: usize, max_abs: i32) -> Tree {
            let new_node = |val| Rc::new(RefCell::new(TreeNode::new(val)));
            if n == 0 {
                return None;
            }
            let mut nodes = vec![new_node(self.between(-max_abs, max_abs))];
            while nodes.len() < n {
                let parent = Rc::clone(&nodes[self.below(nodes.len() as u64) as usize]);
                let mut parent = parent.borrow_mut();
                let slot = if self.below(2) == 0 {
                    &mut parent.left
                } else {
                    &mut parent.right
                };
                if slot.is_none() {
                    let child = new_node(self.between(-max_abs, max_abs));
                    *slot = Some(Rc::clone(&child));
                    nodes.push(child);
                }
            }
            Some(Rc::clone(&nodes[0]))
        }
    }

    #[test]
    fn path_sum() {
        let cases = [
            ("[]", 5, 0),
            ("[5]", 5, 1),
            ("[1]", 0, 0),
            ("[1,2,3]", 3, 2),
            ("[10,5,-3,3,2,null,11,3,-2,null,1]", 8, 3),
            ("[5,4,8,11,null,13,4,7,2,null,null,5,1]", 22, 3),
            ("[1,2,3]", 100, 0),
            ("[0,1,-1]", 0, 1),
        ];
        for (tree, target, want) in cases {
            assert_eq!(Solution::path_sum(parse_tree(tree), target), want, "{tree}");
        }
    }

    #[test]
    fn matches_naive() {
        let mut rng = Rng(437);
        for _ in 0..500 {
            let n = rng.below(40) as usize;
            let root = rng.tree(n, 5);
            let target = rng.between(-5, 5);
            let want = path_sum_naive(&root, i64::from(target));
            assert_eq!(Solution::path_sum(root, target), want);
        }
    }

    /// A chain of right children holding vals from the root down.
    fn chain(vals: impl DoubleEndedIterator<Item = i32>) -> Tree {
        let mut root: Tree = None;
        for val in vals.rev() {
            let node = Rc::new(RefCell::new(TreeNode::new(val)));
            node.borrow_mut().right = root;
            root = Some(node);
        }
        root
    }

    #[test]
    fn largest_trees() {
        // LeetCode's limits: up to 1000 nodes, values in [-10^9, 10^9]
        let root = Rng(1).tree(1000, 3);
        let want = path_sum_naive(&root, 2);
        assert_eq!(Solution::path_sum(root, 2), want);

        // A chain of 500 nodes of 10^9, then 500 of -10^9: prefix sums climb
        // to 5*10^11, past i32, and come back, so each of the 500 sums below
        // the peak repeats once.
        let root = chain((0..1000).map(|i| {
            if i < 500 {
                1_000_000_000
            } else {
                -1_000_000_000
            }
        }));
        assert_eq!(path_sum_naive(&root, 0), 500);
        assert_eq!(Solution::path_sum(root, 0), 500);
    }

    #[test]
    fn sums_past_i32_never_wrap() {
        // The chain sums to exactly 2^32 and every value is positive, so no
        // path sums to 0. Sums kept in i32 that wrap would read the whole
        // chain as one, since 2^32 wraps to 0.
        let root = chain(
            [
                1_000_000_000,
                1_000_000_000,
                1_000_000_000,
                1_000_000_000,
                294_967_296,
            ]
            .into_iter(),
        );
        assert_eq!(Solution::path_sum(root, 0), 0);
    }
}
