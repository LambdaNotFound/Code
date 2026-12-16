// Package slidingwindow holds the two-index window over an array or string:
// right always advances, left advances only to restore the window's
// condition, so each index enters and leaves once: O(n). It needs a
// condition that stays true when the window shrinks (or when it grows), so
// negative numbers in a sum break it; see prefix_sum and mono_queue. Lines
// marked SLOT change from problem to problem.
package slidingwindow

// LongestKDistinct returns the longest substring with at most k distinct
// bytes. The longest-window shape: extend, shrink while invalid, then
// record. 340, 159, 3 (no repeats: shrink while count[s[right]] > 1), 424,
// 1004, 904.
func LongestKDistinct(s string, k int) int {
	var count [256]int
	distinct, best, left := 0, 0, 0
	for right := range len(s) {
		if count[s[right]] == 0 {
			distinct++
		}
		count[s[right]]++
		for distinct > k { // SLOT: window invalid
			count[s[left]]--
			if count[s[left]] == 0 {
				distinct--
			}
			left++
		}
		best = max(best, right-left+1) // longest: record after shrinking
	}
	return best
}

// MinSubArrayLen returns the length of the shortest subarray with sum at
// least target, or 0; all numbers are positive. The shortest-window shape:
// extend, then record and shrink while still valid. 209, 1234.
func MinSubArrayLen(target int, nums []int) int {
	best, sum, left := len(nums)+1, 0, 0
	for right, x := range nums {
		sum += x
		for sum >= target { // SLOT: window valid
			best = min(best, right-left+1) // shortest: record while shrinking
			sum -= nums[left]
			left++
		}
	}
	if best > len(nums) {
		return 0
	}
	return best
}

// MinWindow returns the shortest substring of s containing every byte of t
// with multiplicity, or "". need[c] counts how many more c the window
// needs (negative means surplus); missing counts the bytes still owed, so
// validity is one comparison. 76, 727, 30.
func MinWindow(s, t string) string {
	var need [128]int
	for i := range len(t) {
		need[t[i]]++
	}
	missing := len(t)
	start, best, left := 0, len(s)+1, 0
	for right := range len(s) {
		if need[s[right]] > 0 {
			missing--
		}
		need[s[right]]--
		for missing == 0 {
			if right-left+1 < best {
				start, best = left, right-left+1
			}
			need[s[left]]++
			if need[s[left]] > 0 { // gave up a byte the window needed
				missing++
			}
			left++
		}
	}
	if best > len(s) {
		return ""
	}
	return s[start : start+best]
}

// FindAnagrams returns every start index of an anagram of p in s. The
// fixed-size window: add the byte entering, drop the one leaving len(p)
// back. Go arrays compare with ==, so checking the window is one
// expression. 438, 567, 30.
func FindAnagrams(s, p string) []int {
	var want, window [26]int
	for i := range len(p) {
		want[p[i]-'a']++
	}
	var out []int
	for i := range len(s) {
		window[s[i]-'a']++
		if i >= len(p) {
			window[s[i-len(p)]-'a']--
		}
		if window == want { // SLOT: what a full window must satisfy
			out = append(out, i-len(p)+1)
		}
	}
	return out
}
