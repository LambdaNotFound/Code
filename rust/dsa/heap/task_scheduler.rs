//! LeetCode heap problems: task scheduler

use std::collections::{BinaryHeap, VecDeque};

pub struct Solution;

impl Solution {
    /**
     * 621. Task Scheduler
     *
     * Input: tasks = ["A","A","A","B","B","B"], n = 2
     *
     * Output: 8
     *
     * Heap + Queue
     * Heap to track the next highest freq task
     * Queue to queue(FIFO) the tasks
     *
     * Simulate the CPU one interval at a time: run the most frequent task that
     * is off cooldown, and park it in the queue until n intervals have passed.
     * Running the most frequent first keeps the idle slots fewest. Only the
     * counts matter, so the heap holds counts, not labels.
     *
     * Time: O(T log 26), T the intervals run, at most len(tasks) × (n + 1)
     * Space: O(1), at most 26 kinds of task
     * translated from go/dsa/heap/task_scheduler.go
     */
    pub fn least_interval(tasks: Vec<char>, n: i32) -> i32 {
        let mut counts = [0; 26];
        for task in tasks {
            counts[(task as u8 - b'A') as usize] += 1;
        }
        let mut ready: BinaryHeap<i32> = counts.into_iter().filter(|&c| c > 0).collect();
        let mut cooling: VecDeque<(i32, i32)> = VecDeque::new(); // (count left, interval it is free again)
        let mut elapsed = 0;
        while !ready.is_empty() || !cooling.is_empty() {
            while let Some(&(left, free_at)) = cooling.front()
                && free_at <= elapsed
            {
                cooling.pop_front();
                ready.push(left);
            }
            if let Some(count) = ready.pop()
                && count > 1
            {
                cooling.push_back((count - 1, elapsed + n + 1));
            }
            elapsed += 1;
        }
        elapsed
    }

    // least_interval_claude: the same simulation, but when nothing is off
    // cooldown it jumps straight to the next task's time instead of idling
    // one interval at a time.
    // Time: O(len(tasks) log 26)
    // Space: O(1)
    pub fn least_interval_claude(tasks: Vec<char>, n: i32) -> i32 {
        let mut counts = [0; 26];
        for task in tasks {
            counts[(task as u8 - b'A') as usize] += 1;
        }
        let mut ready: BinaryHeap<i32> = counts.into_iter().filter(|&c| c > 0).collect();
        let mut cooling: VecDeque<(i32, i32)> = VecDeque::new();
        let mut now = 0;
        while !ready.is_empty() || !cooling.is_empty() {
            if let Some(&(left, free_at)) = cooling.front()
                && free_at <= now
            {
                cooling.pop_front();
                ready.push(left);
            }
            if let Some(count) = ready.pop() {
                now += 1;
                if count > 1 {
                    cooling.push_back((count - 1, now + n));
                }
            }
            if ready.is_empty()
                && let Some(&(_, free_at)) = cooling.front()
            {
                now = free_at; // nothing to run: skip ahead
            }
        }
        now
    }
}

/**
 * Tests: Go's cases from go/dsa/heap/task_scheduler_test.go, a check of both
 * versions against searching every schedule, and LeetCode's most tasks.
 */
#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    fn lcg(seed: u64) -> impl FnMut(u64) -> u64 {
        let mut state = seed;
        move |n| {
            state = state
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            (state >> 33) % n
        }
    }

    type Version = fn(Vec<char>, i32) -> i32;
    const VERSIONS: [(&str, Version); 2] = [
        ("heap", Solution::least_interval),
        ("claude", Solution::least_interval_claude),
    ];

    #[test]
    fn least_interval() {
        // same cases as Test_leastInterval in go/dsa/heap/task_scheduler_test.go
        let cases = [
            ("AAABBB", 2, 8),
            ("AAABBB", 0, 6),
            ("AAAAAABCDEFG", 2, 16),
            ("A", 5, 1),
            ("ABC", 2, 3),
            ("AAA", 2, 7),
            ("AAA", 0, 3),
            ("AABB", 2, 5),
        ];
        for (name, version) in VERSIONS {
            for (tasks, n, want) in cases {
                assert_eq!(
                    version(tasks.chars().collect(), n),
                    want,
                    "{name}: {tasks} n={n}"
                );
            }
        }
    }

    /// (tasks left per label, intervals until each may run again) → fewest intervals
    type Memo = HashMap<(Vec<i32>, Vec<i32>), i32>;

    /// Search every choice at every interval: a task off cooldown, or idling.
    /// Copied from rust/dsa/greedy/greedy.rs.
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
            let want = fewest_intervals(&mut left, &mut [0; 3], n, &mut HashMap::new());
            for (name, version) in VERSIONS {
                assert_eq!(version(tasks.clone(), n), want, "{name}: {tasks:?} n={n}");
            }
        }
    }

    #[test]
    fn least_interval_largest_inputs() {
        // LeetCode's 10⁴ tasks: one kind with cooldown 100, then every letter evenly
        for (name, version) in VERSIONS {
            assert_eq!(
                version(vec!['A'; 10_000], 100),
                10_000 + 9_999 * 100,
                "{name}"
            );
            let mixed: Vec<char> = "ABCDEFGHIJKLMNOPQRSTUVWXYZ".repeat(384).chars().collect();
            assert_eq!(version(mixed.clone(), 25), mixed.len() as i32, "{name}");
        }
    }
}
