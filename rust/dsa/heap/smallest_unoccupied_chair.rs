//! LeetCode heap problems: the number of the smallest unoccupied chair

use std::cmp::Reverse;
use std::collections::BinaryHeap;

pub struct Solution;

impl Solution {
    /**
     * 1942. The Number of the Smallest Unoccupied Chair
     *
     * Sweep arrivals in time order. One heap holds who is sitting where, by
     * leaving time, to free chairs as people leave; the other holds the freed
     * chairs, by number, so each arrival takes the smallest. Arrival times are
     * distinct, so the target friend is found by arrival time after the sort.
     *
     * Time: O(n log n)
     * Space: O(n)
     * translated from go/dsa/heap/smallest_unoccupied_chair.go
     */
    pub fn smallest_chair(mut times: Vec<Vec<i32>>, target_friend: i32) -> i32 {
        let target_arrival = times[target_friend as usize][0];
        times.sort_unstable_by_key(|t| t[0]);
        let mut sitting: BinaryHeap<Reverse<(i32, i32)>> = BinaryHeap::new(); // (leaving time, chair)
        let mut free: BinaryHeap<Reverse<i32>> = BinaryHeap::new();
        let mut next_chair = 0;
        for t in &times {
            let (arrival, leaving) = (t[0], t[1]);
            while let Some(&Reverse((left_at, chair))) = sitting.peek()
                && left_at <= arrival
            {
                sitting.pop();
                free.push(Reverse(chair));
            }
            let chair = free.pop().map_or_else(
                || {
                    next_chair += 1;
                    next_chair - 1
                },
                |Reverse(chair)| chair,
            );
            if arrival == target_arrival {
                return chair;
            }
            sitting.push(Reverse((leaving, chair)));
        }
        -1 // unreachable when target_friend is valid
    }
}

/**
 * Tests: Go's cases from go/dsa/heap/smallest_unoccupied_chair_test.go, and
 * a check against stepping through time.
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
    fn smallest_chair() {
        // same cases as Test_smallestChair in go/dsa/heap/smallest_unoccupied_chair_test.go
        let cases: [(&[[i32; 2]], i32, i32); 6] = [
            (&[[1, 4], [2, 3], [4, 6]], 1, 1),
            (&[[3, 10], [1, 5], [2, 6]], 0, 2),
            (&[[1, 5]], 0, 0),
            (&[[1, 2], [3, 4], [5, 6]], 2, 0),
            (&[[5, 10], [1, 20]], 0, 1),
            (&[[1, 5], [2, 6], [3, 7], [10, 15]], 3, 0),
        ];
        for (times, target, want) in cases {
            let times: Vec<Vec<i32>> = times.iter().map(|t| t.to_vec()).collect();
            assert_eq!(
                Solution::smallest_chair(times.clone(), target),
                want,
                "{times:?} target={target}"
            );
        }
    }

    /// Step through time: people leave first, then each arrival takes the
    /// smallest empty chair.
    fn chair_by_simulation(times: &[Vec<i32>], target: usize) -> i32 {
        let end = times.iter().map(|t| t[1]).max().unwrap_or(0);
        let mut chairs: Vec<Option<usize>> = Vec::new(); // the friend in each chair
        for moment in 0..=end {
            for seat in chairs.iter_mut() {
                if seat.is_some_and(|friend| times[friend][1] == moment) {
                    *seat = None;
                }
            }
            for (friend, t) in times.iter().enumerate() {
                if t[0] != moment {
                    continue;
                }
                let chair = chairs
                    .iter()
                    .position(Option::is_none)
                    .unwrap_or(chairs.len());
                if chair == chairs.len() {
                    chairs.push(None);
                }
                chairs[chair] = Some(friend);
                if friend == target {
                    return chair as i32;
                }
            }
        }
        -1
    }

    #[test]
    fn smallest_chair_matches_simulation() {
        let mut next = lcg(1942);
        for _ in 0..300 {
            let n = 2 + next(8) as usize;
            let mut arrivals: Vec<i32> = (0..20).collect();
            for i in 0..n {
                let j = i + next((20 - i) as u64) as usize; // distinct arrivals, as LeetCode promises
                arrivals.swap(i, j);
            }
            let times: Vec<Vec<i32>> = arrivals[..n]
                .iter()
                .map(|&a| vec![a, a + 1 + next(8) as i32])
                .collect();
            let target = next(n as u64) as usize;
            assert_eq!(
                Solution::smallest_chair(times.clone(), target as i32),
                chair_by_simulation(&times, target),
                "{times:?} target={target}"
            );
        }
    }
}
