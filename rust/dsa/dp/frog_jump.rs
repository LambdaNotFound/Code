//! LeetCode DP problems: frog jump

use std::collections::{HashMap, HashSet, VecDeque};

pub struct Solution;

impl Solution {
    /**
     * 403. Frog Jump
     *
     * Given a list of stones positions (in units) in sorted ascending order, determine if the frog can cross the river by landing on the last stone. Initially, the frog is on the first stone and assumes the first jump must be 1 unit.
     *
     * If the frog's last jump was k units, its next jump must be either k - 1, k, or k + 1 units. The frog can only jump in the forward direction.
     *
     * jumps[pos] is the set of jump sizes that can land the frog on the stone at
     * pos. The first stone starts with {0}, so the first jump can only be 1.
     * Each size k offers k-1, k and k+1, and those that land on a stone join its
     * set. A map keyed by position replaces Go's index map and slice of sets.
     * A stone's sizes are copied out before the later stones' sets change, since
     * the map can't be read and written at once.
     *
     * Time: O(n²), since stone i can be reached with at most i different sizes
     * Space: O(n²)
     * translated from go/dsa/dp/frog_jump.go
     */
    pub fn can_cross(stones: Vec<i32>) -> bool {
        let mut jumps: HashMap<i32, HashSet<i32>> =
            stones.iter().map(|&pos| (pos, HashSet::new())).collect();
        jumps.entry(stones[0]).or_default().insert(0);
        for &pos in &stones {
            let sizes: Vec<i32> = jumps[&pos].iter().copied().collect();
            for k in sizes {
                for step in [k - 1, k, k + 1] {
                    if step > 0
                        && let Some(landing) = jumps.get_mut(&(pos + step))
                    {
                        landing.insert(step);
                    }
                }
            }
        }
        !jumps[&stones[stones.len() - 1]].is_empty()
    }

    // can_cross_bfs: the same states, (position, last jump), explored
    // breadth-first from (stones[0], 0) until one reaches the last stone.
    // Time: O(n²)
    // Space: O(n²) for the visited set and the queue
    pub fn can_cross_bfs(stones: Vec<i32>) -> bool {
        let on_stone: HashSet<i32> = stones.iter().copied().collect();
        let last = stones[stones.len() - 1];
        let mut visited = HashSet::from([(stones[0], 0)]);
        let mut queue = VecDeque::from([(stones[0], 0)]);
        while let Some((pos, k)) = queue.pop_front() {
            if pos == last {
                return true;
            }
            for step in [k - 1, k, k + 1] {
                if step > 0
                    && on_stone.contains(&(pos + step))
                    && visited.insert((pos + step, step))
                {
                    queue.push_back((pos + step, step));
                }
            }
        }
        false
    }

    // can_cross_dfs: the same states depth-first, caching whether each one can
    // still reach the last stone. Each jump nests one call deeper, up to one
    // per stone; 2,000 triangular stones, LeetCode's deepest case, fit a test
    // thread's 2 MiB stack. Trying the longest jump first finds shortcuts
    // sooner.
    // Time: O(n²)
    // Space: O(n²) for the cache, O(n) for the recursion
    pub fn can_cross_dfs(stones: Vec<i32>) -> bool {
        fn reaches(
            pos: i32,
            k: i32,
            last: i32,
            on_stone: &HashSet<i32>,
            memo: &mut HashMap<(i32, i32), bool>,
        ) -> bool {
            if pos == last {
                return true;
            }
            if let Some(&known) = memo.get(&(pos, k)) {
                return known;
            }
            let found = [k + 1, k, k - 1].into_iter().any(|step| {
                step > 0
                    && on_stone.contains(&(pos + step))
                    && reaches(pos + step, step, last, on_stone, memo)
            });
            memo.insert((pos, k), found);
            found
        }

        let on_stone: HashSet<i32> = stones.iter().copied().collect();
        reaches(
            stones[0],
            0,
            stones[stones.len() - 1],
            &on_stone,
            &mut HashMap::new(),
        )
    }
}

/**
 * Tests: Go's cases from go/dsa/dp/frog_jump_test.go, run on every version,
 * plus a check that they agree and LeetCode's most stones.
 */
#[cfg(test)]
mod tests {
    use super::*;

    type Cross = fn(Vec<i32>) -> bool;
    const VERSIONS: [(&str, Cross); 3] = [
        ("dp", Solution::can_cross),
        ("bfs", Solution::can_cross_bfs),
        ("dfs_memo", Solution::can_cross_dfs),
    ];

    #[test]
    fn can_cross() {
        // same cases as Test_canCross in go/dsa/dp/frog_jump_test.go
        let cases: [(&[i32], bool); 11] = [
            (&[0, 1, 3, 5, 6, 8, 12, 17], true), // jumps 1, 2, 2, 3, 4, 5
            (&[0, 1, 2, 3, 4, 8, 9, 11], false), // 4 → 8 needs 4, after a jump of 1
            (&[0, 1], true),
            (&[0, 2], false), // the first jump must be 1
            (&[0, 2, 3], false),
            (&[0, 1, 3, 6, 10, 15], true),      // 1, 2, 3, 4, 5
            (&[0, 1, 3, 6, 10, 13, 15], true),  // 1, 2, 3, 4, 3, 2
            (&[0, 1, 3, 6, 10, 15, 16], false), // can't slow from 5 to 1
            (&[0, 1, 1000], false),
            // crossable only by slowing down: jumps 1, 2, then 1
            (&[0, 1, 3, 4], true),
            // and 1, 2, 3, then 2; above, 15 is also reachable by a jump of 5
            (&[0, 1, 3, 6, 8], true),
        ];
        for (name, cross) in VERSIONS {
            for (stones, want) in cases {
                assert_eq!(cross(stones.to_vec()), want, "{name}: {stones:?}");
            }
        }
    }

    #[test]
    fn can_cross_versions_agree() {
        let mut state: u64 = 403;
        let mut next = |n: u64| {
            state = state
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            (state >> 33) % n
        };
        for _ in 0..300 {
            let mut stones = vec![0];
            let count = 2 + next(12);
            while (stones.len() as u64) < count {
                stones.push(stones[stones.len() - 1] + 1 + next(4) as i32);
            }
            let want = Solution::can_cross(stones.clone());
            for (name, cross) in VERSIONS {
                assert_eq!(cross(stones.clone()), want, "{name}: {stones:?}");
            }
        }
    }

    #[test]
    fn can_cross_largest_inputs() {
        // LeetCode's most stones, 2000: consecutive stones admit the most jump
        // sizes, and triangular ones force a jump onto every stone, so the DFS
        // nests 1,999 calls deep
        let consecutive: Vec<i32> = (0..2000).collect();
        let triangular: Vec<i32> = (0..2000).map(|i| i * (i + 1) / 2).collect();
        for (name, cross) in VERSIONS {
            assert!(cross(consecutive.clone()), "{name}");
            assert!(cross(triangular.clone()), "{name}");
        }
    }
}
