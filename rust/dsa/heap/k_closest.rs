//! LeetCode heap problems: k closest points to origin

use std::collections::BinaryHeap;

pub struct Solution;

impl Solution {
    /**
     * 973. K Closest Points to Origin
     *
     * A max-heap of the k closest points so far, keyed by squared distance (no
     * square root needed to compare): a new point replaces the farthest when
     * it is closer. Coordinates stay within ±10⁴, so squares fit an i32.
     *
     * Time: O(n log k)
     * Space: O(k)
     * translated from go/dsa/heap/k_closest.go
     */
    pub fn k_closest(points: Vec<Vec<i32>>, k: i32) -> Vec<Vec<i32>> {
        let k = k as usize;
        let mut farthest_first: BinaryHeap<(i32, i32, i32)> = BinaryHeap::with_capacity(k);
        for point in &points {
            let (x, y) = (point[0], point[1]);
            let entry = (x * x + y * y, x, y);
            if farthest_first.len() < k {
                farthest_first.push(entry);
            } else if farthest_first.peek().is_some_and(|top| entry.0 < top.0) {
                farthest_first.pop(); // closer than the current farthest
                farthest_first.push(entry);
            }
        }
        farthest_first
            .into_iter()
            .map(|(_, x, y)| vec![x, y])
            .collect()
    }
}

/**
 * Tests: Go's cases from go/dsa/heap/heap_test.go, and a check of the
 * distances against sorting.
 */
#[cfg(test)]
mod tests {
    use super::*;

    fn lcg(seed: u64) -> impl FnMut(u64) -> u64 {
        let mut state = seed;
        move |n| {
            state = state
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            (state >> 33) % n
        }
    }

    #[test]
    fn k_closest() {
        // same cases as Test_kClosest in go/dsa/heap/heap_test.go, in any order
        type Case = (&'static [[i32; 2]], i32, &'static [[i32; 2]]);
        let cases: [Case; 6] = [
            (&[[1, 3], [-2, 2]], 1, &[[-2, 2]]),
            (&[[3, 3], [5, -1], [-2, 4]], 2, &[[3, 3], [-2, 4]]),
            (&[[2, 2], [1, 1], [0, 0]], 3, &[[2, 2], [1, 1], [0, 0]]),
            (&[[10, 10]], 1, &[[10, 10]]),
            (&[[0, 0], [1, 1]], 1, &[[0, 0]]),
            (&[[-1, -1], [5, 5], [2, 2]], 1, &[[-1, -1]]),
        ];
        for (points, k, want) in cases {
            let mut got = Solution::k_closest(points.iter().map(|p| p.to_vec()).collect(), k);
            got.sort();
            let mut want: Vec<Vec<i32>> = want.iter().map(|p| p.to_vec()).collect();
            want.sort();
            assert_eq!(got, want, "{points:?} k={k}");
        }
    }

    #[test]
    fn k_closest_matches_sorting() {
        // ties at the kth distance make several answers right, so compare distances
        let mut next = lcg(973);
        for _ in 0..200 {
            let points: Vec<Vec<i32>> = (0..1 + next(10))
                .map(|_| vec![next(11) as i32 - 5, next(11) as i32 - 5])
                .collect();
            let k = 1 + next(points.len() as u64) as usize;
            let mut distances: Vec<i32> =
                points.iter().map(|p| p[0] * p[0] + p[1] * p[1]).collect();
            distances.sort_unstable();
            let mut got: Vec<i32> = Solution::k_closest(points.clone(), k as i32)
                .iter()
                .map(|p| p[0] * p[0] + p[1] * p[1])
                .collect();
            got.sort_unstable();
            assert_eq!(got, distances[..k], "{points:?} k={k}");
        }
    }
}
