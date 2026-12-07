//! LeetCode DFS problems: nested lists

/// LeetCode's definition for 339 and 341.
#[derive(Debug, PartialEq, Eq)]
pub enum NestedInteger {
    Int(i32),
    List(Vec<NestedInteger>),
}

pub struct Solution;

impl Solution {
    /**
     * 339. Nested List Weight Sum
     *
     * Each integer counts its value times its depth, the number of lists around it.
     *
     * Example 1:
     * Input:  [[1,1],2,[1,1]]
     * Output: 10
     * Explanation: Four 1's at depth 2, one 2 at depth 1.
     *              1*2 + 1*2 + 2*1 + 1*2 + 1*2 = 10
     *
     * BFS by level: the depth goes up by one with each level. The function
     * owns the list, so each level moves its inner lists into the next one;
     * two Vecs do the work of Go's queue.
     * Time: O(n) for n integers and lists in all
     * Space: O(n) for the levels
     * translated from go/dsa/dfs/nested_integer.go
     */
    pub fn depth_sum(nested_list: Vec<NestedInteger>) -> i32 {
        let (mut total, mut depth) = (0, 1);
        let mut level = nested_list;
        while !level.is_empty() {
            let mut next_level = Vec::new();
            for item in level {
                match item {
                    NestedInteger::Int(val) => total += val * depth,
                    NestedInteger::List(list) => next_level.extend(list),
                }
            }
            level = next_level;
            depth += 1;
        }
        total
    }

    // depth_sum_dfs: the same sum by recursion, passing the depth down.
    // LeetCode caps the depth at 50, so the recursion stays shallow.
    // Time: O(n)
    // Space: O(d) for the recursion, d the deepest nesting
    pub fn depth_sum_dfs(nested_list: Vec<NestedInteger>) -> i32 {
        fn dfs(list: &[NestedInteger], depth: i32) -> i32 {
            list.iter()
                .map(|item| match item {
                    NestedInteger::Int(val) => val * depth,
                    NestedInteger::List(inner) => dfs(inner, depth + 1),
                })
                .sum()
        }

        dfs(&nested_list, 1)
    }
}

/**
 * 341. Flatten Nested List Iterator
 *
 * You are given a nested list of integers nestedList. Each element is either
 * an integer or a list whose elements may also be integers or other lists.
 * Implement an iterator to flatten it.
 *
 * Example 1:
 *
 * Input:  nestedList = [[1,1],2,[1,1]]
 * Output: [1,1,2,1,1]
 * Example 2:
 *
 * Input:  nestedList = [1,[4,[6]]]
 * Output: [1,4,6]
 *
 * Flatten the whole list in the constructor; next and has_next only walk the Vec.
 * Time: new O(n), next and has_next O(1)
 * Space: O(n) for the flattened values
 * translated from go/dsa/dfs/nested_integer.go
 */
pub struct NestedIterator {
    items: Vec<i32>,
    current: usize,
}

impl NestedIterator {
    pub fn new(nested_list: Vec<NestedInteger>) -> Self {
        fn flatten(list: Vec<NestedInteger>, items: &mut Vec<i32>) {
            for item in list {
                match item {
                    NestedInteger::Int(val) => items.push(val),
                    NestedInteger::List(inner) => flatten(inner, items),
                }
            }
        }

        let mut items = Vec::new();
        flatten(nested_list, &mut items);
        NestedIterator { items, current: 0 }
    }

    #[allow(clippy::should_implement_trait)] // LeetCode's template names it next
    pub fn next(&mut self) -> i32 {
        let val = self.items[self.current];
        self.current += 1;
        val
    }

    pub fn has_next(&self) -> bool {
        self.current < self.items.len()
    }
}

// NestedIteratorStack: a lazy version that flattens only as far as the next
// integer. Go keeps a (list, index) frame per open list; here the iterator
// owns the lists, so each frame is the list's own IntoIter, which remembers
// its position. has_next pops finished lists and steps into nested ones until
// it finds an integer, which it holds until next takes it. That needs
// has_next(&mut self); LeetCode's template gives &self and says to change it
// when a mutable reference is needed.
// Time: O(n) over a full iteration, so O(1) amortized per call
// Space: O(d) for d levels of nesting
pub struct NestedIteratorStack {
    stack: Vec<std::vec::IntoIter<NestedInteger>>,
    ready: Option<i32>, // the next integer, once has_next has found it
}

impl NestedIteratorStack {
    pub fn new(nested_list: Vec<NestedInteger>) -> Self {
        NestedIteratorStack {
            stack: vec![nested_list.into_iter()],
            ready: None,
        }
    }

    #[allow(clippy::should_implement_trait)] // LeetCode's template names it next
    pub fn next(&mut self) -> i32 {
        self.has_next(); // LeetCode calls has_next first, but next shouldn't rely on it
        self.ready
            .take()
            .expect("next called after the last integer")
    }

    pub fn has_next(&mut self) -> bool {
        while self.ready.is_none() {
            let Some(top) = self.stack.last_mut() else {
                break;
            };
            match top.next() {
                None => {
                    self.stack.pop(); // this list is finished
                }
                Some(NestedInteger::Int(val)) => self.ready = Some(val),
                Some(NestedInteger::List(inner)) => self.stack.push(inner.into_iter()),
            }
        }
        self.ready.is_some()
    }
}

/**
 * Tests: Go's cases from go/dsa/dfs/nested_integer_test.go, run on both
 * versions of each problem, plus LeetCode's deepest nesting.
 */
#[cfg(test)]
mod tests {
    use super::*;

    fn int(val: i32) -> NestedInteger {
        NestedInteger::Int(val)
    }

    fn list(items: Vec<NestedInteger>) -> NestedInteger {
        NestedInteger::List(items)
    }

    /// Both 341 iterators behind one interface, as Go's nestedIterator does.
    trait Flatten {
        fn take_next(&mut self) -> i32;
        fn more(&mut self) -> bool;
    }

    impl Flatten for NestedIterator {
        fn take_next(&mut self) -> i32 {
            self.next()
        }
        fn more(&mut self) -> bool {
            self.has_next()
        }
    }

    impl Flatten for NestedIteratorStack {
        fn take_next(&mut self) -> i32 {
            self.next()
        }
        fn more(&mut self) -> bool {
            self.has_next()
        }
    }

    type NewIterator = fn(Vec<NestedInteger>) -> Box<dyn Flatten>;
    type Build = fn() -> Vec<NestedInteger>;

    const ITERATORS: [(&str, NewIterator); 2] = [
        ("flatten_first", |list| Box::new(NestedIterator::new(list))),
        ("lazy_stack", |list| {
            Box::new(NestedIteratorStack::new(list))
        }),
    ];

    fn drain(mut it: Box<dyn Flatten>) -> Vec<i32> {
        let mut out = Vec::new();
        while it.more() {
            out.push(it.take_next());
        }
        out
    }

    /// [[[...[val]...]]] with val inside `depth` lists in all, the outer one included.
    fn nested_to_depth(val: i32, depth: usize) -> Vec<NestedInteger> {
        let mut item = int(val);
        for _ in 1..depth {
            item = list(vec![item]);
        }
        vec![item]
    }

    #[test]
    fn depth_sum() {
        // same cases as Test_depthSum in go/dsa/dfs/nested_integer_test.go
        let cases: [(&str, Build, i32); 7] = [
            // [[1,1],2,[1,1]] → 1*2 + 1*2 + 2*1 + 1*2 + 1*2 = 10
            (
                "example1",
                || {
                    vec![
                        list(vec![int(1), int(1)]),
                        int(2),
                        list(vec![int(1), int(1)]),
                    ]
                },
                10,
            ),
            // [1,[4,[6]]] → 1*1 + 4*2 + 6*3 = 27
            (
                "example2",
                || vec![int(1), list(vec![int(4), list(vec![int(6)])])],
                27,
            ),
            ("example3", || vec![int(0)], 0),
            ("single integer", || vec![int(5)], 5),
            // [[[3]]] → 3*3 = 9
            ("triple nested", || vec![list(vec![list(vec![int(3)])])], 9),
            // [-1,[-2]] → -1*1 + -2*2 = -5
            ("negative values", || vec![int(-1), list(vec![int(-2)])], -5),
            // [[],[[]],3] → 3*1 = 3; empty lists add nothing
            (
                "empty inner lists",
                || vec![list(vec![]), list(vec![list(vec![])]), int(3)],
                3,
            ),
        ];
        for (name, build, want) in cases {
            assert_eq!(Solution::depth_sum(build()), want, "bfs: {name}");
            assert_eq!(Solution::depth_sum_dfs(build()), want, "dfs: {name}");
        }
    }

    #[test]
    fn depth_sum_deepest_nesting() {
        // LeetCode's deepest nesting, 50, with its largest value
        assert_eq!(Solution::depth_sum(nested_to_depth(100, 50)), 5_000);
        assert_eq!(Solution::depth_sum_dfs(nested_to_depth(-100, 50)), -5_000);
    }

    #[test]
    fn nested_iterator() {
        // same cases as Test_NestedIterator in go/dsa/dfs/nested_integer_test.go
        let cases: [(&str, Build, &[i32]); 9] = [
            (
                "example1 [[1,1],2,[1,1]]",
                || {
                    vec![
                        list(vec![int(1), int(1)]),
                        int(2),
                        list(vec![int(1), int(1)]),
                    ]
                },
                &[1, 1, 2, 1, 1],
            ),
            (
                "example2 [1,[4,[6]]]",
                || vec![int(1), list(vec![int(4), list(vec![int(6)])])],
                &[1, 4, 6],
            ),
            ("single integer", || vec![int(7)], &[7]),
            (
                "all nested single level",
                || vec![list(vec![int(1), int(2)]), list(vec![int(3), int(4)])],
                &[1, 2, 3, 4],
            ),
            (
                "deeply nested [[[1,2]]]",
                || vec![list(vec![list(vec![int(1), int(2)])])],
                &[1, 2],
            ),
            ("empty outer list", Vec::new, &[]),
            (
                "list containing empty list",
                || vec![list(vec![]), int(3)],
                &[3],
            ),
            (
                "only empty lists [[[]],[]]",
                || vec![list(vec![list(vec![])]), list(vec![])],
                &[],
            ),
            (
                "empty lists between values [1,[],[[],2],[[]]]",
                || {
                    vec![
                        int(1),
                        list(vec![]),
                        list(vec![list(vec![]), int(2)]),
                        list(vec![list(vec![])]),
                    ]
                },
                &[1, 2],
            ),
        ];
        for (iterator, new_iterator) in ITERATORS {
            for (name, build, want) in cases {
                assert_eq!(drain(new_iterator(build())), want, "{iterator}: {name}");
            }
            assert_eq!(
                drain(new_iterator(nested_to_depth(9, 50))),
                [9],
                "{iterator}: depth 50"
            );
        }
    }

    #[test]
    fn has_next_is_idempotent() {
        for (iterator, new_iterator) in ITERATORS {
            let mut it = new_iterator(vec![int(1), list(vec![]), int(2)]);
            // calling has_next several times without next must not advance
            assert!(it.more(), "{iterator}");
            assert!(it.more(), "{iterator}");
            assert_eq!(it.take_next(), 1, "{iterator}");
            assert!(it.more(), "{iterator}");
            assert_eq!(it.take_next(), 2, "{iterator}");
            assert!(!it.more(), "{iterator}");
            assert!(!it.more(), "{iterator}");
        }
    }

    #[test]
    fn stack_next_without_has_next() {
        let mut it =
            NestedIteratorStack::new(vec![list(vec![]), list(vec![list(vec![int(1)])]), int(2)]);
        assert_eq!(it.next(), 1);
        assert_eq!(it.next(), 2);
        assert!(!it.has_next());
    }
}
