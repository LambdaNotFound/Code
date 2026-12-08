//! LeetCode math problems: egg drop with 2 eggs, points inside circles

pub struct Solution;

impl Solution {
    /**
     * 1884. Egg Drop With 2 Eggs and N Floors
     *
     * With t drops to spend, drop egg 1 from floor t. If it breaks, egg 2 walks
     * floors 1 to t-1 one at a time, using the t-1 drops left. If it survives,
     * t-1 drops remain for the floors above, so egg 1 next goes t-1 floors
     * higher, then t-2, and so on. So t drops cover t + (t-1) + ... + 1 =
     * t(t+1)/2 floors, and the answer is the least t with t(t+1)/2 >= n.
     *
     * Time: O(√n)
     * Space: O(1)
     * translated from go/dsa/math/math.go
     */
    pub fn two_egg_drop(n: i32) -> i32 {
        (1..).find(|t| t * (t + 1) / 2 >= n).unwrap()
    }

    /**
     * 1828. Queries on Number of Points Inside a Circle
     *
     * Check every point against every circle. Point (px, py) is inside circle
     * (cx, cy, r) when (px-cx)² + (py-cy)² <= r²: comparing squares keeps the
     * math in integers with no sqrt, and "<=" counts points on the boundary.
     * Coordinates and radii are at most 500, so the squares fit in i32.
     *
     * Time: O(p × q), p points and q circles
     * Space: O(q) for the answer
     * translated from go/dsa/math/math.go
     */
    pub fn count_points(points: Vec<Vec<i32>>, queries: Vec<Vec<i32>>) -> Vec<i32> {
        queries
            .iter()
            .map(|query| {
                let (cx, cy, r) = (query[0], query[1], query[2]);
                points
                    .iter()
                    .filter(|p| (p[0] - cx).pow(2) + (p[1] - cy).pow(2) <= r * r)
                    .count() as i32
            })
            .collect()
    }

    // count_points_sorted, the follow-up, answers each query in better than
    // O(p): sort the points by x once. It owns points, so it sorts them in
    // place. A circle only reaches points with x in [cx-r, cx+r], and two
    // partition_point searches find that strip, so each circle checks only the
    // points in it. It helps when the points spread out along x; when every
    // point falls in the strip, a query still costs O(p).
    // Time: O(p log p) to sort, then O(log p + points in the strip) per circle
    // Space: O(1) beyond the answer, since the sort reuses points
    pub fn count_points_sorted(mut points: Vec<Vec<i32>>, queries: Vec<Vec<i32>>) -> Vec<i32> {
        points.sort_unstable_by_key(|p| p[0]);
        queries
            .iter()
            .map(|query| {
                let (cx, cy, r) = (query[0], query[1], query[2]);
                let lo = points.partition_point(|p| p[0] < cx - r);
                let hi = points.partition_point(|p| p[0] <= cx + r);
                points[lo..hi]
                    .iter()
                    .filter(|p| (p[0] - cx).pow(2) + (p[1] - cy).pow(2) <= r * r)
                    .count() as i32
            })
            .collect()
    }
}

/**
 * Tests: Go's cases from go/dsa/math/math_test.go, 1884 against a minimax table
 * for every n up to 1000, and 1828's sorted version against the brute force on
 * random inputs up to LeetCode's limits.
 */
#[cfg(test)]
mod tests {
    use super::*;

    type CountPoints = fn(Vec<Vec<i32>>, Vec<Vec<i32>>) -> Vec<i32>;
    const COUNT_METHODS: [(&str, CountPoints); 2] = [
        ("count_points", Solution::count_points),
        ("count_points_sorted", Solution::count_points_sorted),
    ];

    #[test]
    fn two_egg_drop() {
        // same cases as Test_twoEggDrop in go/dsa/math/math_test.go
        let cases = [
            (1, 1),
            (2, 2),
            (3, 2),
            (4, 3),
            (6, 3),
            (7, 4),
            (10, 4),
            (14, 5),
            (100, 14),
            (1000, 45), // 44·45/2 = 990 < 1000 <= 45·46/2 = 1035
        ];
        for (n, want) in cases {
            assert_eq!(Solution::two_egg_drop(n), want, "n = {n}");
        }
    }

    #[test]
    fn two_egg_drop_matches_minimax() {
        // drops[k] is the fewest drops that always find the critical floor
        // among k floors: try every first floor f; a break leaves f-1 floors
        // for egg 2 alone, one drop each, and no break leaves k-f floors and
        // both eggs
        const MAX_N: usize = 1000; // LeetCode's limit
        let mut drops = vec![0; MAX_N + 1];
        for k in 1..=MAX_N {
            drops[k] = (1..=k)
                .map(|f| 1 + (f - 1).max(drops[k - f]))
                .min()
                .unwrap();
        }
        for (n, &want) in drops.iter().enumerate().skip(1) {
            assert_eq!(Solution::two_egg_drop(n as i32), want as i32, "n = {n}");
        }
    }

    #[test]
    fn count_points() {
        // same cases as Test_countPoints in go/dsa/math/math_test.go
        type Case = (&'static [[i32; 2]], &'static [[i32; 3]], &'static [i32]);
        let cases: [Case; 7] = [
            (
                &[[1, 3], [3, 3], [5, 3], [2, 2]],
                &[[2, 3, 1], [4, 3, 1], [1, 1, 2]],
                &[3, 2, 2],
            ),
            (
                &[[1, 1], [2, 2], [3, 3], [4, 4], [5, 5]],
                &[[1, 2, 2], [2, 2, 2], [4, 3, 2], [4, 3, 3]],
                &[2, 3, 2, 4],
            ),
            (&[[1, 0]], &[[0, 0, 1]], &[1]), // on the boundary
            (&[[5, 5]], &[[0, 0, 3]], &[0]),
            (&[[0, 0]], &[[0, 0, 0]], &[1]),
            (&[[10, 10], [20, 20]], &[[0, 0, 5]], &[0]),
            (
                // strip edges and duplicates
                &[[2, 5], [8, 5], [5, 5], [5, 5], [1, 5], [9, 5]],
                &[[5, 5, 3]],
                &[4],
            ),
        ];
        for (name, count) in COUNT_METHODS {
            for (points, queries, want) in cases {
                let points: Vec<Vec<i32>> = points.iter().map(|p| p.to_vec()).collect();
                let queries: Vec<Vec<i32>> = queries.iter().map(|q| q.to_vec()).collect();
                assert_eq!(count(points.clone(), queries), want, "{name}: {points:?}");
            }
        }
    }

    #[test]
    fn count_points_sorted_matches_brute_force() {
        let mut state: u64 = 1828;
        let mut next = |n: u64| {
            state = state
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            ((state >> 33) % n) as i32
        };
        let mut random_input =
            |num_points: i32, num_queries: i32, max_coord: u64, max_radius: u64| {
                let points: Vec<Vec<i32>> = (0..num_points)
                    .map(|_| vec![next(max_coord + 1), next(max_coord + 1)])
                    .collect();
                let queries: Vec<Vec<i32>> = (0..num_queries)
                    .map(|_| {
                        vec![
                            next(max_coord + 1),
                            next(max_coord + 1),
                            1 + next(max_radius),
                        ]
                    })
                    .collect();
                (points, queries)
            };

        // small coordinates, so points repeat and land on circles and strip edges
        for trial in 0..300 {
            let (points, queries) = random_input(1 + trial % 20, 1 + (trial * 7) % 20, 10, 5);
            assert_eq!(
                Solution::count_points_sorted(points.clone(), queries.clone()),
                Solution::count_points(points.clone(), queries),
                "{points:?}"
            );
        }

        // LeetCode's limits: 500 points, 500 circles, coordinates and radii up to 500
        let (points, queries) = random_input(500, 500, 500, 500);
        assert_eq!(
            Solution::count_points_sorted(points.clone(), queries.clone()),
            Solution::count_points(points, queries)
        );
    }
}
