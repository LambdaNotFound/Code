package dp

import (
	"math/rand/v2"
	"strings"
	"testing"

	"github.com/stretchr/testify/assert"
)

func Test_longestPalindrome(t *testing.T) {
	testCases := []struct {
		name     string
		input    string
		expected string
	}{
		{"case 1", "babad", "bab"},
		{"case 2", "cbbd", "bb"},
		{name: "single_char", input: "a", expected: "a"},
		{name: "all_same", input: "aaaa", expected: "aaaa"},
		{name: "entire_string", input: "racecar", expected: "racecar"},
		{name: "no_palindrome_longer_than_1", input: "abcd", expected: "a"},
		{name: "even_palindrome", input: "aabb", expected: "aa"},
		// "xabacabay": "abacaba" is a 7-char palindrome in the middle
		{name: "palindrome_in_middle", input: "xabacabay", expected: "abacaba"},
	}

	for _, tc := range testCases {
		t.Run(tc.name, func(t *testing.T) {
			assert.Equal(t, tc.expected, longestPalindrome(tc.input))
			assert.Equal(t, tc.expected, longestPalindromeOptimized(tc.input))
		})
	}
}

func Test_countSubstrings(t *testing.T) {
	tests := []struct {
		name     string
		input    string
		expected int
	}{
		{name: "single_char", input: "a", expected: 1},
		{name: "two_same", input: "aa", expected: 3},
		{name: "two_diff", input: "ab", expected: 2},
		{name: "leetcode_example1", input: "abc", expected: 3},
		{name: "leetcode_example2", input: "aaa", expected: 6},
		{name: "palindrome_in_middle", input: "aba", expected: 4},
	}

	for _, tc := range tests {
		t.Run(tc.name, func(t *testing.T) {
			assert.Equal(t, tc.expected, countSubstrings(tc.input))
		})
	}
}

// isPalindrome reports whether s reads the same backwards.
func isPalindrome(s string) bool {
	for i, j := 0, len(s)-1; i < j; i, j = i+1, j-1 {
		if s[i] != s[j] {
			return false
		}
	}
	return true
}

func Test_palindrome_matchesBruteForce(t *testing.T) {
	r := rand.New(rand.NewPCG(5, 0))
	for trial := 0; trial < 300; trial++ {
		var b strings.Builder
		for range 1 + r.IntN(16) {
			b.WriteByte('a' + byte(r.IntN(3))) // three letters, so palindromes are common
		}
		s := b.String()

		longest, count := 0, 0
		for i := range s {
			for j := i + 1; j <= len(s); j++ {
				if isPalindrome(s[i:j]) {
					longest = max(longest, j-i)
					count++
				}
			}
		}
		for name, f := range map[string]func(string) string{"2d": longestPalindrome, "1d": longestPalindromeOptimized} {
			got := f(s)
			assert.True(t, strings.Contains(s, got) && isPalindrome(got), "%s: %q from %q", name, got, s)
			assert.Equal(t, longest, len(got), "%s: %q", name, s)
		}
		assert.Equal(t, count, countSubstrings(s), "647: %q", s)
	}
}

func Test_palindrome_largestInputs(t *testing.T) {
	// LeetCode's largest strings: 1000 characters for 5, 1000 for 647
	same := strings.Repeat("a", 1000)
	assert.Equal(t, same, longestPalindrome(same))
	assert.Equal(t, same, longestPalindromeOptimized(same))
	assert.Equal(t, 1000*1001/2, countSubstrings(same)) // every substring
}
