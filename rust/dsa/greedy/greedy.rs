//! LeetCode greedy problems: jump game I and II, gas station, video
//! stitching, task scheduler

pub struct Solution;

impl Solution {
    /**
     * 55. Jump Game
     *
     * Each element is the longest jump from its index; return whether the last
     * index can be reached from the first.
     *
     * The reachable indices always form a prefix, so one number, the end of
     * that prefix, stands for all of them: index i is reachable while
     * i <= reach, and it stretches the prefix to i + nums[i]. dp/jump_game.rs
     * has the table version.
     *
     * Time: O(n)
     * Space: O(1)
     * translated from go/dsa/greedy/greedy.go
     */
    pub fn can_jump(nums: Vec<i32>) -> bool {
        let mut reach = 0;
        for (i, &num) in nums.iter().enumerate() {
            if i > reach {
                return false;
            }
            reach = reach.max(i + num as usize);
        }
        true
    }

    /**
     * 45. Jump Game II
     *
     * Return the fewest jumps to reach the last index; it is always reachable.
     *
     * BFS by levels without a queue: level_end ends the stretch of indices
     * reachable with `jumps` jumps, and farthest the stretch reachable with
     * one more. Reaching level_end finishes a level, so the next jump extends
     * the reach to farthest. dp/jump_game.rs has the O(n²) table version.
     *
     * Time: O(n)
     * Space: O(1)
     * translated from go/dsa/greedy/greedy.go
     */
    pub fn jump(nums: Vec<i32>) -> i32 {
        let (mut jumps, mut level_end, mut farthest) = (0, 0, 0);
        for (i, &num) in nums.iter().enumerate().take(nums.len() - 1) {
            farthest = farthest.max(i + num as usize);
            if i == level_end {
                // this level is done: jump once more
                jumps += 1;
                level_end = farthest;
                if level_end >= nums.len() - 1 {
                    break;
                }
            }
        }
        jumps
    }

    /**
     * 134. Gas Station
     *
     * Given two integer arrays gas and cost, return the starting gas station's
     * index if you can travel around the circuit once in the clockwise
     * direction, otherwise return -1.
     *
     * If the total gas covers the total cost, some start works. Going round
     * from start, if the tank goes negative at station i, no station from start
     * to i can be the start either: each arrives at i with no more gas than
     * start did, since start reached it with a tank of at least 0. So the next
     * candidate is i + 1, and one pass finds the start. The totals stay within
     * 10⁵ × 10⁴, so i32 holds them.
     *
     * Time: O(n)
     * Space: O(1)
     * translated from go/dsa/greedy/greedy.go
     */
    pub fn can_complete_circuit(gas: Vec<i32>, cost: Vec<i32>) -> i32 {
        let (mut total, mut tank, mut start) = (0, 0, 0);
        for (i, (g, c)) in gas.iter().zip(&cost).enumerate() {
            total += g - c;
            tank += g - c;
            if tank < 0 {
                // can't reach i + 1 from start: start fresh there
                start = i + 1;
                tank = 0;
            }
        }
        if total >= 0 { start as i32 } else { -1 }
    }

    // can_complete_circuit_naive: try every start and drive round until the
    // tank goes negative. For comparison: LeetCode's 10⁵ stations make it
    // 10¹⁰ steps.
    // Time: O(n²)
    // Space: O(1)
    pub fn can_complete_circuit_naive(gas: Vec<i32>, cost: Vec<i32>) -> i32 {
        let n = gas.len();
        (0..n)
            .find(|&start| {
                let mut tank = 0;
                (0..n).all(|k| {
                    let i = (start + k) % n;
                    tank += gas[i] - cost[i];
                    tank >= 0
                })
            })
            .map_or(-1, |start| start as i32)
    }

    /**
     * 1024. Video Stitching
     *
     * Return the minimum number of clips needed so that we can cut the clips
     * into segments that cover the entire sporting event [0, time]. If the
     * task is impossible, return -1.
     *
     * Sort the clips by start. Each round takes, among the clips that start by
     * the end covered so far, the one that reaches farthest: 45's greedy, with
     * clips as the jumps.
     *
     * Time: O(n log n) for the sort
     * Space: O(1) beyond the sort
     * translated from go/dsa/greedy/greedy.go
     */
    pub fn video_stitching(mut clips: Vec<Vec<i32>>, time: i32) -> i32 {
        clips.sort_unstable();
        Self::cover(&clips, 0, time)
    }

    // video_stitching_within_range: a variant, not a LeetCode problem, that
    // covers [time_range[0], time_range[1]] instead of [0, time]. Clips that
    // end before the range starts never stretch the reach, so they drop out
    // on their own.
    // Time: O(n log n) for the sort
    // Space: O(1) beyond the sort
    pub fn video_stitching_within_range(mut clips: Vec<Vec<i32>>, time_range: [i32; 2]) -> i32 {
        clips.sort_unstable();
        Self::cover(&clips, time_range[0], time_range[1])
    }

    /// The fewest of the sorted clips that cover [start, end], or -1.
    fn cover(clips: &[Vec<i32>], start: i32, end: i32) -> i32 {
        let (mut covered, mut farthest, mut count, mut i) = (start, start, 0, 0);
        while covered < end {
            while i < clips.len() && clips[i][0] <= covered {
                // clips that overlap what's covered
                farthest = farthest.max(clips[i][1]);
                i += 1;
            }
            if farthest == covered {
                return -1; // a gap no clip spans
            }
            count += 1;
            covered = farthest;
        }
        count
    }

    // video_stitching_jump_game: 45's jump game without the sort. max_end[t]
    // is the farthest any clip starting at t reaches, the longest jump from t;
    // then jumps are counted across [0, time] level by level, as in 45.
    // Time: O(n + time)
    // Space: O(time)
    pub fn video_stitching_jump_game(clips: Vec<Vec<i32>>, time: i32) -> i32 {
        let time = time as usize;
        let mut max_end = vec![0; time + 1];
        for clip in &clips {
            let start = clip[0] as usize;
            if start <= time {
                max_end[start] = max_end[start].max(clip[1] as usize);
            }
        }
        let (mut level_end, mut farthest, mut count) = (0, 0, 0);
        for (t, &end) in max_end.iter().enumerate().take(time) {
            farthest = farthest.max(end);
            if t == level_end {
                if farthest == level_end {
                    return -1;
                }
                count += 1;
                level_end = farthest;
            }
        }
        count
    }

    /**
     * 621. Task Scheduler
     *
     * Given CPU tasks as capital letters and a cooldown n, return the fewest
     * intervals that run them all, but there's a constraint: there has to be
     * a gap of at least n intervals between two tasks with the same label. The
     * CPU may sit idle.
     *
     * The most frequent task sets a frame: max_freq - 1 parts of n + 1 slots,
     * each opened by it, then a last run of the tasks that share the top
     * frequency. The other tasks fill the idle slots; when they outnumber the
     * slots, no slot needs to stay idle and the answer is tasks.len(). Go
     * counts the idle slots left over; the same count folds into one max:
     * tasks.len() + max(0, idles) = max(tasks.len(), frame).
     *
     * Time: O(tasks.len())
     * Space: O(1), one count per letter
     * translated from go/dsa/greedy/greedy.go
     */
    pub fn least_interval(tasks: Vec<char>, n: i32) -> i32 {
        let mut counts = [0; 26];
        for &task in &tasks {
            counts[(task as u8 - b'A') as usize] += 1;
        }
        let max_freq = counts.into_iter().max().unwrap_or(0);
        let tied = counts.iter().filter(|&&count| count == max_freq).count() as i32;
        (tasks.len() as i32).max((max_freq - 1) * (n + 1) + tied)
    }
}

/**
 * Tests: Go's cases from go/dsa/greedy/greedy_test.go, brute-force checks
 * (BFS for 45 and 55, every start for 134, every clip set for 1024, a search
 * over 621's schedules), and LeetCode's largest inputs.
 */
#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::{HashMap, VecDeque};

    /// A deterministic stream of numbers below n, so failures reproduce.
    fn lcg(seed: u64) -> impl FnMut(u64) -> u64 {
        let mut state = seed;
        move |n| {
            state = state
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            (state >> 33) % n
        }
    }

    fn clips_of(clips: &[[i32; 2]]) -> Vec<Vec<i32>> {
        clips.iter().map(|c| c.to_vec()).collect()
    }

    #[test]
    fn can_jump() {
        // same cases as Test_canJump in go/dsa/greedy/greedy_test.go
        let cases: [(&[i32], bool); 8] = [
            (&[2, 3, 1, 1, 4], true),
            (&[3, 2, 1, 0, 4], false),
            (&[0], true),
            (&[0, 1], false),
            (&[5, 0, 0, 0, 0], true),
            (&[1, 0, 2], false),
            (&[1, 1, 1, 1], true),
            (&[2, 0, 1, 0, 1], false),
        ];
        for (nums, want) in cases {
            assert_eq!(Solution::can_jump(nums.to_vec()), want, "{nums:?}");
        }
    }

    #[test]
    fn jump() {
        // same cases as Test_jump in go/dsa/greedy/greedy_test.go
        let cases: [(&[i32], i32); 6] = [
            (&[2, 3, 1, 1, 4], 2),
            (&[2, 3, 0, 1, 4], 2),
            (&[0], 0),
            (&[5], 0),
            (&[1, 1, 1, 1], 3),
            (&[1, 2, 1, 1, 1], 3),
        ];
        for (nums, want) in cases {
            assert_eq!(Solution::jump(nums.to_vec()), want, "{nums:?}");
        }
    }

    #[test]
    fn jump_game_matches_bfs() {
        let mut next = lcg(45);
        for _ in 0..300 {
            let nums: Vec<i32> = (0..1 + next(15)).map(|_| next(4) as i32).collect();
            let mut dist: Vec<Option<i32>> = vec![None; nums.len()];
            dist[0] = Some(0);
            let mut queue = VecDeque::from([0]);
            while let Some(i) = queue.pop_front() {
                for j in i + 1..=(i + nums[i] as usize).min(nums.len() - 1) {
                    if dist[j].is_none() {
                        dist[j] = dist[i].map(|d| d + 1);
                        queue.push_back(j);
                    }
                }
            }
            let last = dist[nums.len() - 1];
            assert_eq!(
                Solution::can_jump(nums.clone()),
                last.is_some(),
                "55: {nums:?}"
            );
            if let Some(jumps) = last {
                assert_eq!(Solution::jump(nums.clone()), jumps, "45: {nums:?}");
            }
        }
    }

    #[test]
    fn can_complete_circuit() {
        // same cases as Test_canCompleteCircuit in go/dsa/greedy/greedy_test.go
        let cases: [(&[i32], &[i32], i32); 6] = [
            (&[1, 2, 3, 4, 5], &[3, 4, 5, 1, 2], 3),
            (&[2, 3, 4], &[3, 4, 3], -1),
            (&[5], &[4], 0),
            (&[2, 2, 2], &[2, 2, 2], 0),
            (&[1, 1, 1], &[2, 2, 2], -1),
            (&[3, 1, 1], &[1, 2, 2], 0),
        ];
        for (gas, cost, want) in cases {
            assert_eq!(
                Solution::can_complete_circuit(gas.to_vec(), cost.to_vec()),
                want,
                "{gas:?}"
            );
            assert_eq!(
                Solution::can_complete_circuit_naive(gas.to_vec(), cost.to_vec()),
                want,
                "naive: {gas:?}"
            );
        }
    }

    #[test]
    fn can_complete_circuit_matches_naive() {
        let mut next = lcg(134);
        for _ in 0..300 {
            let n = 1 + next(8) as usize;
            let gas: Vec<i32> = (0..n).map(|_| next(5) as i32).collect();
            let cost: Vec<i32> = (0..n).map(|_| next(5) as i32).collect();
            let got = Solution::can_complete_circuit(gas.clone(), cost.clone());
            if Solution::can_complete_circuit_naive(gas.clone(), cost.clone()) == -1 {
                assert_eq!(got, -1, "{gas:?} {cost:?}");
            } else {
                // LeetCode promises a unique start; random inputs can have several
                let start = got as usize;
                let mut tank = 0;
                let round = (0..n).all(|k| {
                    let i = (start + k) % n;
                    tank += gas[i] - cost[i];
                    tank >= 0
                });
                assert!(round, "{gas:?} {cost:?} start {got}");
            }
        }
    }

    #[test]
    fn video_stitching() {
        // same cases as Test_videoStitching in go/dsa/greedy/greedy_test.go
        let cases: [(&[[i32; 2]], i32, i32); 10] = [
            (&[[0, 2], [4, 6], [8, 10], [1, 9], [1, 5], [5, 9]], 10, 3),
            (&[[0, 1], [1, 2]], 5, -1),
            (&[[0, 10]], 10, 1),
            (&[[0, 5], [5, 10]], 10, 2),
            (&[[0, 3], [5, 10]], 10, -1),
            (&[[1, 5], [5, 10]], 10, -1),
            (&[], 5, -1),
            (&[[0, 5]], 0, 0),
            (&[[0, 5], [0, 5], [0, 10]], 10, 1),
            (&[[5, 9], [1, 5], [0, 2], [1, 9]], 9, 2),
        ];
        for (clips, time, want) in cases {
            assert_eq!(
                Solution::video_stitching(clips_of(clips), time),
                want,
                "{clips:?}"
            );
            assert_eq!(
                Solution::video_stitching_jump_game(clips_of(clips), time),
                want,
                "jump: {clips:?}"
            );
        }
    }

    #[test]
    fn video_stitching_within_range() {
        // same cases as Test_videoStitchingWithinRange in go/dsa/greedy/greedy_test.go
        type Case = (&'static [[i32; 2]], [i32; 2], i32); // (clips, range, want)
        let cases: [Case; 11] = [
            (
                &[[0, 2], [4, 6], [8, 10], [1, 9], [1, 5], [5, 9]],
                [0, 10],
                3,
            ),
            (&[[0, 4], [2, 6], [5, 9]], [2, 8], 2),
            (&[[0, 5], [3, 9]], [2, 9], 2),
            (&[[4, 8]], [2, 8], -1),
            (&[[3, 7]], [3, 7], 1),
            (&[[2, 15]], [2, 10], 1),
            (&[[3, 6], [5, 9]], [3, 9], 2),
            (&[[0, 4], [6, 10]], [0, 10], -1),
            (&[], [0, 5], -1),
            (&[[3, 7]], [5, 5], 0),
            (&[[5, 9], [1, 5], [0, 2], [1, 9]], [0, 9], 2),
        ];
        for (clips, range, want) in cases {
            assert_eq!(
                Solution::video_stitching_within_range(clips_of(clips), range),
                want,
                "{clips:?} {range:?}"
            );
        }
    }

    /// Try every set of clips; the smallest that covers [start, end], or -1.
    fn fewest_clips(clips: &[Vec<i32>], start: i32, end: i32) -> i32 {
        let mut sorted = clips.to_vec();
        sorted.sort();
        let mut best = -1;
        for mask in 1u32..1 << sorted.len() {
            let mut reach = start;
            for (_, clip) in sorted
                .iter()
                .enumerate()
                .filter(|&(i, _)| mask >> i & 1 == 1)
            {
                if clip[0] <= reach {
                    reach = reach.max(clip[1]);
                }
            }
            let size = mask.count_ones() as i32;
            if reach >= end && (best == -1 || size < best) {
                best = size;
            }
        }
        best
    }

    #[test]
    fn video_stitching_matches_brute_force() {
        let mut next = lcg(1024);
        for _ in 0..300 {
            let clips: Vec<Vec<i32>> = (0..1 + next(8))
                .map(|_| {
                    let start = next(10) as i32;
                    vec![start, start + 1 + next(5) as i32]
                })
                .collect();
            let time = 1 + next(10) as i32;
            let want = fewest_clips(&clips, 0, time);
            assert_eq!(
                Solution::video_stitching(clips.clone(), time),
                want,
                "{clips:?} {time}"
            );
            assert_eq!(
                Solution::video_stitching_jump_game(clips.clone(), time),
                want,
                "{clips:?} {time}"
            );
            let lo = next(5) as i32;
            let hi = lo + 1 + next(6) as i32;
            assert_eq!(
                Solution::video_stitching_within_range(clips.clone(), [lo, hi]),
                fewest_clips(&clips, lo, hi),
                "{clips:?} [{lo}, {hi}]"
            );
        }
    }

    #[test]
    fn least_interval() {
        // same cases as Test_leastInterval in go/dsa/greedy/greedy_test.go
        let cases = [
            ("AAABBB", 2, 8),
            ("ACABDB", 1, 6),
            ("AAABBB", 3, 10),
            ("A", 5, 1),
            ("ABCABC", 2, 6),
            ("AAABBBCCC", 2, 9),
        ];
        for (tasks, n, want) in cases {
            assert_eq!(
                Solution::least_interval(tasks.chars().collect(), n),
                want,
                "{tasks} n={n}"
            );
        }
    }

    /// (tasks left per label, intervals until each may run again) → fewest intervals
    type Memo = HashMap<(Vec<i32>, Vec<i32>), i32>;

    /// Search every choice at every interval: a task off cooldown, or idling.
    fn fewest_intervals(left: &mut [i32], wait: &mut [i32], n: i32, memo: &mut Memo) -> i32 {
        if left.iter().all(|&c| c == 0) {
            return 0;
        }
        if let Some(&known) = memo.get(&(left.to_vec(), wait.to_vec())) {
            return known;
        }
        let saved = wait.to_vec();
        let tick = |wait: &mut [i32]| wait.iter_mut().for_each(|w| *w = (*w - 1).max(0));
        let mut best = i32::MAX;
        if wait.iter().any(|&w| w > 0) {
            // idling with nothing cooling down would return to this same state
            tick(wait);
            best = best.min(1 + fewest_intervals(left, wait, n, memo));
            wait.copy_from_slice(&saved);
        }
        for i in 0..left.len() {
            if left[i] > 0 && wait[i] == 0 {
                left[i] -= 1;
                tick(wait);
                wait[i] = n;
                best = best.min(1 + fewest_intervals(left, wait, n, memo));
                wait.copy_from_slice(&saved);
                left[i] += 1;
            }
        }
        memo.insert((left.to_vec(), wait.to_vec()), best);
        best
    }

    #[test]
    fn least_interval_matches_search() {
        let mut next = lcg(621);
        for _ in 0..200 {
            let tasks: Vec<char> = (0..1 + next(7))
                .map(|_| (b'A' + next(3) as u8) as char)
                .collect();
            let n = next(4) as i32;
            let mut left: Vec<i32> = ['A', 'B', 'C']
                .iter()
                .map(|&t| tasks.iter().filter(|&&c| c == t).count() as i32)
                .collect();
            let mut wait = vec![0; 3];
            let want = fewest_intervals(&mut left, &mut wait, n, &mut HashMap::new());
            assert_eq!(
                Solution::least_interval(tasks.clone(), n),
                want,
                "{tasks:?} n={n}"
            );
        }
    }

    #[test]
    fn greedy_largest_inputs() {
        // 55 and 45: LeetCode's 10⁴ elements
        let mut ones = vec![1; 10_000];
        assert!(Solution::can_jump(ones.clone()));
        assert_eq!(Solution::jump(ones.clone()), 9_999);
        ones[5_000] = 0;
        assert!(!Solution::can_jump(ones));

        // 134: 10⁵ stations, each a loss of 1 but the last, which gains enough for all
        let n = 100_000;
        let mut gas = vec![1; n];
        gas[n - 1] = n as i32 + 1;
        assert_eq!(
            Solution::can_complete_circuit(gas, vec![2; n]),
            n as i32 - 1
        );

        // 621: 10⁴ copies of one task with cooldown 100, and every letter evenly
        assert_eq!(
            Solution::least_interval(vec!['A'; 10_000], 100),
            10_000 + 9_999 * 100
        );
        let mixed: Vec<char> = "ABCDEFGHIJKLMNOPQRSTUVWXYZ".repeat(384).chars().collect();
        assert_eq!(
            Solution::least_interval(mixed.clone(), 25),
            mixed.len() as i32
        );
    }
}
