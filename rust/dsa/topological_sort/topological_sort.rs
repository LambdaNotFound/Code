//! LeetCode topological sort problems: course schedule I and II

use std::collections::VecDeque;

pub struct Solution;

impl Solution {
    /**
     * 207. Course Schedule
     *
     * There are numCourses courses labelled 0 to numCourses - 1, and
     * prerequisites[i] = [a, b] means course b must be taken before course a.
     * Return true if you can finish all courses. Otherwise, return false.
     *
     * Kahn's algorithm: add an edge b -> a for each pair and count each
     * course's unmet prerequisites (its indegree). Take any course with none
     * left; each course it unlocks loses one. A course on a cycle never gets
     * to zero, so every course gets taken exactly when there is no cycle.
     *
     * Time: O(V + E), V = numCourses, E = len(prerequisites)
     * Space: O(V + E)
     * translated from go/dsa/topological_sort/topological_sort.go
     */
    pub fn can_finish(num_courses: i32, prerequisites: Vec<Vec<i32>>) -> bool {
        let n = num_courses as usize;
        let mut indegree = vec![0; n];
        let mut adj_list: Vec<Vec<usize>> = vec![Vec::new(); n];
        for prereq in &prerequisites {
            let (course, prereq_course) = (prereq[0] as usize, prereq[1] as usize);
            indegree[course] += 1;
            adj_list[prereq_course].push(course);
        }

        let mut queue: VecDeque<usize> = (0..n).filter(|&i| indegree[i] == 0).collect();
        let mut taken = 0;
        while let Some(course) = queue.pop_front() {
            taken += 1;
            for &next_course in &adj_list[course] {
                indegree[next_course] -= 1;
                if indegree[next_course] == 0 {
                    queue.push_back(next_course);
                }
            }
        }

        taken == n
    }

    /**
     * 210. Course Schedule II
     *
     * Same input as 207. Return an order in which to take every course, or an
     * empty array if there is none. Any valid order is accepted.
     *
     * Kahn's algorithm as in 207, recording courses as they are taken: a
     * course enters the queue only once all its prerequisites are taken. If a
     * cycle leaves some course untaken, no order exists.
     *
     * Time: O(V + E)
     *     Building indegree and adj_list: O(E)
     *     Seeding the queue: O(V)
     *     BFS: each course dequeued once O(V), each edge traversed once O(E)
     *
     * Space: O(V + E)
     *     adj_list: O(V + E) — V sublists with E total entries
     *     indegree, queue, order: O(V) each
     * translated from go/dsa/topological_sort/topological_sort.go
     */
    pub fn find_order(num_courses: i32, prerequisites: Vec<Vec<i32>>) -> Vec<i32> {
        let n = num_courses as usize;
        let mut indegree = vec![0; n];
        let mut adj_list: Vec<Vec<usize>> = vec![Vec::new(); n];
        for prereq in &prerequisites {
            let (course, prereq_course) = (prereq[0] as usize, prereq[1] as usize);
            indegree[course] += 1;
            adj_list[prereq_course].push(course);
        }

        let mut queue: VecDeque<usize> = (0..n).filter(|&i| indegree[i] == 0).collect();
        let mut order = Vec::with_capacity(n);
        while let Some(course) = queue.pop_front() {
            order.push(course as i32);
            for &next_course in &adj_list[course] {
                indegree[next_course] -= 1;
                if indegree[next_course] == 0 {
                    queue.push_back(next_course);
                }
            }
        }

        if order.len() != n {
            return Vec::new();
        }
        order
    }
}

/**
 * Tests: the Go cases, a brute-force cycle check on random graphs, and
 * LeetCode's largest inputs. `Rng` is shared with the folder's other test
 * modules.
 */
#[cfg(test)]
pub(crate) mod tests {
    use super::Solution;
    use std::collections::HashSet;

    /// xorshift; the crate has no rand
    pub(crate) struct Rng(pub(crate) u64);

    impl Rng {
        pub(crate) fn below(&mut self, bound: u64) -> u64 {
            self.0 ^= self.0 << 13;
            self.0 ^= self.0 >> 7;
            self.0 ^= self.0 << 17;
            self.0 % bound
        }

        /// a value in lo..=hi
        pub(crate) fn between(&mut self, lo: i64, hi: i64) -> i64 {
            lo + self.below((hi - lo + 1) as u64) as i64
        }

        pub(crate) fn shuffle<T>(&mut self, v: &mut [T]) {
            for i in (1..v.len()).rev() {
                let j = self.below(i as u64 + 1) as usize;
                v.swap(i, j);
            }
        }

        /// 0..n in random order
        pub(crate) fn perm(&mut self, n: usize) -> Vec<usize> {
            let mut v: Vec<usize> = (0..n).collect();
            self.shuffle(&mut v);
            v
        }
    }

    fn pairs(list: &[[i32; 2]]) -> Vec<Vec<i32>> {
        list.iter().map(|p| p.to_vec()).collect()
    }

    /// Works out which courses can reach which (Floyd–Warshall closure).
    fn has_cycle_brute(n: usize, prerequisites: &[Vec<i32>]) -> bool {
        let mut reach = vec![vec![false; n]; n];
        for p in prerequisites {
            reach[p[1] as usize][p[0] as usize] = true;
        }
        for k in 0..n {
            let row_k = reach[k].clone();
            for row in reach.iter_mut() {
                if row[k] {
                    for (cell, &r) in row.iter_mut().zip(&row_k) {
                        *cell |= r;
                    }
                }
            }
        }
        (0..n).any(|i| reach[i][i])
    }

    /// order holds every course exactly once, each prerequisite first.
    fn assert_valid_order(n: usize, prerequisites: &[Vec<i32>], order: &[i32]) {
        let mut sorted = order.to_vec();
        sorted.sort_unstable();
        assert_eq!(sorted, (0..n as i32).collect::<Vec<_>>(), "order {order:?}");
        let mut pos = vec![0; n];
        for (i, &course) in order.iter().enumerate() {
            pos[course as usize] = i;
        }
        for p in prerequisites {
            assert!(
                pos[p[1] as usize] < pos[p[0] as usize],
                "{} must come before {}",
                p[1],
                p[0]
            );
        }
    }

    /// Distinct pairs [a, b] with a != b. When acyclic, every pair points
    /// forward in a random ranking of the courses, so there is no cycle.
    fn random_prerequisites(rng: &mut Rng, n: usize, count: usize, acyclic: bool) -> Vec<Vec<i32>> {
        let rank = rng.perm(n);
        let mut seen = HashSet::new();
        let mut prerequisites = Vec::new();
        for _ in 0..20 * count {
            if prerequisites.len() == count {
                break;
            }
            let (a, b) = (rng.below(n as u64) as usize, rng.below(n as u64) as usize);
            if a == b || (acyclic && rank[b] > rank[a]) || !seen.insert((a, b)) {
                continue;
            }
            prerequisites.push(vec![a as i32, b as i32]);
        }
        prerequisites
    }

    const CYCLE_AFTER_CHAIN: &[[i32; 2]] = &[[1, 0], [2, 1], [3, 2], [4, 3], [5, 4], [3, 5]];

    #[test]
    fn can_finish() {
        // same cases as Test_canFinish in go/dsa/topological_sort/topological_sort_test.go
        let cases: &[(i32, &[[i32; 2]], bool)] = &[
            (2, &[[1, 0]], true),
            (2, &[[1, 0], [0, 1]], false),
            (3, &[], true),
            (1, &[], true),
            (4, &[[1, 0], [2, 1], [3, 2]], true),
            (4, &[[0, 1], [1, 0], [2, 3], [3, 2]], false),
            (2, &[[0, 0]], false), // self loop
            // courses 0 -> 1 -> 2 are fine; the cycle 3 -> 4 -> 5 -> 3 hangs off course 2
            (6, CYCLE_AFTER_CHAIN, false),
            // diamond: two routes to course 3, no cycle
            (4, &[[1, 0], [2, 0], [3, 1], [3, 2]], true),
        ];
        for &(n, prereqs, want) in cases {
            assert_eq!(
                Solution::can_finish(n, pairs(prereqs)),
                want,
                "{n} {prereqs:?}"
            );
        }
    }

    #[test]
    fn find_order() {
        // same cases as Test_findOrder in go/dsa/topological_sort/topological_sort_test.go
        let cases: &[(i32, &[[i32; 2]], bool)] = &[
            (2, &[[1, 0]], true),
            (4, &[[1, 0], [2, 0], [3, 1], [3, 2]], true),
            (1, &[], true),
            (3, &[], true),
            (2, &[[1, 0], [0, 1]], false),
            (6, CYCLE_AFTER_CHAIN, false),
        ];
        for &(n, prereqs, possible) in cases {
            let order = Solution::find_order(n, pairs(prereqs));
            if possible {
                assert_valid_order(n as usize, &pairs(prereqs), &order);
            } else {
                assert!(order.is_empty(), "{n} {prereqs:?}: {order:?}");
            }
        }
        // a chain admits exactly one order
        assert_eq!(
            Solution::find_order(4, pairs(&[[1, 3], [0, 1], [2, 0]])),
            vec![3, 1, 0, 2]
        );
    }

    #[test]
    fn course_schedule_matches_brute() {
        let mut rng = Rng(0x9E37_79B9_7F4A_7C15);
        let (mut cyclic, mut acyclic) = (0, 0);
        for _ in 0..3000 {
            let n = rng.between(1, 7) as usize;
            let count = rng.between(0, (n * (n - 1)) as i64) as usize;
            let acyclic_only = rng.below(2) == 0;
            let prerequisites = random_prerequisites(&mut rng, n, count, acyclic_only);
            let has_cycle = has_cycle_brute(n, &prerequisites);
            if has_cycle {
                cyclic += 1;
            } else {
                acyclic += 1;
            }
            assert_eq!(
                Solution::can_finish(n as i32, prerequisites.clone()),
                !has_cycle,
                "{n} {prerequisites:?}"
            );
            let order = Solution::find_order(n as i32, prerequisites.clone());
            if has_cycle {
                assert!(order.is_empty(), "{n} {prerequisites:?}: {order:?}");
            } else {
                assert_valid_order(n, &prerequisites, &order);
            }
        }
        // both outcomes must be exercised
        assert!(cyclic > 500 && acyclic > 500, "{cyclic} {acyclic}");
    }

    #[test]
    fn course_schedule_large_inputs() {
        let mut rng = Rng(0xD1B5_4A32_D192_ED03);

        // 207's limits: 2000 courses, 5000 distinct pairs.
        // A chain through all 2000 courses in random order, plus forward pairs.
        let n = 2000;
        let chain = rng.perm(n);
        let mut rank = vec![0; n];
        for (i, &c) in chain.iter().enumerate() {
            rank[c] = i;
        }
        let mut seen: HashSet<(usize, usize)> = (1..n).map(|i| (chain[i], chain[i - 1])).collect();
        let mut prerequisites: Vec<Vec<i32>> = (1..n)
            .map(|i| vec![chain[i] as i32, chain[i - 1] as i32])
            .collect();
        while prerequisites.len() < 4999 {
            let (a, b) = (rng.below(n as u64) as usize, rng.below(n as u64) as usize);
            if rank[b] < rank[a] && seen.insert((a, b)) {
                prerequisites.push(vec![a as i32, b as i32]);
            }
        }
        let chain_order: Vec<i32> = chain.iter().map(|&c| c as i32).collect();
        assert!(Solution::can_finish(n as i32, prerequisites.clone()));
        // the chain forces the order
        assert_eq!(
            Solution::find_order(n as i32, prerequisites.clone()),
            chain_order
        );

        // one back edge, from the chain's last course to its first, closes a cycle
        let mut with_cycle = prerequisites;
        with_cycle.push(vec![chain[0] as i32, chain[n - 1] as i32]);
        assert!(!Solution::can_finish(n as i32, with_cycle.clone()));
        assert!(Solution::find_order(n as i32, with_cycle).is_empty());

        // 210 allows up to numCourses·(numCourses-1) pairs: every forward pair
        // among 1000 courses in random order is 499,500 pairs.
        let dense = 1000;
        let order = rng.perm(dense);
        let mut all: Vec<Vec<i32>> = (0..dense)
            .flat_map(|i| (i + 1..dense).map(move |j| (i, j)))
            .map(|(i, j)| vec![order[j] as i32, order[i] as i32])
            .collect();
        rng.shuffle(&mut all);
        assert!(Solution::can_finish(dense as i32, all.clone()));
        // a complete DAG has one order
        let want: Vec<i32> = order.iter().map(|&c| c as i32).collect();
        assert_eq!(Solution::find_order(dense as i32, all), want);
    }
}
