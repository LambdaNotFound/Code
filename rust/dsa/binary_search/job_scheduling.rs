use std::iter::zip;

pub struct Solution;

impl Solution {
    /**
     * 1235. Maximum Profit in Job Scheduling
     *
     * Sort the jobs by end time. dp[i] is the best profit from the first i
     * jobs, so dp[0] = 0 covers having no earlier job:
     *
     * dp[i + 1] = max(dp[i], dp[number of jobs that end by jobs[i].start] + jobs[i].profit)
     *
     * top-down DFS needs start-time order, bottom-up DP needs end-time order.
     *
     * Time: O(n log n) Space: O(n)
     * translated from go/dsa/binary_search/job_scheduling.go
     */
    pub fn job_scheduling(start_time: Vec<i32>, end_time: Vec<i32>, profit: Vec<i32>) -> i32 {
        // (end, (start, profit)): tuples sort by their first field first
        let mut jobs: Vec<_> = zip(end_time, zip(start_time, profit)).collect();
        jobs.sort_unstable();

        let mut dp = vec![0; jobs.len() + 1];
        for (i, &(_, (start, profit))) in jobs.iter().enumerate() {
            let earlier = jobs[..i].partition_point(|&(end, _)| end <= start);
            dp[i + 1] = dp[i].max(dp[earlier] + profit);
        }
        dp[jobs.len()]
    }

    // Top-down: take this job and continue from the next one that starts at or
    // after its end, or skip it. The recursion goes one call deeper per job,
    // so a large input needs a large stack; use the version above for those.
    pub fn job_scheduling_top_down(
        start_time: Vec<i32>,
        end_time: Vec<i32>,
        profit: Vec<i32>,
    ) -> i32 {
        fn dfs(pos: usize, jobs: &[(i32, (i32, i32))], memo: &mut [Option<i32>]) -> i32 {
            let Some(&(_, (end, profit))) = jobs.get(pos) else {
                return 0; // no jobs left
            };
            if let Some(best) = memo[pos] {
                return best;
            }

            let next = jobs.partition_point(|&(start, _)| start < end);
            let include = profit + dfs(next, jobs, memo);
            let exclude = dfs(pos + 1, jobs, memo);
            *memo[pos].insert(include.max(exclude))
        }

        // (start, (end, profit)), sorted by start
        let mut jobs: Vec<_> = zip(start_time, zip(end_time, profit)).collect();
        jobs.sort_unstable();
        dfs(0, &jobs, &mut vec![None; jobs.len()])
    }
}

#[cfg(test)]
mod tests {
    use super::Solution;

    #[test]
    fn job_scheduling() {
        type Nums = &'static [i32];
        let cases: &[(Nums, Nums, Nums, i32)] = &[
            // same cases as Test_jobScheduling in
            // go/dsa/binary_search/job_scheduling_test.go
            (&[1, 2, 3, 3], &[3, 4, 5, 6], &[50, 10, 40, 70], 120),
            (
                &[1, 2, 3, 4, 6],
                &[3, 5, 10, 6, 9],
                &[20, 20, 100, 70, 60],
                150,
            ),
            (&[1, 1, 1], &[2, 3, 4], &[5, 6, 4], 6),
            (&[1], &[5], &[100], 100),
            (&[1, 3, 5], &[3, 5, 7], &[10, 20, 30], 60),
            (&[5, 1, 3], &[7, 3, 5], &[30, 10, 20], 60), // unsorted
            (&[1, 1, 1], &[4, 4, 4], &[10, 30, 20], 30),
        ];
        for &(start, end, profit, want) in cases {
            let got = Solution::job_scheduling(start.to_vec(), end.to_vec(), profit.to_vec());
            assert_eq!(got, want, "{start:?}, {end:?}");
            let got =
                Solution::job_scheduling_top_down(start.to_vec(), end.to_vec(), profit.to_vec());
            assert_eq!(got, want, "top-down: {start:?}, {end:?}");
        }
    }

    #[test]
    fn job_scheduling_largest_input() {
        let n = 50_000; // back to back, so every job is taken
        let (start, end) = ((0..n).collect(), (1..=n).collect());
        assert_eq!(Solution::job_scheduling(start, end, vec![1; n as usize]), n);
    }
}
