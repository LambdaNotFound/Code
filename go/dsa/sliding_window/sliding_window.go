package slidingwindow

import (
	"math"
	"sort"
	"strconv"
)

/**
 * Sliding Window
 *
 * 1). Fixed-size window
 *
 * 2). Variable-size window (expand + shrink)
 *
 * 3). Anagram / frequency counter windows
 */

/**
 * 3. Longest Substring Without Repeating Characters
 *
 * Find the length of the longest substring of s with no repeated
 * character.
 *
 * Grow the window [left, right] one character at a time, counting each
 * character in freq. When the new character's count reaches 2, move left
 * past its earlier copy: the window is repeat-free again, and any longer
 * window ending at right would hold the repeat.
 *
 * Time: O(n), each pointer moves forward only
 * Space: O(1) — bounded by alphabet size, not input length
 */
func lengthOfLongestSubstring(s string) int {
	freq := make(map[byte]int)
	maxLen := 0
	for left, right := 0, 0; right < len(s); right++ {
		char := s[right]
		freq[char]++
		for freq[char] > 1 {
			freq[s[left]]--
			left++
		}

		maxLen = max(maxLen, right-left+1)
	}
	return maxLen
}

// lengthOfLongestSubstringRune handles multi-byte Unicode characters correctly
// by operating on runes instead of bytes.
func lengthOfLongestSubstringRune(s string) int {
	freq := make(map[rune]int)
	runes := []rune(s)
	maxLen := 0
	for left, right := 0, 0; right < len(runes); right++ {
		char := runes[right]
		freq[char]++
		for freq[char] > 1 {
			freq[runes[left]]--
			left++
		}
		maxLen = max(maxLen, right-left+1)
	}
	return maxLen
}

/**
 * 76. Minimum Window Substring
 *
 * Return the shortest substring of s that contains every character of t,
 * duplicates included, or "" if there is none.
 *
 * freqMap[c] counts the copies of c the window still needs; it goes below
 * zero for surplus copies and for characters t doesn't have. needed is
 * the total still missing. Grow right; once needed is 0, drop surplus
 * from the left, record the window, then drop one required character so
 * the window falls short again, and keep growing.
 *
 * Time: O(n + m) where n = len(s) and m = len(t)
 * Space: O(1), one count per character of the alphabet
 */
func minWindow(s string, t string) string {
	freqMap := make(map[byte]int)
	for i := range t {
		freqMap[t[i]]++
	}

	res, minLen, needed := "", math.MaxInt, len(t)
	for left, right := 0, 0; right < len(s); right++ {
		freqMap[s[right]]--
		if freqMap[s[right]] >= 0 {
			needed--
		}
		for needed == 0 {
			// shrink past non-required chars first
			for freqMap[s[left]] < 0 {
				freqMap[s[left]]++
				left++
			}
			// now s[left] is a required char — record window
			if right-left+1 < minLen {
				minLen = right - left + 1
				res = s[left : left+minLen]
			}
			// invalidate window by removing s[left]
			freqMap[s[left]]++
			needed++
			left++
		}
	}
	return res
}

/**
 * 424. Longest Repeating Character Replacement
 *
 * You are given a string s and an integer k. You can choose any character of the string and
 * change it to any other uppercase English character. You can perform this operation at most k times.
 *
 * Return the length of the longest substring of one repeated letter you
 * can get.
 *
 * Input:  "AABABBA", 1,
 * Output: 4
 *
 * A window is valid when its length minus its most frequent letter's
 * count is at most k. The window never shrinks: when it turns invalid it
 * slides one step right, keeping its length, since only a longer valid
 * window can beat the best so far. So maxFreq never has to come down: a
 * stale maxFreq only keeps the window at a length already reached, and
 * growing past it takes a letter count above the old maxFreq.
 *
 * Time: O(n)
 * Space: O(1), 26 counts
 */
func characterReplacement(s string, k int) int {
	freq := [26]int{}
	maxFreq, maxLen := 0, 0
	left := 0
	for right := 0; right < len(s); right++ {
		freq[s[right]-'A']++
		maxFreq = max(maxFreq, freq[s[right]-'A'])

		// window is invalid: shrink by exactly one step
		if right-left+1 > k+maxFreq {
			freq[s[left]-'A']--
			left++
		}

		maxLen = max(maxLen, right-left+1)
	}
	return maxLen
}

/**
 * 438. Find All Anagrams in a String
 *
 * Given two strings s and p, return an array of all the start
 * indices of p's anagrams in s.
 *
 * freqMap counts the characters of p the window hasn't used. Add
 * s[right]; if that overdraws its count, drop characters from the left
 * until it doesn't, so the window is always part of an anagram of p. A
 * window as long as p is then a whole anagram: record its start and drop
 * its first character.
 *
 * Time: O(n + m) where n = len(s) and m = len(p)
 * Space: O(1), one count per character of the alphabet
 */
func findAnagrams(s string, p string) []int {
	freqMap := make(map[byte]int)
	for i := range p {
		freqMap[p[i]]++ // tracks char within the window
	}

	res := []int{}
	for left, right := 0, 0; right < len(s); right++ {
		freqMap[s[right]]--
		// shrink until window is valid again
		for freqMap[s[right]] < 0 {
			freqMap[s[left]]++
			left++
		}
		if right-left+1 == len(p) {
			res = append(res, left)
			freqMap[s[left]]++
			left++
		}
	}
	return res
}

/**
 * 209. Minimum Size Subarray Sum
 *
 * Return the minimal length of a subarray of the positive nums whose sum
 * is at least target, or 0 if there is none.
 *
 * Every number is positive, so growing the window only raises its sum and
 * shrinking only lowers it. Grow right; while the sum reaches target,
 * record the length and shrink from the left.
 *
 * Time: O(n), each pointer moves forward only
 * Space: O(1)
 */
func minSubArrayLen(target int, nums []int) int {
	minLen, sum := math.MaxInt32, 0
	for left, right := 0, 0; right < len(nums); right++ {
		sum += nums[right]

		for sum >= target {
			minLen = min(minLen, right-left+1)

			sum -= nums[left]
			left += 1
		}
	}

	if minLen == math.MaxInt32 {
		return 0
	}
	return minLen
}

/**
 * 2933. High-Access Employees
 *
 * An employee is high-access if they used the system three or more times
 * within one hour; times exactly an hour apart don't count. Return them in
 * any order. Times are "HHMM" strings within one day.
 *
 * Input: access_times = [["a","0549"],["b","0457"],["a","0532"],["a","0621"],["b","0540"]]
 * Output: ["a"]
 * Explanation: "a" has three access times in the one-hour period of [05:32, 06:31] which are 05:32, 05:49, and 06:21.
 * But "b" does not have more than two access times at all.
 * So the answer is ["a"].
 *
 * Sort each employee's times: three accesses fit in an hour exactly when
 * some window of three sorted times, times[i+2] - times[i], spans under an
 * hour. As HHMM integers, under an hour is a difference below 100: within
 * one hour both differences are the minutes; an hour later, both tests
 * hold exactly when the minutes went down; two hours or more, neither does.
 *
 * Time: O(n log n) for the sorts
 * Space: O(n)
 */
func findHighAccessEmployees(accessTimes [][]string) []string {
	// group and parse access times by employee name
	timesByEmployee := make(map[string][]int)
	for _, entry := range accessTimes {
		name := entry[0]
		timeVal, _ := strconv.Atoi(entry[1])
		timesByEmployee[name] = append(timesByEmployee[name], timeVal)
	}

	highAccess := make([]string, 0)
	for name, times := range timesByEmployee {
		if len(times) < 3 {
			continue
		}
		sort.Ints(times)

		// sliding window of size 3 — check if 3 accesses fit within 1 hour
		// HHMM format: difference < 100 means within same hour window
		for i := 0; i+2 < len(times); i++ {
			if times[i+2]-times[i] < 100 {
				highAccess = append(highAccess, name)
				break
			}
		}
	}

	return highAccess
}

/**
 * 219. Contains Duplicate II
 *
 * Return whether two equal values sit at most k positions apart.
 *
 * Remember where each value was last seen: of the earlier copies, only
 * the nearest can be within k.
 *
 * Time: O(n)
 * Space: O(n) for lastSeenAt
 */
func containsNearbyDuplicate(nums []int, k int) bool {
	lastSeenAt := make(map[int]int)
	for i, num := range nums {
		if lastIdx, found := lastSeenAt[num]; found && i-lastIdx <= k {
			return true
		}
		lastSeenAt[num] = i
	}
	return false
}

/**
 * 1004. Max Consecutive Ones III
 *
 * Given a binary array nums and an integer k, return the longest run of
 * 1s possible after flipping at most k 0s.
 *
 * Input: nums = [1,1,1,0,0,0,1,1,1,1,0], k = 2
 * Output: 6
 *
 * count is the flips the window has left. As in 424, the window never
 * shrinks: when a 0 overdraws count, the window slides one step right,
 * taking back left's flip if left was a 0, so its length stays the best
 * found so far.
 *
 * Time: O(n)
 * Space: O(1)
 */
func longestOnes(nums []int, k int) int {
	left, maxLen := 0, 0
	count := k
	for right := range len(nums) {
		if nums[right] == 0 {
			count--
		}
		if count < 0 {
			if nums[left] == 0 {
				count++
			}
			left++
		}
		maxLen = max(maxLen, right-left+1)
	}
	return maxLen
}
