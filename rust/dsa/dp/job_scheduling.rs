//! LeetCode DP problems: maximum profit in job scheduling

use std::collections::HashMap;

pub struct Solution;

impl Solution {
    /**
     * 1235. Maximum Profit in Job Scheduling
     *
     * We have n jobs, where every job is scheduled to be done from startTime[i] to endTime[i],
     * obtaining a profit of profit[i].
     *
     * You're given the startTime, endTime and profit arrays, return the maximum profit you can take
     * such that there are no two jobs in the subset with overlapping time range.
     *
     * Sort the jobs by start time. dp[i] is the most profit from jobs i.. onward:
     * skip job i (dp[i+1]), or take it and continue at the first job that starts
     * when it ends or later, which partition_point finds by binary search.
     *
     * 1. DP, bottom-up approach
     * 2. DFS w/ memo, top-down approach
     *
     * Time: O(n log n)
     * Space: O(n)
     * translated from go/dsa/dp/job_scheduling.go
     */
    pub fn job_scheduling(start_time: Vec<i32>, end_time: Vec<i32>, profit: Vec<i32>) -> i32 {
        let jobs = Self::sorted_jobs(&start_time, &end_time, &profit);
        let mut dp = vec![0; jobs.len() + 1]; // dp[jobs.len()] = 0: no jobs left
        for i in (0..jobs.len()).rev() {
            let (_, end, gain) = jobs[i];
            dp[i] = (gain + dp[Self::next_job(&jobs, i, end)]).max(dp[i + 1]);
        }
        dp[0]
    }

    /// The jobs as (start, end, profit), sorted by start time.
    fn sorted_jobs(start_time: &[i32], end_time: &[i32], profit: &[i32]) -> Vec<(i32, i32, i32)> {
        let mut jobs: Vec<(i32, i32, i32)> = (0..start_time.len())
            .map(|i| (start_time[i], end_time[i], profit[i]))
            .collect();
        jobs.sort_unstable();
        jobs
    }

    /// The first job after i that starts at end or later, or jobs.len().
    fn next_job(jobs: &[(i32, i32, i32)], i: usize, end: i32) -> usize {
        i + 1 + jobs[i + 1..].partition_point(|&(start, _, _)| start < end)
    }

    // job_scheduling_memoization: the same choice top-down, take job pos or
    // skip it, with each position's best cached. Skipping nests one call
    // deeper per job: measured in a debug build on a test thread's 2 MiB
    // stack, 10,000 back-to-back jobs fit and 20,000 overflow it, where
    // LeetCode allows 5 × 10⁴. The table above has no such limit.
    // Time: O(n log n)
    // Space: O(n) for the cache and the recursion
    pub fn job_scheduling_memoization(
        start_time: Vec<i32>,
        end_time: Vec<i32>,
        profit: Vec<i32>,
    ) -> i32 {
        fn best(jobs: &[(i32, i32, i32)], pos: usize, memo: &mut HashMap<usize, i32>) -> i32 {
            if pos == jobs.len() {
                return 0;
            }
            if let Some(&known) = memo.get(&pos) {
                return known;
            }
            let (_, end, gain) = jobs[pos];
            let take = gain + best(jobs, Solution::next_job(jobs, pos, end), memo);
            let result = take.max(best(jobs, pos + 1, memo));
            memo.insert(pos, result);
            result
        }

        let jobs = Self::sorted_jobs(&start_time, &end_time, &profit);
        best(&jobs, 0, &mut HashMap::new())
    }
}

/**
 * Tests: Go's cases from go/dsa/dp/job_scheduling_test.go, run on both
 * versions, plus a brute-force check and LeetCode's most jobs.
 */
#[cfg(test)]
mod tests {
    use super::*;

    type Schedule = fn(Vec<i32>, Vec<i32>, Vec<i32>) -> i32;
    const VERSIONS: [(&str, Schedule); 2] = [
        ("tabulation", Solution::job_scheduling),
        ("memoization", Solution::job_scheduling_memoization),
    ];

    #[test]
    fn job_scheduling() {
        // same cases as Test_jobScheduling in go/dsa/dp/job_scheduling_test.go
        type Case = (&'static [i32], &'static [i32], &'static [i32], i32);
        let cases: [Case; 6] = [
            (&[1, 2, 3, 3], &[3, 4, 5, 6], &[50, 10, 40, 70], 120),
            (
                &[1, 2, 3, 4, 6],
                &[3, 5, 10, 6, 9],
                &[20, 20, 100, 70, 60],
                150,
            ),
            (&[1, 1, 1], &[2, 3, 4], &[5, 6, 4], 6),
            (&[5], &[10], &[42], 42),
            (&[1, 3, 5], &[3, 5, 7], &[10, 20, 30], 60), // back to back: take all
            (&[1, 1, 1], &[10, 10, 10], &[5, 15, 8], 15),
        ];
        for (name, schedule) in VERSIONS {
            for (start, end, profit, want) in cases {
                assert_eq!(
                    schedule(start.to_vec(), end.to_vec(), profit.to_vec()),
                    want,
                    "{name}: {start:?}"
                );
            }
        }
    }

    #[test]
    fn job_scheduling_matches_brute_force() {
        // every set of jobs with no two overlapping; a job may start as another ends
        let mut state: u64 = 1235;
        let mut next = |n: u64| {
            state = state
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            (state >> 33) % n
        };
        for _ in 0..200 {
            let n = 1 + next(9) as usize;
            let start: Vec<i32> = (0..n).map(|_| 1 + next(10) as i32).collect();
            let end: Vec<i32> = start.iter().map(|&s| s + 1 + next(5) as i32).collect();
            let profit: Vec<i32> = (0..n).map(|_| 1 + next(20) as i32).collect();
            let mut want = 0;
            for chosen in 0u32..1 << n {
                let picked: Vec<usize> = (0..n).filter(|&i| chosen >> i & 1 == 1).collect();
                let apart = picked.iter().all(|&i| {
                    picked
                        .iter()
                        .all(|&j| i == j || end[i] <= start[j] || end[j] <= start[i])
                });
                if apart {
                    want = want.max(picked.iter().map(|&i| profit[i]).sum());
                }
            }
            for (name, schedule) in VERSIONS {
                assert_eq!(
                    schedule(start.clone(), end.clone(), profit.clone()),
                    want,
                    "{name}: {start:?} {end:?} {profit:?}"
                );
            }
        }
    }

    #[test]
    fn job_scheduling_largest_input() {
        // LeetCode's most jobs, 5 × 10⁴: back-to-back jobs of profit 1 beat one
        // long job that overlaps them all
        let n = 50_000;
        let mut start: Vec<i32> = (1..n).collect();
        let mut end: Vec<i32> = (2..=n).collect();
        let mut profit = vec![1; n as usize - 1];
        start.push(1);
        end.push(n + 1);
        profit.push(n - 2);
        assert_eq!(Solution::job_scheduling(start, end, profit), n - 1);
    }

    #[test]
    fn job_scheduling_memoization_depth() {
        // half the 10,000 back-to-back jobs measured to fit, since frame sizes
        // vary by platform
        let n = 5_000;
        assert_eq!(
            Solution::job_scheduling_memoization(
                (0..n).collect(),
                (1..=n).collect(),
                vec![1; n as usize]
            ),
            n
        );
    }
}
