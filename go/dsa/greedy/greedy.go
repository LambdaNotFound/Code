package greedy

import (
	"sort"
)

/**
 * Math/Greedy Tricks
 */

/**
 * 55. Jump Game
 *
 * Each element is the longest jump from its index; return whether the last
 * index can be reached from the first.
 *
 * The reachable indices always form a prefix, so one number, the end of that
 * prefix, stands for all of them: index i is reachable while
 * i <= reachablePosition, and it stretches the prefix to i + nums[i].
 * dp/jump_game.go has the table version.
 *
 * Time: O(n)
 * Space: O(1)
 */
func canJump(nums []int) bool {
	reachablePosition := 0
	for i := 0; i < len(nums); i++ {
		if i > reachablePosition {
			return false
		}
		if i+nums[i] > reachablePosition {
			reachablePosition = i + nums[i]
		}
	}
	return true
}

/**
 * 45. Jump Game II
 *
 * Return the fewest jumps to reach the last index; it is always reachable.
 *
 * BFS by levels without a queue: curJump ends the stretch of indices reachable
 * with `jumps` jumps, and farthestJump the stretch reachable with one more.
 * Reaching curJump finishes a level, so the next jump extends the reach to
 * farthestJump. dp/jump_game.go has the O(n²) table version.
 *
 * Time: O(n)
 * Space: O(1)
 */
func jump(nums []int) int {
	curJump, farthestJump, jumps := 0, 0, 0
	for i := 0; i < len(nums)-1; i++ {
		// push index of furthest jump during current iteration
		if i+nums[i] > farthestJump {
			farthestJump = i + nums[i]
		}

		// if current iteration is ended - setup the next one
		if i == curJump {
			jumps, curJump = jumps+1, farthestJump

			if curJump >= len(nums)-1 {
				return jumps
			}
		}
	}

	return 0 // a single index: already at the end
}

/**
 * Scheduling & Intervals
 */

/**
 * 134. Gas Station
 * Given two integer arrays gas and cost, return the starting gas station's index
 * if you can travel around the circuit once in the clockwise direction,
 * otherwise return -1
 *
 * If the total gas covers the total cost, some start works. Going round from
 * start, if the tank goes negative at station i, no station from start to i
 * can be the start either: each arrives at i with no more gas than start
 * did, since start reached it with a tank of at least 0. So the next
 * candidate is i + 1, and one pass finds the start.
 *
 * Time: O(n)
 * Space: O(1)
 */
func canCompleteCircuit(gas []int, cost []int) int {
	totalTank, currTank, start := 0, 0, 0

	for i := 0; i < len(gas); i++ {
		diff := gas[i] - cost[i]
		totalTank += diff
		currTank += diff

		// currTank < 0 means we can't reach i+1 from start
		// so start fresh from i+1
		if currTank < 0 {
			start = i + 1
			currTank = 0
		}
	}

	// if total gas < total cost, no solution exists
	if totalTank < 0 {
		return -1
	}
	return start
}

// canCompleteCircuitNaive: try every start and drive round until the tank
// goes negative. For comparison: LeetCode's 10⁵ stations make it 10¹⁰ steps.
// Time: O(n²)
// Space: O(1)
func canCompleteCircuitNaive(gas []int, cost []int) int {
	n := len(gas)

	for start := 0; start < n; start++ {
		tank := 0
		completed := 0

		for completed < n {
			i := (start + completed) % n
			tank += gas[i] - cost[i]
			if tank < 0 {
				break // can't continue from this start
			}
			completed++
		}

		if completed == n {
			return start
		}
	}

	return -1
}

/**
 * 1024. Video Stitching
 *
 * Return the minimum number of clips needed so that we can cut the clips into segments that cover the entire sporting event [0, time]. If the task is impossible, return -1.
 *
 * Sort the clips by start. Each round takes, among the clips that start by
 * the end covered so far, the one that reaches farthest: 45's greedy, with
 * clips as the jumps.
 *
 * [currStart             currEnd]
 *  i:               <-     ->
 *  j:                 <-            ->
 *  k:                 <-                   ->
 *
 *  next, need to expand                   <-     ->
 *
 * Time: O(n log n) for the sort
 * Space: O(1) beyond the sort
 */
func videoStitching(clips [][]int, time int) int {
	sort.Slice(clips, func(i, j int) bool {
		return clips[i][0] < clips[j][0]
	})
	if len(clips) == 0 || clips[0][0] != 0 {
		return -1
	}

	currEnd, farthestReach := 0, 0
	clipIdx, clipCount := 0, 0
	for currEnd < time {
		for clipIdx < len(clips) && clips[clipIdx][0] <= currEnd { // overlapping intervals
			farthestReach = max(farthestReach, clips[clipIdx][1])
			clipIdx++
		}

		if farthestReach == currEnd {
			return -1
		}
		clipCount++
		currEnd = farthestReach
	}

	return clipCount
}

// videoStitchingWithinRange: a variant, not a LeetCode problem, that covers
// [timeRange[0], timeRange[1]] instead of [0, time]. Clips that end before
// the range starts never stretch the reach, so they drop out on their own.
// Time: O(n log n) for the sort
// Space: O(1) beyond the sort
func videoStitchingWithinRange(clips [][]int, timeRange []int) int {
	rangeStart, rangeEnd := timeRange[0], timeRange[1]
	sort.Slice(clips, func(i, j int) bool {
		return clips[i][0] < clips[j][0]
	})
	if len(clips) == 0 || clips[0][0] > rangeStart {
		return -1
	}

	currEnd, farthestReach := rangeStart, rangeStart // skip intervals before start time
	clipIdx, clipCount := 0, 0
	for currEnd < rangeEnd {
		for clipIdx < len(clips) && clips[clipIdx][0] <= currEnd {
			farthestReach = max(farthestReach, clips[clipIdx][1])
			clipIdx++
		}

		if farthestReach == currEnd {
			return -1
		}
		clipCount++
		currEnd = farthestReach
	}

	return clipCount
}

// videoStitchingJumpGame: 45's jump game without the sort. maxEnd[t] is the
// farthest any clip starting at t reaches, the longest jump from t; then
// jumps are counted across [0, time] level by level, as in 45.
// Time: O(n + time)
// Space: O(time)
func videoStitchingJumpGame(clips [][]int, time int) int {
	maxEnd := make([]int, time+1)
	for _, clip := range clips {
		if clip[0] <= time {
			maxEnd[clip[0]] = max(maxEnd[clip[0]], clip[1])
		}
	}

	currEnd, farthestReach, clipCount := 0, 0, 0
	for i := 0; i < time; i++ {
		farthestReach = max(farthestReach, maxEnd[i])
		if i == currEnd {
			if farthestReach == currEnd {
				return -1
			}
			clipCount++
			currEnd = farthestReach
		}
	}
	return clipCount
}

/**
 * Tasks / Allocation
 */

/**
 * 621. Task Scheduler
 *
 * Given CPU tasks as capital letters and a cooldown n, return the fewest
 * intervals that run them all, but there's a constraint: there has to be a
 * gap of at least n intervals between two tasks with the same label. The CPU
 * may sit idle.
 *
 * The most frequent task sets a frame: maxFreq - 1 parts of n + 1 slots, each
 * opened by it, then a last run of the maxFreqCount tasks that share the top
 * frequency. The other tasks fill the idle slots; when they outnumber the
 * slots, no slot needs to stay idle and the answer is len(tasks).
 *
 * Time: O(len(tasks))
 * Space: O(1), one counter per letter
 */
func leastInterval(tasks []byte, n int) int {
	var counts [26]int
	maxFreq := 0
	for _, task := range tasks {
		counts[task-'A']++
		maxFreq = max(maxFreq, counts[task-'A'])
	}

	maxFreqCount := 0
	// if there are tasks with equal freq, then time increases
	for _, count := range counts {
		if count == maxFreq {
			maxFreqCount++
		}
	}

	partCount := maxFreq - 1
	partLength := n - (maxFreqCount - 1) // idle slots in each part
	emptySlots := partCount * partLength
	availableTasks := len(tasks) - maxFreq*maxFreqCount
	idles := max(0, emptySlots-availableTasks)

	return len(tasks) + idles
}
