package slidingwindow

import (
	"fmt"
	"math/rand"
	"slices"
	"sort"
	"strings"
	"testing"

	"github.com/stretchr/testify/assert"
)

func Test_lengthOfLongestSubstring(t *testing.T) {
	asciiCases := []struct {
		name     string
		str      string
		expected int
	}{
		{"case 1", "abcabcbb", 3},
		{"case 2", "bbbbb", 1},
		{"case 3", "pwwkew", 3},
		{"case 4", "abc!@#abc", 6},
		{"empty", "", 0},
	}

	for _, tc := range asciiCases {
		t.Run(tc.name, func(t *testing.T) {
			// byte-based version — correct for ASCII input
			assert.Equal(t, tc.expected, lengthOfLongestSubstring(tc.str))
		})
	}
}

func Test_lengthOfLongestSubstringRune(t *testing.T) {
	testCases := []struct {
		name     string
		str      string
		expected int
	}{
		{"case 1", "abcabcbb", 3},
		{"case 2", "bbbbb", 1},
		{"case 3", "pwwkew", 3},
		{"case 4", "abc!@#abc", 6},
		{"unicode", "你好世界", 4}, // multi-byte chars — rune version handles correctly
	}

	for _, tc := range testCases {
		t.Run(tc.name, func(t *testing.T) {
			assert.Equal(t, tc.expected, lengthOfLongestSubstringRune(tc.str))
		})
	}
}

func Test_minWindow(t *testing.T) {
	testCases := []struct {
		name     string
		s        string
		t        string
		expected string
	}{
		{
			"case 1",
			"ADOBECODEBANC",
			"ABC",
			"BANC",
		},
		{
			"case 2",
			"a",
			"a",
			"a",
		},
		{
			"case 3",
			"a",
			"aa",
			"",
		},
		{
			"duplicates_in_t",
			"ABCDE",
			"AA",
			"",
		},
		{
			"t_longer",
			"AB",
			"ABC",
			"",
		},
	}

	for _, tc := range testCases {
		t.Run(tc.name, func(t *testing.T) {
			result := minWindow(tc.s, tc.t)
			assert.Equal(t, tc.expected, result)
		})
	}
}

func Test_minSubArrayLen(t *testing.T) {
	testCases := []struct {
		name     string
		target   int
		nums     []int
		expected int
	}{
		{
			"leetcode_example1",
			7,
			[]int{2, 3, 1, 2, 4, 3},
			2,
		},
		{
			"leetcode_example2",
			4,
			[]int{1, 4, 4},
			1,
		},
		{
			"leetcode_example3",
			11,
			[]int{1, 1, 1, 1, 1, 1, 1, 1},
			0,
		},
	}

	for _, tc := range testCases {
		t.Run(tc.name, func(t *testing.T) {
			result := minSubArrayLen(tc.target, tc.nums)
			assert.Equal(t, tc.expected, result)
		})
	}
}

func Test_lengthOfLongestSubstringKDistinct(t *testing.T) {
	testCases := []struct {
		name     string
		s        string
		k        int
		expected int
	}{
		{name: "basic_eceba", s: "eceba", k: 2, expected: 3}, // "ece"
		{name: "basic_double_a", s: "aa", k: 1, expected: 2}, // "aa"
		{name: "single_char_k1", s: "a", k: 1, expected: 1},  // single char
		{name: "single_char_k2", s: "a", k: 2, expected: 1},  // still just 1 char

		// Edge cases
		{name: "empty_string", s: "", k: 2, expected: 0},              // empty string
		{name: "k_zero", s: "abc", k: 0, expected: 0},                 // k=0 means no substring
		{name: "k_greater_than_unique", s: "abc", k: 10, expected: 3}, // k > unique chars → whole string

		// Repeated patterns
		{name: "repeated_pattern", s: "abcadcacacaca", k: 3, expected: 11}, // "cadcacacaca"
		{name: "abaccc", s: "abaccc", k: 2, expected: 4},                   // "accc"

		// Larger repetition
		{name: "long_repetition", s: "aaaaabbbbbccccc", k: 2, expected: 10}, // "aaaaabbbbb"
		{name: "abcabcabc", s: "abcabcabc", k: 2, expected: 2},              // any "ab" or "bc"

		// Long alternating
		{name: "long_alternating", s: "abababababab", k: 2, expected: 12}, // whole string
	}

	for _, tc := range testCases {
		t.Run(tc.name, func(t *testing.T) {
			result := lengthOfLongestSubstringKDistinct(tc.s, tc.k)
			assert.Equal(t, tc.expected, result)
		})
	}
}

func Test_findAnagrams(t *testing.T) {
	testCases := []struct {
		name     string
		s        string
		p        string
		expected []int
	}{
		{
			"case 1",
			"cbaebabacd",
			"abc",
			[]int{0, 6},
		},
		{
			"case 2",
			"abab",
			"ab",
			[]int{0, 1, 2},
		},
		{
			"no_match",
			"af",
			"be",
			[]int{},
		},
		{
			"p_longer_than_s",
			"ab",
			"abc",
			[]int{},
		},
		{
			"whole_string_match",
			"abc",
			"bca",
			[]int{0},
		},
	}

	for _, tc := range testCases {
		t.Run(tc.name, func(t *testing.T) {
			result := findAnagrams(tc.s, tc.p)
			assert.Equal(t, tc.expected, result)
		})
	}
}

func Test_characterReplacement(t *testing.T) {
	testCases := []struct {
		name     string
		s        string
		k        int
		expected int
	}{
		{"case 1", "ABAB", 2, 4},
		{"case 2", "AABABBA", 1, 4},
		{"all_same", "AAAA", 0, 4},
		{"k_zero", "ABCD", 0, 1},
		{"single_char", "A", 1, 1},
		{"whole_string", "ABCD", 4, 4},
	}

	for _, tc := range testCases {
		t.Run(tc.name, func(t *testing.T) {
			result := characterReplacement(tc.s, tc.k)
			assert.Equal(t, tc.expected, result)
		})
	}
}

func Test_containsNearbyDuplicate(t *testing.T) {
	testCases := []struct {
		name     string
		nums     []int
		k        int
		expected bool
	}{
		{"leetcode_example1", []int{1, 2, 3, 1}, 3, true},
		{"leetcode_example2", []int{1, 0, 1, 1}, 1, true},
		{"leetcode_example3", []int{1, 2, 3, 1, 2, 3}, 2, false},
		{"empty", []int{}, 1, false},
		{"single_element", []int{1}, 0, false},
		{"k_zero_no_duplicate", []int{1, 1}, 0, false},
		{"window_exact_k", []int{1, 2, 1}, 2, true},
		{"window_just_outside_k", []int{1, 2, 3, 1}, 2, false},
	}

	for _, tc := range testCases {
		t.Run(tc.name, func(t *testing.T) {
			assert.Equal(t, tc.expected, containsNearbyDuplicate(tc.nums, tc.k))
		})
	}
}

func Test_findHighAccessEmployees(t *testing.T) {
	testCases := []struct {
		name        string
		accessTimes [][]string
		expected    []string
	}{
		{
			"leetcode_example",
			[][]string{{"a", "0549"}, {"b", "0457"}, {"a", "0532"}, {"a", "0621"}, {"b", "0540"}},
			[]string{"a"},
		},
		{
			"no_high_access",
			[][]string{{"a", "0800"}, {"a", "1400"}, {"a", "2000"}},
			[]string{},
		},
		{
			"boundary_exactly_one_hour",
			[][]string{{"a", "0100"}, {"a", "0159"}, {"a", "0200"}},
			[]string{},
		},
		{
			"boundary_within_one_hour",
			[][]string{{"a", "0100"}, {"a", "0159"}, {"a", "0159"}},
			[]string{"a"},
		},
		{
			"multiple_high_access",
			[][]string{{"a", "0100"}, {"a", "0110"}, {"a", "0120"}, {"b", "0200"}, {"b", "0210"}, {"b", "0220"}},
			[]string{"a", "b"},
		},
		{
			"fewer_than_3_accesses",
			[][]string{{"a", "0100"}, {"a", "0110"}},
			[]string{},
		},
	}

	for _, tc := range testCases {
		t.Run(tc.name, func(t *testing.T) {
			result := findHighAccessEmployees(tc.accessTimes)
			assert.ElementsMatch(t, tc.expected, result)
		})
	}
}

func Test_longestSubstring(t *testing.T) {
	testCases := []struct {
		name     string
		s        string
		k        int
		expected int
	}{
		{"leetcode_example1", "aaabb", 3, 3},  // "aaa"
		{"leetcode_example2", "ababbc", 2, 5}, // "ababb"
		{"all_satisfy", "aaabbb", 1, 6},       // whole string
		{"none_satisfy", "abcdef", 2, 0},      // every char appears once
		{"empty_string", "", 1, 0},
		{"single_char_meets_k", "aaaa", 4, 4},
		{"single_char_short", "aaa", 4, 0}, // "a" only appears 3 times, k=4
		{"mixed", "ababacb", 3, 0},
		{"all_26_letters", "abcdefghijklmnopqrstuvwxyz", 1, 26}, // needs uniqueTarget = 26         // no char appears ≥ 3 in a valid window
	}

	for _, tc := range testCases {
		t.Run(tc.name, func(t *testing.T) {
			assert.Equal(t, tc.expected, longestSubstring(tc.s, tc.k))
		})
	}
}

func Test_findSubstring(t *testing.T) {
	testCases := []struct {
		name     string
		s        string
		words    []string
		expected []int
	}{
		{
			"leetcode_example1",
			"barfoothefoobarman",
			[]string{"foo", "bar"},
			[]int{0, 9},
		},
		{
			"leetcode_example2",
			"wordgoodgoodgoodbestword",
			[]string{"word", "good", "best", "word"},
			[]int{},
		},
		{
			"leetcode_example3",
			"barfoofoobarthefoobarman",
			[]string{"bar", "foo", "the"},
			[]int{6, 9, 12},
		},
		{
			"single_word",
			"aaa",
			[]string{"a"},
			[]int{0, 1, 2},
		},
		{
			"duplicate_words",
			"aaaa",
			[]string{"aa", "aa"},
			[]int{0},
		},
		{
			"no_match",
			"lingmindraboofooowingdrabo",
			[]string{"fooo", "barr", "wing", "ding", "wing"},
			[]int{},
		},
	}

	for _, tc := range testCases {
		t.Run(tc.name, func(t *testing.T) {
			result := findSubstring(tc.s, tc.words)
			assert.ElementsMatch(t, tc.expected, result)
		})
	}
}

func Test_longestOnes(t *testing.T) {
	tests := []struct {
		name     string
		nums     []int
		k        int
		expected int
	}{
		{
			// flip indices 3 and 4 → window [1,1,1,0,0] becomes all ones after 2 flips → length 6
			name:     "leetcode_example_1",
			nums:     []int{1, 1, 1, 0, 0, 0, 1, 1, 1, 1, 0},
			k:        2,
			expected: 6,
		},
		{
			// k=3 flips; optimal window covers indices 0..9, length 10
			name:     "leetcode_example_2",
			nums:     []int{0, 0, 1, 1, 0, 0, 1, 1, 1, 0, 1, 1, 0, 0, 0, 1, 1, 1, 1},
			k:        3,
			expected: 10,
		},
		{
			// all ones, no flips needed
			name:     "all_ones",
			nums:     []int{1, 1, 1, 1},
			k:        0,
			expected: 4,
		},
		{
			// k=0, no zeros can be flipped → longest consecutive ones block is 2
			name:     "k_zero_no_flips",
			nums:     []int{1, 0, 1, 1, 0},
			k:        0,
			expected: 2,
		},
		{
			// k covers all zeros → entire array
			name:     "k_covers_all_zeros",
			nums:     []int{0, 1, 0, 1, 0},
			k:        3,
			expected: 5,
		},
		{
			// single element
			name:     "single_zero_k1",
			nums:     []int{0},
			k:        1,
			expected: 1,
		},
	}

	for _, tt := range tests {
		t.Run(tt.name, func(t *testing.T) {
			assert.Equal(t, tt.expected, longestOnes(tt.nums, tt.k))
		})
	}
}

// ── Brute-force checks and LeetCode-size inputs ──────────────────────────────

func randomString(rng *rand.Rand, n int, alphabet string) string {
	b := make([]byte, n)
	for i := range b {
		b[i] = alphabet[rng.Intn(len(alphabet))]
	}
	return string(b)
}

func randomInts(rng *rand.Rand, n, lo, hi int) []int {
	nums := make([]int, n)
	for i := range nums {
		nums[i] = lo + rng.Intn(hi-lo+1)
	}
	return nums
}

func countBytes(s string) map[byte]int {
	counts := map[byte]int{}
	for i := range s {
		counts[s[i]]++
	}
	return counts
}

// longestUniqueBrute scans forward from every start until a repeat.
func longestUniqueBrute(s string) int {
	best := 0
	for i := range len(s) {
		seen := map[byte]bool{}
		j := i
		for j < len(s) && !seen[s[j]] {
			seen[s[j]] = true
			j++
		}
		best = max(best, j-i)
	}
	return best
}

// covers reports whether window holds every character of t, duplicates included.
func covers(window, t string) bool {
	have := countBytes(window)
	for c, n := range countBytes(t) {
		if have[c] < n {
			return false
		}
	}
	return true
}

// minWindowLenByLength binary-searches the shortest length L such that
// some fixed window of length L covers t; 0 if none does.
func minWindowLenByLength(s, t string) int {
	need := countBytes(t)
	coversAtLength := func(length int) bool {
		have := map[byte]int{}
		for i := range len(s) {
			have[s[i]]++
			if i >= length {
				have[s[i-length]]--
			}
			if i >= length-1 {
				ok := true
				for c, n := range need {
					if have[c] < n {
						ok = false
						break
					}
				}
				if ok {
					return true
				}
			}
		}
		return false
	}
	if !coversAtLength(len(s)) {
		return 0
	}
	return sort.Search(len(s), func(length int) bool { return length > 0 && coversAtLength(length) })
}

// characterReplacementByLetter tries each letter as the one kept: the
// longest window with at most k other letters.
func characterReplacementByLetter(s string, k int) int {
	best := 0
	for c := byte('A'); c <= 'Z'; c++ {
		others := 0
		for left, right := 0, 0; right < len(s); right++ {
			if s[right] != c {
				others++
			}
			for others > k {
				if s[left] != c {
					others--
				}
				left++
			}
			best = max(best, right-left+1)
		}
	}
	return best
}

// findAnagramsFixed slides a window exactly as long as p and compares 26 counts.
func findAnagramsFixed(s, p string) []int {
	starts := []int{}
	var want, have [26]int
	for i := range p {
		want[p[i]-'a']++
	}
	for i := range len(s) {
		have[s[i]-'a']++
		if i >= len(p) {
			have[s[i-len(p)]-'a']--
		}
		if i >= len(p)-1 && have == want {
			starts = append(starts, i-len(p)+1)
		}
	}
	return starts
}

// minSubArrayLenBinarySearch binary-searches prefix sums for each start.
func minSubArrayLenBinarySearch(target int, nums []int) int {
	prefix := make([]int, len(nums)+1)
	for i, num := range nums {
		prefix[i+1] = prefix[i] + num
	}
	best := 0
	for i := range nums {
		// first j with prefix[j] - prefix[i] >= target
		j := sort.SearchInts(prefix, prefix[i]+target)
		if j <= len(nums) && (best == 0 || j-i < best) {
			best = j - i
		}
	}
	return best
}

// highAccessBrute converts to minutes and tries every three accesses.
func highAccessBrute(accessTimes [][]string) []string {
	minutes := map[string][]int{}
	for _, entry := range accessTimes {
		var h, m int
		fmt.Sscanf(entry[1], "%02d%02d", &h, &m)
		minutes[entry[0]] = append(minutes[entry[0]], h*60+m)
	}
	names := []string{}
	for name, ts := range minutes {
		found := false
		for a := range ts {
			for b := range ts {
				for c := range ts {
					if a != b && b != c && a != c && ts[a] <= ts[b] && ts[a] <= ts[c] &&
						ts[b]-ts[a] < 60 && ts[c]-ts[a] < 60 {
						found = true
					}
				}
			}
		}
		if found {
			names = append(names, name)
		}
	}
	return names
}

// longestOnesBinarySearch counts zeros with prefix sums and binary-searches
// the furthest left each right can reach.
func longestOnesBinarySearch(nums []int, k int) int {
	zeros := make([]int, len(nums)+1)
	for i, num := range nums {
		zeros[i+1] = zeros[i] + 1 - num
	}
	best := 0
	for right := 1; right <= len(nums); right++ {
		// smallest left with zeros[right] - zeros[left] <= k
		left := sort.SearchInts(zeros[:right], zeros[right]-k)
		best = max(best, right-left)
	}
	return best
}

// longestSubstringDivide splits s at every character that appears fewer
// than k times in it, since no valid substring can hold one.
func longestSubstringDivide(s string, k int) int {
	counts := countBytes(s)
	for i := range len(s) {
		if counts[s[i]] < k {
			best := 0
			for _, part := range strings.FieldsFunc(s, func(r rune) bool { return counts[byte(r)] < k }) {
				best = max(best, longestSubstringDivide(part, k))
			}
			return best
		}
	}
	return len(s)
}

// kDistinctBrute scans forward from every start until k+1 kinds appear.
func kDistinctBrute(s string, k int) int {
	best := 0
	for i := range len(s) {
		kinds := map[byte]bool{}
		j := i
		for j < len(s) && (kinds[s[j]] || len(kinds) < k) {
			kinds[s[j]] = true
			j++
		}
		best = max(best, j-i)
	}
	return best
}

// findSubstringBrute checks every start by counting its words.
func findSubstringBrute(s string, words []string) []int {
	wordLen, starts := len(words[0]), []int{}
	for i := 0; i+wordLen*len(words) <= len(s); i++ {
		counts := map[string]int{}
		for _, w := range words {
			counts[w]++
		}
		ok := true
		for j := range len(words) {
			w := s[i+j*wordLen : i+(j+1)*wordLen]
			counts[w]--
			if counts[w] < 0 {
				ok = false
				break
			}
		}
		if ok {
			starts = append(starts, i)
		}
	}
	return starts
}

func sorted(nums []int) []int {
	nums = slices.Clone(nums)
	sort.Ints(nums)
	return nums
}

func Test_slidingWindow_matchesBrute(t *testing.T) {
	rng := rand.New(rand.NewSource(3))
	for range 1000 {
		s := randomString(rng, rng.Intn(16), "abcd")
		k := rng.Intn(4)

		// 3, and the rune version on the same text with multi-byte letters
		want := longestUniqueBrute(s)
		assert.Equal(t, want, lengthOfLongestSubstring(s), "3 %q", s)
		wide := strings.NewReplacer("a", "α", "b", "β", "c", "γ", "d", "δ").Replace(s)
		assert.Equal(t, want, lengthOfLongestSubstringRune(wide), "3 rune %q", wide)

		// 76: the answer is unique on LeetCode; here ties can occur, so
		// check the length and that the window covers t
		target := randomString(rng, 1+rng.Intn(4), "abcd")
		got := minWindow(s, target)
		assert.Equal(t, minWindowLenByLength(s, target), len(got), "76 %q %q", s, target)
		if got != "" {
			assert.True(t, strings.Contains(s, got) && covers(got, target), "76 %q %q -> %q", s, target, got)
		}

		upper := randomString(rng, rng.Intn(16), "ABC")
		assert.Equal(t, characterReplacementByLetter(upper, k), characterReplacement(upper, k), "424 %q k=%d", upper, k)

		p := randomString(rng, 1+rng.Intn(4), "abc")
		text := randomString(rng, rng.Intn(16), "abc")
		assert.Equal(t, findAnagramsFixed(text, p), findAnagrams(text, p), "438 %q %q", text, p)

		nums := randomInts(rng, rng.Intn(12), 1, 5)
		goal := 1 + rng.Intn(20)
		assert.Equal(t, minSubArrayLenBinarySearch(goal, nums), minSubArrayLen(goal, nums), "209 %v %d", nums, goal)

		var accessTimes [][]string
		for range rng.Intn(10) {
			accessTimes = append(accessTimes, []string{string("xyz"[rng.Intn(3)]), fmt.Sprintf("%02d%02d", rng.Intn(3), rng.Intn(60))})
		}
		assert.ElementsMatch(t, highAccessBrute(accessTimes), findHighAccessEmployees(accessTimes), "2933 %v", accessTimes)

		dup := randomInts(rng, rng.Intn(10), 0, 4)
		gap := rng.Intn(5)
		nearby := false
		for i := range dup {
			for j := i + 1; j < len(dup) && j-i <= gap; j++ {
				nearby = nearby || dup[i] == dup[j]
			}
		}
		assert.Equal(t, nearby, containsNearbyDuplicate(dup, gap), "219 %v %d", dup, gap)

		bits := randomInts(rng, rng.Intn(16), 0, 1)
		assert.Equal(t, longestOnesBinarySearch(bits, k), longestOnes(bits, k), "1004 %v k=%d", bits, k)

		atLeast := 1 + rng.Intn(3)
		assert.Equal(t, longestSubstringDivide(s, atLeast), longestSubstring(s, atLeast), "395 %q k=%d", s, atLeast)

		assert.Equal(t, kDistinctBrute(s, k), lengthOfLongestSubstringKDistinct(s, k), "340 %q k=%d", s, k)

		wordLen := 1 + rng.Intn(2)
		words := make([]string, 1+rng.Intn(3))
		for i := range words {
			words[i] = randomString(rng, wordLen, "ab")
		}
		haystack := randomString(rng, rng.Intn(16), "ab")
		assert.Equal(t, findSubstringBrute(haystack, words), sorted(findSubstring(haystack, words)), "30 %q %v", haystack, words)
	}
}

func Test_slidingWindow_largeInputs(t *testing.T) {
	rng := rand.New(rand.NewSource(4))
	letters := "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ"

	t.Run("3_50000_chars", func(t *testing.T) {
		var printable strings.Builder
		for c := byte(' '); c <= '~'; c++ {
			printable.WriteByte(c)
		}
		s := randomString(rng, 50_000, printable.String())
		assert.Equal(t, longestUniqueBrute(s), lengthOfLongestSubstring(s))
		// all 95 printable characters in a row, repeated
		cycle := strings.Repeat(printable.String(), 600)
		assert.Equal(t, 95, lengthOfLongestSubstring(cycle[:50_000]))
	})
	t.Run("76_100000_chars", func(t *testing.T) {
		s := randomString(rng, 100_000, letters)
		target := randomString(rng, 200, letters)
		assert.Equal(t, minWindowLenByLength(s, target), len(minWindow(s, target)))
		// x and y once each, far into a run of a: the answer is between them
		long := strings.Repeat("a", 50_000) + "x" + strings.Repeat("a", 10) + "y" + strings.Repeat("a", 49_988)
		assert.Equal(t, "x"+strings.Repeat("a", 10)+"y", minWindow(long, "xaay"))
	})
	t.Run("424_100000_chars", func(t *testing.T) {
		s := randomString(rng, 100_000, "ABCDEFGHIJKLMNOPQRSTUVWXYZ")
		for _, k := range []int{0, 7, 5000} {
			assert.Equal(t, characterReplacementByLetter(s, k), characterReplacement(s, k), "k=%d", k)
		}
	})
	t.Run("438_30000_chars", func(t *testing.T) {
		s := randomString(rng, 30_000, "ab")
		assert.Equal(t, findAnagramsFixed(s, "aabab"), findAnagrams(s, "aabab"))
	})
	t.Run("209_100000_nums", func(t *testing.T) {
		nums := randomInts(rng, 100_000, 1, 10_000)
		for _, target := range []int{1, 77_777, 1_000_000_000} {
			assert.Equal(t, minSubArrayLenBinarySearch(target, nums), minSubArrayLen(target, nums), "target=%d", target)
		}
	})
	t.Run("2933_100_accesses", func(t *testing.T) {
		var accessTimes [][]string
		for range 100 {
			accessTimes = append(accessTimes, []string{string("abcde"[rng.Intn(5)]), fmt.Sprintf("%02d%02d", rng.Intn(24), rng.Intn(60))})
		}
		assert.ElementsMatch(t, highAccessBrute(accessTimes), findHighAccessEmployees(accessTimes))
	})
	t.Run("219_100000_nums", func(t *testing.T) {
		// all distinct except one pair 777 apart
		nums := rng.Perm(100_000)
		nums[90_000] = nums[90_000-777]
		assert.True(t, containsNearbyDuplicate(nums, 777))
		assert.False(t, containsNearbyDuplicate(nums, 776))
	})
	t.Run("1004_100000_bits", func(t *testing.T) {
		bits := randomInts(rng, 100_000, 0, 1)
		for _, k := range []int{0, 10, 50_000} {
			assert.Equal(t, longestOnesBinarySearch(bits, k), longestOnes(bits, k), "k=%d", k)
		}
	})
	t.Run("395_10000_chars", func(t *testing.T) {
		s := randomString(rng, 10_000, "abcde")
		for _, k := range []int{1, 3, 2000, 100_000} {
			assert.Equal(t, longestSubstringDivide(s, k), longestSubstring(s, k), "k=%d", k)
		}
	})
	t.Run("340_50000_chars", func(t *testing.T) {
		s := randomString(rng, 50_000, letters)
		for _, k := range []int{0, 1, 26, 50} {
			assert.Equal(t, kDistinctBrute(s, k), lengthOfLongestSubstringKDistinct(s, k), "k=%d", k)
		}
	})
	t.Run("30_10000_chars", func(t *testing.T) {
		// 5000 words "a" in a run of 10^4 a's: every start up to 5000 matches
		words := slices.Repeat([]string{"a"}, 5000)
		want := make([]int, 5001)
		for i := range want {
			want[i] = i
		}
		assert.Equal(t, want, sorted(findSubstring(strings.Repeat("a", 10_000), words)))

		s := randomString(rng, 10_000, "ab")
		words = make([]string, 6)
		for i := range words {
			words[i] = randomString(rng, 2, "ab")
		}
		assert.Equal(t, findSubstringBrute(s, words), sorted(findSubstring(s, words)))
	})
}
