package trie

import (
	"math/rand"
	"sort"
	"strings"
	"testing"

	"github.com/stretchr/testify/assert"
)

func Test_shortestSubstrings(t *testing.T) {
	t.Run("leetcode_example_1", func(t *testing.T) {
		// "ab" < "ca" lexicographically, both length 2 and unique to "cab"
		// "ad" is a substring of "bad", so "ad" has no unique substring
		// "ba" is unique to "bad" (length 2, shorter than "bad")
		// "c" appears in "cab", so "c" has no unique substring
		arr := []string{"cab", "ad", "bad", "c"}
		expected := []string{"ab", "", "ba", ""}
		assert.Equal(t, expected, shortestSubstrings(arr))
	})

	t.Run("leetcode_example_2", func(t *testing.T) {
		// every substring of "abc" and "bcd" also appears in "abcd"
		// "abcd" itself is the only substring unique to arr[2]
		arr := []string{"abc", "bcd", "abcd"}
		expected := []string{"", "", "abcd"}
		assert.Equal(t, expected, shortestSubstrings(arr))
	})

	t.Run("two_disjoint_strings", func(t *testing.T) {
		// no letter is shared, so each string's first letter is unique
		arr := []string{"abc", "d"}
		assert.Equal(t, []string{"a", "d"}, shortestSubstrings(arr))
	})

	t.Run("identical_strings", func(t *testing.T) {
		// Both strings are the same — no substring is unique to either
		arr := []string{"abc", "abc"}
		expected := []string{"", ""}
		assert.Equal(t, expected, shortestSubstrings(arr))
	})

	t.Run("one_char_strings_distinct", func(t *testing.T) {
		arr := []string{"a", "b", "c"}
		expected := []string{"a", "b", "c"}
		assert.Equal(t, expected, shortestSubstrings(arr))
	})

	t.Run("one_char_strings_duplicate", func(t *testing.T) {
		arr := []string{"a", "a"}
		expected := []string{"", ""}
		assert.Equal(t, expected, shortestSubstrings(arr))
	})

	t.Run("substring_overlap", func(t *testing.T) {
		// every substring of "ab" also appears in "abc", so "ab" has no unique substring
		// "c" (length 1) is unique to "abc" — shorter than "bc" or "abc"
		arr := []string{"ab", "abc"}
		expected := []string{"", "c"}
		assert.Equal(t, expected, shortestSubstrings(arr))
	})

	t.Run("repeated_chars_in_string", func(t *testing.T) {
		// "aaa" — all its substrings are "a", "aa", "aaa".
		// "bbb" has "b","bb","bbb"; none overlap with "aaa".
		arr := []string{"aaa", "bbb"}
		expected := []string{"a", "b"}
		assert.Equal(t, expected, shortestSubstrings(arr))
	})

	t.Run("lexicographic_tiebreak", func(t *testing.T) {
		// "c" and "b" are both unique to "cb"; "b" is smaller though it comes later
		arr := []string{"cb", "a"}
		assert.Equal(t, []string{"b", "a"}, shortestSubstrings(arr))
	})
}

// shortestSubstringsBrute tries the substrings of each string from the
// shortest up, keeping those found in no other string, and returns the
// smallest of the first length that has any.
func shortestSubstringsBrute(arr []string) []string {
	answer := make([]string, len(arr))
	for i, s := range arr {
		for length := 1; length <= len(s) && answer[i] == ""; length++ {
			unique := []string{}
			for start := 0; start+length <= len(s); start++ {
				sub := s[start : start+length]
				found := false
				for j, other := range arr {
					if j != i && strings.Contains(other, sub) {
						found = true
						break
					}
				}
				if !found {
					unique = append(unique, sub)
				}
			}
			if len(unique) > 0 {
				sort.Strings(unique)
				answer[i] = unique[0]
			}
		}
	}
	return answer
}

func randomStrings(r *rand.Rand, n, maxLen int, alphabet string) []string {
	arr := make([]string, n)
	for i := range arr {
		b := make([]byte, 1+r.Intn(maxLen))
		for j := range b {
			b[j] = alphabet[r.Intn(len(alphabet))]
		}
		arr[i] = string(b)
	}
	return arr
}

func Test_shortestSubstrings_matchesBrute(t *testing.T) {
	r := rand.New(rand.NewSource(5))
	for iter := 0; iter < 3000; iter++ {
		arr := randomStrings(r, 2+r.Intn(5), 6, "ab")
		if !assert.Equal(t, shortestSubstringsBrute(arr), shortestSubstrings(arr), "%q", arr) {
			return
		}
	}
}

func Test_shortestSubstrings_largeInputs(t *testing.T) {
	r := rand.New(rand.NewSource(6))
	// LeetCode's limits: 100 strings of up to 20 letters; a two-letter
	// alphabet makes most short substrings shared
	for _, alphabet := range []string{"ab", "abcdefghijklmnopqrstuvwxyz"} {
		arr := randomStrings(r, 100, 20, alphabet)
		for i := range arr[:50] {
			arr[i] = arr[i] + strings.Repeat(alphabet[:1], 20-len(arr[i])) // half at full length
		}
		assert.Equal(t, shortestSubstringsBrute(arr), shortestSubstrings(arr), alphabet)
	}
}
