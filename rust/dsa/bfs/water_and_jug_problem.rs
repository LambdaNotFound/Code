use std::collections::{HashSet, VecDeque};

pub struct Solution;

impl Solution {
    /**
     * 365. Water and Jug Problem
     *
     * BFS over (water in jug 1, water in jug 2). After any move at least one
     * jug is empty or full, so only O(x + y) states are reachable, not
     * O(x * y).
     *
     * Time: O(x + y) Space: O(x + y)
     * translated from go/dsa/bfs/water_and_jug_problem.go
     */
    pub fn can_measure_water(x: i32, y: i32, target: i32) -> bool {
        let mut queue = VecDeque::from([(0, 0)]);
        let mut visited = HashSet::from([(0, 0)]);

        while let Some((a, b)) = queue.pop_front() {
            if [a, b, a + b].contains(&target) {
                return true;
            }

            let pour_1_to_2 = a.min(y - b);
            let pour_2_to_1 = b.min(x - a);
            let states = [
                (x, b),                             // fill jug 1
                (a, y),                             // fill jug 2
                (0, b),                             // empty jug 1
                (a, 0),                             // empty jug 2
                (a - pour_1_to_2, b + pour_1_to_2), // pour jug 1 → jug 2
                (a + pour_2_to_1, b - pour_2_to_1), // pour jug 2 → jug 1
            ];
            // insert() returns false for a visited state, so filter drops it
            queue.extend(states.into_iter().filter(|&state| visited.insert(state)));
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::Solution;

    #[test]
    fn can_measure_water() {
        let cases = [
            // same cases as Test_canMeasureWater in go/dsa/bfs/bfs_test.go
            (3, 5, 4, true),
            (2, 6, 5, false),
            (1, 2, 3, true),
            (3, 5, 0, true),
            (3, 5, 3, true),
            (3, 5, 5, true),
            (3, 5, 9, false), // more than both jugs hold
            (4, 4, 4, true),
            (3, 5, 8, true), // both jugs full
            (2, 4, 3, false),
        ];
        for (x, y, target, want) in cases {
            assert_eq!(
                Solution::can_measure_water(x, y, target),
                want,
                "{x}, {y}, {target}"
            );
        }
    }
}
