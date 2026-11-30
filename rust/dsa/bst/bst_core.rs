//! BST — Binary Search Tree
//!
//! A BST is a binary tree satisfying the invariant:
//!   `left.val < node.val < right.val`   (strict; no duplicates)
//!
//! Go uses LeetCode's node type, which in Rust is `Option<Rc<RefCell<..>>>`.
//! Here each node has exactly one owner, its parent, so a child is an
//! `Option<Box<Node>>`: no reference counts, and borrows are checked at compile
//! time. Nodes are private, so lookups return the value (`Option<i32>`), and
//! no caller can hold a node across a `remove` or break the ordering.
//!
//! Where Go has a method, Rust often has a standard trait or name:
//!
//! ```text
//! Go                            Rust
//! NewBST()                      Bst::new(), Bst::default()
//! NewBST() + Insert in a loop   [4, 2, 6].into_iter().collect::<Bst>()
//! NewBSTFromSorted              Bst::from_sorted(&vals)
//! NewBSTFromLevelOrder          Bst::from_level_order(&vals), None for no node
//! Insert, Delete                insert, remove: true if the tree changed
//! Search(v) != nil              contains(v)
//! Inorder()                     iter(), or for val in &tree
//! Size(), IsEmpty()             len(), is_empty()
//! SprintTree(), PrintTree()     to_string(), println!("{tree}")
//! ```
//!
//! Go's stacks grow, but a Rust thread's stack has a fixed size. So everything
//! that could go as deep as a skewed tree is a loop, including `Drop`. Only
//! `from_sorted` (O(log n) deep) and drawing (at most 10 deep) recurse.
//!
//! Complexity (h = height; O(log n) avg, O(n) worst on skewed trees):
//!
//! ```text
//! insert, remove, contains        O(h) time, O(1) space
//! min, max, floor, ceiling,
//!   predecessor, successor        O(h) time, O(1) space
//! iter (whole tree), len          O(n) time, O(h) space
//! preorder, postorder             O(n) time, O(n) space for the result
//! level_order, height             O(n) time, O(n) space
//! ```
//!
//! translated from go/dsa/bst/bst_core.go

use std::cmp::Ordering;
use std::collections::VecDeque;
use std::fmt;
use std::iter::successors;

/// The tallest tree `Display` draws: 1023 cells wide.
pub const MAX_PRINT_HEIGHT: usize = 10;

type Link = Option<Box<Node>>;

#[derive(Debug)]
struct Node {
    val: i32,
    left: Link,
    right: Link,
}

impl Node {
    fn new(val: i32) -> Self {
        Node {
            val,
            left: None,
            right: None,
        }
    }

    /// The children that exist, left to right.
    fn children(&self) -> impl Iterator<Item = &Node> {
        self.left
            .as_deref()
            .into_iter()
            .chain(self.right.as_deref())
    }
}

/// A binary search tree of distinct values.
#[derive(Debug, Default)]
pub struct Bst {
    root: Link,
}

impl Bst {
    pub fn new() -> Self {
        Self::default()
    }

    /// Builds a height-balanced BST from sorted, distinct values.
    pub fn from_sorted(vals: &[i32]) -> Self {
        fn build(vals: &[i32]) -> Link {
            let (left, rest) = vals.split_at(vals.len() / 2);
            let (&val, right) = rest.split_first()?;
            Some(Box::new(Node {
                val,
                left: build(left),
                right: build(right),
            }))
        }

        Bst { root: build(vals) }
    }

    /// Builds a tree from LeetCode's level-order format; `None` means no node.
    ///
    /// This builds any binary tree, not only valid BSTs; check `is_valid()`.
    pub fn from_level_order(vals: &[Option<i32>]) -> Self {
        let mut tree = Self::new();
        // The empty links still to fill, in level order. Each value takes one;
        // a new node adds its own two.
        let mut links = VecDeque::from([&mut tree.root]);
        for &val in vals {
            let Some(link) = links.pop_front() else {
                break;
            };
            if let Some(val) = val {
                let node = link.insert(Box::new(Node::new(val)));
                links.push_back(&mut node.left);
                links.push_back(&mut node.right);
            }
        }
        tree
    }

    // --- insert and remove ---

    /// The link that holds `val`, or the empty link where it belongs.
    ///
    /// A link is the parent's field (or the root), not the node, so writing to
    /// it adds or replaces a node with no parent pointer or root special case.
    ///
    /// The loop checks the node through a shared borrow, which ends before the
    /// mutable one that moves down. A loop that matches on `link` mutably, and
    /// either moves down or replaces `*link` in the same match, is rejected:
    /// the borrow checker counts the node as still borrowed (E0506).
    fn link_to(&mut self, val: i32) -> &mut Link {
        let mut link = &mut self.root;
        while link.as_ref().is_some_and(|node| node.val != val) {
            let node = link.as_mut().expect("the loop condition saw a node");
            link = if val < node.val {
                &mut node.left
            } else {
                &mut node.right
            };
        }
        link
    }

    /// Adds `val`. Returns false, changing nothing, if it was already there.
    pub fn insert(&mut self, val: i32) -> bool {
        let link = self.link_to(val);
        if link.is_some() {
            return false;
        }
        *link = Some(Box::new(Node::new(val)));
        true
    }

    /// Removes `val`. Returns false, changing nothing, if it was not there.
    ///
    /// 1. Leaf: its link becomes `None`.
    /// 2. One child: its link takes that child.
    /// 3. Two children: the node takes its inorder successor's value, and the
    ///    successor's node is removed from the right subtree.
    pub fn remove(&mut self, val: i32) -> bool {
        let link = self.link_to(val);
        let Some(node) = link else {
            return false;
        };
        if node.left.is_some()
            && let Some(successor) = Self::pop_min(&mut node.right)
        {
            node.val = successor;
        } else {
            // at most one child
            *link = node.left.take().or_else(|| node.right.take());
        }
        true
    }

    /// Removes the smallest value under `link` and returns it.
    fn pop_min(mut link: &mut Link) -> Option<i32> {
        while link.as_ref()?.left.is_some() {
            link = &mut link.as_mut()?.left;
        }
        let min = link.take()?;
        *link = min.right;
        Some(min.val)
    }

    // --- lookups ---

    pub fn contains(&self, target: i32) -> bool {
        let mut link = &self.root;
        while let Some(node) = link {
            link = match target.cmp(&node.val) {
                Ordering::Less => &node.left,
                Ordering::Greater => &node.right,
                Ordering::Equal => return true,
            };
        }
        false
    }

    pub fn min(&self) -> Option<i32> {
        successors(self.root.as_deref(), |node| node.left.as_deref())
            .last()
            .map(|node| node.val)
    }

    pub fn max(&self) -> Option<i32> {
        successors(self.root.as_deref(), |node| node.right.as_deref())
            .last()
            .map(|node| node.val)
    }

    /// The largest value <= `target`.
    pub fn floor(&self, target: i32) -> Option<i32> {
        self.last_where(|val| val <= target)
    }

    /// The smallest value >= `target`.
    pub fn ceiling(&self, target: i32) -> Option<i32> {
        self.first_where(|val| val >= target)
    }

    /// The largest value < `target`.
    pub fn predecessor(&self, target: i32) -> Option<i32> {
        self.last_where(|val| val < target)
    }

    /// The smallest value > `target`.
    pub fn successor(&self, target: i32) -> Option<i32> {
        self.first_where(|val| val > target)
    }

    /// The largest value that passes `test`, which must hold for every value
    /// up to some point and for none after it. Each value that passes is a
    /// candidate, and only its right subtree can hold a larger one.
    fn last_where(&self, test: impl Fn(i32) -> bool) -> Option<i32> {
        let (mut link, mut res) = (&self.root, None);
        while let Some(node) = link {
            if test(node.val) {
                res = Some(node.val);
                link = &node.right;
            } else {
                link = &node.left;
            }
        }
        res
    }

    /// The mirror image: the smallest value that passes `test`, which must
    /// hold for no value up to some point and for every one after it.
    fn first_where(&self, test: impl Fn(i32) -> bool) -> Option<i32> {
        let (mut link, mut res) = (&self.root, None);
        while let Some(node) = link {
            if test(node.val) {
                res = Some(node.val);
                link = &node.left;
            } else {
                link = &node.right;
            }
        }
        res
    }

    // --- traversals ---

    /// The values in ascending order (left, root, right), lazily.
    pub fn iter(&self) -> Iter<'_> {
        let mut iter = Iter { stack: Vec::new() };
        iter.push_left_spine(&self.root);
        iter
    }

    /// Values in root, left, right order.
    pub fn preorder(&self) -> Vec<i32> {
        let mut res = Vec::new();
        let mut stack: Vec<&Node> = self.root.as_deref().into_iter().collect();
        while let Some(node) = stack.pop() {
            res.push(node.val);
            stack.extend(node.right.as_deref());
            stack.extend(node.left.as_deref()); // popped first
        }
        res
    }

    /// Values in left, right, root order.
    pub fn postorder(&self) -> Vec<i32> {
        let mut res = Vec::new();
        let mut stack: Vec<&Node> = self.root.as_deref().into_iter().collect();
        while let Some(node) = stack.pop() {
            res.push(node.val); // root, right, left: postorder reversed
            stack.extend(node.children());
        }
        res.reverse();
        res
    }

    /// Values grouped by level, left to right.
    pub fn level_order(&self) -> Vec<Vec<i32>> {
        self.levels()
            .map(|level| level.iter().map(|node| node.val).collect())
            .collect()
    }

    /// The nodes of each level, from the root down.
    fn levels(&self) -> impl Iterator<Item = Vec<&Node>> {
        let root = self.root.as_deref().map(|root| vec![root]);
        successors(root, |level| {
            let next: Vec<&Node> = level.iter().flat_map(|node| node.children()).collect();
            (!next.is_empty()).then_some(next)
        })
    }

    // --- size, height and validity ---

    /// The number of nodes on the longest root-to-leaf path; 0 when empty.
    pub fn height(&self) -> usize {
        self.levels().count()
    }

    /// Counts the values, in O(n) as in Go; std's collections store theirs.
    pub fn len(&self) -> usize {
        self.iter().count()
    }

    pub fn is_empty(&self) -> bool {
        self.root.is_none()
    }

    /// Whether the values strictly increase in order, as a BST's must.
    pub fn is_valid(&self) -> bool {
        self.iter().is_sorted_by(|a, b| a < b)
    }
}

/// The default drop frees a `Box`'s children recursively, which overflows the
/// stack on a tall enough tree. This detaches the children first, so each node
/// is freed on its own.
impl Drop for Bst {
    fn drop(&mut self) {
        let mut stack: Vec<Box<Node>> = self.root.take().into_iter().collect();
        while let Some(mut node) = stack.pop() {
            stack.extend(node.left.take());
            stack.extend(node.right.take());
        }
    }
}

/// `collect::<Bst>()` inserts the values in order.
impl FromIterator<i32> for Bst {
    fn from_iter<I: IntoIterator<Item = i32>>(vals: I) -> Self {
        let mut tree = Self::new();
        for val in vals {
            tree.insert(val);
        }
        tree
    }
}

/// `for val in &tree`
impl<'a> IntoIterator for &'a Bst {
    type Item = i32;
    type IntoIter = Iter<'a>;

    fn into_iter(self) -> Iter<'a> {
        self.iter()
    }
}

/// Inorder iterator. It borrows the tree, so the compiler rejects an `insert`
/// or `remove` while it is in use.
pub struct Iter<'a> {
    stack: Vec<&'a Node>, // nodes whose left subtree is done, next one on top
}

impl<'a> Iter<'a> {
    fn push_left_spine(&mut self, link: &'a Link) {
        self.stack
            .extend(successors(link.as_deref(), |node| node.left.as_deref()));
    }
}

impl Iterator for Iter<'_> {
    type Item = i32;

    fn next(&mut self) -> Option<i32> {
        let node = self.stack.pop()?;
        self.push_left_spine(&node.right);
        Some(node.val)
    }
}

/// Draws the tree top-down, the way LeetCode's illustrations do:
///
/// ```text
///    4
///   / \
///  2   6
/// / \ / \
/// 1 3 5 7
/// ```
///
/// Each row is 2^h - 1 cells, all as wide as the longest value. A node with
/// cell range [lo, hi] goes in the middle cell, mid, with '/' in cell mid-1
/// and '\' in cell mid+1 of the row below. Each node has its own column of
/// cells, so values never overlap. The width doubles with each level, so trees
/// taller than `MAX_PRINT_HEIGHT` are not drawn.
///
/// There is no trailing newline, since `println!` adds one; Go's has one.
impl fmt::Display for Bst {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fn fill(
            node: &Node,
            depth: usize,
            lo: usize,
            hi: usize,
            width: usize,
            rows: &mut [Vec<String>],
        ) {
            let mid = (lo + hi) / 2;
            rows[2 * depth][mid] = format!("{:^width$}", node.val);
            if let Some(left) = &node.left {
                rows[2 * depth + 1][mid - 1] = format!("{:>width$}", '/');
                fill(left, depth + 1, lo, mid - 1, width, rows);
            }
            if let Some(right) = &node.right {
                rows[2 * depth + 1][mid + 1] = format!("{:<width$}", '\\');
                fill(right, depth + 1, mid + 1, hi, width, rows);
            }
        }

        let Some(root) = &self.root else {
            return f.write_str("<empty>");
        };
        let height = self.height();
        if height > MAX_PRINT_HEIGHT {
            return write!(
                f,
                "<tree too tall to print: height {height}, limit {MAX_PRINT_HEIGHT}>"
            );
        }

        let width = self.iter().map(|val| val.to_string().len()).max();
        let width = width.unwrap_or(0);
        let cells = (1 << height) - 1;
        let mut rows = vec![vec![" ".repeat(width); cells]; 2 * height - 1];
        fill(root, 0, 0, cells - 1, width, &mut rows);

        for (i, row) in rows.iter().enumerate() {
            if i > 0 {
                f.write_str("\n")?;
            }
            f.write_str(row.concat().trim_end())?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    //       4
    //      / \
    //     2   6
    //    / \ / \
    //   1  3 5  7
    const SEVEN: [i32; 7] = [4, 2, 6, 1, 3, 5, 7];
    const ODDS: [i32; 5] = [1, 3, 5, 7, 9];

    fn bst(vals: &[i32]) -> Bst {
        vals.iter().copied().collect()
    }

    fn inorder(tree: &Bst) -> Vec<i32> {
        tree.iter().collect()
    }

    // The tests follow the Test_BST_* functions in go/dsa/bst/bst_core_test.go.

    #[test]
    fn insert() {
        let cases: &[(&[i32], &[i32])] = &[
            (&[5], &[5]),
            (&[5, 5], &[5]),                      // duplicate ignored
            (&[5, 4, 3, 2, 1], &[1, 2, 3, 4, 5]), // left spine
            (&[1, 2, 3, 4, 5], &[1, 2, 3, 4, 5]), // right spine
            (&[5, 3, 7, 1, 4, 6, 8], &[1, 3, 4, 5, 6, 7, 8]),
            (&[5, 3, 7, 3, 7, 5], &[3, 5, 7]), // duplicates below the root
        ];
        for &(vals, want) in cases {
            let tree = bst(vals);
            assert_eq!(inorder(&tree), want);
            assert_eq!(tree.len(), want.len());
            assert!(tree.is_valid());
        }

        let mut tree = Bst::new();
        assert!(tree.insert(5));
        assert!(!tree.insert(5));
    }

    #[test]
    fn remove() {
        // For a BST, the preorder values determine the tree's shape.
        let cases: &[(&[i32], i32, &[i32])] = &[
            (&SEVEN, 1, &[4, 2, 3, 6, 5, 7]),           // leftmost leaf
            (&SEVEN, 7, &[4, 2, 1, 3, 6, 5]),           // rightmost leaf
            (&SEVEN, 3, &[4, 2, 1, 6, 5, 7]),           // interior leaf
            (&[4, 2, 6, 1, 3, 5], 6, &[4, 2, 1, 3, 5]), // only a left child
            (&[4, 2, 6, 3, 5, 7], 2, &[4, 3, 6, 5, 7]), // only a right child
            (&SEVEN, 2, &[4, 3, 1, 6, 5, 7]),           // two children
            (&SEVEN, 4, &[5, 2, 1, 3, 6, 7]),           // root, two children
            // the successor, 15, has a right child, which must be kept
            (&[10, 5, 20, 15, 17], 10, &[15, 5, 20, 17]),
            (&[2, 1], 2, &[1]), // root, one child
            (&[2], 2, &[]),     // the only node
        ];
        for &(vals, val, want) in cases {
            let mut tree = bst(vals);
            assert!(tree.remove(val));
            assert_eq!(tree.preorder(), want, "remove {val} from {vals:?}");
            assert!(!tree.remove(val));
            assert_eq!(tree.preorder(), want);
        }

        assert!(!Bst::new().remove(5));
    }

    #[test]
    fn remove_until_empty() {
        let mut tree = bst(&SEVEN);
        for val in SEVEN {
            assert!(tree.remove(val));
            assert!(!tree.contains(val));
            assert!(tree.is_valid());
        }
        assert!(tree.is_empty());
        assert_eq!(tree.len(), 0);
    }

    #[test]
    fn contains() {
        let tree = Bst::from_sorted(&ODDS);
        let found: Vec<i32> = (0..=10).filter(|&val| tree.contains(val)).collect();
        assert_eq!(found, ODDS);
        assert!(!Bst::new().contains(1));
    }

    #[test]
    fn min_max() {
        let cases = [
            (Bst::new(), None, None),
            (bst(&[42]), Some(42), Some(42)),
            (Bst::from_sorted(&[1, 2, 3, 4, 5, 6, 7]), Some(1), Some(7)),
            (bst(&[1, 2, 3]), Some(1), Some(3)), // the root is the min
        ];
        for (tree, min, max) in cases {
            assert_eq!((tree.min(), tree.max()), (min, max));
        }
    }

    #[test]
    fn floor_ceiling_predecessor_successor() {
        type Lookup = fn(&Bst, i32) -> Option<i32>;
        type Queries = &'static [(i32, Option<i32>)];
        let cases: &[(Lookup, Queries)] = &[
            (
                Bst::floor,
                &[
                    (5, Some(5)),
                    (4, Some(3)),
                    (1, Some(1)),
                    (9, Some(9)),
                    (100, Some(9)),
                    (0, None),
                ],
            ),
            (
                Bst::ceiling,
                &[
                    (5, Some(5)),
                    (4, Some(5)),
                    (1, Some(1)),
                    (0, Some(1)),
                    (10, None),
                ],
            ),
            (
                Bst::predecessor,
                &[(5, Some(3)), (9, Some(7)), (1, None), (4, Some(3))],
            ),
            (
                Bst::successor,
                &[(5, Some(7)), (1, Some(3)), (9, None), (4, Some(5))],
            ),
        ];
        let tree = Bst::from_sorted(&ODDS);
        for &(lookup, queries) in cases {
            for &(target, want) in queries {
                assert_eq!(lookup(&tree, target), want, "{target}");
                assert_eq!(lookup(&Bst::new(), target), None);
            }
        }

        // predecessor and successor are inverses
        for val in [3, 5, 7] {
            let next = tree.successor(val).unwrap();
            assert_eq!(tree.predecessor(next), Some(val));
        }
    }

    #[test]
    fn traversals() {
        let tree = bst(&SEVEN);
        assert_eq!(inorder(&tree), [1, 2, 3, 4, 5, 6, 7]);
        assert_eq!(tree.preorder(), [4, 2, 1, 3, 6, 5, 7]);
        assert_eq!(tree.postorder(), [1, 3, 2, 5, 7, 6, 4]);
        assert_eq!(tree.level_order(), [vec![4], vec![2, 6], vec![1, 3, 5, 7]]);

        let single = bst(&[99]);
        assert_eq!(inorder(&single), [99]);
        assert_eq!(single.preorder(), [99]);
        assert_eq!(single.postorder(), [99]);
        assert_eq!(single.level_order(), [[99]]);

        let empty = Bst::new();
        assert!(inorder(&empty).is_empty());
        assert!(empty.preorder().is_empty());
        assert!(empty.postorder().is_empty());
        assert!(empty.level_order().is_empty());
    }

    #[test]
    fn iteration() {
        let tree = bst(&SEVEN);
        let mut sum = 0;
        for val in &tree {
            sum += val;
        }
        assert_eq!(sum, 28);
        // lazy: take(2) visits only what it needs
        assert_eq!(tree.iter().take(2).collect::<Vec<_>>(), [1, 2]);
    }

    #[test]
    fn height_and_len() {
        let cases = [
            (Bst::new(), 0, 0),
            (bst(&[1]), 1, 1),
            (Bst::from_sorted(&[1, 2, 3, 4, 5, 6, 7]), 3, 7),
            (bst(&[1, 2, 3, 4, 5]), 5, 5), // right-skewed
        ];
        for (tree, height, len) in cases {
            assert_eq!((tree.height(), tree.len()), (height, len));
            assert_eq!(tree.is_empty(), len == 0);
        }

        let mut tree = Bst::from_sorted(&[1, 2, 3, 4, 5]);
        tree.remove(3);
        assert_eq!(tree.len(), 4);
        tree.remove(99); // not in the tree
        assert_eq!(tree.len(), 4);
    }

    #[test]
    fn from_level_order() {
        assert!(Bst::from_level_order(&[]).is_empty());
        assert!(Bst::from_level_order(&[None]).is_empty());

        // For a BST, the preorder values determine the tree's shape.
        let cases: &[(&[Option<i32>], &[i32])] = &[
            (&[Some(5)], &[5]),
            (&[Some(2), Some(1), Some(3)], &[2, 1, 3]),
            (&[Some(5), None, Some(7)], &[5, 7]), // no left child
            (&[Some(5), Some(3), None, Some(1)], &[5, 3, 1]), // no right child
            (&SEVEN.map(Some), &[4, 2, 1, 3, 6, 5, 7]),
        ];
        for &(vals, want) in cases {
            let tree = Bst::from_level_order(vals);
            assert!(tree.is_valid());
            assert_eq!(tree.preorder(), want);
        }
    }

    #[test]
    fn is_valid() {
        assert!(Bst::new().is_valid());
        assert!(bst(&[5, 3, 7, 1, 4, 6, 8]).is_valid());
        assert!(bst(&[0, i32::MIN, i32::MAX]).is_valid());

        let invalid: [&[Option<i32>]; 3] = [
            &[Some(2), Some(99), Some(3)], // left child greater than root
            &[Some(10), Some(5), Some(15), None, Some(12)], // 12 > 10, on the left
            &[Some(1), Some(1)],           // duplicate
        ];
        for vals in invalid {
            assert!(!Bst::from_level_order(vals).is_valid(), "{vals:?}");
        }
    }

    #[test]
    fn display() {
        // Each drawing starts with a newline so its rows line up.
        let cases: &[(&[i32], &str)] = &[
            (
                &[2, 1, 3],
                r"
 2
/ \
1 3",
            ),
            (
                &SEVEN,
                r"
   4
  / \
 2   6
/ \ / \
1 3 5 7",
            ),
            (
                &[1, 2, 3],
                r"
   1
    \
     2
      \
      3",
            ),
            (
                &[3, 2, 1],
                r"
   3
  /
 2
/
1",
            ),
            (
                &[20, 10, 30],
                r"
  20
 /  \
10  30",
            ),
            (
                &[40, 20, 60, 10, 30, 50, 70],
                r"
      40
     /  \
  20      60
 /  \    /  \
10  30  50  70",
            ),
            (
                &[200, 100, 300],
                r"
   200
  /   \
100   300",
            ),
            (
                &[5, -10, 100],
                r"
    5
  /   \
-10   100",
            ),
        ];
        for &(vals, want) in cases {
            assert_eq!(format!("\n{}", bst(vals)), want);
        }

        assert_eq!(Bst::new().to_string(), "<empty>");
        assert_eq!(bst(&[1]).to_string(), "1");
    }

    #[test]
    fn display_height_limit() {
        let mut tree: Bst = (0..MAX_PRINT_HEIGHT as i32).collect();
        assert_eq!(tree.to_string().lines().count(), 2 * MAX_PRINT_HEIGHT - 1);
        tree.insert(MAX_PRINT_HEIGHT as i32);
        assert_eq!(
            tree.to_string(),
            "<tree too tall to print: height 11, limit 10>"
        );
    }

    #[test]
    fn tall_tree_does_not_overflow_the_stack() {
        // A right-leaning chain. Level order builds it in O(n); sorted inserts
        // would take O(n^2).
        let n = 1_000_000;
        let vals: Vec<_> = (0..n).flat_map(|val| [Some(val), None]).collect();
        let mut tree = Bst::from_level_order(&vals);
        assert_eq!(tree.len(), n as usize);
        assert_eq!(tree.height(), n as usize);
        assert!(tree.is_valid());
        assert_eq!(tree.floor(n), Some(n - 1));
        assert!(tree.insert(n));
        assert!(tree.remove(n));
        drop(tree); // the default, recursive drop would overflow here
    }
}
