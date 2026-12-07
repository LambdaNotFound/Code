package dp

import "sort"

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
 * when it ends or later, which a binary search finds.
 *
 * 1. DP, bottom-up approach
 * 2. DFS w/ memo, top-down approach
 *
 * Time: O(n log n)
 * Space: O(n)
 */
type job struct {
	start, end, profit int
}

// sortedJobs zips the three arrays into jobs sorted by start time.
func sortedJobs(startTime []int, endTime []int, profit []int) []job {
	jobs := make([]job, len(startTime))
	for i := range startTime {
		jobs[i] = job{startTime[i], endTime[i], profit[i]}
	}
	sort.Slice(jobs, func(i, j int) bool { return jobs[i].start < jobs[j].start })
	return jobs
}

// nextJob is the first job after i that starts when job i ends or later, or
// len(jobs) if there is none.
func nextJob(jobs []job, i int) int {
	return i + 1 + sort.Search(len(jobs)-i-1, func(k int) bool {
		return jobs[i+1+k].start >= jobs[i].end
	})
}

func jobScheduling(startTime []int, endTime []int, profit []int) int {
	jobs := sortedJobs(startTime, endTime, profit)
	dp := make([]int, len(jobs)+1) // dp[len(jobs)] = 0: no jobs left
	for i := len(jobs) - 1; i >= 0; i-- {
		take := jobs[i].profit + dp[nextJob(jobs, i)]
		dp[i] = max(take, dp[i+1])
	}
	return dp[0]
}

// jobSchedulingMemoization: the same choice top-down, take job pos or skip it,
// with each position's best cached.
// Time: O(n log n)
// Space: O(n) for the cache and the recursion
func jobSchedulingMemoization(startTime []int, endTime []int, profit []int) int {
	jobs := sortedJobs(startTime, endTime, profit)
	memo := make(map[int]int)
	var dfs func(int) int
	dfs = func(pos int) int {
		if pos == len(jobs) { // base condition
			return 0
		}

		if ans, ok := memo[pos]; ok { // memoization
			return ans
		}

		take := jobs[pos].profit + dfs(nextJob(jobs, pos))
		skip := dfs(pos + 1)
		memo[pos] = max(take, skip)
		return memo[pos]
	}

	return dfs(0)
}
