package hashtable

import (
	"math/rand/v2"
	"strings"
	"testing"

	"github.com/stretchr/testify/assert"
)

func Test_isPalindrome(t *testing.T) {
	tests := []struct {
		name     string
		s        string
		expected bool
	}{
		{name: "empty", s: "", expected: true},
		{name: "single_char", s: "a", expected: true},
		{name: "two_same", s: "aa", expected: true},
		{name: "two_diff", s: "ab", expected: false},
		{name: "odd_palindrome", s: "racecar", expected: true},
		{name: "even_palindrome", s: "abba", expected: true},
		{name: "not_palindrome", s: "hello", expected: false},
	}

	for _, tt := range tests {
		t.Run(tt.name, func(t *testing.T) {
			assert.Equal(t, tt.expected, isPalindrome(tt.s))
		})
	}
}

func Test_reverse(t *testing.T) {
	tests := []struct {
		name     string
		s        string
		expected string
	}{
		{name: "empty", s: "", expected: ""},
		{name: "single", s: "a", expected: "a"},
		{name: "two", s: "ab", expected: "ba"},
		{name: "word", s: "hello", expected: "olleh"},
		{name: "palindrome", s: "racecar", expected: "racecar"},
	}

	for _, tt := range tests {
		t.Run(tt.name, func(t *testing.T) {
			assert.Equal(t, tt.expected, reverse(tt.s))
		})
	}
}

func Test_palindromePairs(t *testing.T) {
	tests := []struct {
		name     string
		words    []string
		expected [][]int
	}{
		{
			name:     "leetcode_example1",
			words:    []string{"abcd", "dcba", "lls", "s", "sssll"},
			expected: [][]int{{0, 1}, {1, 0}, {3, 2}, {2, 4}},
		},
		{
			name:     "leetcode_example2",
			words:    []string{"bat", "tab", "cat"},
			expected: [][]int{{0, 1}, {1, 0}},
		},
		{
			name:     "with_empty_string",
			words:    []string{"a", ""},
			expected: [][]int{{0, 1}, {1, 0}},
		},
		{
			name:     "all_same_palindromes",
			words:    []string{"aa", "bb"},
			expected: [][]int{},
		},
		{
			name:     "single_word",
			words:    []string{"abc"},
			expected: [][]int{},
		},
		{
			// Case 4: suffix is palindrome, reverse(prefix) found in list
			// "abcxyx": suffix "xyx" is palindrome, prefix "abc" → reverse is "cba" (index 1)
			// → "abcxyx"+"cba" = "abcxyxcba" ✓
			name:     "case4_palindrome_suffix",
			words:    []string{"abcxyx", "cba"},
			expected: [][]int{{0, 1}},
		},
	}

	for _, tt := range tests {
		t.Run(tt.name, func(t *testing.T) {
			got := palindromePairs(tt.words)
			assert.ElementsMatch(t, tt.expected, got)
		})
	}
}

func Test_palindromePairs_matchesEveryPair(t *testing.T) {
	r := rand.New(rand.NewPCG(336, 0))
	for trial := 0; trial < 300; trial++ {
		seen := map[string]bool{}
		var words []string
		for len(words) < 1+r.IntN(8) {
			var b strings.Builder
			for range r.IntN(4) { // lengths 0 to 3, so "" turns up too
				b.WriteByte('a' + byte(r.IntN(2)))
			}
			if word := b.String(); !seen[word] { // LeetCode's words are unique
				seen[word] = true
				words = append(words, word)
			}
		}
		want := [][]int{}
		for i := range words {
			for j := range words {
				if i != j && isPalindrome(words[i]+words[j]) {
					want = append(want, []int{i, j})
				}
			}
		}
		assert.ElementsMatch(t, want, palindromePairs(words), "%q", words)
	}
}

func Test_palindromePairs_manyWords(t *testing.T) {
	// 3,000 distinct words over two letters, up to 11 long, against every pair
	r := rand.New(rand.NewPCG(5000, 0))
	seen := map[string]bool{}
	var words []string
	for len(words) < 3000 {
		var b strings.Builder
		for range 1 + r.IntN(11) {
			b.WriteByte('a' + byte(r.IntN(2)))
		}
		if word := b.String(); !seen[word] {
			seen[word] = true
			words = append(words, word)
		}
	}
	got := palindromePairs(words)
	count := 0
	for i := range words {
		for j := range words {
			if i != j && isPalindrome(words[i]+words[j]) {
				count++
			}
		}
	}
	assert.Len(t, got, count)
	for _, pair := range got {
		assert.True(t, isPalindrome(words[pair[0]]+words[pair[1]]), "%v", pair)
	}
}
